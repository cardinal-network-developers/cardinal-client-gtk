//! A whole folder of patterns or recipes, brought in at once
//! (`basics/import.md`, "A folder at once", D380): it is got ready for an agent,
//! and what the agent made is one list here. What was kept is written down
//! (`opens::shelf`), so this can be closed at any time and gone on with.

use super::bring::{copy, fresh, jpeg, label, now, part, told, Buttons, Trial};
use super::{paint, row, Apps};
use adw::prelude::*;
use gtk::{gio, glib};
use look::Value;
use opens::folder::{applications, Folder, Readied, State};
use opens::shelf::{Change, Changes, How, One, Shelf, Tell, Told};
use opens::{App, Do, Goal};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

const TITLE: &str = "Bring in a whole folder";
/// The longer side of a page that is kept.
const LONG: i32 = 2400;
/// Narrower than this, a page stands above its text and not beside it.
const BESIDE: i32 = 760;

/// Which page of this is up.
#[derive(Clone, Default, PartialEq)]
enum At {
    #[default]
    List,
    One(String),
}

#[derive(Default)]
pub struct Foldering {
    shelf: RefCell<Option<Shelf>>,
    looked: Cell<bool>,
    path: RefCell<Option<PathBuf>>,
    at: RefCell<At>,
    /// What is being done that takes a while.
    busy: RefCell<Option<String>>,
    /// So many are kept, of so many that are to be.
    doing: Cell<Option<(usize, usize)>>,
    bar: RefCell<Option<gtk::ProgressBar>>,
    /// What could not be kept, and why.
    wrong: RefCell<Vec<String>>,
    /// Why nobody can say what is there.
    lost: RefCell<Option<String>>,
    /// What an improved one would change, by its key.
    changes: RefCell<Option<(String, Option<Changes>)>>,
    note: RefCell<String>,
    held: RefCell<Option<Rc<Trial>>>,
    on: RefCell<Option<On>>,
}

/// What it is shown on, while it is.
#[derive(Clone)]
struct On {
    dialog: adw::Dialog,
    page: gtk::Box,
    scroll: gtk::ScrolledWindow,
    over: adw::ToastOverlay,
}

fn dir() -> PathBuf {
    glib::user_data_dir().join(crate::DIR).join("folders")
}

/// The folder that is gone on with, if one is.
fn path(w: &Apps) -> Option<PathBuf> {
    let f = &w.foldering;
    if !f.looked.replace(true) {
        let last = std::fs::read(dir().join("last")).ok();
        let last = last.filter(|b| !b.is_empty());
        f.path
            .replace(last.map(|b| PathBuf::from(OsString::from_vec(b))));
    }
    f.path.borrow().clone()
}

fn remember(w: &Apps, to: Option<PathBuf>) {
    let at = dir().join("last");
    let _ = match &to {
        Some(p) => std::fs::create_dir_all(dir())
            .and_then(|_| std::fs::write(at, p.as_os_str().as_bytes())),
        None => std::fs::remove_file(at),
    };
    w.foldering.path.replace(to);
}

fn name(p: &Path) -> String {
    let own = p.file_name().unwrap_or(p.as_os_str());
    own.to_string_lossy().into_owned()
}

fn say(w: &Apps, words: &str) {
    match w.foldering.on.borrow().as_ref() {
        Some(on) => on.over.add_toast(w.words(words, adw::ToastPriority::High)),
        None => w.say(words),
    }
}

/// A line for the one that is under way, on the page of them all.
pub fn waits(w: &Rc<Apps>) -> Option<adw::ActionRow> {
    let p = path(w)?;
    let r = row(
        None,
        &format!("From the folder {}", name(&p)),
        "Go on bringing it in here.",
    );
    r.set_widget_name("folder");
    let me = Rc::downgrade(w);
    r.connect_activated(move |_| {
        if let Some(me) = me.upgrade() {
            begin(&me);
        }
    });
    Some(r)
}

pub fn begin(w: &Rc<Apps>) {
    w.foldering.at.replace(At::List);
    show(w);
    if let Some(p) = path(w) {
        load(w, p);
    }
}

