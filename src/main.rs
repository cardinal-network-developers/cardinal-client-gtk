//! Cardinal for the Linux desktop. A window on the Cardinal service: it draws
//! what the service says and sends what the person asks for, and it decides
//! nothing about what any of it means.

mod call;
mod camera;
mod model;
mod qr;
mod service;
mod thumbs;
mod ui;

use gtk::prelude::*;
use gtk::{gio, glib};

fn main() -> glib::ExitCode {
    let mut flags = gio::ApplicationFlags::empty();
    // Beside a real one, or a second window on a test service.
    if std::env::var_os("CARDINAL_SOCKET").is_some() {
        flags |= gio::ApplicationFlags::NON_UNIQUE;
    }
    let app = gtk::Application::builder()
        .application_id("network.cardinal.Client")
        .flags(flags)
        .build();
    app.connect_activate(ui::open);
    app.run_with_args::<&str>(&[])
}
