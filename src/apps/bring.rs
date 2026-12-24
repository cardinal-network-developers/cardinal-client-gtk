//! Pages into a space with the help of an AI the person has
//! (`basics/import.md`): the pages, a text to copy, and its answer. How far it
//! has come is kept in files (`opens::Desk`), so nothing is lost by closing
//! this, or the window, on the way.

use super::boxes::{sizes, Bx, Stage};
use super::{paint, row, small, style, Apps};
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use look::{Id, Room, Session, Tap};
use opens::{Desk, Do, Goal, News};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const TITLE: &str = "Bring in from a PDF or photos";
const COPIED: &str =
    "Copied. Give it to the AI with your pages, and come back here with its answer.";
/// The longer side of a page: small print is read when it is made larger.
const LONG: i32 = 2400;
/// The longest answer in a file, and the largest archive.
const MOST_FILE: u64 = 64 * 1024 * 1024;

#[derive(Default)]
pub struct Bringing {
    desk: RefCell<Option<Desk>>,
    looked: Cell<bool>,
    /// So much of it is in its space, of so much.
    done: Cell<Option<(usize, usize)>>,
    making: Cell<bool>,
    /// What just came, to open once it is seen there.
    then: RefCell<Option<Id>>,
    /// What it is shown on, while it is.
    on: RefCell<Option<(adw::Dialog, gtk::Box, adw::ToastOverlay)>>,
}

pub(super) fn now() -> i64 {
    glib::real_time() / 1000
}

fn dir() -> PathBuf {
    glib::user_data_dir().join(crate::DIR).join("import")
}

/// The one that is under way, if one is: found in its files the first time.
fn with<T>(w: &Apps, f: impl FnOnce(&mut Desk) -> T) -> Option<T> {
    let b = &w.bringing;
    if !b.looked.replace(true) {
        b.desk.replace(Desk::left(&dir(), &w.way.apps, now()));
    }
    b.desk.borrow_mut().as_mut().map(f)
}

/// Does something to it, says what went wrong, and shows how it stands.
fn does(w: &Rc<Apps>, f: impl FnOnce(&mut Desk) -> opens::Res<()>) {
    if let Some(Err(why)) = with(w, f) {
        say(w, &why);
    }
    fill(w);
}

fn say(w: &Apps, words: &str) {
    match w.bringing.on.borrow().as_ref() {
        Some((_, _, over)) => over.add_toast(w.words(words, adw::ToastPriority::High)),
        None => w.say(words),
    }
}

/// Begins one for the space that is open.
pub fn begin(w: &Rc<Apps>) {
    let place = w.open.borrow().clone();
    let Some((p, app)) = place.and_then(|p| Some((p.clone(), p.app?))) else {
        return;
    };
    // the one under way is of the same, and is gone on with
    if with(w, |d| d.fits(&p)) != Some(true) {
        let goal = Goal {
            space: Some(p.id),
            new: false,
            name: p.name,
        };
        match Desk::begin(&dir(), app, goal) {
            Ok(d) => drop(w.bringing.desk.replace(Some(d))),
            Err(why) => return w.say(&why),
        }
    }
    show(w);
}

/// A line for the one that is under way, on the page of them all.
pub fn waits(w: &Rc<Apps>) -> Option<adw::ActionRow> {
    let places = w.places.borrow().clone();
    let (app, name) = with(w, |d| (d.app.clone(), d.settle(&places).name))?;
    let r = row(
        Some(&app),
        &format!("Pages for {name}"),
        "They are not in it yet. Go on with it here.",
    );
    r.set_widget_name("import");
    let me = Rc::downgrade(w);
    r.connect_activated(move |_| {
        if let Some(me) = me.upgrade() {
            show(&me);
        }
    });
    Some(r)
}

