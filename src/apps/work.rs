//! For what is worked through with the hands full: a pattern beside whoever
//! knits it. The screen stays on, a page is looked at by itself, and which
//! time round it is, is asked.

use super::{small, Apps};
use adw::prelude::*;
use gtk::{gdk, glib};
use look::Id;
use opens::{Bring, News};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

/// The longest row there is does not take so long; whoever has gone away is
/// spared the battery.
const AWAY: Duration = Duration::from_secs(45 * 60);
/// The most a page is made larger.
const MOST: f64 = 8.0;

#[derive(Default)]
pub struct Awake {
    asked: Cell<Option<u32>>,
    work: Cell<bool>,
    away: RefCell<Option<glib::SourceId>>,
    win: RefCell<glib::WeakRef<adw::ApplicationWindow>>,
    /// How each page was looked at last: how much larger, and where.
    zooms: RefCell<HashMap<Id, (f64, f64, f64)>>,
    /// The page that is looked at by itself, where it is shown, and what is
    /// said there where it could not be had.
    large: RefCell<Option<(Id, gtk::Picture, adw::StatusPage)>>,
}

impl Awake {
    /// Whether what is on the screen is worked through.
    pub fn set(self: &Awake, win: &adw::ApplicationWindow, work: bool) {
        self.win.replace(win.downgrade());
        if self.work.replace(work) != work {
            if work {
                self.stirred();
            } else {
                self.rest();
            }
        }
    }

    /// Somebody is at it: the screen stays on from here for a while.
    pub fn stirred(&self) {
        let Some(win) = self.win.borrow().upgrade().filter(|_| self.work.get()) else {
            return;
        };
        let Some(app) = win.application() else { return };
        if self.asked.get().is_none() {
            let why = Some("A pattern is being worked through");
            let n = app.inhibit(Some(&win), gtk::ApplicationInhibitFlags::IDLE, why);
            self.asked.set(Some(n).filter(|n| *n != 0));
        }
        if let Some(t) = self.away.take() {
            t.remove();
        }
        let apps = app.downgrade();
        let n = self.asked.get();
        // what is asked for once more is asked for anew
        self.away.replace(n.map(|n| {
            glib::timeout_add_local_once(AWAY, move || {
                if let Some(a) = apps.upgrade() {
                    a.uninhibit(n);
                }
            })
        }));
    }

    pub fn rest(&self) {
        self.work.set(false);
        if let Some(t) = self.away.take() {
            t.remove();
        }
        let app = self.win.borrow().upgrade().and_then(|w| w.application());
        if let (Some(app), Some(n)) = (app, self.asked.take()) {
            app.uninhibit(n);
        }
    }

    /// Takes a picture that is wanted as large as it is.
    pub fn pictured(&self, file: &str, bytes: &glib::Bytes) {
        let Some((_, p, not)) = self.large.borrow().clone().filter(|l| l.0 == file) else {
            return;
        };
        not.set_visible(false);
        let bytes = bytes.clone();
        glib::spawn_future_local(async move {
            let made = gtk::gio::spawn_blocking(move || super::paint::texture(&bytes, 4000));
            if let Ok(Some(t)) = made.await {
                p.set_paintable(Some(&t));
            }
        });
    }

    /// One that is looked at by itself could not be had.
    pub fn missing(&self, file: &str, words: &str) {
        if let Some((_, _, not)) = self.large.borrow().as_ref().filter(|l| l.0 == file) {
            not.set_description(Some(&glib::markup_escape_text(words)));
            not.set_visible(true);
        }
    }
}

/// The person is at this one: which time round it is, only they can say.
pub fn here(w: &Rc<Apps>, thing: Id, field: u64) {
    let go = move |w: &Rc<Apps>, thing: &str, lap| {
        let to = w.with(|s| s.after(thing)).flatten();
        w.act(|s| s.here(thing, field, lap));
        // where the person already is in it, they are shown what is on top now
        if w.opened() == to {
            w.scroll.vadjustment().set_value(0.0);
        }
        w.go(to);
    };
    let Some((lap, laps)) = w.with(|s| s.laps(&thing)).flatten() else {
        return go(w, &thing, None);
    };
    let about = laps.map_or(".".into(), |n| format!(", about {n} times in all."));
    let d = adw::AlertDialog::new(
        Some("Which time is this?"),
        Some(&format!("It is done over and over{about}")),
    );
    let n = gtk::SpinButton::with_range(1.0, 9999.0, 1.0);
    n.set_value(lap as f64);
    n.set_halign(gtk::Align::Center);
    n.set_activates_default(true);
    n.update_property(&[gtk::accessible::Property::Label("Which time")]);
    d.set_extra_child(Some(&n));
    d.add_responses(&[("no", "Cancel"), ("here", "I am here")]);
    d.set_response_appearance("here", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("here"));
    d.set_close_response("no");
    let me = Rc::downgrade(w);
    d.connect_response(Some("here"), move |_, _| {
        if let Some(me) = me.upgrade() {
            go(&me, &thing, Some(n.value() as i64));
        }
    });
    d.present(Some(&w.win));
}

/// One more of the thing that is open, with nothing in it ticked.
pub fn another(w: &Rc<Apps>) {
    let Some((things, said)) = w.with(|s| s.another()).flatten() else {
        return;
    };
    let place = w.open.borrow().clone();
    let Some((space, app)) = place.and_then(|p| Some((p.id, p.app?))) else {
        return;
    };
    let way = w.way.clone();
    std::thread::spawn(move || {
        let done = Bring::open(&way, app)
            .and_then(|mut b| b.put(&space, &things, &HashMap::new(), |_, _| {}));
        (way.tell)(News::Said(done.map_or_else(|why| why, |_| said)));
    });
}