fn show(w: &Rc<Apps>) {
    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(6)
        .margin_bottom(24)
        .margin_start(18)
        .margin_end(18)
        .build();
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&page)
        .build();
    let over = adw::ToastOverlay::new();
    over.set_child(Some(&scroll));
    over.set_focusable(true);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&over));
    let dialog = adw::Dialog::builder()
        .title(TITLE)
        .content_width(980)
        .content_height(860)
        .child(&view)
        .build();
    let me = Rc::downgrade(w);
    dialog.connect_closed(move |_| {
        let Some(me) = me.upgrade() else { return };
        me.foldering.on.replace(None);
        me.foldering.held.replace(None);
        if !me.is_open() {
            me.choose();
        }
    });
    w.foldering.on.replace(Some(On {
        dialog: dialog.clone(),
        page,
        scroll,
        over,
    }));
    fill(w);
    w.present(&dialog);
}

// ---- What takes a while ----

fn load(w: &Rc<Apps>, at: PathBuf) {
    if w.foldering.doing.get().is_some() || w.foldering.busy.borrow().is_some() {
        return;
    }
    w.foldering.busy.replace(Some("Reading the folder".into()));
    fill(w);
    let me = w.clone();
    glib::spawn_future_local(async move {
        let from = at.clone();
        let read = gio::spawn_blocking(move || Shelf::open(&dir(), &from, now())).await;
        me.foldering.busy.replace(None);
        match read.unwrap_or_else(|_| Err("It cannot be read.".into())) {
            Ok(s) => {
                me.foldering.shelf.replace(Some(s));
                remember(&me, Some(at));
                ask(&me);
            }
            Err(why) => {
                me.foldering.shelf.replace(None);
                remember(&me, None);
                fill(&me);
                say(&me, &why);
            }
        }
        fill(&me);
    });
}

/// Asks what is there already.
fn ask(w: &Rc<Apps>) {
    w.foldering.lost.replace(None);
    let places = w.places.borrow().clone();
    if let Some(s) = w.foldering.shelf.borrow().as_ref() {
        s.ask(&w.way, &places, tell(w));
    }
}

/// What a thread tells comes to [`heard`].
fn tell(w: &Rc<Apps>) -> Tell {
    let (to, from) = async_channel::unbounded();
    let me = Rc::downgrade(w);
    glib::spawn_future_local(async move {
        while let Ok(t) = from.recv().await {
            let Some(me) = me.upgrade() else { return };
            heard(&me, t);
        }
    });
    Arc::new(move |t| drop(to.send_blocking(t)))
}

/// Gets a folder ready for an agent: what is new in it.
fn prepare(w: &Rc<Apps>, of: PathBuf) {
    let words = "Getting it ready".to_owned();
    if w.foldering.busy.borrow_mut().replace(words).is_some() {
        return;
    }
    fill(w);
    let (to, from) = async_channel::unbounded::<String>();
    let me = Rc::downgrade(w);
    glib::spawn_future_local(async move {
        while let Ok(file) = from.recv().await {
            let Some(me) = me.upgrade() else { return };
            if me.foldering.busy.borrow().is_some() {
                let words = format!("Getting it ready: {file}");
                me.foldering.busy.replace(Some(words));
                fill(&me);
            }
        }
    });
    let (me, say_so) = (w.clone(), w.foldering.note.borrow().clone());
    glib::spawn_future_local(async move {
        let at = of.clone();
        let made = gio::spawn_blocking(move || ready(&at, &say_so, to)).await;
        me.foldering.busy.replace(None);
        match made.unwrap_or_else(|_| Err("It cannot be read.".into())) {
            Ok(r) => {
                let words = match (r.new.len(), r.there) {
                    (0, _) => "There is nothing new in it.".to_owned(),
                    (1, _) => "One is ready for the agent.".to_owned(),
                    (n, _) => format!("{n} are ready for the agent."),
                };
                say(&me, &words);
                load(&me, of);
            }
            Err(why) => {
                fill(&me);
                say(&me, &why);
            }
        }
    });
}

fn ready(of: &Path, note: &str, told: async_channel::Sender<String>) -> opens::Res<Readied> {
    let work = dir().join("work");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|why| format!("It cannot be got ready: {why}"))?;
    let picture = |b: &[u8], long: u32| {
        let made = jpeg(b, long as i32);
        made.ok_or_else(|| "it is no picture this computer can open".to_owned())
    };
    let made = Folder::ready(of, &applications(&[])?, note, &picture, &work, |file| {
        let _ = told.send_blocking(file.to_owned());
    });
    let _ = std::fs::remove_dir_all(work);
    made
}

