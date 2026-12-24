//! The sheet a thing is made or changed on, from its kind's fields, in the
//! look's own colours and voices. What it is called is written large; the rest
//! are quiet lines under it.

use super::wrap;
use super::Apps;
use adw::prelude::*;
use gtk::{gdk, glib};
use look::{value, Did, Id, Kind, Thing, Type, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Reads what stands in one field now; `None` is what cannot be kept, already said.
type Read = Box<dyn Fn() -> Option<Option<Value>>>;

struct Line {
    key: u64,
    read: Read,
    /// Empties it for the next one, where the next is not likely to be the same.
    clear: Box<dyn Fn()>,
}

pub fn add(w: &Rc<Apps>, kinds: &[u64], within: &str) {
    let kinds = w
        .with(|s| {
            kinds
                .iter()
                .filter_map(|k| s.doc.kind(*k).cloned())
                .collect()
        })
        .unwrap_or_default();
    open(w, kinds, within.to_owned(), None);
}

pub fn change(w: &Rc<Apps>, t: Thing) {
    let Some(k) = w.with(|s| s.doc.kind(t.kind).cloned()).flatten() else {
        return;
    };
    open(w, vec![k], t.within.clone(), Some(t));
}

/// Keeps what is on the sheet.
type Keep = Rc<RefCell<Option<Press>>>;
type Press = Box<dyn Fn()>;

/// What is typed looks like the person's recovery words: whether they mean
/// to put them here is asked before it goes anywhere. Taken out, nothing of
/// them stays, not even to be undone.
fn warn(
    on: &adw::Dialog,
    views: &Rc<RefCell<Vec<gtk::TextView>>>,
    kept: &Rc<Cell<bool>>,
    keep: &std::rc::Weak<RefCell<Option<Press>>>,
) {
    let d = adw::AlertDialog::new(Some(WORDS), Some(WORDS_SAYS));
    d.add_responses(&[("keep", "Keep them"), ("out", "Take them out")]);
    d.set_response_appearance("out", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("out"));
    d.set_close_response("ask");
    let (views, kept, keep) = (views.clone(), kept.clone(), keep.clone());
    d.connect_response(None, move |_, said| match said {
        "keep" => {
            kept.set(true);
            if let Some(f) = keep
                .upgrade()
                .as_ref()
                .and_then(|k| k.try_borrow().ok())
                .as_ref()
                .and_then(|k| k.as_ref())
            {
                f()
            }
        }
        "out" => {
            for v in views
                .borrow()
                .iter()
                .filter(|v| look::like_recovery_words(&written(v)))
            {
                let b = v.buffer();
                b.begin_irreversible_action();
                b.set_text("");
                b.end_irreversible_action();
                v.grab_focus();
            }
        }
        _ => {}
    });
    d.present(Some(on));
}

/// Of recovery words typed into something of an application's.
const WORDS: &str = "These look like your 24 recovery words";
const WORDS_SAYS: &str = "Whoever has them can become you. Cardinal never asks for them here.";

/// A sheet with nothing on it yet, and where that goes.
fn empty(title: &str) -> (adw::Dialog, gtk::Box) {
    let dialog = adw::Dialog::builder()
        .content_width(440)
        .title(title)
        .build();
    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["look-sheet"])
        .build();
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(720)
        .child(&page)
        .css_classes(["look-paper"])
        .build();
    dialog.set_child(Some(&scroll));
    // of its own it is 360 high, whatever is in it; and what is asked for
    // while things are being given their places is not heard, so just after
    let (d, p) = (dialog.clone(), page.clone());
    scroll.vadjustment().connect_changed(move |_| {
        let (d, p) = (d.clone(), p.clone());
        glib::idle_add_local_once(move || {
            let wide = p.parent().map_or(0, |up| up.width());
            if wide > 0 {
                d.set_content_height(p.measure(gtk::Orientation::Vertical, wide).1.min(720));
            }
        });
    });
    page.set_margin_top(20);
    page.set_margin_bottom(18);
    page.set_margin_start(22);
    page.set_margin_end(22);
    (dialog, page)
}