// ---- What it is shown on ----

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
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&over));
    let d = adw::Dialog::builder()
        .title(TITLE)
        .content_width(640)
        .content_height(760)
        .child(&view)
        .build();
    let me = Rc::downgrade(w);
    d.connect_closed(move |_| {
        if let Some(me) = me.upgrade() {
            me.bringing.on.replace(None);
            // it stands on the page of them all, or no longer does
            if !me.is_open() {
                me.choose();
            }
        }
    });
    // files dropped on it are pages
    let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    let me = Rc::downgrade(w);
    drop.connect_drop(move |_, v, _, _| {
        let (Some(me), Ok(all)) = (me.upgrade(), v.get::<gdk::FileList>()) else {
            return false;
        };
        add(&me, all.files().iter().filter_map(|f| f.path()).collect());
        true
    });
    view.add_controller(drop);
    w.bringing.on.replace(Some((d.clone(), page, over)));
    fill(w);
    w.present(&d);
}

pub(super) fn label(words: &str, class: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(words)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .css_classes(class.to_vec())
        .build()
}

pub(super) fn part(on: &gtk::Box, title: &str) -> gtk::Box {
    let b = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .css_classes(["card"])
        .build();
    let inside = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .margin_top(14)
        .margin_bottom(14)
        .margin_start(16)
        .margin_end(16)
        .build();
    inside.append(&label(title, &["heading"]));
    b.append(&inside);
    on.append(&b);
    inside
}

/// Buttons, on more lines where there is no room.
pub(super) struct Buttons(gtk::Box);

impl Buttons {
    pub(super) fn on(b: &gtk::Box) -> Buttons {
        let row = super::wrap::chips();
        b.append(&row);
        Buttons(row)
    }

    pub(super) fn add(
        &self,
        w: &Rc<Apps>,
        words: &str,
        class: &[&str],
        does: impl Fn(&Rc<Apps>) + 'static,
    ) {
        let b = gtk::Button::builder()
            .label(words)
            .css_classes(class.to_vec())
            .build();
        let me = Rc::downgrade(w);
        b.connect_clicked(move |_| {
            if let Some(me) = me.upgrade() {
                does(&me);
            }
        });
        self.0.append(&b);
    }
}

/// How it stands, all of it anew.
fn fill(w: &Rc<Apps>) {
    let Some((_, page, _)) = w.bringing.on.borrow().clone() else {
        return;
    };
    super::clear(&page);
    let places = w.places.borrow().clone();
    let done = w.bringing.done.get();
    let filled = with(w, |d| {
        let to = d.settle(&places);
        if let Some((at, of)) = done {
            page.append(&label(&format!("Putting it in {}", to.name), &["heading"]));
            let bar = gtk::ProgressBar::new();
            bar.set_fraction(at as f64 / of.max(1) as f64);
            page.append(&bar);
            return;
        }
        if d.half {
            let words = format!(
                "Cardinal was stopped while this was being put in {}. Look there first: some of it may be there already.",
                to.name
            );
            page.append(&label(&words, &["error"]));
        }
        came(w, d, &page, &to);
        let steps = d.came.is_none() && d.wrong.is_none();
        let titled = |n: u32, words: &str| match steps {
            true => format!("{n}. {words}"),
            false => words.to_owned(),
        };
        pages(w, d, &part(&page, &titled(1, "Your pages")));
        question(w, d, &part(&page, &titled(2, "Ask any AI you use")));
        let more = d.came.as_ref().is_some_and(|c| c.answer.go_on.is_some());
        let title = match (more, steps) {
            (true, _) => "The rest of the answer".to_owned(),
            (_, true) => titled(3, "Bring its answer here"),
            _ => "Another answer".to_owned(),
        };
        answer(w, &part(&page, &title), more);
        let stop = gtk::Button::builder()
            .label("Stop, and keep none of it")
            .css_classes(["flat"])
            .halign(gtk::Align::Center)
            .build();
        let me = Rc::downgrade(w);
        stop.connect_clicked(move |_| {
            if let Some(me) = me.upgrade() {
                over(&me);
            }
        });
        page.append(&stop);
    });
    if filled.is_none() {
        close(w);
    }
}

fn close(w: &Apps) {
    let on = w.bringing.on.borrow().clone();
    if let Some((d, ..)) = on {
        d.force_close();
    }
}

fn over(w: &Rc<Apps>) {
    if let Some(d) = w.bringing.desk.take() {
        d.done();
    }
    close(w);
}

// ---- The pages ----