fn heard(w: &Rc<Apps>, t: Told) {
    let f = &w.foldering;
    if let Told::Putting(done, of) = t {
        if let (Some(bar), Some((n, many))) = (f.bar.borrow().as_ref(), f.doing.get()) {
            let part = done as f64 / of.max(1) as f64;
            bar.set_fraction((n as f64 + part) / many.max(1) as f64);
        }
        return;
    }
    if let Some(s) = f.shelf.borrow_mut().as_mut() {
        s.heard(&t);
    }
    let title = |key: &str| {
        let s = f.shelf.borrow();
        let one = s.as_ref().and_then(|s| s.one(key));
        one.map_or(String::new(), |o| o.entry.name.clone())
    };
    match t {
        Told::Tops(Err(why)) => drop(f.lost.replace(Some(why))),
        Told::Tops(Ok(_)) | Told::Putting(..) => {}
        Told::Kept(key, came) => {
            let (n, many) = f.doing.get().unwrap_or((0, 1));
            f.doing.set(Some((n + 1, many)));
            match came {
                Ok(_) => gone_on(w, &key),
                Err(why) => {
                    let words = format!("{} could not be kept: {why}", title(&key));
                    f.wrong.borrow_mut().push(words);
                }
            }
        }
        Told::Over => {
            f.doing.set(None);
            w.ask(Do::Spaces);
        }
        Told::Changes(key, came) => match came {
            Ok(c) => drop(f.changes.replace(Some((key, c)))),
            Err(why) => {
                f.at.replace(At::List);
                say(w, &why);
            }
        },
        Told::Changed(key, came) => match came {
            Ok(_) => {
                say(w, &format!("{} is changed.", title(&key)));
                gone_on(w, &key);
            }
            Err(why) => say(w, &why),
        },
    }
    fill(w);
}

/// From one that is done with to the next that is to be looked at.
fn gone_on(w: &Rc<Apps>, key: &str) {
    let f = &w.foldering;
    if *f.at.borrow() != At::One(key.to_owned()) {
        return;
    }
    let next = f.shelf.borrow().as_ref().and_then(|s| {
        let at = s.all.iter().position(|o| o.entry.key == key)?;
        let (before, after) = s.all.split_at(at + 1);
        let look = |o: &&One| matches!(o.how, How::Look(_) | How::Better(_));
        let mut all = after.iter().chain(before).filter(look);
        all.find(|o| o.entry.key != key)
            .map(|o| o.entry.key.clone())
    });
    turn(w, next.map_or(At::List, At::One));
}

fn turn(w: &Rc<Apps>, to: At) {
    let f = &w.foldering;
    f.changes.replace(None);
    if let (At::One(key), Some(s)) = (&to, f.shelf.borrow().as_ref()) {
        if s.one(key).is_some_and(|o| matches!(o.how, How::Better(_))) {
            s.compare(&w.way, key, tell(w));
        }
    }
    f.at.replace(to);
    if let Some(on) = f.on.borrow().as_ref() {
        on.scroll.vadjustment().set_value(0.0);
    }
    fill(w);
}

/// Keeps these, where those of their applications go.
fn keep(w: &Rc<Apps>, keys: Vec<String>) {
    let f = &w.foldering;
    if f.doing.get().is_some() || keys.is_empty() {
        return;
    }
    let goals = goals(w);
    let mut shelf = f.shelf.borrow_mut();
    let Some(s) = shelf.as_mut() else { return };
    f.wrong.borrow_mut().clear();
    f.doing.set(Some((0, keys.len())));
    let anew = |b: &[u8]| {
        let made = jpeg(b, LONG);
        made.ok_or_else(|| "One of its pages is no picture this computer can open.".to_owned())
    };
    s.keep(&w.way, &keys, goals, Arc::new(anew), tell(w));
    drop(shelf);
    fill(w);
}

fn goals(w: &Apps) -> BTreeMap<String, Goal> {
    let (places, open) = (w.places.borrow(), w.open.borrow());
    let open = open.as_ref().map(|p| &p.id);
    let shelf = w.foldering.shelf.borrow();
    let all = shelf.iter().flat_map(|s| {
        let goal = |a: Arc<App>| (a.doc.name.clone(), s.goal(&a, &places, open));
        s.apps().into_iter().map(goal)
    });
    all.collect()
}

// ---- What is seen ----

fn count(n: usize, one: &str, many: &str) -> String {
    match n {
        1 => format!("1 {one}"),
        n => format!("{n} {many}"),
    }
}

