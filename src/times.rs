//! When things happen in the window, for measuring it (`scripts/opening.py`):
//! with `CARDINAL_UI_TIMES` set, a line on stderr for each, with when it
//! ended and how long it took, in milliseconds of the machine's clock.
//! Nothing is measured, nor said, without it.

use std::sync::OnceLock;
use std::time::Instant;

use gtk::prelude::*;
use gtk::{gdk, glib};

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("CARDINAL_UI_TIMES").is_some())
}

/// Something being done, until [`Timing::done`].
#[must_use]
pub struct Timing(Option<Instant>);

pub fn start() -> Timing {
    Timing(on().then(Instant::now))
}

impl Timing {
    /// `what` is done, and took the time since [`start`].
    pub fn done(self, what: impl FnOnce() -> String) {
        if let Some(began) = self.0 {
            say(&what(), began.elapsed().as_secs_f64() * 1e3);
        }
    }
}

/// `what` happens now.
pub fn now(what: impl FnOnce() -> String) {
    if on() {
        say(&what(), 0.0);
    }
}

fn say(what: &str, took: f64) {
    eprintln!(
        "T {:.2} {took:.2} {what}",
        glib::monotonic_time() as f64 / 1e3
    );
}

/// Says of every frame the window draws how long it took, and of that how
/// long styling, measuring and placing took.
pub fn frames(window: &impl IsA<gtk::Widget>) {
    if !on() {
        return;
    }
    window.connect_realize(|w| {
        let Some(clock): Option<gdk::FrameClock> = w.frame_clock() else {
            return;
        };
        let began = std::rc::Rc::new(std::cell::Cell::new((0i64, 0i64, 0i64)));
        let b = began.clone();
        clock.connect_before_paint(move |_| b.set((glib::monotonic_time(), 0, 0)));
        let b = began.clone();
        clock.connect_update(move |_| b.set((b.get().0, glib::monotonic_time(), 0)));
        let b = began.clone();
        clock.connect_layout(move |_| b.set((b.get().0, b.get().1, glib::monotonic_time())));
        clock.connect_after_paint(move |_| {
            let (first, update, laid) = began.get();
            let now = glib::monotonic_time();
            let laid = if laid == 0 { now } else { laid };
            say(
                &format!(
                    "frame layout={:.2}",
                    (laid - update.max(first)) as f64 / 1e3
                ),
                (now - first) as f64 / 1e3,
            );
        });
    });
}
