//! Cardinal for the Linux desktop. A window on the Cardinal service: it draws
//! what the service says and sends what the person asks for, and it decides
//! nothing about what any of it means.
//!
//! It runs as a messaging app does: closing the window hides it, and it goes
//! on telling of new messages and calls until Quit. Started again, it shows
//! the window already running.

// `named!` reads a record a token at a time.
#![recursion_limit = "512"]

mod allowed;
mod api;
mod apps;
mod asking;
mod bench;
mod call;
mod camera;
mod copies;
mod deleted;
mod faces;
mod fraction;
mod glossary;
mod invited;
mod model;
mod notices;
mod notify;
mod own_picture;
mod programs;
mod qr;
mod records;
mod same_bytes;
mod same_reading;
mod service;
mod steps;
mod storing;
mod thumbs;
mod times;
mod ui;
mod viewport;
mod writing;

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};

/// The window's own id, beside the 0.1.x window's `network.cardinal.Client`:
/// both may be installed, each with its own desktop entry and autostart.
pub const APP_ID: &str = "network.cardinal.Client2";
/// The window's own folder in the config, data and cache directories,
/// beside the 0.1.x window's `cardinal-gtk`.
pub const DIR: &str = "cardinal2-gtk";
/// What the desktop calls it, told apart from the 0.1.x window's "Cardinal".
pub const NAME: &str = "Cardinal Contact";

/// Whether this is the login's own window, and not one beside it, on a test
/// service; a test of starting twice asks to be the one.
pub fn the_logins_own() -> bool {
    std::env::var_os("CARDINAL2_SOCKET").is_none()
        || std::env::var_os("CARDINAL_UI_UNIQUE").is_some()
}

fn main() -> glib::ExitCode {
    // Listing cameras starts libcamera, which says what it is and what it
    // lacks (`No IPA found`) on every start: only its errors, unless the
    // person asked for more.
    if std::env::var_os("LIBCAMERA_LOG_LEVELS").is_none() {
        // First thing, before any other thread is started.
        std::env::set_var("LIBCAMERA_LOG_LEVELS", "*:ERROR");
    }
    // Files given (from Files' right-click menu) are to be shared, and a
    // `cardinal:` link is an invitation; the window already running is the
    // one asked.
    let mut flags = gio::ApplicationFlags::HANDLES_OPEN;
    if !the_logins_own() {
        flags |= gio::ApplicationFlags::NON_UNIQUE;
    }
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(flags)
        .build();
    app.add_main_option(
        "background",
        glib::Char::from(0),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        "Start with no window, as at login",
        None,
    );
    let hidden = Rc::new(Cell::new(false));
    let h = hidden.clone();
    app.connect_handle_local_options(move |app, options| {
        if options.contains("background") {
            // Already running: nothing to do, and no window to show.
            if app.register(gio::Cancellable::NONE).is_ok() && app.is_remote() {
                return std::ops::ControlFlow::Break(glib::ExitCode::SUCCESS);
            }
            h.set(true);
        }
        std::ops::ControlFlow::Continue(())
    });
    app.connect_startup(|_| adw::init().expect("libadwaita starts"));
    app.connect_activate(move |app| ui::activate(app, hidden.replace(false)));
    app.connect_open(|app, files, _| {
        let given: Vec<_> = files.iter().map(|f| f.uri()).collect();
        // An invitation, from wherever links are opened.
        if let Some(code) = given.iter().find_map(|l| programs::invitation_in(l)) {
            ui::take_invitation(app, &code);
            return;
        }
        // An icon of a space's own, or a program, opens it here.
        if let Some(space) = given.first().and_then(|u| apps::pin::named(u)) {
            ui::open_space(app, &space);
            return;
        }
        let paths = files.iter().filter_map(|f| f.path()).collect();
        ui::share_files(app, paths);
    });
    app.run()
}