pub fn upper(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

fn open(w: &Rc<Apps>, kinds: Vec<Kind>, within: Id, was: Option<Thing>) {
    let (dialog, page) = empty(if was.is_some() { "Change" } else { "New" });
    let form = gtk::Box::new(gtk::Orientation::Vertical, 0);
    if kinds.len() > 1 {
        // which kind of thing: chips, the first one chosen
        let chips = gtk::Box::builder().spacing(8).margin_bottom(12).build();
        let mut first: Option<gtk::ToggleButton> = None;
        for k in &kinds {
            let b = gtk::ToggleButton::builder()
                .label(upper(&k.name))
                .css_classes(["chip"])
                .build();
            b.set_group(first.as_ref());
            let (w, k, form, d, within) = (
                w.clone(),
                k.clone(),
                form.clone(),
                dialog.clone(),
                within.clone(),
            );
            b.connect_toggled(move |b| {
                if b.is_active() {
                    fill(&w, &d, &form, &k, &within, None);
                }
            });
            chips.append(&b);
            first.get_or_insert(b);
        }
        page.append(&chips);
        page.append(&form);
        w.present(&dialog);
        if let Some(f) = first {
            f.set_active(true);
        }
        return;
    }
    page.append(&form);
    w.present(&dialog);
    if let Some(k) = kinds.first() {
        fill(w, &dialog, &form, k, &within, was);
    }
}

/// A place to write that is as high as what is in it, with a hint while it is empty.
fn writing(
    name: &str,
    hint: &str,
    text: &str,
    enter: impl Fn() + 'static,
) -> (gtk::Overlay, gtk::TextView) {
    let v = gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .hexpand(true)
        .build();
    v.update_property(&[gtk::accessible::Property::Label(&upper(name))]);
    v.buffer().set_text(text);
    let h = gtk::Label::builder()
        .label(hint)
        .css_classes(["hint"])
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .can_target(false)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .visible(text.is_empty())
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    let o = gtk::Overlay::builder().child(&v).build();
    o.add_overlay(&h);
    v.buffer()
        .connect_changed(move |b| h.set_visible(b.char_count() == 0));
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, held| {
        if matches!(key, gdk::Key::Return | gdk::Key::KP_Enter)
            && !held.contains(gdk::ModifierType::SHIFT_MASK)
        {
            enter();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    v.add_controller(keys);
    (o, v)
}

pub fn written(v: &gtk::TextView) -> String {
    let b = v.buffer();
    b.text(&b.start_iter(), &b.end_iter(), false)
        .trim()
        .to_owned()
}

fn fill(
    w: &Rc<Apps>,
    dialog: &adw::Dialog,
    form: &gtk::Box,
    k: &Kind,
    within: &str,
    was: Option<Thing>,
) {
    while let Some(c) = form.first_child() {
        form.remove(&c);
    }
    let Some(title) = k.title().cloned() else {
        return;
    };
    let lines: Rc<RefCell<Vec<Line>>> = Default::default();
    // everything words are typed into
    let views: Rc<RefCell<Vec<gtk::TextView>>> = Default::default();
    let keep: Keep = Default::default();
    // the person said to keep what looks like recovery words, once
    let kept: Rc<Cell<bool>> = Default::default();
    let enter = {
        let keep = keep.clone();
        move || {
            if let Some(f) = keep.borrow().as_ref() {
                f()
            }
        }
    };
    let old = |key: u64| was.as_ref().and_then(|t| t.get(key).cloned());
    let text = |key: u64| old(key).as_ref().map(Value::written).unwrap_or_default();

    // what it is called
    let (large, name) = writing(
        &title.name,
        &format!("{}…", upper(&title.name)),
        &text(title.key),
        enter.clone(),
    );
    large.add_css_class("title");
    large.set_margin_bottom(8);
    form.append(&large);
    views.borrow_mut().push(name.clone());
    let again = gtk::Box::new(gtk::Orientation::Vertical, 0);
    form.append(&again);

    // what the lines are called is one column, as wide as it has to be
    let names = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
    for f in w.with(|s| s.lines(k)).unwrap_or_default() {
        let (body, read, clear): (gtk::Widget, Read, Box<dyn Fn()>) = match f.ty {
            Type::Text | Type::Integer => {
                let groups = w.with(|s| s.groups(k.kind, f.key)).flatten();
                let grouped = groups.is_some();
                let (o, v) = writing(
                    &f.name,
                    if grouped { "Choose or write one" } else { "" },
                    &text(f.key),
                    enter.clone(),
                );
                views.borrow_mut().push(v.clone());
                let b = gtk::Box::new(gtk::Orientation::Vertical, 8);
                b.append(&o);
                if let Some(all) = groups {
                    b.append(&chips(&all, &v));
                }
                let (win, ty, view) = (w.clone(), f.ty, v.clone());
                let read = move || match value(ty, &written(&view)) {
                    Ok(v) => Some(v),
                    Err(why) => {
                        win.say(why);
                        view.grab_focus();
                        None
                    }
                };
                let clear = move || {
                    if !grouped {
                        v.buffer().set_text("")
                    }
                };
                (b.upcast(), Box::new(read), Box::new(clear))
            }
            Type::Member => {
                let (b, read) = member(w, old(f.key));
                (b, read, Box::new(|| ()))
            }
            Type::File => {
                let (b, got) = file(w, old(f.key));
                let g = got.clone();
                (
                    b,
                    Box::new(move || Some(got.borrow().clone())),
                    Box::new(move || {
                        g.replace(None);
                    }),
                )
            }
            _ => {
                let (b, read) = day(old(f.key));
                (b, read, Box::new(|| ()))
            }
        };
        let line = gtk::Box::builder()
            .spacing(12)
            .css_classes(["field"])
            .build();
        let what = gtk::Label::builder()
            .label(upper(&f.name))
            .css_classes(["soft", "small"])
            .xalign(0.0)
            .yalign(0.0)
            .width_request(76)
            .wrap(true)
            .max_width_chars(14)
            .valign(gtk::Align::Start)
            .margin_top(2)
            .build();
        names.add_widget(&what);
        line.append(&what);
        // its name leads into it too
        let (press, into) = (gtk::GestureClick::new(), body.clone());
        press.connect_released(move |_, _, _, _| {
            if into.focus_child().is_none() {
                into.child_focus(gtk::DirectionType::TabForward);
            }
        });
        what.add_controller(press);
        line.append(&body);
        form.append(&line);
        lines.borrow_mut().push(Line {
            key: f.key,
            read,
            clear,
        });
    }
    // at the foot also where a sheet is higher than what is on it, as they are at least 360
    let foot = gtk::Box::builder()
        .spacing(8)
        .margin_top(16)
        .vexpand(true)
        .valign(gtk::Align::End)
        .build();
    let said = gtk::Label::builder()
        .css_classes(["soft", "small"])
        .hexpand(true)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    if let Some(t) = &was {
        let b = gtk::Button::builder()
            .label("Delete")
            .css_classes(["quiet"])
            .build();
        let (w, d, id) = (w.clone(), dialog.clone(), t.id.clone());
        b.connect_clicked(move |_| {
            d.close();
            w.delete(&id);
        });
        foot.append(&b);
    }
    foot.append(&said);
    let close = gtk::Button::builder()
        .label(if was.is_some() { "Cancel" } else { "Done" })
        .css_classes(["quiet"])
        .build();
    let d = dialog.clone();
    close.connect_clicked(move |_| {
        d.close();
    });
    foot.append(&close);
    let go = gtk::Button::builder()
        .label(if was.is_some() { "Save" } else { "Add" })
        .css_classes(["go"])
        .sensitive(was.is_some())
        .build();
    let press = enter.clone();
    go.connect_clicked(move |_| press());
    foot.append(&go);
    form.append(&foot);

    if was.is_none() {
        // the name of something finished offers it again
        let (w, said, view, k, within) = (
            w.clone(),
            said.clone(),
            name.clone(),
            k.clone(),
            within.to_owned(),
        );
        name.buffer().connect_changed(move |_| {
            while let Some(c) = again.first_child() {
                again.remove(&c);
            }
            for a in w
                .with(|s| s.again(&k, &within, &written(&view)))
                .into_iter()
                .flatten()
                .take(4)
            {
                let b = gtk::Button::builder()
                    .css_classes(["again", "flat"])
                    .build();
                let inside = gtk::Box::new(gtk::Orientation::Horizontal, 10);
                inside.append(&gtk::Image::from_icon_name("edit-undo-symbolic"));
                inside.append(
                    &gtk::Label::builder()
                        .label(&a.title)
                        .ellipsize(gtk::pango::EllipsizeMode::End)
                        .build(),
                );
                inside.append(
                    &gtk::Label::builder()
                        .label("again")
                        .css_classes(["soft", "small"])
                        .build(),
                );
                b.set_child(Some(&inside));
                b.update_property(&[gtk::accessible::Property::Label(&format!(
                    "{} again",
                    a.title
                ))]);
                let (w, said, view) = (w.clone(), said.clone(), view.clone());
                b.connect_clicked(move |_| {
                    said.set_label(&act(&w, |s| s.back(&a, Vec::new())));
                    view.buffer().set_text("");
                    view.grab_focus();
                });
                again.append(&b);
            }
        });
    }
    let (view, button) = (name.clone(), go.clone());
    name.buffer()
        .connect_changed(move |_| button.set_sensitive(!written(&view).is_empty()));

    let (w, d, k, within, view) = (
        w.clone(),
        dialog.clone(),
        k.clone(),
        within.to_owned(),
        name.clone(),
    );
    let again = Rc::downgrade(&keep);
    // nothing typed here outlasts the sheet
    let over = keep.clone();
    dialog.connect_closed(move |_| {
        let over = over.clone();
        glib::idle_add_local_once(move || drop(over.replace(None)));
    });
    keep.replace(Some(Box::new(move || {
        let now = written(&view);
        if now.is_empty() {
            return;
        }
        let mut fields = Vec::new();
        for l in lines.borrow().iter() {
            match (l.read)() {
                Some(v) => fields.push((l.key, v)),
                None => return,
            }
        }
        let words = |v: &Value| matches!(v, Value::Text(t) if look::like_recovery_words(t));
        if !kept.take()
            && (look::like_recovery_words(&now)
                || fields.iter().any(|(_, v)| v.as_ref().is_some_and(words)))
        {
            warn(&d, &views, &kept, &again);
            return;
        }
        if let Some(t) = &was {
            fields.push((title.key, Some(Value::Text(now))));
            w.act(|s| s.save(&t.id, fields));
            d.close();
            return;
        }
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        let words = act(&w, |s| s.add(&k, &within, &now, fields, time));
        said.set_label(&words);
        said.announce(&words, gtk::AccessibleAnnouncementPriority::Medium);
        lines.borrow().iter().for_each(|l| (l.clear)());
        view.buffer().set_text("");
        view.grab_focus();
    })));
    name.grab_focus();
}

/// Does it, and answers what is to be said of it, which is said on the sheet.
fn act(w: &Rc<Apps>, f: impl FnOnce(&mut look::Session) -> Did) -> String {
    let mut words = None;
    w.act(|s| {
        let mut did = f(s);
        words = did.said.take();
        did
    });
    words.unwrap_or_default()
}

/// The groups there are already, to tap rather than write.
fn chips(all: &[String], into: &gtk::TextView) -> gtk::Widget {
    let b = wrap::chips();
    for g in all {
        let c = gtk::ToggleButton::builder()
            .label(g)
            .css_classes(["chip"])
            .focus_on_click(false)
            .active(written(into) == *g)
            .build();
        let (v, g2) = (into.clone(), g.clone());
        c.connect_clicked(move |c| v.buffer().set_text(if c.is_active() { &g2 } else { "" }));
        let (v, g2, c2) = (into.clone(), g.clone(), c.clone());
        into.buffer()
            .connect_changed(move |_| c2.set_active(written(&v) == g2));
        b.append(&c);
    }
    b.upcast()
}

fn member(w: &Rc<Apps>, was: Option<Value>) -> (gtk::Widget, Read) {
    let b = wrap::chips();
    let mut all: Vec<(gtk::ToggleButton, Id)> = Vec::new();
    for m in w
        .with(|s| s.members.clone())
        .unwrap_or_default()
        .into_iter()
        .filter(|m| !m.left || was == Some(Value::Member(m.id.clone())))
    {
        let c = gtk::ToggleButton::builder()
            .label(&m.name)
            .css_classes(["chip"])
            .focus_on_click(false)
            .active(was == Some(Value::Member(m.id.clone())))
            .build();
        b.append(&c);
        all.push((c, m.id));
    }
    // one, or by another tap on that one, nobody
    let every: Vec<_> = all.iter().map(|(c, _)| c.clone()).collect();
    for c in &every {
        let every = every.clone();
        c.connect_clicked(move |c| {
            every
                .iter()
                .filter(|o| *o != c)
                .for_each(|o| o.set_active(false))
        });
    }
    (
        b.upcast(),
        Box::new(move || {
            Some(
                all.iter()
                    .find(|(c, _)| c.is_active())
                    .map(|(_, id)| Value::Member(id.clone())),
            )
        }),
    )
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

fn file(w: &Rc<Apps>, was: Option<Value>) -> (gtk::Widget, Rc<RefCell<Option<Value>>>) {
    let got = Rc::new(RefCell::new(was.clone()));
    let b = gtk::Button::builder()
        .label(if was.is_some() {
            "Choose another…"
        } else {
            "Choose a picture…"
        })
        .css_classes(["chip"])
        .focus_on_click(false)
        .halign(gtk::Align::Start)
        .build();
    let (g, b2) = (got.clone(), b.clone());
    let (row, no) = beside(&b, "No picture", was.is_some(), move || {
        g.replace(None);
        b2.set_label("Choose a picture…");
    });
    let (w, g) = (w.clone(), got.clone());
    b.connect_clicked(move |b| {
        let filter = gtk::FileFilter::new();
        filter.add_mime_type("image/*");
        let d = gtk::FileDialog::builder()
            .title("Choose a picture")
            .default_filter(&filter)
            .build();
        let (w2, g, b, no) = (w.clone(), g.clone(), b.clone(), no.clone());
        d.open(Some(&w.win), gtk::gio::Cancellable::NONE, move |r| {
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
    (row, got)
}

fn day(was: Option<Value>) -> (gtk::Widget, Read) {
    let ms = match was {
        Some(Value::Number(n)) => Some(n),
        _ => None,
    };
    let chosen = Rc::new(Cell::new(ms));
    let said = |d: &glib::DateTime| d.format("%-d %B %Y").map(String::from).unwrap_or_default();
    let then = ms.and_then(|n| glib::DateTime::from_unix_local(n / 1000).ok());
    let b = gtk::MenuButton::builder()
        .label(then.as_ref().map_or("Choose a day…".into(), said))
        .css_classes(["chip"])
        .focus_on_click(false)
        .halign(gtk::Align::Start)
        .build();
    let c = gtk::Calendar::new();
    if let Some(d) = &then {
        c.select_day(d);
    }
    let p = gtk::Popover::builder().child(&c).build();
    b.set_popover(Some(&p));
    let (b2, ch) = (b.clone(), chosen.clone());
    let (row, no) = beside(&b, "No day", ms.is_some(), move || {
        ch.set(None);
        b2.set_label("Choose a day…");
    });
    let (b2, ch) = (b.clone(), chosen.clone());
    c.connect_day_selected(move |c| {
        ch.set(Some(c.date().to_unix() * 1000));
        b2.set_label(&said(&c.date()));
        no.set_visible(true);
    });
    (row, Box::new(move || Some(chosen.get().map(Value::Number))))
}
