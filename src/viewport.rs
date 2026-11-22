//! Viewports (`basics/video.md#viewports`): each receiver of a person's video
//! says the shape of the area it shows it in, and fills that area with the
//! centre of the picture. The sender's self-view shows the union of what its
//! receivers keep, and in a group marks the intersection, what all of them
//! see.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A viewport not given again for this long is gone.
pub const FORGET: Duration = Duration::from_secs(12);

/// The centred part of a picture that is kept: fractions of its width and
/// height, each above 0 and at most 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub width: f64,
    pub height: f64,
}

impl Crop {
    /// The whole picture.
    pub const WHOLE: Crop = Crop {
        width: 1.0,
        height: 1.0,
    };

    /// What a viewport of width over height `view` keeps of a picture of
    /// width over height `source`: a fraction min(1, R/S) of its width and
    /// min(1, S/R) of its height.
    pub fn of(source: f64, view: f64) -> Crop {
        if !(source > 0.0 && view > 0.0 && source.is_finite() && view.is_finite()) {
            return Crop::WHOLE;
        }
        Crop {
            width: (view / source).min(1.0),
            height: (source / view).min(1.0),
        }
    }

    /// The pixels of a picture `w` by `h` this keeps, centred: left, top,
    /// width and height, at least one pixel each way.
    pub fn pixels(&self, w: i32, h: i32) -> (i32, i32, i32, i32) {
        let cw = ((w as f64 * self.width).round() as i32).clamp(1, w.max(1));
        let ch = ((h as f64 * self.height).round() as i32).clamp(1, h.max(1));
        ((w - cw) / 2, (h - ch) / 2, cw, ch)
    }
}

/// All that anyone sees: the widest width and the tallest height of the
/// crops. With none, the whole picture.
pub fn union(crops: &[Crop]) -> Crop {
    if crops.is_empty() {
        return Crop::WHOLE;
    }
    crops.iter().fold(
        Crop {
            width: 0.0,
            height: 0.0,
        },
        |a, c| Crop {
            width: a.width.max(c.width),
            height: a.height.max(c.height),
        },
    )
}

/// What everyone sees: the narrowest width and the shortest height of the
/// crops. With none, the whole picture.
pub fn intersection(crops: &[Crop]) -> Crop {
    crops.iter().fold(Crop::WHOLE, |a, c| Crop {
        width: a.width.min(c.width),
        height: a.height.min(c.height),
    })
}

/// Where the intersection lies within a self-view showing the union, as the
/// centred fraction of it: none when they are the same, as with one receiver.
pub fn reticle(crops: &[Crop]) -> Option<Crop> {
    let (u, i) = (union(crops), intersection(crops));
    let r = Crop {
        width: i.width / u.width,
        height: i.height / u.height,
    };
    (r.width < 0.999 || r.height < 0.999).then_some(r)
}

/// A shape as two small integers in lowest terms, each from 1 to 65535.
pub fn shape(width: i32, height: i32) -> Option<(u16, u16)> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let (mut a, mut b) = (width as u64, height as u64);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let (mut w, mut h) = (width as u64 / a, height as u64 / a);
    // Lowest terms past what two bytes hold: near enough, scaled down.
    while w > u64::from(u16::MAX) || h > u64::from(u16::MAX) {
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
    }
    Some((w as u16, h as u16))
}

/// The receivers' viewports, each by the voice it came from (none between
/// two people), and when it last came.
#[derive(Default)]
pub struct Viewports {
    seen: HashMap<Vec<u8>, ((u16, u16), Instant)>,
}

impl Viewports {
    pub fn set(&mut self, from: Option<&[u8]>, shape: (u16, u16), now: Instant) {
        self.seen
            .insert(from.unwrap_or_default().to_vec(), (shape, now));
    }

    /// Those given within the last twelve seconds; older ones go.
    pub fn current(&mut self, now: Instant) -> Vec<(u16, u16)> {
        self.seen
            .retain(|_, (_, at)| now.saturating_duration_since(*at) < FORGET);
        let mut v: Vec<_> = self.seen.values().map(|(s, _)| *s).collect();
        v.sort_unstable();
        v
    }