fn fill(w: &Rc<Apps>) {
    let f = &w.foldering;
    let Some(on) = f.on.borrow().clone() else {
        return;
    };
    let page = &on.page;
    // the button that was pressed goes with the old page; without this, so
    // would the keys, and Escape would no longer close it
    if page.focus_child().is_some() {
        on.over.grab_focus();
    }
    super::clear(page);
    f.held.replace(None);
    f.bar.replace(None);
    if let Some(words) = f.busy.borrow().as_ref() {
        page.append(&label(words, &["heading"]));
        let turns = gtk::Spinner::builder()
            .spinning(true)
            .width_request(32)
            .height_request(32)
            .halign(gtk::Align::Center)
            .build();
        page.append(&turns);
        return;
    }
    let at = f.at.borrow().clone();
    let shelf = f.shelf.borrow();
    match (shelf.as_ref(), at) {
        (None, _) => start(w, page),
        (Some(s), At::One(key)) => match s.one(&key) {
            Some(o) => one(w, s, o, page),
            None => list(w, s, page),
        },
        (Some(s), At::List) => list(w, s, page),
    }
}

fn choose(w: &Rc<Apps>) {
    let d = gtk::FileDialog::builder()
        .title("Choose a folder with PDFs or photos")
        .build();
    let me = w.clone();
    d.select_folder(Some(&w.win), gio::Cancellable::NONE, move |r| {
        let Some(p) = r.ok().and_then(|f| f.path()) else {
            return;
        };
        match Folder::open(&p) {
            Ok(_) => load(&me, p),
            Err(_) => prepare(&me, p),
        }
    });
}

fn start(w: &Rc<Apps>, page: &gtk::Box) {
    let on = part(page, "Many at once");
    on.append(&label("Choose a folder with patterns or recipes, as PDFs or photos. Cardinal gets it ready for an agent, which is an AI that can read and write files by itself. What the agent makes of it comes back here as one list.", &[]));
    on.append(&label(
        "Cardinal makes one folder in yours, and changes nothing else in it.",
        &["dim-label"],
    ));
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    let note = adw::EntryRow::builder()
        .title("What should it know? Such as the size you make")
        .text(w.foldering.note.borrow().as_str())
        .build();
    let me = Rc::downgrade(w);
    note.connect_changed(move |n| {
        if let Some(me) = me.upgrade() {
            me.foldering.note.replace(n.text().into());
        }
    });
    list.append(&note);
    on.append(&list);
    Buttons::on(&on).add(w, "Choose a folder…", &["suggested-action"], choose);
}

/// What to tell an agent, while it has not read all.
fn agent(w: &Rc<Apps>, s: &Shelf, page: &gtk::Box) {
    let unread = s.unread();
    if unread == 0 && !s.all.is_empty() {
        return;
    }
    let title = match s.all.is_empty() {
        true => "Now an agent reads it".to_owned(),
        false => count(unread, "file is not read yet", "files are not read yet"),
    };
    let on = part(page, &title);
    on.append(&label("An agent is an AI that can read and write files by itself. Start one in this folder, and tell it this:", &[]));
    let first = std::path::absolute(s.first()).unwrap_or(s.first());
    let words = format!("Read {} and do what it says.", first.display());
    let line = label(&words, &["monospace"]);
    line.set_selectable(true);
    line.set_can_focus(false);
    on.append(&line);
    on.append(&label("What it reads goes to whoever makes that agent. Only one that runs on your own computer keeps it there. Cardinal sends nothing. A pattern you bought is for your own use.", &["dim-label"]));
    let b = Buttons::on(&on);
    b.add(w, "Copy that", &["suggested-action"], move |w| {
        copy(w, &words);
        say(
            w,
            "Copied. Give it to the agent, and look here again when it is done.",
        );
    });
    b.add(w, "Look again", &[], |w| {
        if let Some(p) = path(w) {
            load(w, p);
        }
    });
}

fn boxed(on: &gtk::Box) -> gtk::ListBox {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    on.append(&list);
    list
}

/// A line that leads nowhere: only to be read.
fn still(title: &str, under: &str) -> adw::ActionRow {
    adw::ActionRow::builder()
        .title(title)
        .subtitle(under)
        .use_markup(false)
        .subtitle_lines(3)
        .build()
}

