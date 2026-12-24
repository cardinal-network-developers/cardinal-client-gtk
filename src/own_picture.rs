//! A person's own picture (D371): the words, how a square is cut of a
//! picture, how small it is made, and what is not opened at all. Nothing
//! here draws; `ui_own_picture.rs` does.

pub const TITLE: &str = "Your picture";
pub const CHOOSE: &str = "Choose a picture";
pub const CHANGE: &str = "Change";
pub const REMOVE: &str = "Remove";
/// Beneath the name and the picture.
pub const WHO_SEES: &str = "Your contacts see your name and picture, unless they picked others for \
                            you. Nobody else does, but for the name on an invitation or in a group.";
/// After a changed name, or a first picture: no old one is out there.
pub const SOON_SEEN: &str = "Your contacts will see it soon.";
/// After a picture changed or taken away.
pub const SOON: &str = "Your contacts will see it soon. They may keep a copy of the old picture.";
/// The window that cuts it, and what it says to do.
pub const HOW: &str = "Drag the picture to move it.";
pub const SIZE: &str = "Size";
pub const TURN: &str = "Turn";
pub const USE: &str = "Use";
pub const CANNOT_OPEN: &str = "This picture cannot be opened.";
pub const TOO_LARGE: &str = "This picture is too large to open.";
/// A contact's.
pub const THEIRS: &str = "Their picture";
pub const USE_THIS: &str = "Use this picture";
pub const THEIRS_AGAIN: &str = "Use theirs again";

/// Whose picture a contact's is, as About heads it.
pub fn whose(name: &str, picture: bool, own: Option<bool>) -> String {
    match (picture, own) {
        (true, Some(true)) => format!("Your picture for {name}"),
        (true, Some(false)) => THEIRS.to_owned(),
        _ => "Picture".to_owned(),
    }
}

/// What a file says of itself, before any of it is opened: a file as long
/// as this, or one that says it is this large, is not. A JPEG is read no
/// larger than it is shown; anything else is held whole first.
pub fn may_open(bytes: u64, jpeg: bool, w: i32, h: i32) -> bool {
    let most: i64 = if jpeg { 200_000_000 } else { 24_000_000 };
    bytes <= 64 << 20 && w > 0 && h > 0 && i64::from(w) * i64::from(h) <= most
}

/// What the service takes of a person's own picture (`basics/card.md`).
pub const MOST_BYTES: usize = 16 * 1024;
/// The sides it is tried at, the largest first, and the quality below which
/// a smaller one looks better: at 16 KB a face is best with every point it
/// can have, but what has more in it than a face shows blocks before it
/// shows a want of points. The last is taken at whatever quality fits.
const SIDES: [u32; 5] = [512, 448, 384, 320, 256];
const WORST: u8 = 55;
const BEST: u8 = 92;

/// The largest of these a square of `side` is shown at well in what the
/// service takes. `encode` gives the picture at a side and a quality.
pub fn smallest(side: u32, encode: impl Fn(u32, u8) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let last = SIDES[SIDES.len() - 1].min(side.max(1));
    let mut sides: Vec<u32> = SIDES.iter().copied().filter(|s| *s <= side).collect();
    // One a little smaller than a step is not made smaller than it is.
    if side < SIDES[0] && !sides.contains(&side) {
        sides.insert(0, side.max(1));
    }
    for s in sides {
        let worst = if s <= last { 1 } else { WORST };
        if let Some(found) = best_at(s, worst, &encode) {
            return Some(found);
        }
    }
    None
}

/// At one side, the best quality that fits, from `worst` up.
fn best_at(side: u32, worst: u8, encode: &impl Fn(u32, u8) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let fits = |q| encode(side, q).filter(|b| b.len() <= MOST_BYTES);
    let mut best = fits(worst)?;
    let (mut low, mut high) = (worst, BEST + 1);
    while high - low > 1 {
        let q = low + (high - low) / 2;
        match fits(q) {
            Some(b) => (low, best) = (q, b),
            None => high = q,
        }
    }
    Some(best)
}

/// The square cut of a picture: its middle and its side, in the picture's
/// own points. It never leaves the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    w: f64,
    h: f64,
    x: f64,
    y: f64,
    side: f64,
}

/// How far in it goes: a tenth of the picture, but no fewer points than
/// make a face on a list.
const NEAREST: f64 = 10.0;
const FEWEST: f64 = 96.0;

impl Cut {
    /// As large as the picture lets it be, in its middle.
    pub fn new(w: i32, h: i32) -> Cut {
        let (w, h) = (f64::from(w.max(1)), f64::from(h.max(1)));
        Cut {
            w,
            h,
            x: w / 2.0,
            y: h / 2.0,
            side: w.min(h),
        }
    }

    fn most(&self) -> f64 {
        self.w.min(self.h)
    }

    /// How many times nearer than the whole it can come.
    pub fn nearest(&self) -> f64 {
        (self.most() / FEWEST).clamp(1.0, NEAREST)
    }

    pub fn nearer(&self) -> f64 {
        self.most() / self.side
    }

    fn within(mut self) -> Cut {
        self.side = self.side.clamp(self.most() / self.nearest(), self.most());
        let half = self.side / 2.0;
        self.x = self.x.clamp(half, self.w - half);
        self.y = self.y.clamp(half, self.h - half);
        self
    }

    /// So many times nearer than the whole, about its middle.
    pub fn at(mut self, nearer: f64) -> Cut {
        self.side = self.most() / nearer.max(1.0);
        self.within()
    }