fn pages(w: &Rc<Apps>, d: &Desk, on: &gtk::Box) {
    if d.pages == 0 {
        on.append(&label("A PDF, or photos of the pages, in their order. They stay with what comes of them, so that each row can be checked on its page.", &["dim-label"]));
    } else {
        let all = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        for n in 1..=d.pages {
            let p = gtk::Picture::builder()
                .alternative_text(format!("Page {n}"))
                .height_request(120)
                .width_request(84)
                .content_fit(gtk::ContentFit::Contain)
                .build();
            all.append(&p);
            let at = d.page(n);
            glib::spawn_future_local(async move {
                let read = move || paint::texture(&std::fs::read(at).ok()?, 360);
                if let Ok(Some(t)) = gio::spawn_blocking(read).await {
                    p.set_paintable(Some(&t));
                }
            });
        }
        let row = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Never)
            .child(&all)
            .build();
        on.append(&row);
        let many = if d.pages == 1 {
            "1 page".into()
        } else {
            format!("{} pages", d.pages)
        };
        on.append(&label(&many, &[]));
    }
    if w.bringing.making.get() {
        on.append(&label("Getting them ready", &["dim-label"]));
        return;
    }
    let b = Buttons::on(on);
    let words = if d.pages == 0 {
        "Choose a PDF or photos…"
    } else {
        "More pages…"
    };
    b.add(w, words, &[], |w| {
        let filter = gtk::FileFilter::new();
        filter.add_mime_type("application/pdf");
        filter.add_mime_type("image/*");
        let d = gtk::FileDialog::builder()
            .title("Choose a PDF or photos")
            .default_filter(&filter)
            .build();
        let me = w.clone();
        d.open_multiple(Some(&w.win), gio::Cancellable::NONE, move |r| {
            let Ok(all) = r else { return };
            let files = all.iter::<gio::File>().flatten();
            add(&me, files.filter_map(|f| f.path()).collect());
        });
    });
    if d.pages > 0 {
        b.add(w, "Take these away", &["flat"], |w| {
            does(w, |d| {
                d.no_pages();
                Ok(())
            })
        });
    }
}

/// Pages out of files, each made a picture of its own: upright, and with
/// nothing in it that a camera wrote.
fn add(w: &Rc<Apps>, files: Vec<PathBuf>) {
    let Some(had) = with(w, |d| d.pages) else {
        return;
    };
    if files.is_empty() || w.bringing.making.replace(true) {
        return;
    }
    fill(w);
    let me = w.clone();
    glib::spawn_future_local(async move {
        let most = opens::MOST_PAGES - had;
        let made = gio::spawn_blocking(move || made(&files, most)).await;
        me.bringing.making.set(false);
        let (all, why) = made.unwrap_or_else(|_| (Vec::new(), Some("They cannot be read.".into())));
        does(&me, |d| all.iter().try_for_each(|p| d.add_page(p)));
        if let Some(why) = why {
            say(&me, &why);
        }
        if let Some(p) = all.first().and_then(|p| p.parent()) {
            let _ = std::fs::remove_dir_all(p);
        }
    });
}

/// Those that could be made, and why the rest could not.
fn made(files: &[PathBuf], most: usize) -> (Vec<PathBuf>, Option<String>) {
    let dir = dir().with_file_name(format!("pages-{}", now()));
    let mut all = Vec::new();
    let mut each = || -> opens::Res<()> {
        for (i, f) in files.iter().enumerate() {
            let name = f
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let read = |e: std::io::Error| format!("{name} cannot be read: {e}");
            let part = dir.join(format!("part-{i}"));
            std::fs::create_dir_all(&part).map_err(read)?;
            let mut from = std::fs::File::open(f).map_err(read)?;
            let mut head = [0; 1024];
            let n = std::io::Read::read(&mut from, &mut head).map_err(read)?;
            let pages = if opens::pdf::is_pdf(&head[..n]) {
                opens::pdf::pages(f, &part, most - all.len())?
            } else {
                let to = part.join("page.jpg");
                anew(f, &to).ok_or(format!(
                    "{name} is neither a PDF nor a picture this computer can open."
                ))?;
                vec![to]
            };
            for p in pages {
                if all.len() == most {
                    return Err("That is more than can be brought in at once. The first pages are there, and the rest is not.".into());
                }
                let to = dir.join(format!("{}.jpg", all.len()));
                std::fs::rename(p, &to).map_err(read)?;
                all.push(to);
            }
        }
        Ok(())
    };
    let why = each().err();
    (all, why)
}