/// Some of them under a title; those nobody has to do anything with are folded.
fn some(w: &Rc<Apps>, page: &gtk::Box, title: &str, all: &[&One], fold: bool) {
    if all.is_empty() {
        return;
    }
    let title = format!("{title} ({})", all.len());
    let on = gtk::Box::new(gtk::Orientation::Vertical, 8);
    if fold {
        let e = gtk::Expander::new(Some(&title));
        on.set_margin_top(8);
        e.set_child(Some(&on));
        page.append(&e);
    } else {
        on.append(&label(&title, &["heading"]));
        page.append(&on);
    }
    let list = boxed(&on);
    for o in all {
        let under = match &o.how {
            How::Look(why) => match &why[..] {
                [one] => one.clone(),
                [one, rest @ ..] => format!("{one} And {} more.", rest.len()),
                [] => String::new(),
            },
            How::Not(why) => why.clone(),
            How::Better(_) => "It was read again since, and is not the same.".into(),
            How::Deleted => "It was kept before, and is not there any more.".into(),
            _ => o.entry.summary.join(" · "),
        };
        if matches!(o.how, How::Not(_)) {
            list.append(&still(&o.entry.name, &under));
            continue;
        }
        let r = row(o.entry.app.as_deref(), &o.entry.name, &under);
        r.set_subtitle_lines(3);
        let (me, key) = (Rc::downgrade(w), o.entry.key.clone());
        r.connect_activated(move |_| {
            if let Some(me) = me.upgrade() {
                turn(&me, At::One(key.clone()));
            }
        });
        list.append(&r);
    }
}

fn list(w: &Rc<Apps>, s: &Shelf, page: &gtk::Box) {
    let f = &w.foldering;
    page.append(&label(&name(&s.path), &["title-2"]));
    if let Some((n, many)) = f.doing.get() {
        let on = part(page, &format!("Keeping {} of {many}", (n + 1).min(many)));
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(n as f64 / many.max(1) as f64);
        on.append(&bar);
        f.bar.replace(Some(bar));
        Buttons::on(&on).add(w, "Stop after this one", &[], |w| {
            if let Some(s) = w.foldering.shelf.borrow().as_ref() {
                s.stop();
            }
            say(
                w,
                "It stops when this one is there. You can go on at any time.",
            );
        });
    }
    agent(w, s, page);
    let of = |is: fn(&How) -> bool| -> Vec<&One> { s.all.iter().filter(|o| is(&o.how)).collect() };
    let ready = of(|h| matches!(h, How::Ready));
    let open = |h: &How| !matches!(h, How::There(_) | How::Not(_) | How::Better(_));
    if s.all.iter().any(|o| open(&o.how)) && f.doing.get().is_none() {
        let title = match ready.len() {
            0 => "Where they go".to_owned(),
            n => count(n, "is ready", "are ready"),
        };
        let on = part(page, &title);
        goes_into(w, s, &on);
        if let Some(why) = f.lost.borrow().as_ref() {
            let words = format!("Cardinal cannot say what is there already: {why}");
            on.append(&label(&words, &["error"]));
            Buttons::on(&on).add(w, "Try again", &[], |w| {
                ask(w);
                fill(w);
            });
        } else if !s.known() {
            on.append(&label("Looking at what is there already", &["dim-label"]));
        } else if !ready.is_empty() {
            let words = match ready.len() {
                1 => "Keep the one that is ready".to_owned(),
                n => format!("Keep all {n} that are ready"),
            };
            let keys = s.ready();
            Buttons::on(&on).add(w, &words, &["suggested-action"], move |w| {
                keep(w, keys.clone())
            });
        }
        told(&on, "Not kept", &f.wrong.borrow());
    }
    some(
        w,
        page,
        "Look at these",
        &of(|h| matches!(h, How::Look(_))),
        false,
    );
    some(
        w,
        page,
        "Read better since",
        &of(|h| matches!(h, How::Better(_))),
        false,
    );
    some(w, page, "Ready", &ready, false);
    some(
        w,
        page,
        "There already",
        &of(|h| matches!(h, How::There(_))),
        true,
    );
    let gone = of(|h| matches!(h, How::Deleted));
    some(w, page, "Kept before, and not there any more", &gone, true);
    some(w, page, "Left out", &of(|h| matches!(h, How::Left)), true);
    some(
        w,
        page,
        "Cannot be used",
        &of(|h| matches!(h, How::Not(_))),
        false,
    );
    let without = s.without.iter().filter(|x| x.1 != opens::folder::NOT_YET);
    let without: Vec<_> = without.collect();
    if !without.is_empty() {
        let on = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let title = format!("Nothing came of these ({})", without.len());
        on.append(&label(&title, &["heading"]));
        page.append(&on);
        let list = boxed(&on);
        for (file, why) in without {
            list.append(&still(file, why));
        }
    }
    if f.doing.get().is_some() {
        return;
    }
    let b = Buttons::on(page);
    b.add(w, "Get new files in it ready", &["flat"], |w| {
        if let Some(p) = path(w) {
            prepare(w, p);
        }
    });
    b.add(w, "Another folder…", &["flat"], choose);
    b.add(w, "Done with this folder", &["flat"], |w| {
        remember(w, None);
        w.foldering.shelf.replace(None);
        let on = w.foldering.on.borrow().clone();
        if let Some(on) = on {
            on.dialog.force_close();
        }
    });
}