    /// The picture moved under it, by parts of its side: to the right shows
    /// more of its left.
    pub fn moved(mut self, dx: f64, dy: f64) -> Cut {
        self.x -= dx * self.side;
        self.y -= dy * self.side;
        self.within()
    }

    /// The picture turned a quarter to the right, the same part in it.
    pub fn turned(self) -> Cut {
        Cut {
            w: self.h,
            h: self.w,
            x: self.h - self.y,
            y: self.x,
            side: self.side,
        }
        .within()
    }

    /// In whole points: its left, its top and its side.
    pub fn square(&self) -> (i32, i32, i32) {
        let side = (self.side.round() as i32).clamp(1, self.most() as i32);
        let at = |mid: f64, most: f64| {
            ((mid - self.side / 2.0).round() as i32).clamp(0, most as i32 - side)
        };
        (at(self.x, self.w), at(self.y, self.h), side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for an encoder: as long as its points and quality make it.
    fn long(per: f64) -> impl Fn(u32, u8) -> Option<Vec<u8>> {
        move |s, q| {
            let n = f64::from(s * s) * per * f64::from(q) / 100.0;
            let mut b = vec![q; n as usize];
            b.insert(0, (s / 8) as u8);
            Some(b)
        }
    }

    fn found(side: u32, per: f64) -> (u32, u8, usize) {
        let b = smallest(side, long(per)).unwrap();
        (u32::from(b[0]) * 8, b[1], b.len())
    }

    #[test]
    fn it_is_as_large_as_looks_well_in_what_the_service_takes() {
        // Little in it: every point, at the best.
        assert_eq!(found(3000, 0.01).0, 512);
        assert_eq!(found(3000, 0.01).1, BEST);
        // More: fewer points, never below the worst that looks well.
        for per in [0.05, 0.1, 0.12, 0.15, 0.2, 0.25] {
            let (side, q, bytes) = found(3000, per);
            assert!(bytes <= MOST_BYTES, "{per}: {bytes}");
            assert!(q >= WORST || side == 256, "{per}: {side} at {q}");
        }
        assert_eq!(found(3000, 0.12).0, 448);
        // A great deal: the last, at whatever fits.
        let (side, q, bytes) = found(3000, 2.0);
        assert!(side == 256 && q < WORST && bytes <= MOST_BYTES);
        // And what fits nowhere is not made.
        assert!(smallest(512, |_, _| Some(vec![0; MOST_BYTES + 1])).is_none());
        assert!(smallest(512, |_, _| None).is_none());
    }

    #[test]
    fn a_small_picture_is_not_made_larger() {
        assert_eq!(found(400, 0.01).0, 400);
        assert_eq!(found(256, 0.01).0, 256);
        assert_eq!(found(120, 0.01).0, 120);
        assert!(found(120, 5.0).1 < WORST);
        assert_eq!(found(400, 0.2).0, 384);
    }

    #[test]
    fn the_square_never_leaves_the_picture() {
        let c = Cut::new(4000, 3000);
        assert_eq!(c.square(), (500, 0, 3000));
        // The whole height: it only goes sideways.
        assert_eq!(c.moved(1.0, 1.0).square(), (0, 0, 3000));
        assert_eq!(c.moved(-5.0, -1.0).square(), (1000, 0, 3000));
        let near = c.at(3.0);
        assert_eq!(near.square(), (1500, 1000, 1000));
        assert_eq!(near.moved(0.5, -0.25).square(), (1000, 1250, 1000));
        // Moved to a corner and let out again, it is whole there.
        assert_eq!(near.moved(-9.0, -9.0).at(1.0).square(), (1000, 0, 3000));
        // No nearer than there is anything to see, no further than it goes.
        assert_eq!(c.at(100.0).square().2, 300);
        assert_eq!(c.at(0.1).square().2, 3000);
        let small = Cut::new(120, 200);
        assert_eq!(small.nearest(), 1.25);
        assert_eq!(small.at(9.0).square().2, 96);
        assert_eq!(Cut::new(20, 30).at(4.0).square(), (0, 5, 20));
        assert_eq!(Cut::new(1, 1).square(), (0, 0, 1));
    }

    #[test]
    fn turned_it_keeps_the_part_in_it() {
        let c = Cut::new(4000, 3000).at(3.0).moved(1.0, 0.5);
        assert_eq!(c.square(), (500, 500, 1000));
        let t = c.turned();
        // What was near the left is near the top.
        assert_eq!(t.square(), (1500, 500, 1000));
        assert_eq!(t.turned().turned().turned(), c);
    }

    #[test]
    fn what_says_it_is_too_large_is_not_opened() {
        assert!(may_open(15_000, true, 512, 512));
        assert!(may_open(20 << 20, true, 12_000, 9_000));
        assert!(!may_open(15_000, true, 60_000, 60_000));
        assert!(!may_open(15_000, false, 30_000, 30_000));
        assert!(!may_open(100 << 20, true, 512, 512));
        assert!(!may_open(10, false, 0, 5));
    }

    #[test]
    fn whose_a_contacts_picture_is() {
        assert_eq!(whose("Ben", true, Some(true)), "Your picture for Ben");
        assert_eq!(whose("Ben", true, Some(false)), "Their picture");
        assert_eq!(whose("Ben", false, None), "Picture");
        // A service from before says nothing of whose it is.
        assert_eq!(whose("Ben", true, None), "Picture");
    }
}