fn anew(from: &Path, to: &Path) -> Option<()> {
    let b = jpeg(&std::fs::read(from).ok()?, LONG)?;
    std::fs::write(to, b).ok()
}

/// A picture made anew, no longer than that on either side.
pub(super) fn jpeg(b: &[u8], long: i32) -> Option<Vec<u8>> {
    let p = paint::pixbuf(b, long)?;
    let (w, h) = (p.width(), p.height());
    // paper, where there is nothing
    let p = if p.has_alpha() {
        let near = gtk::gdk_pixbuf::InterpType::Nearest;
        p.composite_color_simple(w, h, near, 255, 8, 0xffffff, 0xffffff)?
    } else {
        p
    };
    p.save_to_bufferv("jpeg", &[("quality", "82")]).ok()
}

// ---- The text to give an AI ----

pub(super) fn copy(w: &Apps, text: &str) {
    WidgetExt::display(&w.win).clipboard().set_text(text);
}

fn question(w: &Rc<Apps>, d: &Desk, on: &gtk::Box) {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    let note = adw::EntryRow::builder()
        .title("What should it know? Such as the size you make")
        .text(&d.note)
        .build();
    let me = Rc::downgrade(w);
    note.connect_changed(move |n| {
        if let Some(me) = me.upgrade() {
            // it stays as it is, with the hand in it
            if let Some(Err(why)) = with(&me, |d| d.say(&n.text())) {
                say(&me, &why);
            }
        }
    });
    list.append(&note);
    on.append(&list);
    on.append(&label("Copy the text, and give it to the AI together with your pages. What you give it goes to whoever makes that AI. Cardinal sends nothing.", &["dim-label"]));
    Buttons::on(on).add(w, "Copy the text", &["suggested-action"], |w| {
        if let Some(q) = with(w, |d| d.question()) {
            copy(w, &q);
            say(w, COPIED);
        }
    });
}

// ---- Its answer ----

fn answer(w: &Rc<Apps>, on: &gtk::Box, more: bool) {
    on.append(&label(
        "Copy the AI's whole answer, and then come back.",
        &["dim-label"],
    ));
    let b = Buttons::on(on);
    let words = if more {
        "Paste the rest"
    } else {
        "Paste the answer"
    };
    b.add(w, words, &["suggested-action"], |w| {
        let me = w.clone();
        let clip = WidgetExt::display(&w.win).clipboard();
        glib::spawn_future_local(async move {
            match clip.read_text_future().await {
                Ok(Some(t)) if !t.trim().is_empty() => does(&me, |d| d.given(&t, now())),
                _ => say(&me, "Nothing is copied yet."),
            }
        });
    });
    b.add(w, "Open a file it made…", &[], |w| {
        let d = gtk::FileDialog::builder().title("What the AI made").build();
        let me = w.clone();
        d.open(Some(&w.win), gio::Cancellable::NONE, move |r| {
            if let Some(path) = r.ok().and_then(|f| f.path()) {
                file(&me, path);
            }
        });
    });
}

fn file(w: &Rc<Apps>, path: PathBuf) {
    let size = std::fs::metadata(&path).map(|m| m.len());
    if size.as_ref().is_ok_and(|n| *n > MOST_FILE) {
        return say(w, "That is larger than any answer is.");
    }
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(why) => return say(w, &format!("It cannot be read: {why}")),
    };
    does(w, |d| {
        if !opens::is_zip(&bytes) {
            return d.given(&String::from_utf8_lossy(&bytes), now());
        }
        for p in d.package(&bytes, now())? {
            // what cannot be made anew is not kept
            if anew(&p, &p).is_none() {
                let _ = std::fs::remove_file(p);
            }
        }
        d.settled(now());
        Ok(())
    });
}