    /// What each current receiver keeps of a picture `w` by `h`.
    pub fn crops(&mut self, w: i32, h: i32, now: Instant) -> Vec<Crop> {
        let source = w as f64 / h as f64;
        self.current(now)
            .into_iter()
            .map(|(vw, vh)| Crop::of(source, f64::from(vw) / f64::from(vh)))
            .collect()
    }
}

/// The part `crop` keeps of a picture, made `w` by `h`.
pub fn cut(
    f: &crate::camera::Frame,
    crop: crate::viewport::Crop,
    w: i32,
    h: i32,
) -> crate::camera::Frame {
    let (left, top, cw, ch) = crop.pixels(f.width, f.height);
    let (w, h) = (w.max(1), h.max(1));
    let stride = (w as usize * 3).div_ceil(4) * 4;
    let mut data = vec![0u8; stride * h as usize];
    for y in 0..h as usize {
        let fy = top as usize + y * ch as usize / h as usize;
        for x in 0..w as usize {
            let fx = left as usize + x * cw as usize / w as usize;
            let from = fy * f.stride + fx * 3;
            let to = y * stride + x * 3;
            if from + 3 <= f.data.len() {
                data[to..to + 3].copy_from_slice(&f.data[from..from + 3]);
            }
        }
    }
    crate::camera::Frame {
        width: w,
        height: h,
        stride,
        data,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_receiver_keeps_the_centre_and_one_side_whole() {
        let s = 16.0 / 9.0;
        // A phone held upright: a little under a third of the width.
        let phone = Crop::of(s, 9.0 / 16.0);
        assert!(near(phone.width, 81.0 / 256.0) && near(phone.height, 1.0));
        // A 16:10 laptop: nine tenths of the width.
        let laptop = Crop::of(s, 8.0 / 5.0);
        assert!(near(laptop.width, 0.9) && near(laptop.height, 1.0));
        // A wider window than the picture keeps all the width.
        let wide = Crop::of(s, 21.0 / 9.0);
        assert!(near(wide.width, 1.0) && near(wide.height, (16.0 / 9.0) / (21.0 / 9.0)));
        assert_eq!(Crop::of(s, s), Crop::WHOLE);
        // A shape that is no shape keeps everything.
        assert_eq!(Crop::of(s, 0.0), Crop::WHOLE);
        assert_eq!(Crop::of(f64::NAN, 1.0), Crop::WHOLE);
    }

    #[test]
    fn a_crop_in_pixels_is_centred() {
        let phone = Crop::of(640.0 / 360.0, 9.0 / 16.0);
        // 640 × 81/256 = 202.5, rounded.
        assert_eq!(phone.pixels(640, 360), (218, 0, 203, 360));
        assert_eq!(Crop::WHOLE.pixels(640, 360), (0, 0, 640, 360));
        let flat = Crop::of(640.0 / 360.0, 4.0);
        assert_eq!(flat.pixels(640, 360), (0, 100, 640, 160));
        // Never less than a pixel.
        let thin = Crop {
            width: 1e-6,
            height: 1.0,
        };
        assert_eq!(thin.pixels(640, 360).2, 1);
    }

    #[test]
    fn the_union_is_all_anyone_sees() {
        let s = 16.0 / 9.0;
        let crops = [Crop::of(s, 9.0 / 16.0), Crop::of(s, 8.0 / 5.0)];
        let u = union(&crops);
        assert!(near(u.width, 0.9) && near(u.height, 1.0));
        // One receiver wide, one flat: each keeps more one way.
        let mixed = [Crop::of(s, 1.0), Crop::of(s, 3.0)];
        let u = union(&mixed);
        assert!(near(u.width, 1.0) && near(u.height, 1.0));
        assert_eq!(union(&[]), Crop::WHOLE);
    }

    #[test]
    fn the_intersection_is_what_everyone_sees() {
        let s = 16.0 / 9.0;
        let crops = [Crop::of(s, 9.0 / 16.0), Crop::of(s, 8.0 / 5.0)];
        let i = intersection(&crops);
        assert!(near(i.width, 81.0 / 256.0) && near(i.height, 1.0));
        let mixed = [Crop::of(s, 1.0), Crop::of(s, 3.0)];
        let i = intersection(&mixed);
        assert!(near(i.width, 9.0 / 16.0) && near(i.height, (16.0 / 9.0) / 3.0));
        assert_eq!(intersection(&[]), Crop::WHOLE);
    }

    #[test]
    fn the_reticle_is_the_intersection_within_the_union() {
        let s = 16.0 / 9.0;
        // The spec's example: the middle 81/256 of the camera, within a
        // self-view of its middle 9/10.
        let r = reticle(&[Crop::of(s, 9.0 / 16.0), Crop::of(s, 8.0 / 5.0)]).unwrap();
        assert!(near(r.width, (81.0 / 256.0) / 0.9) && near(r.height, 1.0));
        // One receiver, or receivers alike: no reticle.
        assert_eq!(reticle(&[Crop::of(s, 9.0 / 16.0)]), None);
        assert_eq!(reticle(&[Crop::of(s, 1.0), Crop::of(s, 1.0)]), None);
        assert_eq!(reticle(&[]), None);
    }

    /// A household's group call: four receivers of one sender's picture,
    /// each by its voice. The self-view shows the widest and the tallest
    /// any of them keeps, the reticle what every one keeps; one gone, both
    /// change with it.
    #[test]
    fn with_several_receivers_the_union_and_intersection_follow_each() {
        let start = Instant::now();
        let mut v = Viewports::default();
        v.set(Some(&[1; 8]), (9, 19), start); // a phone upright
        v.set(Some(&[2; 8]), (16, 10), start); // a laptop
        v.set(Some(&[3; 8]), (1, 1), start); // a square face in a grid
        v.set(Some(&[4; 8]), (21, 9), start); // a wide monitor
        let crops = v.crops(960, 540, start);
        assert_eq!(crops.len(), 4);
        let s = 16.0 / 9.0;
        let u = union(&crops);
        // All the width (the wide monitor), all the height (the others).
        assert!(near(u.width, 1.0) && near(u.height, 1.0));
        let i = intersection(&crops);
        assert!(near(i.width, (9.0 / 19.0) / s), "{i:?}");
        assert!(near(i.height, s / (21.0 / 9.0)), "{i:?}");
        let r = reticle(&crops).unwrap();
        assert!(near(r.width, i.width) && near(r.height, i.height));
        // The monitor and the phone gone: the laptop and the square remain.
        let later = start + Duration::from_secs(6);
        v.set(Some(&[2; 8]), (16, 10), later);
        v.set(Some(&[3; 8]), (1, 1), later);
        let crops = v.crops(960, 540, start + FORGET);
        assert_eq!(crops.len(), 2);
        let u = union(&crops);
        assert!(near(u.width, 0.9) && near(u.height, 1.0));
        let r = reticle(&crops).unwrap();
        assert!(near(r.width, (9.0 / 16.0) / 0.9) && near(r.height, 1.0));
        // A receiver saying again the same shape is still one receiver.
        v.set(Some(&[3; 8]), (1, 1), later);
        assert_eq!(v.crops(960, 540, later).len(), 2);
    }

    #[test]
    fn a_shape_is_sent_in_lowest_terms() {
        assert_eq!(shape(1920, 1080), Some((16, 9)));
        assert_eq!(shape(360, 760), Some((9, 19)));
        assert_eq!(shape(783, 421), Some((783, 421)));
        assert_eq!(shape(0, 10), None);
        assert_eq!(shape(10, -1), None);
        assert_eq!(shape(i32::MAX, 1), Some((65535, 1)));
    }

    #[test]
    fn a_viewport_not_given_again_is_forgotten() {
        let start = Instant::now();
        let mut v = Viewports::default();
        v.set(None, (16, 9), start);
        v.set(Some(&[1; 8]), (9, 16), start);
        assert_eq!(v.current(start), [(9, 16), (16, 9)]);
        // Given again, it stays; the other goes after twelve seconds.
        v.set(None, (16, 10), start + Duration::from_secs(10));
        assert_eq!(v.current(start + Duration::from_secs(11)).len(), 2);
        assert_eq!(v.current(start + FORGET), [(16, 10)]);
        assert_eq!(v.crops(640, 360, start + FORGET).len(), 1);
        assert!(v.current(start + Duration::from_secs(23)).is_empty());
    }
}