/// A picture by itself, as large as the window: the wheel or two fingers make
/// it larger, and it is as it was left when it is opened again.
pub fn large(w: &Rc<Apps>, file: &str) {
    let p = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Contain)
        .can_shrink(true)
        .hexpand(true)
        .vexpand(true)
        .alternative_text("The page")
        .build();
    p.set_paintable(w.stage.pictures.borrow().get(file));
    let scroll = gtk::ScrolledWindow::builder()
        .child(&p)
        .kinetic_scrolling(true)
        .build();
    let was = w.awake.zooms.borrow().get(file).copied();
    let zoom = Rc::new(Cell::new(1.0));
    // `at` stays where it is on the screen
    let set = {
        let (p, scroll, zoom) = (p.clone(), scroll.clone(), zoom.clone());
        Rc::new(move |to: f64, at: (f64, f64)| {
            let (from, to) = (zoom.get(), to.clamp(1.0, MOST));
            zoom.set(to);
            let (h, v) = (scroll.hadjustment(), scroll.vadjustment());
            let (x, y) = (h.value() + at.0, v.value() + at.1);
            let size = |n: i32| if to > 1.0 { (n as f64 * to) as i32 } else { -1 };
            p.set_size_request(size(scroll.width()), size(scroll.height()));
            let (x, y) = (x * to / from - at.0, y * to / from - at.1);
            scroll.add_tick_callback(move |_, _| {
                h.set_value(x);
                v.set_value(y);
                glib::ControlFlow::Break
            });
        })
    };
    let middle = |s: &gtk::ScrolledWindow| (s.width() as f64 / 2.0, s.height() as f64 / 2.0);

    let mouse = Rc::new(Cell::new((0.0, 0.0)));
    let motion = gtk::EventControllerMotion::new();
    let m = mouse.clone();
    motion.connect_motion(move |_, x, y| m.set((x, y)));
    scroll.add_controller(motion);
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    let (s, z) = (set.clone(), zoom.clone());
    wheel.connect_scroll(move |c, _, dy| {
        // two fingers on a touchpad move it, as anywhere
        let turned = c.unit() == gdk::ScrollUnit::Wheel;
        if !turned
            && !c
                .current_event_state()
                .contains(gdk::ModifierType::CONTROL_MASK)
        {
            return glib::Propagation::Proceed;
        }
        s(z.get() * 1.2f64.powf(-dy), mouse.get());
        glib::Propagation::Stop
    });
    scroll.add_controller(wheel);
    let pinch = gtk::GestureZoom::new();
    let began = Rc::new(Cell::new(1.0));
    let (b, z) = (began.clone(), zoom.clone());
    pinch.connect_begin(move |_, _| b.set(z.get()));
    let s = set.clone();
    pinch.connect_scale_changed(move |g, by| {
        let at = g.bounding_box_center().unwrap_or_default();
        s(began.get() * by, at);
    });
    scroll.add_controller(pinch);
    let twice = gtk::GestureClick::new();
    let (s, z) = (set.clone(), zoom.clone());
    twice.connect_pressed(move |_, n, x, y| {
        if n == 2 {
            s(if z.get() > 1.0 { 1.0 } else { 3.0 }, (x, y));
        }
    });
    scroll.add_controller(twice);

    let bar = adw::HeaderBar::new();
    for (icon, words, by) in [
        ("zoom-in-symbolic", "Larger", 1.5),
        ("zoom-out-symbolic", "Smaller", 1.0 / 1.5),
    ] {
        let b = gtk::Button::builder()
            .icon_name(icon)
            .tooltip_text(words)
            .build();
        let (s, z, scroll) = (set.clone(), zoom.clone(), scroll.clone());
        b.connect_clicked(move |_| s(z.get() * by, middle(&scroll)));
        bar.pack_start(&b);
    }
    let view = adw::ToolbarView::new();
    view.add_top_bar(&bar);
    // over it, while it is not there
    let again = gtk::Button::builder()
        .label(super::paint::AGAIN)
        .halign(gtk::Align::Center)
        .css_classes(["pill"])
        .build();
    let not = adw::StatusPage::builder()
        .child(&again)
        .visible(false)
        .build();
    let (me, f, n) = (Rc::downgrade(w), file.to_owned(), not.clone());
    again.connect_clicked(move |_| {
        n.set_visible(false);
        if let Some(me) = me.upgrade() {
            me.again(&f);
        }
    });
    let over = gtk::Overlay::builder().child(&scroll).build();
    over.add_overlay(&not);
    view.set_content(Some(&over));
    let d = small("The page", &gtk::Box::default());
    d.set_child(Some(&view));
    d.set_content_width(1400);
    d.set_content_height(1600);
    let (me, f) = (Rc::downgrade(w), file.to_owned());
    let (s, z) = (scroll.clone(), zoom.clone());
    d.connect_closed(move |_| {
        let Some(me) = me.upgrade() else { return };
        me.awake.large.replace(None);
        let at = (z.get(), s.hadjustment().value(), s.vadjustment().value());
        me.awake.zooms.borrow_mut().insert(f.clone(), at);
    });
    w.awake.large.replace(Some((file.to_owned(), p, not)));
    if let (Some(p), Some(s)) = (w.open.borrow().as_ref(), w.service.borrow().as_ref()) {
        s.picture(&p.id, file);
    }
    w.present(&d);
    if let Some((by, x, y)) = was.filter(|z| z.0 > 1.0) {
        // once it has its size
        glib::timeout_add_local_once(Duration::from_millis(250), move || {
            set(by, (0.0, 0.0));
            let (h, v) = (scroll.hadjustment(), scroll.vadjustment());
            scroll.add_tick_callback(move |_, _| {
                h.set_value(x);
                v.set_value(y);
                glib::ControlFlow::Break
            });
        });
    }
}