/// Something for the AI, to copy.
fn tell(w: &Rc<Apps>, on: &gtk::Box, why: &str, text: &str) {
    on.append(&label(why, &[]));
    let words = label(text, &["dim-label", "caption"]);
    words.set_selectable(true);
    words.set_can_focus(false);
    on.append(&words);
    let text = text.to_owned();
    Buttons::on(on).add(w, "Copy this", &[], move |w| {
        copy(w, &text);
        say(
            w,
            "Copied. Paste it to the AI, and bring what it answers here.",
        );
    });
}

pub(super) fn told(on: &gtk::Box, what: &str, all: &[String]) {
    if all.is_empty() {
        return;
    }
    const SOME: usize = 6;
    on.append(&label(what, &["caption-heading"]));
    let first = if all.len() > SOME + 1 {
        SOME
    } else {
        all.len()
    };
    for l in &all[..first] {
        on.append(&label(l, &[]));
    }
    if first < all.len() {
        let more = gtk::Expander::new(Some(&format!("And {} more", all.len() - first)));
        let rest = gtk::Box::new(gtk::Orientation::Vertical, 6);
        for l in &all[first..] {
            rest.append(&label(l, &[]));
        }
        more.set_child(Some(&rest));
        on.append(&more);
    }
}

/// What came of the answer, to be read before any of it is kept.
fn came(w: &Rc<Apps>, d: &Desk, page: &gtk::Box, to: &Goal) {
    if let Some(e) = &d.wrong {
        let on = part(page, "That cannot be used yet");
        on.append(&label(&e.why, &[]));
        if !e.mend.is_empty() {
            let why = "You can have the AI put it right: paste this to it.";
            tell(w, &on, why, &e.mend);
        }
    }
    let Some(c) = &d.came else { return };
    let title = match c.answer.go_on {
        None => "This is what came",
        Some(_) => "The answer stops before its end",
    };
    let on = part(page, title);
    for l in c.answer.summary(&c.laid) {
        on.append(&label(&l, &["heading"]));
    }
    if let Some(go_on) = &c.answer.go_on {
        let why = "What there is so far is kept. To have the rest, paste this to the AI.";
        tell(w, &on, why, go_on);
    }
    told(&on, "What repeats", &c.answer.repeats());
    told(&on, "The AI is not sure of this", &c.answer.unsure);
    told(&on, "Look at this on the page", &c.answer.odd);
    told(&on, "Not taken in", &c.answer.passed_over);
    told(&on, "Missing", &c.laid.missing);
    if c.answer.go_on.is_some() {
        return;
    }
    if let Some(again) = c.answer.look_again() {
        let more = gtk::Expander::new(Some("Have the AI look again"));
        let inside = gtk::Box::new(gtk::Orientation::Vertical, 10);
        tell(w, &inside, "Paste this to it.", &again);
        more.set_child(Some(&inside));
        on.append(&more);
    }
    // where it goes, where there is more than one place for it
    let places = w.places.borrow().clone();
    let fits: Vec<_> = places.iter().filter(|p| d.fits(p)).cloned().collect();
    if !fits.is_empty() {
        let mut names: Vec<String> = fits.iter().map(|p| p.name.clone()).collect();
        let new = fresh(&d.app.doc.name, &names);
        names.push("A new one".into());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let pick = gtk::DropDown::from_strings(&names);
        let at = fits.iter().position(|p| Some(&p.id) == to.space.as_ref());
        pick.set_selected(at.unwrap_or(fits.len()) as u32);
        let me = Rc::downgrade(w);
        pick.connect_selected_notify(move |p| {
            let Some(me) = me.upgrade() else { return };
            let to = fits.get(p.selected() as usize);
            let goal = Goal {
                new: to.is_none(),
                space: to.map(|p| p.id.clone()),
                name: to.map_or(&new, |p| &p.name).clone(),
            };
            // not from under the hand of the list that is open
            glib::idle_add_local_once(move || does(&me, |d| d.aim(goal)));
        });
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        line.append(&label("It goes into", &[]));
        pick.update_property(&[gtk::accessible::Property::Label("It goes into")]);
        line.append(&pick);
        on.append(&line);
    }
    let b = Buttons::on(&on);
    b.add(
        w,
        &format!("Keep it in {}", to.name),
        &["suggested-action"],
        keep,
    );
    b.add(w, "See how it looks", &[], try_on);
}

