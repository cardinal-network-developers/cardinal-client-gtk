//! The faces of a group call (`basics/video.md#groups`): which of those on
//! it this window shows, where, and the level it asks of each.
//!
//! The one speaking most of late is shown large, asked for large, with
//! those who spoke before them small along the bottom, asked for small;
//! when nobody has the floor, everyone shows alike in a grid, each asked
//! for the size its square is drawn at. A person pinned is always large. A
//! desktop window shows up to six faces; those past that are asked for
//! nothing, as are those not heard from for a while.

use std::time::{Duration, Instant};

/// A device on the call, by the eight bytes the service names it with.
pub type Voice = Vec<u8>;

/// The levels a window asks of a sender: none, small, large.
pub const NONE: u8 = 0;
pub const SMALL: u8 = 1;
pub const LARGE: u8 = 2;

/// How many faces a desktop window shows at once.
pub const DESKTOP_FACES: usize = 6;

/// In a grid, a face drawn at least this wide is asked for large; small is
/// about 320 pixels wide, large about 960.
pub const LARGE_FROM: f64 = 480.0;

/// A voice not heard from for this long, in sound, viewport or picture,
/// has left the call.
pub const GONE_AFTER: Duration = Duration::from_secs(15);

/// How quickly speaking is forgotten: half of it every three seconds.
const HALF_LIFE: f64 = 3.0;

/// One has the floor with at least this share of what was said of late,
/// and keeps it down to the lower share, so that it does not flicker.
const FLOOR: f64 = 0.6;
const KEEP_FLOOR: f64 = 0.45;

/// At least this much speaking, in seconds as remembered, to have the
/// floor at all.
const ENOUGH: f64 = 0.5;

/// Space between faces, in pixels.
pub const GAP: f64 = 8.0;

/// Where a face is drawn, in pixels of the room for the call's video.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A face shown: whose, where, and the level asked of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub voice: Voice,
    pub rect: Rect,
    pub level: u8,
    pub pinned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One large, the others small.
    Speaker,
    /// Everyone alike.
    Grid,
}

/// How the faces are laid out, and the level asked of every voice on the
/// call, those not shown at none.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub mode: Mode,
    pub tiles: Vec<Tile>,
    pub hidden: Vec<Voice>,
}

impl Layout {
    /// The level asked of each voice on the call.
    pub fn levels(&self) -> Vec<(Voice, u8)> {
        self.tiles
            .iter()
            .map(|t| (t.voice.clone(), t.level))
            .chain(self.hidden.iter().map(|v| (v.clone(), NONE)))
            .collect()
    }

