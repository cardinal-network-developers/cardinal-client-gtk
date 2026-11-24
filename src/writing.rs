//! The box a message is written in: it wraps what is written, grows a line at
//! a time to [`MOST_LINES`], and then scrolls, keeping where one writes in
//! view. Enter sends; Shift+Enter starts a new line.

use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{gdk, glib, pango};

/// How tall the box grows, in lines, before what is in it scrolls.
pub const MOST_LINES: i32 = 6;
/// Above and below what is written: one line is then as tall as the buttons
/// beside it, as a GNOME entry is, and centred in it.
const PAD: i32 = 8;

#[derive(Clone)]
pub struct Writing {
    /// What is shown: the box, with its hint over it while it is empty.
    pub widget: gtk::Overlay,
    view: gtk::TextView,
    hint: gtk::Label,
}

impl Writing {
    pub fn new(label: &str) -> Writing {
        let view = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .accepts_tab(false)
            .top_margin(PAD)
            .bottom_margin(PAD)
            .left_margin(10)
            .right_margin(10)
            .build();
        view.update_property(&[Property::Label(label), Property::MultiLine(true)]);
        let metrics = view.pango_context().metrics(None, None);
        let line = (metrics.height() as f64 / pango::SCALE as f64).ceil() as i32;
        let most = line.max(14) * MOST_LINES + 2 * PAD;
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            // No scrollbar until it is needed: one counts towards the box's
            // height, and would make one line almost two.
            .vscrollbar_policy(gtk::PolicyType::Never)
            .max_content_height(most)
            .child(&view)
            .hexpand(true)
            .build();
        // As tall as what is written, to `most`. A text view lays its lines
        // out a little later, so this looks once they are: when its height
        // changes, and after each change to what is written.
        let fit = {
            let (view, scroll) = (view.clone(), scroll.clone());
            move || {
                // The lines' own height, from the first line's top: where
                // the first starts already counts the margin above it.
                let b = view.buffer();
                let (top, _) = view.line_yrange(&b.start_iter());
                let (y, h) = view.line_yrange(&b.end_iter());
                let tall = y + h - top + view.top_margin() + view.bottom_margin();
                scroll.set_min_content_height(tall.clamp(line + 2 * PAD, most));
                let policy = if tall > most {
                    gtk::PolicyType::Automatic
                } else {
                    gtk::PolicyType::Never
                };
                if scroll.vscrollbar_policy() != policy {
                    scroll.set_vscrollbar_policy(policy);
                }
                // All of it fits: none of it is to be scrolled past, as it
                // was while the box was a line shorter.
                if tall <= most {
                    let view = view.clone();
                    glib::idle_add_local_once(move || {
                        if let Some(a) = view.vadjustment() {
                            a.set_value(0.0);
                        }
                    });
                }
            }
        };
        let f = fit.clone();
        view.vadjustment()
            .expect("a text view scrolls")
            .connect_upper_notify(move |_| f());
        // One line to begin with, and then as tall as it has to be once shown.
        scroll.set_min_content_height(line + 2 * PAD);
        let f = fit.clone();
        view.connect_map(move |_| {
            let f = f.clone();
            glib::idle_add_local_once(f);
        });
        let f = fit.clone();
        view.buffer().connect_changed(move |_| {
            let f = f.clone();
            glib::idle_add_local_once(f);
        });
        scroll.add_css_class("writing");
        let hint = gtk::Label::new(None);
        hint.add_css_class("dim-label");
        hint.set_halign(gtk::Align::Start);
        hint.set_valign(gtk::Align::Center);
        hint.set_margin_start(12);
        hint.set_can_target(false);
        hint.set_ellipsize(pango::EllipsizeMode::End);
        let widget = gtk::Overlay::new();
        widget.set_child(Some(&scroll));
        widget.add_overlay(&hint);
        widget.set_hexpand(true);
        // Its own height, not the row's: as tall as what is written.
        widget.set_valign(gtk::Align::End);
        let h = hint.clone();
        view.buffer()
            .connect_changed(move |b| h.set_visible(b.char_count() == 0));
        Writing { widget, view, hint }
    }

    /// Enter, without Shift, does `send`; Shift+Enter is a new line.
    pub fn on_send(&self, send: impl Fn() + 'static) {
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, key, _, mods| {
            let enter = matches!(
                key,
                gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter
            );
            if enter && !mods.contains(gdk::ModifierType::SHIFT_MASK) {
                send();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        self.view.add_controller(keys);
    }

    /// Calls `f` with what is written whenever it changes.
    pub fn on_changed(&self, f: impl Fn(&str) + 'static) {
        self.view.buffer().connect_changed(move |b| {
            f(&b.text(&b.start_iter(), &b.end_iter(), false));
        });
    }

    /// The view itself, whose text follows the conversation's text size.
    pub fn view(&self) -> &gtk::TextView {
        &self.view
    }

    pub fn text(&self) -> String {
        let b = self.view.buffer();
        b.text(&b.start_iter(), &b.end_iter(), false).to_string()
    }

    pub fn set_text(&self, text: &str) {
        self.view.buffer().set_text(text);
    }

    pub fn set_placeholder_text(&self, text: Option<&str>) {
        self.hint.set_text(text.unwrap_or_default());
    }

    pub fn grab_focus(&self) -> bool {
        self.view.grab_focus()
    }

    /// Takes the keyboard, the place written at where it was.
    pub fn grab_focus_without_selecting(&self) -> bool {
        self.view.grab_focus()
    }

    /// Puts where one writes at the end.
    pub fn to_end(&self) {
        let b = self.view.buffer();
        b.place_cursor(&b.end_iter());
    }
}