/// A name none of them has yet.
pub(super) fn fresh(name: &str, there: &[String]) -> String {
    let named = |n: u32| match n {
        1 => name.to_owned(),
        n => format!("{name} {n}"),
    };
    (1..)
        .map(named)
        .find(|n| !there.contains(n))
        .unwrap_or_default()
}

fn keep(w: &Rc<Apps>) {
    if w.bringing.done.get().is_some() {
        return;
    }
    let places = w.places.borrow().clone();
    let way = w.way.clone();
    does(w, |d| {
        d.aim(d.settle(&places))?;
        d.put(&way);
        w.bringing.done.set(Some((0, 0)));
        Ok(())
    });
}

/// What the service said of it on its way in.
pub fn heard(w: &Rc<Apps>, n: News) {
    match n {
        News::Bringing(done, many) => {
            w.bringing.done.set(Some((done, many)));
            fill(w);
        }
        News::NotBrought(why) => {
            w.bringing.done.set(None);
            fill(w);
            say(w, &why);
        }
        News::Brought { space, top } => {
            w.bringing.done.set(None);
            let one = Some(top).filter(|t| t.len() == 1).and_then(|mut t| t.pop());
            w.bringing.then.replace(one);
            let name = with(w, |d| d.goal.name.clone()).unwrap_or_default();
            over(w);
            w.go_to(&space, "It opens here in a moment.");
            w.ask(Do::Spaces);
            w.say(&format!("It is in {name}."));
            seen(w);
        }
        _ => {}
    }
}

/// Opens what was just brought in, once it is there.
pub fn seen(w: &Rc<Apps>) {
    let then = w.bringing.then.borrow().clone();
    let Some(id) = then else { return };
    if w.with(|s| s.thing(&id).is_some()) == Some(true) {
        w.bringing.then.replace(None);
        w.go(Some(id));
    }
}

// ---- How it will look ----

/// It on the screen as it will be there, and nothing done to it.
fn try_on(w: &Rc<Apps>) {
    let places = w.places.borrow().clone();
    let id = w.open.borrow().as_ref().map(|p| p.id.clone());
    let made = with(w, |d| {
        let to = d.settle(&places);
        let place = places.iter().find(|p| Some(&p.id) == to.space.as_ref());
        // in the look it has there
        let look = match to.space.is_some() && to.space == id {
            true => w.with(|s| s.wears().to_owned()),
            false => place.and_then(|p| w.way.picked(p)).map(str::to_owned),
        };
        let files: Vec<_> = (1..=d.pages)
            .map(|n| (format!("page:{n}"), d.page(n)))
            .collect();
        Some((d.trial(look)?, files, to.name))
    });
    let Some((session, files, name)) = made.flatten() else {
        return;
    };
    let (scroll, trial) = Trial::new(session);
    for (file, at) in files {
        let me = Rc::downgrade(&trial);
        glib::spawn_future_local(async move {
            let read = move || paint::texture(&std::fs::read(at).ok()?, paint::SCREEN);
            if let (Ok(Some(t)), Some(me)) = (gio::spawn_blocking(read).await, me.upgrade()) {
                me.picture(file, t);
            }
        });
    }
    let foot = gtk::Box::builder()
        .spacing(12)
        .halign(gtk::Align::Center)
        .margin_top(10)
        .margin_bottom(10)
        .build();
    foot.append(&label("It is not kept yet.", &["dim-label"]));
    let back = gtk::Button::builder().label("Back").build();
    foot.append(&back);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&scroll));
    view.add_bottom_bar(&foot);
    let d = small("So it will look", &gtk::Box::default());
    d.set_child(Some(&view));
    d.set_content_width(1000);
    d.set_content_height(900);
    let go = gtk::Button::builder()
        .label(format!("Keep it in {name}"))
        .css_classes(["suggested-action"])
        .build();
    foot.append(&go);
    let (me, over) = (Rc::downgrade(w), d.downgrade());
    go.connect_clicked(move |_| {
        if let (Some(me), Some(d)) = (me.upgrade(), over.upgrade()) {
            d.close();
            keep(&me);
        }
    });
    let (t, over) = (trial.clone(), d.downgrade());
    back.connect_clicked(move |_| {
        if !t.back() {
            if let Some(d) = over.upgrade() {
                d.close();
            }
        }
    });
    // it goes with what it is shown on
    let held = RefCell::new(Some(trial));
    d.connect_closed(move |_| drop(held.take()));
    d.present(Some(&w.win));
}

