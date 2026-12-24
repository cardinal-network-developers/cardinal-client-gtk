//! Which day and hour it is on this computer, and how it writes an hour.

use gtk::prelude::*;
use gtk::{gio, glib};
use look::when::Zone;
use look::View;
use std::cell::RefCell;

pub fn now() -> i64 {
    glib::real_time() / 1000
}

/// Seconds from UTC, now.
fn from_utc() -> i64 {
    glib::DateTime::now_local().map_or(0, |n| n.utc_offset().as_seconds())
}

/// Tells what is about to be drawn what time it is, and where.
pub fn set(view: &mut View) {
    thread_local! {
        // the day it was made for, and how far this computer was from UTC then
        static ZONE: RefCell<((i64, i64), Zone)> = RefCell::new(((-1, 0), Zone::default()));
    }
    view.now = now();
    view.twelve = twelve();
    let from = from_utc();
    let of = ((view.now / 1000 + from).div_euclid(86_400), from);
    ZONE.with_borrow_mut(|(was, zone)| {
        if *was != of {
            let place = glib::TimeZone::local();
            *zone = Zone::of(view.now, |ms| {
                let at = place.find_interval(glib::TimeType::Universal, ms.div_euclid(1000));
                place.offset(at) / 60
            });
            *was = of;
        }
        view.zone.clone_from(zone);
    });
}

/// Whether it writes hours up to twelve, twice a day.
fn twelve() -> bool {
    thread_local! {
        static SETTINGS: Option<gio::Settings> = {
            let id = "org.gnome.desktop.interface";
            gio::SettingsSchemaSource::default()
                .and_then(|s| s.lookup(id, true))
                .filter(|s| s.has_key("clock-format"))
                .map(|_| gio::Settings::new(id))
        };
    }
    SETTINGS.with(|s| {
        s.as_ref()
            .is_some_and(|s| s.string("clock-format") == "12h")
    })
}