    /// The face that is largest: whose shape this window says as its
    /// viewport (`basics/video.md#viewports`).
    pub fn largest(&self) -> Option<&Tile> {
        self.tiles.iter().max_by(|a, b| {
            (a.rect.w * a.rect.h)
                .partial_cmp(&(b.rect.w * b.rect.h))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// The face the self-view sits on, in its lower right corner: the large
    /// one, or in a grid the one lowest and furthest right.
    pub fn corner(&self) -> Option<&Tile> {
        match self.mode {
            Mode::Speaker => self.tiles.first(),
            Mode::Grid => self.tiles.iter().max_by(|a, b| {
                let key = |t: &Tile| (t.rect.y + t.rect.h, t.rect.x + t.rect.w);
                key(a)
                    .partial_cmp(&key(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
        }
    }
}

/// What is known of one voice.
#[derive(Clone, Debug)]
struct Seen {
    voice: Voice,
    heard: Instant,
    spoke: Option<Instant>,
    /// Seconds of speaking, fading by `HALF_LIFE`, as of `at`.
    talk: f64,
    at: Instant,
}

impl Seen {
    fn talk(&self, now: Instant) -> f64 {
        let age = now.saturating_duration_since(self.at).as_secs_f64();
        self.talk * 0.5f64.powf(age / HALF_LIFE)
    }
}

/// Those on a group call as this window has heard them, in the order first
/// heard, who has the floor, and who is pinned.
#[derive(Default)]
pub struct Faces {
    seen: Vec<Seen>,
    floor: Option<Voice>,
    pinned: Option<Voice>,
}

impl Faces {
    fn entry(&mut self, voice: &[u8], now: Instant) -> &mut Seen {
        let at = match self.seen.iter().position(|s| s.voice == voice) {
            Some(at) => at,
            None => {
                self.seen.push(Seen {
                    voice: voice.to_vec(),
                    heard: now,
                    spoke: None,
                    talk: 0.0,
                    at: now,
                });
                self.seen.len() - 1
            }
        };
        let s = &mut self.seen[at];
        s.heard = s.heard.max(now);
        s
    }

    /// Something came from `voice`: a viewport or a picture.
    pub fn heard(&mut self, voice: &[u8], now: Instant) {
        self.entry(voice, now);
    }

    /// `voice` spoke for `seconds`: in a group, sound is sent only while
    /// someone speaks, so each frame of it is speech.
    pub fn spoke(&mut self, voice: &[u8], seconds: f64, now: Instant) {
        let s = self.entry(voice, now);
        s.talk = s.talk(now) + seconds;
        s.at = now;
        s.spoke = Some(now);
    }

    /// Pins `voice`, or unpins it if it is pinned: a pinned face is large.
    pub fn pin(&mut self, voice: &[u8]) {
        if self.pinned.as_deref() == Some(voice) {
            self.pinned = None;
        } else {
            self.pinned = Some(voice.to_vec());
        }
    }

    #[cfg(test)]
    pub fn pinned(&self) -> Option<&[u8]> {
        self.pinned.as_deref()
    }

    /// Those on the call now; any not heard from for `GONE_AFTER` are
    /// forgotten, and a pin on them goes too.
    pub fn present(&mut self, now: Instant) -> Vec<Voice> {
        self.seen
            .retain(|s| now.saturating_duration_since(s.heard) < GONE_AFTER);
        let here = |v: &Option<Voice>, seen: &[Seen]| {
            v.as_ref()
                .is_some_and(|v| seen.iter().any(|s| &s.voice == v))
        };
        if !here(&self.pinned, &self.seen) {
            self.pinned = None;
        }
        if !here(&self.floor, &self.seen) {
            self.floor = None;
        }
        self.seen.iter().map(|s| s.voice.clone()).collect()
    }

    /// Who has the floor: the one with most of what was said of late, if
    /// they said enough of it.
    fn floor(&mut self, now: Instant) -> Option<Voice> {
        let total: f64 = self.seen.iter().map(|s| s.talk(now)).sum();
        let share = |s: &Seen| {
            if total > 0.0 {
                s.talk(now) / total
            } else {
                0.0
            }
        };
        let keeps = self.floor.as_ref().and_then(|f| {
            self.seen
                .iter()
                .find(|s| &s.voice == f)
                .filter(|s| s.talk(now) >= ENOUGH && share(s) >= KEEP_FLOOR)
        });
        let floor = match keeps {
            Some(s) => Some(s.voice.clone()),
            None => self
                .seen
                .iter()
                .filter(|s| s.talk(now) >= ENOUGH && share(s) >= FLOOR)
                .max_by(|a, b| {
                    a.talk(now)
                        .partial_cmp(&b.talk(now))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|s| s.voice.clone()),
        };
        self.floor = floor.clone();
        floor
    }

    /// The faces in a room `w` by `h`, at most `most` of them, each asked
    /// for no more than `ceiling`.
    pub fn layout(&mut self, w: f64, h: f64, most: usize, ceiling: u8, now: Instant) -> Layout {
        self.present(now);
        let floor = self.floor(now);
        let large = self.pinned.clone().or(floor);
        // Who is shown first: the large one, then the most recent speakers,
        // then the others as they came.
        let mut order: Vec<&Seen> = self.seen.iter().collect();
        order.sort_by_key(|s| (Some(&s.voice) != large.as_ref(), std::cmp::Reverse(s.spoke)));
        let shown = order.len().min(most);
        let voices: Vec<Voice> = order.iter().map(|s| s.voice.clone()).collect();
        let (on, off) = voices.split_at(shown);
        let mode = if large.is_some() && shown > 0 {
            Mode::Speaker
        } else {
            Mode::Grid
        };
        let rects = match mode {
            Mode::Speaker => speaker_rects(w, h, shown),
            Mode::Grid => grid_rects(w, h, shown),
        };
        let tiles = on
            .iter()
            .zip(rects)
            .enumerate()
            .map(|(i, (voice, rect))| {
                let level = match mode {
                    Mode::Speaker if i == 0 => LARGE,
                    Mode::Speaker => SMALL,
                    Mode::Grid if rect.w >= LARGE_FROM => LARGE,
                    Mode::Grid => SMALL,
                };
                Tile {
                    voice: voice.clone(),
                    rect,
                    level: level.min(ceiling),
                    pinned: self.pinned.as_ref() == Some(voice),
                }
            })
            .collect();
        Layout {
            mode,
            tiles,
            hidden: off.to_vec(),
        }
    }
}

/// One large face above, the others small in a row along the bottom.
pub fn speaker_rects(w: f64, h: f64, n: usize) -> Vec<Rect> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        }];
    }
    let k = (n - 1) as f64;
    let mut strip = (h * 0.24).clamp(60.0, 200.0);
    let mut small_w = strip * 16.0 / 9.0;
    if k * small_w + (k - 1.0) * GAP > w {
        small_w = ((w - (k - 1.0) * GAP) / k).max(1.0);
        strip = small_w * 9.0 / 16.0;
    }
    let large = Rect {
        x: 0.0,
        y: 0.0,
        w,
        h: (h - strip - GAP).max(1.0),
    };
    let row = k * small_w + (k - 1.0) * GAP;
    let left = (w - row) / 2.0;
    std::iter::once(large)
        .chain((0..n - 1).map(|i| Rect {
            x: left + i as f64 * (small_w + GAP),
            y: h - strip,
            w: small_w,
            h: strip,
        }))
        .collect()
}

/// Everyone alike: the columns and rows that give each face the most room
/// of the camera's shape, the last row centred.
pub fn grid_rects(w: f64, h: f64, n: usize) -> Vec<Rect> {
    if n == 0 {
        return Vec::new();
    }
    let cell = |cols: usize| {
        let rows = n.div_ceil(cols);
        let cw = (w - (cols as f64 - 1.0) * GAP) / cols as f64;
        let ch = (h - (rows as f64 - 1.0) * GAP) / rows as f64;
        (rows, cw, ch)
    };
    // The room in each cell for a 16:9 picture.
    let room = |cols: usize| {
        let (_, cw, ch) = cell(cols);
        let fit = cw.min(ch * 16.0 / 9.0);
        fit * fit
    };
    let cols = (1..=n)
        .max_by(|a, b| {
            room(*a)
                .partial_cmp(&room(*b))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.cmp(a))
        })
        .unwrap_or(1);
    let (rows, cw, ch) = cell(cols);
    let mut out = Vec::with_capacity(n);
    for r in 0..rows {
        let in_row = (n - r * cols).min(cols);
        let used = in_row as f64 * cw + (in_row as f64 - 1.0) * GAP;
        let left = (w - used) / 2.0;
        for c in 0..in_row {
            out.push(Rect {
                x: left + c as f64 * (cw + GAP),
                y: r as f64 * (ch + GAP),
                w: cw,
                h: ch,
            });
        }
    }
    out
}

/// What changed of the levels asked: those to say, given what was said.
/// A voice newly asked for none is not said, since none is where every
/// sender starts; one asked before is told none when it is no longer shown.
pub fn to_say(said: &mut Vec<(Voice, u8)>, now: &[(Voice, u8)]) -> Vec<(Voice, u8)> {
    let mut out = Vec::new();
    for (v, level) in now {
        let before = said.iter().find(|(s, _)| s == v).map(|(_, l)| *l);
        if before.unwrap_or(NONE) != *level {
            out.push((v.clone(), *level));
        }
    }
    // Those gone from the call altogether, asked for something before.
    for (v, level) in said.iter() {
        if *level != NONE && !now.iter().any(|(n, _)| n == v) {
            out.push((v.clone(), NONE));
        }
    }
    *said = now.iter().filter(|(_, l)| *l != NONE).cloned().collect();
    out
}

/// The senders to be told plainly that nothing is asked of them (level 0),
/// beyond what `to_say` said (`asked`): each of `now` at level 0 never yet
/// told so, as a window that has not said to show video tells everyone on
/// the call. `zeroed` keeps who has been.
pub fn zeros_to_say(
    zeroed: &mut Vec<Voice>,
    asked: &[(Voice, u8)],
    now: &[(Voice, u8)],
) -> Vec<(Voice, u8)> {
    for (v, l) in asked {
        if *l == NONE && !zeroed.contains(v) {
            zeroed.push(v.clone());
        }
    }
    let mut out = Vec::new();
    for (v, l) in now {
        if *l == NONE && !zeroed.contains(v) {
            zeroed.push(v.clone());
            out.push((v.clone(), NONE));
        }
    }
    out
}

/// The size a picture is encoded at for a crop `cw` by `ch` of the camera:
/// about 320 pixels wide for small and 960 for large at the camera's shape,
/// the same number of pixels at another shape, never more than the crop
/// has, and even each way, as the encoder wants.
pub fn encoded_size(size: u8, cw: i32, ch: i32) -> (i32, i32) {
    let pixels = if size == LARGE {
        960.0 * 540.0
    } else {
        320.0 * 180.0
    };
    let (cw, ch) = (f64::from(cw.max(2)), f64::from(ch.max(2)));
    let aspect = cw / ch;
    let mut w = (pixels * aspect).sqrt();
    let mut h = w / aspect;
    if w > cw || h > ch {
        let s = (cw / w).min(ch / h);
        w *= s;
        h *= s;
    }
    let even = |x: f64| ((x / 2.0).floor() as i32 * 2).max(2);
    (even(w), even(h))
}

#[cfg(test)]
mod tests {
    #[test]
    fn everyone_is_told_once_that_nothing_is_asked_of_them() {
        let (a, b) = (vec![1u8], vec![2u8]);
        let mut said = Vec::new();
        let mut zeroed = Vec::new();
        let hidden = vec![(a.clone(), NONE), (b.clone(), NONE)];
        let asked = to_say(&mut said, &hidden);
        assert!(asked.is_empty());
        assert_eq!(
            zeros_to_say(&mut zeroed, &asked, &hidden),
            vec![(a.clone(), NONE), (b.clone(), NONE)]
        );
        // Said once: not again.
        let asked = to_say(&mut said, &hidden);
        assert!(zeros_to_say(&mut zeroed, &asked, &hidden).is_empty());
        // Shown, then hidden again: the change is said once, by to_say.
        let shown = vec![(a.clone(), LARGE), (b.clone(), SMALL)];
        let asked = to_say(&mut said, &shown);
        assert_eq!(asked, shown);
        assert!(zeros_to_say(&mut zeroed, &asked, &shown).is_empty());
        let asked = to_say(&mut said, &hidden);
        assert_eq!(asked, hidden);
        assert!(zeros_to_say(&mut zeroed, &asked, &hidden).is_empty());
        // Someone new, while hidden: told at once.
        let c = vec![3u8];
        let three = vec![(a, NONE), (b, NONE), (c.clone(), NONE)];
        let asked = to_say(&mut said, &three);
        assert_eq!(zeros_to_say(&mut zeroed, &asked, &three), vec![(c, NONE)]);
    }

    use super::*;

    fn v(n: u8) -> Voice {
        vec![n; 8]
    }

    fn levels(l: &Layout) -> Vec<(u8, u8)> {
        let mut out: Vec<(u8, u8)> = l.levels().iter().map(|(v, l)| (v[0], *l)).collect();
        out.sort_unstable();
        out
    }

    /// Everyone speaking alike: a grid, nobody large.
    #[test]
    fn with_nobody_speaking_most_the_faces_are_a_grid() {
        let now = Instant::now();
        let mut f = Faces::default();
        for n in 1..=3 {
            f.spoke(&v(n), 1.0, now);
        }
        let l = f.layout(1200.0, 700.0, DESKTOP_FACES, LARGE, now);
        assert_eq!(l.mode, Mode::Grid);
        assert_eq!(l.tiles.len(), 3);
        // Three in a window this shape: two above, one below, centred.
        let r: Vec<Rect> = l.tiles.iter().map(|t| t.rect).collect();
        assert_eq!(r[0].y, r[1].y);
        assert!(r[2].y > r[0].y);
        assert!((r[2].x + r[2].w / 2.0 - 600.0).abs() < 1e-6);
        // Each square is wider than small is, so each is asked for large.
        assert!(r[0].w >= LARGE_FROM);
        assert_eq!(levels(&l), [(1, LARGE), (2, LARGE), (3, LARGE)]);
        // Six in a smaller room are smaller: small, each.
        for n in 4..=6 {
            f.spoke(&v(n), 1.0, now);
        }
        let l = f.layout(900.0, 600.0, DESKTOP_FACES, LARGE, now);
        assert_eq!(l.tiles.len(), 6);
        assert!(l.tiles.iter().all(|t| t.rect.w < LARGE_FROM));
        assert!(l.tiles.iter().all(|t| t.level == SMALL));
    }

    /// One speaking most: they are large and asked for large; the others
    /// small along the bottom, asked for small, the latest to speak first.
    #[test]
    fn the_one_speaking_most_is_large_and_the_others_small() {
        let start = Instant::now();
        let mut f = Faces::default();
        f.heard(&v(1), start);
        f.spoke(&v(2), 0.2, start);
        f.spoke(&v(3), 0.1, start + Duration::from_millis(100));
        for i in 0..100 {
            f.spoke(&v(4), 0.02, start + Duration::from_millis(200 + 20 * i));
        }
        let now = start + Duration::from_millis(2200);
        let l = f.layout(1200.0, 700.0, DESKTOP_FACES, LARGE, now);
        assert_eq!(l.mode, Mode::Speaker);
        let order: Vec<u8> = l.tiles.iter().map(|t| t.voice[0]).collect();
        assert_eq!(order, [4, 3, 2, 1]);
        assert_eq!(l.tiles[0].level, LARGE);
        assert!(l.tiles[1..].iter().all(|t| t.level == SMALL));
        // The large one fills the width above; the small ones are below it.
        let big = l.tiles[0].rect;
        assert_eq!((big.x, big.y, big.w), (0.0, 0.0, 1200.0));
        assert!(l.tiles[1..].iter().all(|t| t.rect.y >= big.y + big.h));
        assert!(l.tiles[1..].iter().all(|t| t.rect.w < big.w / 3.0));
        assert_eq!(l.largest().map(|t| t.voice[0]), Some(4));
        assert_eq!(l.corner().map(|t| t.voice[0]), Some(4));
    }

    /// The floor fades: when the one who had it stops, and others speak
    /// alike, it is a grid again.
    #[test]
    fn the_floor_is_given_up_when_others_speak_as_much() {
        let start = Instant::now();
        let mut f = Faces::default();
        f.spoke(&v(1), 2.0, start);
        f.heard(&v(2), start);
        f.heard(&v(3), start);
        assert_eq!(f.layout(1200.0, 700.0, 6, LARGE, start).mode, Mode::Speaker);
        let later = start + Duration::from_secs(12);
        for n in 1..=3 {
            f.spoke(&v(n), 0.5, later);
        }
        assert_eq!(f.layout(1200.0, 700.0, 6, LARGE, later).mode, Mode::Grid);
    }

    /// Pinned: always large, whoever speaks; pinned again, it is let go.
    #[test]
    fn a_face_pinned_is_large_whoever_speaks() {
        let now = Instant::now();
        let mut f = Faces::default();
        f.spoke(&v(1), 3.0, now);
        f.heard(&v(2), now);
        f.heard(&v(3), now);
        f.pin(&v(3));
        let l = f.layout(1200.0, 700.0, 6, LARGE, now);
        assert_eq!(l.mode, Mode::Speaker);
        assert_eq!(l.tiles[0].voice, v(3));
        assert!(l.tiles[0].pinned && l.tiles[0].level == LARGE);
        assert_eq!(levels(&l), [(1, SMALL), (2, SMALL), (3, LARGE)]);
        f.pin(&v(3));
        let l = f.layout(1200.0, 700.0, 6, LARGE, now);
        assert_eq!(l.tiles[0].voice, v(1));
        assert!(!l.tiles.iter().any(|t| t.pinned));
    }

    /// Past the most a window shows, faces are asked for nothing; those
    /// gone quiet longest are the ones left out.
    #[test]
    fn past_the_most_shown_the_rest_are_asked_for_nothing() {
        let start = Instant::now();
        let mut f = Faces::default();
        for n in 1..=8u8 {
            f.spoke(&v(n), 0.3, start + Duration::from_millis(u64::from(n) * 10));
        }
        let now = start + Duration::from_millis(100);
        let l = f.layout(1200.0, 700.0, DESKTOP_FACES, LARGE, now);
        assert_eq!(l.tiles.len(), 6);
        let mut hidden: Vec<u8> = l.hidden.iter().map(|v| v[0]).collect();
        hidden.sort_unstable();
        assert_eq!(hidden, [1, 2]);
        assert_eq!(l.levels().len(), 8);
        // A window that shows none asks nothing of anyone.
        let none = f.layout(1200.0, 700.0, 0, LARGE, now);
        assert!(none.tiles.is_empty());
        assert!(none.levels().iter().all(|(_, l)| *l == NONE));
        // On a metered link, small at most.
        let metered = f.layout(1200.0, 700.0, 2, SMALL, now);
        assert!(metered.levels().iter().all(|(_, l)| *l <= SMALL));
        assert!(metered.levels().iter().any(|(_, l)| *l == SMALL));
    }

    /// A voice not heard from for fifteen seconds has left: no face, and a
    /// pin on them goes.
    #[test]
    fn one_not_heard_from_is_forgotten() {
        let start = Instant::now();
        let mut f = Faces::default();
        f.heard(&v(1), start);
        f.heard(&v(2), start);
        f.pin(&v(2));
        let later = start + Duration::from_secs(10);
        f.heard(&v(1), later);
        assert_eq!(f.present(later).len(), 2);
        let gone = start + GONE_AFTER;
        assert_eq!(f.present(gone), [v(1)]);
        assert_eq!(f.pinned(), None);
    }

    /// Levels are said when they change, none to one no longer shown.
    #[test]
    fn levels_are_said_as_they_change() {
        let mut said = Vec::new();
        let first = [(v(1), LARGE), (v(2), SMALL), (v(3), NONE)];
        let mut out = to_say(&mut said, &first);
        out.sort();
        // None is where a sender starts: it is not said.
        assert_eq!(out, [(v(1), LARGE), (v(2), SMALL)]);
        assert!(to_say(&mut said, &first).is_empty());
        let next = [(v(1), SMALL), (v(2), SMALL), (v(3), LARGE)];
        let mut out = to_say(&mut said, &next);
        out.sort();
        assert_eq!(out, [(v(1), SMALL), (v(3), LARGE)]);
        // Two left the call, each asked for something: each is told none.
        let mut out = to_say(&mut said, &[(v(1), SMALL)]);
        out.sort();
        assert_eq!(out, [(v(2), NONE), (v(3), NONE)]);
        let mut out = to_say(&mut said, &[(v(1), NONE)]);
        out.sort();
        assert_eq!(out, [(v(1), NONE)]);
        assert!(said.is_empty());
    }

    #[test]
    fn pictures_are_encoded_at_two_sizes() {
        assert_eq!(encoded_size(SMALL, 960, 540), (320, 180));
        assert_eq!(encoded_size(LARGE, 960, 540), (960, 540));
        // Cut to a phone's shape: the same pixels, taller, within the crop.
        let (w, h) = encoded_size(SMALL, 304, 540);
        assert!(w % 2 == 0 && h % 2 == 0 && w < h);
        assert!(((w * h) as f64 - 320.0 * 180.0).abs() < 320.0 * 180.0 * 0.05);
        let (w, h) = encoded_size(LARGE, 304, 540);
        assert!(w <= 304 && h <= 540);
        assert_eq!(encoded_size(LARGE, 3, 3), (2, 2));
    }

    #[test]
    fn a_grid_fills_its_room() {
        // One face fills it.
        assert_eq!(
            grid_rects(800.0, 450.0, 1),
            [Rect {
                x: 0.0,
                y: 0.0,
                w: 800.0,
                h: 450.0
            }]
        );
        // Four in a wide room: two by two.
        let r = grid_rects(1200.0, 700.0, 4);
        assert_eq!(r[0].y, r[1].y);
        assert_eq!(r[2].y, r[3].y);
        assert!((r[0].w - (1200.0 - GAP) / 2.0).abs() < 1e-9);
        // Two in a wide room: side by side; in a tall one, one above another.
        let r = grid_rects(1200.0, 500.0, 2);
        assert_eq!(r[0].y, r[1].y);
        let r = grid_rects(500.0, 1000.0, 2);
        assert_eq!(r[0].x, r[1].x);
        // None of them past the room.
        for n in 1..=6 {
            for r in grid_rects(1000.0, 600.0, n) {
                assert!(r.x >= 0.0 && r.y >= 0.0);
                assert!(r.x + r.w <= 1000.0 + 1e-6 && r.y + r.h <= 600.0 + 1e-6);
            }
        }
    }
}