/// Something drawn as it will look, and nothing can be done to it.
pub(super) struct Trial {
    session: RefCell<Session>,
    first: Option<Id>,
    stage: Rc<Stage>,
    holder: gtk::Box,
    scroll: gtk::ScrolledWindow,
    css: style::Sheet,
    root: RefCell<Option<Bx>>,
}

impl Trial {
    /// It, and what it is drawn on: as long as that is there, it is to be held.
    pub(super) fn new(session: Session) -> (gtk::ScrolledWindow, Rc<Trial>) {
        let holder = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&holder)
            .css_classes(["look-paper"])
            .build();
        let trial = Rc::new(Trial {
            first: session.view.opened.clone(),
            session: RefCell::new(session),
            stage: Default::default(),
            holder,
            scroll: scroll.clone(),
            css: style::Sheet::new(),
            root: Default::default(),
        });
        let click = gtk::GestureClick::new();
        let t = Rc::downgrade(&trial);
        click.connect_released(move |_, _, x, y| {
            if let Some(t) = t.upgrade() {
                t.tap(x, y);
            }
        });
        scroll.add_controller(click);
        let t = Rc::downgrade(&trial);
        scroll.hadjustment().connect_page_size_notify(move |_| {
            let t = t.clone();
            glib::idle_add_local_once(move || {
                if let Some(t) = t.upgrade() {
                    t.draw();
                }
            });
        });
        (scroll, trial)
    }

    pub(super) fn picture(&self, file: Id, t: gdk::Texture) {
        self.stage.pictures.borrow_mut().insert(file, t);
        self.holder.queue_draw();
        self.draw();
    }

    fn draw(&self) {
        let (width, height) = (self.scroll.width(), self.scroll.height());
        if width <= 0 {
            return;
        }
        let words = self.holder.pango_context();
        let mut s = self.session.borrow_mut();
        s.view.dark = adw::StyleManager::default().is_dark();
        super::clock::set(&mut s.view);
        let room = Room {
            width,
            height,
            bar: 0,
        };
        s.draw(room, &mut |all| sizes(&words, all));
        let Some(screen) = &s.screen else { return };
        self.css.set(style::css(screen));
        self.stage.focus.set(screen.theme.accent);
        self.stage.paper.set(screen.paper);
        let tree = screen.root.clone();
        drop(s);
        let old = self.root.borrow().clone();
        match old.filter(|r| r.node().key == tree.key) {
            Some(r) => r.show(tree),
            None => {
                super::clear(&self.holder);
                let r = Bx::new(tree, &self.stage);
                self.holder.append(&r);
                self.root.replace(Some(r));
            }
        }
    }

    fn turn(&self, to: Option<Id>) {
        self.session.borrow_mut().view.opened = to;
        self.scroll.vadjustment().set_value(0.0);
        self.draw();
    }

    /// Back in it, or not where it began.
    fn back(&self) -> bool {
        let (now, up) = {
            let s = self.session.borrow();
            (s.view.opened.clone(), s.up())
        };
        if now == self.first {
            return false;
        }
        self.turn(up);
        true
    }

    fn tap(&self, x: f64, y: f64) {
        let found = self.scroll.pick(x, y, gtk::PickFlags::DEFAULT);
        let found = found.and_then(|f| match f.downcast::<Bx>() {
            Ok(b) => Some(b),
            Err(f) => f.ancestor(Bx::static_type()).and_downcast(),
        });
        let tap = found
            .and_then(|b| b.up(|n| n.tap.is_some()))
            .and_then(|b| b.node().tap.clone());
        match tap {
            Some(Tap::Open { thing }) => self.turn(Some(thing)),
            Some(tap @ (Tap::Fold { .. } | Tap::Pick { .. })) => {
                self.session.borrow_mut().tap(&tap);
                self.draw();
            }
            _ => {}
        }
    }
}