/// Where those of each application go.
fn goes_into(w: &Rc<Apps>, s: &Shelf, on: &gtk::Box) {
    let places = w.places.borrow().clone();
    let goals = goals(w);
    for app in s.apps() {
        let Some(to) = goals.get(&app.doc.name) else {
            continue;
        };
        let fits: Vec<_> = Shelf::fits(&app, &places).into_iter().cloned().collect();
        let mut names: Vec<String> = fits.iter().map(|p| p.name.clone()).collect();
        let new = fresh(&app.doc.name, &names);
        names.push("A new one".into());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let pick = gtk::DropDown::from_strings(&names);
        let at = fits.iter().position(|p| Some(&p.id) == to.space.as_ref());
        pick.set_selected(at.unwrap_or(fits.len()) as u32);
        let me = Rc::downgrade(w);
        let words = format!("{} go into", app.doc.name);
        pick.update_property(&[gtk::accessible::Property::Label(&words)]);
        pick.connect_selected_notify(move |p| {
            let Some(me) = me.upgrade() else { return };
            let to = fits.get(p.selected() as usize);
            let goal = Goal {
                new: to.is_none(),
                space: to.map(|p| p.id.clone()),
                name: to.map_or(&new, |p| &p.name).clone(),
            };
            let app = app.clone();
            // not from under the hand of the list that is open
            glib::idle_add_local_once(move || {
                let mut s = me.foldering.shelf.borrow_mut();
                let aimed = s.as_mut().map(|s| s.aim(&app, goal));
                drop(s);
                if let Some(Err(why)) = aimed {
                    say(&me, &why);
                }
                fill(&me);
            });
        });
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        line.append(&label(&words, &[]));
        line.append(&pick);
        on.append(&line);
    }
}

// ---- One of them, with its page beside it ----

fn one(w: &Rc<Apps>, s: &Shelf, o: &One, page: &gtk::Box) {
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let back = gtk::Button::builder()
        .icon_name("go-previous-symbolic")
        .tooltip_text("Back to the list")
        .css_classes(["flat"])
        .valign(gtk::Align::Center)
        .build();
    let me = Rc::downgrade(w);
    back.connect_clicked(move |_| {
        if let Some(me) = me.upgrade() {
            turn(&me, At::List);
        }
    });
    top.append(&back);
    top.append(&label(&o.entry.name, &["title-2"]));
    page.append(&top);
    if !o.entry.from.is_empty() {
        page.append(&label(&format!("From {}", o.entry.from), &["dim-label"]));
    }
    if w.foldering.doing.get().is_some() {
        page.append(&label("Keeping it", &["heading"]));
        let bar = gtk::ProgressBar::new();
        page.append(&bar);
        w.foldering.bar.replace(Some(bar));
        return;
    }
    told(page, "Not kept", &w.foldering.wrong.borrow());
    let changes = w.foldering.changes.borrow().clone();
    let changes = changes.filter(|c| c.0 == o.entry.key).map(|c| c.1);
    match &o.how {
        How::Look(why) => told(page, "Look at this on the page", why),
        How::Better(_) => {
            better(o, page, changes.as_ref());
            if let State::Look(why) = &o.entry.state {
                let why: Vec<String> = why.iter().map(|w| w.by_page(o.entry.pages.len())).collect();
                told(page, "Look at this on the page", &why);
            }
        }
        How::Deleted => page.append(&label(
            "It was kept before, and is not there any more.",
            &[],
        )),
        How::There(_) => page.append(&label("It is there, as it is here.", &[])),
        How::Left => page.append(&label("You left it out.", &[])),
        _ => {}
    }
    does(w, s, o, page, changes.as_ref());
    let beside = w.win.width() >= BESIDE;
    let both = gtk::Box::builder()
        .orientation(match beside {
            true => gtk::Orientation::Horizontal,
            false => gtk::Orientation::Vertical,
        })
        .spacing(14)
        .homogeneous(beside)
        .build();
    page.append(&both);
    // the page of the first thing that is to be looked at
    let first = match &o.entry.state {
        State::Look(why) => why
            .iter()
            .find_map(|w| o.entry.pages.iter().position(|p| p.0 == w.page)),
        _ => None,
    };
    let first = changes
        .flatten()
        .and_then(|c| c.all.first()?.page)
        .or(first);
    both.append(&pages(s, o, first.unwrap_or(0)));
    let look = {
        let goals = goals(w);
        let to = o.entry.app.as_ref().and_then(|a| goals.get(&a.doc.name));
        let places = w.places.borrow();
        let place = to.and_then(|g| places.iter().find(|p| Some(&p.id) == g.space.as_ref()));
        place.and_then(|p| w.way.picked(p)).map(str::to_owned)
    };
    let Some(session) = s.trial(&o.entry.key, look, &o.entry.name) else {
        return;
    };
    let (scroll, trial) = Trial::new(session);
    scroll.set_height_request(620);
    scroll.set_hexpand(true);
    both.append(&scroll);
    for n in 0..o.entry.pages.len() {
        let (read, me) = (s.pages(&o.entry.key), Rc::downgrade(&trial));
        glib::spawn_future_local(async move {
            let read = move || paint::texture(&read(n).ok()?, paint::SCREEN);
            if let (Ok(Some(t)), Some(me)) = (gio::spawn_blocking(read).await, me.upgrade()) {
                me.picture(format!("page:{}", n + 1), t);
            }
        });
    }
    w.foldering.held.replace(Some(trial));
}

