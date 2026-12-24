//! How each kind of field is asked for on the sheet: one of some words, a
//! member, a day, a time, yes or no, a picture or a file. What is written is
//! asked for in `sheet.rs`.

use super::wrap;
use super::Apps;
use adw::prelude::*;
use gtk::{gio, glib};
use look::{when, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Reads what stands in one field now; `None` is what cannot be kept, already said.
pub type Read = Box<dyn Fn() -> Option<Option<Value>>>;

pub struct Asked {
    pub body: gtk::Widget,
    pub read: Read,
    /// Empties it for the next one, where the next is not likely to be the same.
    pub clear: Box<dyn Fn()>,
}

/// One of these, each by its words, or by another tap on it none.
pub fn one_of(all: Vec<(String, Value)>, was: Option<Value>) -> Asked {
    let b = wrap::chips();
    let all: Rc<Vec<(gtk::ToggleButton, Value)>> = Rc::new(
        all.into_iter()
            .map(|(words, v)| {
                let c = gtk::ToggleButton::builder()
                    .label(words)
                    .css_classes(["chip"])
                    .focus_on_click(false)
                    .active(was.as_ref() == Some(&v))
                    .build();
                b.append(&c);
                (c, v)
            })
            .collect(),
    );
    for (c, _) in all.iter() {
        let every = Rc::downgrade(&all);
        c.connect_clicked(move |c| {
            let every = every.upgrade();
            let others = every.iter().flat_map(|a| a.iter()).filter(|o| o.0 != *c);
            others.for_each(|o| o.0.set_active(false));
        });
    }
    let read = {
        let all = all.clone();
        move || {
            let on = all.iter().find(|(c, _)| c.is_active());
            Some(on.map(|(_, v)| v.clone()))
        }
    };
    Asked {
        body: b.upcast(),
        read: Box::new(read),
        clear: Box::new(move || all.iter().for_each(|(c, _)| c.set_active(false))),
    }
}

/// A text that is one of so many. One that is none of them, as another
/// program may have written it, stands after them while it is there.
pub fn choice(all: &[String], was: Option<Value>) -> Asked {
    let mut all: Vec<(String, Value)> = (all.iter())
        .map(|c| (c.clone(), Value::Text(c.clone())))
        .collect();
    if let Some(Value::Text(t)) = was.as_ref().filter(|w| all.iter().all(|a| a.1 != **w)) {
        if !t.is_empty() {
            all.push((t.clone(), Value::Text(t.clone())));
        }
    }
    one_of(all, was)
}

pub fn member(w: &Rc<Apps>, was: Option<Value>) -> Asked {
    let all = w.with(|s| s.members.clone()).unwrap_or_default();
    let here = |m: &look::Member| !m.left || was == Some(Value::Member(m.id.clone()));
    let all = all.into_iter().filter(here);
    let all = all.map(|m| (m.name, Value::Member(m.id))).collect();
    Asked {
        // the next is as likely to be the same one's
        clear: Box::new(|| ()),
        ..one_of(all, was)
    }
}

pub fn switch(name: &str, was: Option<Value>) -> Asked {
    let b = gtk::Switch::builder()
        .active(was == Some(Value::Yes(true)))
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .build();
    b.update_property(&[gtk::accessible::Property::Label(name)]);
    let s = b.clone();
    Asked {
        body: b.clone().upcast(),
        // what was never set stays so
        read: Box::new(move || {
            let set = b.is_active() || was.is_some();
            Some(set.then(|| Value::Yes(b.is_active())))
        }),
        clear: Box::new(move || s.set_active(false)),
    }
}

/// What takes a chosen one away again, beside where it is chosen; seen while there is one.
fn beside(
    b: &impl IsA<gtk::Widget>,
    words: &str,
    there: bool,
    away: impl Fn() + 'static,
) -> (gtk::Widget, gtk::Button) {
    let no = gtk::Button::builder()
        .label(words)
        .css_classes(["quiet"])
        .focus_on_click(false)
        .visible(there)
        .build();
    no.connect_clicked(move |no| {
        away();
        no.set_visible(false);
    });
    let row = wrap::chips();
    row.append(b);
    row.append(&no);
    (row.upcast(), no)
}

pub fn file(w: &Rc<Apps>, was: Option<Value>) -> Asked {
    const CHOOSE: &str = "Choose a picture or file…";
    let got = Rc::new(RefCell::new(was.clone()));
    let b = gtk::Button::builder()
        .label(if was.is_some() {
            "Choose another…"
        } else {
            CHOOSE
        })
        .css_classes(["chip"])
        .focus_on_click(false)
        .halign(gtk::Align::Start)
        .build();
    if let Some(l) = b.child().and_downcast::<gtk::Label>() {
        l.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        l.set_max_width_chars(28);
    }
    // one that is no picture is called what it is called
    let named = was.as_ref().and_then(|v| match v {
        Value::File(f) => w.with(|s| s.files.get(f).filter(|a| !a.is_picture()).cloned())?,
        _ => None,
    });
    if let Some(about) = &named {
        b.set_label(about.called());
        b.set_tooltip_text(Some("Choose another"));
    }
    let empty = {
        let (g, b) = (got.clone(), b.clone());
        move || {
            g.replace(None);
            b.set_label(CHOOSE);
            b.set_tooltip_text(None);
        }
    };
    let clear = empty.clone();
    let (row, no) = beside(&b, "None", was.is_some(), empty);
    let (w, g, hide) = (w.clone(), got.clone(), no.clone());
    b.connect_clicked(move |b| {
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        for (name, kinds) in [("Pictures and files", "*"), ("Pictures", "image/*")] {
            let f = gtk::FileFilter::new();
            f.set_name(Some(name));
            match kinds {
                "*" => f.add_pattern("*"),
                kinds => f.add_mime_type(kinds),
            }
            filters.append(&f);
        }
        let d = gtk::FileDialog::builder()
            .title("Choose a picture or file")
            .filters(&filters)
            .build();
        let (w2, g, b, no) = (w.clone(), g.clone(), b.clone(), no.clone());
        d.open(Some(&w.win), gio::Cancellable::NONE, move |r| {
            let Some(path) = r.ok().and_then(|f| f.path()) else {
                return;
            };
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let was = b.label().unwrap_or_default();
            b.set_label("Adding it…");
            w2.put(path, move |file| {
                let Some(file) = file else {
                    return b.set_label(&was);
                };
                g.replace(Some(Value::File(file)));
                b.set_label(&name);
                no.set_visible(true);
            });
        });
    });
    Asked {
        body: row,
        read: Box::new(move || Some(got.borrow().clone())),
        clear: Box::new(move || {
            clear();
            hide.set_visible(false);
        }),
    }
}

/// A day on a calendar; or with `clock`, a time on a calendar and a clock,
/// which begins at now as soon as it is asked for.
pub fn time(w: &Rc<Apps>, name: &str, was: Option<Value>, clock: bool) -> Asked {
    let (zone, twelve) = w
        .with(|s| (s.view.zone.clone(), s.view.twelve))
        .unwrap_or_default();
    let choose = if clock {
        "Choose a day and time…"
    } else {
        "Choose a day…"
    };
    let chosen: Rc<Cell<Option<i64>>> = Rc::new(Cell::new(match was {
        Some(Value::Number(n)) => Some(n),
        _ => None,
    }));
    let b = gtk::MenuButton::builder()
        .css_classes(["chip"])
        .focus_on_click(false)
        .halign(gtk::Align::Start)
        .build();
    let (b2, ch) = (b.clone(), chosen.clone());
    let show = Rc::new({
        let zone = zone.clone();
        move || {
            let said = ch.get().map(|n| {
                let (day, minutes) = if clock { zone.day(n) } else { (n, 0) };
                let day = when::date(day);
                match clock {
                    true => format!("{day}, {}", when::clock(minutes, twelve)),
                    false => day,
                }
            });
            b2.set_label(said.as_deref().unwrap_or(choose));
        }
    });
    show();
    let (sh, ch) = (show.clone(), chosen.clone());
    let none = if clock { "No time" } else { "No day" };
    let (row, no) = beside(&b, none, chosen.get().is_some(), move || {
        ch.set(None);
        sh();
    });

    let inside = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let days = gtk::Calendar::new();
    days.update_property(&[gtk::accessible::Property::Label(name)]);
    inside.append(&days);
    let hands = clock.then(|| Hands::new(twelve));
    let at_once = gtk::Button::builder()
        .label(if clock { "Now" } else { "Today" })
        .css_classes(["flat"])
        .hexpand(true)
        .halign(gtk::Align::End)
        .build();
    let foot = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    if let Some(h) = &hands {
        foot.append(&h.row);
    }
    foot.append(&at_once);
    inside.append(&foot);
    let p = gtk::Popover::builder().child(&inside).build();
    b.set_popover(Some(&p));

    // what is set here is not taken for something the person did
    let quiet = Rc::new(Cell::new(false));
    let put = Rc::new({
        let (days, hands, quiet, zone) = (days.clone(), hands.clone(), quiet.clone(), zone.clone());
        move |n: i64| {
            quiet.set(true);
            let (day, minutes) = if clock { zone.day(n) } else { (n, 0) };
            let (year, month, first) = when::civil(day);
            // midday, so that it is that day whatever was done to the clocks
            let d = glib::DateTime::from_local(year as i32, month as i32, first as i32, 12, 0, 0.0);
            if let Ok(d) = d {
                days.select_day(&d);
            }
            if let Some(h) = &hands {
                h.put(minutes);
            }
            quiet.set(false);
        }
    });
    let taken = Rc::new({
        let (days, hands, quiet) = (days.clone(), hands.clone(), quiet.clone());
        let (chosen, show, no, zone) = (chosen.clone(), show.clone(), no.clone(), zone.clone());
        move || {
            if quiet.get() {
                return;
            }
            let d = days.date();
            let (year, month, first) = d.ymd();
            let day = when::day(year as i64, month as u32, first as u32);
            chosen.set(Some(match &hands {
                Some(h) => zone.moment(day, h.minutes()),
                None => day,
            }));
            show();
            no.set_visible(true);
        }
    });
    let t = taken.clone();
    days.connect_day_selected(move |_| t());
    if let Some(h) = &hands {
        let t = taken.clone();
        h.moved(move || t());
    }
    let now = {
        let zone = zone.clone();
        move || {
            let now = super::clock::now();
            if clock {
                now
            } else {
                zone.day(now).0
            }
        }
    };
    let (pt, t, n) = (put.clone(), taken.clone(), now.clone());
    let over = p.downgrade();
    at_once.connect_clicked(move |_| {
        pt(n());
        t();
        if let Some(p) = over.upgrade() {
            p.popdown();
        }
    });
    let (ch, t) = (chosen.clone(), taken.clone());
    p.connect_show(move |_| {
        put(ch.get().unwrap_or_else(&now));
        if clock && ch.get().is_none() {
            t();
        }
    });
    let ch = chosen.clone();
    let read = move || {
        // what is still being written on the clock counts
        if let Some(h) = &hands {
            h.done();
        }
        Some(ch.get().map(Value::Number))
    };
    Asked {
        body: row,
        read: Box::new(read),
        // the next one is as likely on the same day, but never at the same time
        clear: Box::new(move || {
            if clock {
                chosen.set(None);
                no.set_visible(false);
                show();
            }
        }),
    }
}

/// Hours and minutes, as this computer writes them.
#[derive(Clone)]
struct Hands {
    row: gtk::Box,
    hour: gtk::SpinButton,
    minute: gtk::SpinButton,
    /// After noon, where hours go up to twelve.
    late: Option<gtk::ToggleButton>,
}

impl Hands {
    fn new(twelve: bool) -> Hands {
        let row = gtk::Box::builder()
            .spacing(4)
            .css_classes(["look-clock"])
            .build();
        let spin = |name: &str, low: f64, high: f64| {
            let s = gtk::SpinButton::with_range(low, high, 1.0);
            s.set_wrap(true);
            s.set_numeric(true);
            s.set_width_chars(2);
            s.set_max_width_chars(2);
            s.set_orientation(gtk::Orientation::Vertical);
            s.update_property(&[gtk::accessible::Property::Label(name)]);
            s
        };
        let hour = if twelve {
            spin("Hour", 1.0, 12.0)
        } else {
            spin("Hour", 0.0, 23.0)
        };
        let minute = spin("Minute", 0.0, 59.0);
        minute.connect_output(|s| {
            s.set_text(&format!("{:02}", s.adjustment().value() as i64));
            glib::Propagation::Stop
        });
        row.append(&hour);
        row.append(&gtk::Label::new(Some(":")));
        row.append(&minute);
        let late = twelve.then(|| {
            let both = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .css_classes(["linked"])
                .valign(gtk::Align::Center)
                .margin_start(4)
                .build();
            let am = gtk::ToggleButton::with_label("am");
            let pm = gtk::ToggleButton::with_label("pm");
            pm.set_group(Some(&am));
            am.set_active(true);
            both.append(&am);
            both.append(&pm);
            row.append(&both);
            pm
        });
        Hands {
            row,
            hour,
            minute,
            late,
        }
    }

    fn put(&self, minutes: i64) {
        let hour = minutes / 60;
        self.minute.set_value((minutes % 60) as f64);
        match &self.late {
            None => self.hour.set_value(hour as f64),
            Some(late) => {
                self.hour.set_value(((hour + 11) % 12 + 1) as f64);
                late.set_active(hour >= 12);
                if let Some(am) = late.prev_sibling().and_downcast::<gtk::ToggleButton>() {
                    am.set_active(hour < 12);
                }
            }
        }
    }

    fn minutes(&self) -> i64 {
        let hour = self.hour.value() as i64;
        let hour = match &self.late {
            None => hour,
            Some(late) => hour % 12 + if late.is_active() { 12 } else { 0 },
        };
        hour * 60 + self.minute.value() as i64
    }

    fn done(&self) {
        self.hour.update();
        self.minute.update();
    }

    fn moved(&self, f: impl Fn() + Clone + 'static) {
        for s in [&self.hour, &self.minute] {
            let f = f.clone();
            s.connect_value_changed(move |_| f());
        }
        if let Some(late) = &self.late {
            late.connect_toggled(move |_| f());
        }
    }
}