/// What can be done with it.
fn does(w: &Rc<Apps>, s: &Shelf, o: &One, page: &gtk::Box, changes: Option<&Option<Changes>>) {
    let b = Buttons::on(page);
    let key = o.entry.key.clone();
    let to = o.entry.app.as_ref();
    let to = to.and_then(|a| goals(w).remove(&a.doc.name));
    let to = to.map_or(String::new(), |g| g.name);
    let kept = |words: &str, class: &[&str]| {
        let key = key.clone();
        b.add(w, words, class, move |w| keep(w, vec![key.clone()]));
    };
    let left = |words: &str| {
        let key = key.clone();
        b.add(w, words, &[], move |w| {
            let done = w
                .foldering
                .shelf
                .borrow_mut()
                .as_mut()
                .map(|s| s.leave(&key));
            if let Some(Err(why)) = done {
                say(w, &why);
            }
            gone_on(w, &key);
        });
    };
    if !s.known() {
        return;
    }
    match &o.how {
        How::Ready | How::Look(_) => {
            kept(&format!("Keep it in {to}"), &["suggested-action"]);
            left("Leave it out");
        }
        How::Deleted => {
            kept(&format!("Keep it in {to} again"), &[]);
            left("Leave it out");
        }
        How::Left => {
            let key = key.clone();
            b.add(w, "Take it after all", &[], move |w| {
                let mut s = w.foldering.shelf.borrow_mut();
                let done = s.as_mut().map(|s| s.take_back(&key));
                drop(s);
                if let Some(Err(why)) = done {
                    say(w, &why);
                }
                fill(w);
            });
        }
        How::Better(_) => {
            let Some(c) = changes else { return };
            if let Some(c) = c.as_ref().filter(|c| !c.all.is_empty()) {
                let (key, seen) = (key.clone(), c.clone());
                let words = match c.all.len() {
                    1 => "Change this one".to_owned(),
                    n => format!("Change these {n}"),
                };
                b.add(w, &words, &["suggested-action"], move |w| {
                    if let Some(s) = w.foldering.shelf.borrow().as_ref() {
                        s.change(&w.way, &key, seen.clone(), tell(w));
                    }
                });
            }
            left("Leave the old one as it is");
            kept("Keep both", &[]);
        }
        How::There(_) | How::Not(_) => {}
    }
}

/// What an improved one would change, each with what it was.
fn better(o: &One, page: &gtk::Box, changes: Option<&Option<Changes>>) {
    let on = part(page, "It was read again since you kept it");
    let Some(c) = changes else {
        on.append(&label("Comparing the two", &["dim-label"]));
        return;
    };
    let Some(c) = c else {
        on.append(&label("The two are too different for only some words to be changed. You can keep the new one beside the old one. Your ticks and notes stay with the old one.", &[]));
        return;
    };
    if c.all.is_empty() {
        on.append(&label(
            "Nothing in the old one would be other than it is.",
            &[],
        ));
    }
    let written = |v: &Option<Value>| match v {
        Some(Value::Text(t)) => t.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => "nothing".into(),
    };
    for Change {
        of, was, now, page, ..
    } in &c.all
    {
        let at = page.and_then(|n| o.entry.pages.get(n));
        let at = at.map_or(String::new(), |_| {
            format!(", page {}", page.unwrap_or(0) + 1)
        });
        on.append(&label(&format!("{of}{at}"), &["caption-heading"]));
        on.append(&label(&format!("Now: {}", written(was)), &["dim-label"]));
        on.append(&label(&format!("New: {}", written(now)), &[]));
    }
    let own = match c.own {
        0 => String::new(),
        1 => " One place you changed yourself stays as you have it.".into(),
        n => format!(" {n} places you changed yourself stay as you have them."),
    };
    let words = format!("Your ticks, your place and your notes stay.{own}");
    on.append(&label(&words, &["dim-label"]));
}

/// Its pages, one at a time, and larger where the print is small.
fn pages(s: &Shelf, o: &One, first: usize) -> gtk::Box {
    let all = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let many = o.entry.pages.len();
    if many == 0 {
        all.append(&label(
            "It does not say which page it is from.",
            &["dim-label"],
        ));
        return all;
    }
    let read = s.pages(&o.entry.key);
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Contain)
        .hexpand(true)
        .build();
    let scroll = gtk::ScrolledWindow::builder()
        .child(&picture)
        .height_request(560)
        .vexpand(true)
        .build();
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    line.set_halign(gtk::Align::Center);
    let button = |icon: &str, words: &str| {
        gtk::Button::builder()
            .icon_name(icon)
            .tooltip_text(words)
            .css_classes(["flat"])
            .build()
    };
    let before = button("go-previous-symbolic", "The page before");
    let after = button("go-next-symbolic", "The next page");
    let less = button("zoom-out-symbolic", "Smaller");
    let more = button("zoom-in-symbolic", "Larger");
    let which = label("", &[]);
    for x in [
        before.upcast_ref::<gtk::Widget>(),
        which.upcast_ref(),
        after.upcast_ref(),
    ] {
        line.append(x);
        x.set_visible(many > 1);
    }
    line.append(&less);
    line.append(&more);
    all.append(&line);
    all.append(&scroll);
    let at = Rc::new(Cell::new(first.min(many - 1)));
    let turn = {
        let (at, picture, which) = (at.clone(), picture.clone(), which.clone());
        let (before, after) = (before.clone(), after.clone());
        Rc::new(move |by: isize| {
            let n = at.get().saturating_add_signed(by).min(many - 1);
            at.set(n);
            which.set_label(&format!("Page {} of {many}", n + 1));
            picture.set_alternative_text(Some(&format!("Page {}", n + 1)));
            before.set_sensitive(n > 0);
            after.set_sensitive(n + 1 < many);
            let (read, picture, at) = (read.clone(), picture.clone(), at.clone());
            glib::spawn_future_local(async move {
                let read = move || paint::texture(&read(n).ok()?, LONG);
                if let Ok(Some(t)) = gio::spawn_blocking(read).await {
                    if at.get() == n {
                        picture.set_paintable(Some(&t));
                    }
                }
            });
        })
    };
    turn(0);
    for (b, by) in [(&before, -1), (&after, 1)] {
        let turn = turn.clone();
        b.connect_clicked(move |_| turn(by));
    }
    let large = Rc::new(Cell::new(1.0f64));
    less.set_sensitive(false);
    for (b, by) in [(&less, 1.0 / 1.4), (&more, 1.4)] {
        let (large, picture, scroll) = (large.clone(), picture.clone(), scroll.clone());
        let (less, more) = (less.clone(), more.clone());
        b.connect_clicked(move |_| {
            let to = (large.get() * by).clamp(1.0, 4.0);
            large.set(to);
            let (width, height) = match to > 1.01 {
                true => (scroll.width() as f64 * to, scroll.height() as f64 * to),
                false => (-1.0, -1.0),
            };
            picture.set_size_request(width as i32, height as i32);
            less.set_sensitive(to > 1.01);
            more.set_sensitive(to < 3.99);
        });
    }
    all
}
