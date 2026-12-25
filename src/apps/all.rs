//! The pages the spaces of applications are opened from (D384, D386): of
//! every application with at most a few of its spaces, the same of what is
//! shared with somebody, and of one application with all of them. Which
//! spaces stand where is `cardinal-opens`' to say.

use super::{boxed, bring, folder, icon, Apps, From};
use adw::prelude::*;
use gtk::accessible::{Property, State};
use gtk::{gio, glib};
use opens::{Entry, Listed, Page, Place, Shown, PROGRAMS};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Somebody whose page is on show, and where Back leads to from it.
pub struct Whom {
    /// Their identity, or the start of it.
    pub who: String,
    pub from: From,
}

/// What stands on an application's own page.
enum Item {
    Head(Entry),
    Place(Place),
    Words(String),
    /// Closes the box the others are in.
    Foot,
}

pub struct Pages {
    page: RefCell<Page>,
    pub whom: RefCell<Option<Whom>>,
    /// The application whose own page is on show, by its key.
    pub one: RefCell<Option<String>>,
    /// The page of them, and what it was drawn from.
    pub few: gtk::ScrolledWindow,
    holder: adw::Clamp,
    drawn: RefCell<Option<(Option<String>, Shown)>>,
    pub wait: gtk::ScrolledWindow,
    /// The page of one.
    pub own: gtk::Box,
    find: gtk::SearchEntry,
    finds: adw::Clamp,
    rows: gio::ListStore,
    list: gtk::ListView,
    entry: RefCell<Option<(Entry, Vec<Place>)>>,
}

fn scrolls() -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build()
}

fn column() -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(18)
        .margin_bottom(24)
        .margin_start(18)
        .margin_end(18)
        .build()
}

fn words(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .css_classes(classes.iter().map(|c| c.to_string()).collect::<Vec<_>>())
        .build()
}

fn goes_on() -> gtk::Image {
    gtk::Image::from_icon_name("go-next-symbolic")
}

/// What a row is called to a screen reader, where its title alone would not do.
fn called(r: &adw::ActionRow, words: &str) {
    let r = r.upcast_ref::<gtk::ListBoxRow>();
    r.reset_relation(gtk::AccessibleRelation::LabelledBy);
    r.update_property(&[Property::Label(words)]);
}

fn until(p: &Place) -> String {
    format!("“{}” opens here as soon as it arrives.", p.name)
}

impl Pages {
    pub fn new() -> Pages {
        let (few, wait) = (scrolls(), scrolls());
        let holder = adw::Clamp::builder().maximum_size(620).build();
        few.set_child(Some(&holder));
        let find = gtk::SearchEntry::builder()
            .placeholder_text("Look for a name")
            .margin_top(12)
            .margin_start(18)
            .margin_end(18)
            .build();
        let finds = adw::Clamp::builder()
            .maximum_size(620)
            .child(&find)
            .visible(false)
            .build();
        let rows = gio::ListStore::new::<glib::BoxedAnyObject>();
        let list = gtk::ListView::builder()
            .model(&gtk::NoSelection::new(Some(rows.clone())))
            .single_click_activate(true)
            .css_classes(["apps-all"])
            .build();
        let scroll = scrolls();
        let clamp = adw::ClampScrollable::builder()
            .maximum_size(620)
            .child(&list)
            .build();
        scroll.set_child(Some(&clamp));
        let own = gtk::Box::new(gtk::Orientation::Vertical, 0);
        own.append(&finds);
        own.append(&scroll);
        Pages {
            page: Default::default(),
            whom: Default::default(),
            one: Default::default(),
            few,
            holder,
            drawn: Default::default(),
            wait,
            own,
            find,
            finds,
            rows,
            list,
            entry: Default::default(),
        }
    }

    /// Of them all, wherever the person was.
    pub fn afresh(&self) {
        self.whom.replace(None);
        self.leave_one();
    }

    /// The page of one is closed: which it was.
    fn leave_one(&self) -> Option<String> {
        self.find.set_text("");
        self.entry.replace(None);
        self.rows.remove_all();
        self.one.take()
    }

    /// What the application whose page is on show is called.
    pub fn called(&self) -> Option<String> {
        self.entry.borrow().as_ref().map(|e| e.0.name.clone())
    }

    pub fn with_whom(&self) -> Option<String> {
        self.whom.borrow().as_ref().map(|w| w.from.name.clone())
    }
}

/// Before the window is seen: what the lists do.
pub fn begin(w: &Rc<Apps>) {
    let all = &w.all;
    let factory = gtk::SignalListItemFactory::new();
    let me = Rc::downgrade(w);
    factory.connect_bind(move |_, i| {
        let (Some(me), Some(i)) = (me.upgrade(), i.downcast_ref::<gtk::ListItem>()) else {
            return;
        };
        let Some(item) = i.item().and_downcast::<glib::BoxedAnyObject>() else {
            return;
        };
        let item = item.borrow::<Item>();
        let opens = matches!(*item, Item::Place(_));
        i.set_activatable(opens);
        i.set_focusable(opens);
        let (child, name, under): (gtk::Widget, String, String) = match &*item {
            Item::Head(e) => (me.head(e).upcast(), e.name.clone(), e.says.clone()),
            Item::Place(p) => (line(p).upcast(), p.name.clone(), p.whose()),
            Item::Words(t) => {
                let b = gtk::Box::builder().css_classes(["apps-line"]).build();
                b.append(&words(t, &["dim-label"]));
                (b.upcast(), t.clone(), String::new())
            }
            Item::Foot => {
                let b = gtk::Box::builder().css_classes(["apps-foot"]).build();
                (b.upcast(), String::new(), String::new())
            }
        };
        i.set_accessible_label(&name);
        i.set_accessible_description(&under);
        i.set_child(Some(&child));
    });
    factory.connect_unbind(|_, i| {
        if let Some(i) = i.downcast_ref::<gtk::ListItem>() {
            i.set_child(gtk::Widget::NONE);
        }
    });
    all.list.set_factory(Some(&factory));
    escapes(w, &all.few);
    escapes(w, &all.own);
    let me = Rc::downgrade(w);
    all.list.connect_activate(move |list, at| {
        let item = list.model().and_then(|m| m.item(at));
        let (Some(me), Some(item)) = (me.upgrade(), item.and_downcast::<glib::BoxedAnyObject>())
        else {
            return;
        };
        let place = match &*item.borrow::<Item>() {
            Item::Place(p) => p.clone(),
            _ => return,
        };
        me.opens(&place);
    });
    let me = Rc::downgrade(w);
    all.find.connect_search_changed(move |_| {
        if let Some(me) = me.upgrade() {
            me.fill();
        }
    });
    let me = Rc::downgrade(w);
    all.find.connect_stop_search(move |f| match me.upgrade() {
        Some(me) if f.text().is_empty() => me.up(),
        _ => f.set_text(""),
    });
}

/// Escape leads back from here too.
fn escapes(w: &Rc<Apps>, page: &impl IsA<gtk::Widget>) {
    let keys = gtk::EventControllerKey::new();
    let me = Rc::downgrade(w);
    keys.connect_key_pressed(move |_, key, _, _| match me.upgrade() {
        Some(me) if key == gtk::gdk::Key::Escape && me.goes_back() => {
            me.up();
            glib::Propagation::Stop
        }
        _ => glib::Propagation::Proceed,
    });
    page.add_controller(keys);
}

/// A space on its application's own page.
fn line(p: &Place) -> gtk::Box {
    let b = gtk::Box::builder()
        .spacing(12)
        .css_classes(["apps-line"])
        .build();
    let both = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    both.append(&words(&p.name, &[]));
    both.append(&words(&p.whose(), &["dim-label", "caption"]));
    b.append(&both);
    b.append(&goes_on());
    b
}

impl Apps {
    /// A page of the spaces is on the screen, and not a space.
    pub fn lists(&self) -> bool {
        self.open.borrow().is_none() && !self.is_waited_for()
    }

    /// The field to find one on an application's own page, where it has one.
    pub fn looks_for_one(&self) -> bool {
        let is = self.lists() && self.all.one.borrow().is_some() && self.all.finds.is_visible();
        is && self.all.find.grab_focus()
    }

    /// Goes to what is shared with somebody.
    pub fn go_with(self: &Rc<Self>, whom: Whom) {
        if self.is_open() {
            self.leave();
        }
        self.want.replace(None);
        self.all.whom.replace(Some(whom));
        self.begin_page();
        self.list_them();
    }

    /// Goes to the application's own page.
    fn go_to_one(self: &Rc<Self>, key: String) {
        self.all.leave_one();
        self.all.one.replace(Some(key));
        self.list_them();
        // from its top, and the keyboard with it
        self.all.list.scroll_to(0, gtk::ListScrollFlags::NONE, None);
        self.all.list.child_focus(gtk::DirectionType::TabForward);
    }

    /// Back from there to the page it was opened from.
    pub fn leave_one(self: &Rc<Self>) -> bool {
        let key = self.all.leave_one();
        if let Some(key) = &key {
            self.on.replace(Some(format!("app-{key}")));
            self.list_them();
        }
        key.is_some()
    }

    fn opens(self: &Rc<Self>, p: &Place) {
        self.stay();
        self.go_to(&p.id, &until(p));
    }

    /// The page the person comes to is drawn anew: the few that stand on it are
    /// the latest by now.
    pub fn begin_page(&self) {
        let who = self.all.whom.borrow().as_ref().map(|w| w.who.clone());
        self.all.page.replace(Page::begin(&self.way, who));
    }

    pub(super) fn list_them(self: &Rc<Self>) {
        let was = self.pages.visible_child_name();
        let want = self.want.borrow().clone();
        let page = if let Some((_, until)) = want.filter(|w| !w.1.is_empty()) {
            self.waits_for(&until);
            "wait"
        } else if self.known.get() && self.one() {
            "own"
        } else {
            if was.as_deref() != Some("list") {
                self.begin_page();
            }
            self.few();
            "list"
        };
        self.pages.set_visible_child_name(page);
        self.bare();
        // a page made anew takes the keyboard where it was
        if let Some(on) = self.on.take() {
            match page {
                "own" => self.stand_on(&on),
                "list" => drop(self.focus_on(&on)),
                _ => {}
            }
        }
    }

    /// While the space is on its way.
    fn waits_for(self: &Rc<Self>, until: &str) {
        let wait = adw::StatusPage::builder()
            .title("On its way")
            .description(glib::markup_escape_text(until))
            .vexpand(true)
            .build();
        let spinner = gtk::Spinner::builder()
            .spinning(true)
            .width_request(32)
            .height_request(32)
            .halign(gtk::Align::Center)
            .build();
        let see = gtk::Button::builder()
            .label("See the others")
            .css_classes(["pill"])
            .halign(gtk::Align::Center)
            .build();
        let me = Rc::downgrade(self);
        see.connect_clicked(move |_| {
            if let Some(me) = me.upgrade() {
                me.stay();
                me.close();
            }
        });
        let both = gtk::Box::new(gtk::Orientation::Vertical, 24);
        both.append(&spinner);
        both.append(&see);
        wait.set_child(Some(&both));
        self.all.wait.set_child(Some(&wait));
    }

    // ---- Every application ----

    fn few(self: &Rc<Self>) {
        let all = &self.all;
        let whom = all.with_whom();
        let mut waiting: Vec<adw::ActionRow> = Vec::new();
        if whom.is_none() && self.known.get() {
            let some = [bring::waits(self), folder::waits(self)];
            waiting.extend(some.into_iter().flatten());
        }
        let places = self.places.borrow().clone();
        let shown = match self.known.get() {
            true => all.page.borrow_mut().show(&self.way, &places),
            false => Shown::default(),
        };
        let now = Some((whom.clone(), shown.clone()));
        if waiting.is_empty() && *all.drawn.borrow() == now {
            return;
        }
        all.drawn.replace(now.filter(|_| waiting.is_empty()));
        // it is made anew whenever something is another, and the keyboard stays where it was
        let at = gtk::prelude::GtkWindowExt::focus(&self.win)
            .filter(|f| f.is_ancestor(&all.few))
            .map(|f| f.widget_name());
        let page = column();
        let title = match &whom {
            Some(name) => format!("Apps with {name}"),
            None => "Apps".to_owned(),
        };
        let title = words(&title, &["title-2"]);
        page.append(&title);
        if !waiting.is_empty() {
            let list = boxed();
            waiting.iter().for_each(|r| list.append(r));
            page.append(&list);
        }
        let says = match &whom {
            _ if !self.known.get() => None,
            Some(name) if shown.lines.is_empty() && shown.programs.is_empty() => {
                Some(format!("Nothing is shared with {name} now."))
            }
            Some(name) => Some(format!("What you share with {name}.")),
            None if places.is_empty() => Some(
                "Lists and more, for you alone or with people you know. Start with one of these."
                    .to_owned(),
            ),
            None => None,
        };
        if let Some(says) = says {
            page.append(&words(&says, &["dim-label"]));
        }
        for l in &shown.lines {
            page.append(&self.kind(l));
        }
        if !shown.programs.is_empty() {
            page.append(&self.programs(&shown));
        }
        all.holder.set_child(Some(&page));
        if let Some(at) = at {
            self.focus_on(&at);
        }
    }

    /// The keyboard goes to what has this name on the page.
    fn focus_on(&self, name: &str) -> bool {
        fn find(w: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
            if w.widget_name() == name {
                return Some(w.clone());
            }
            let mut next = w.first_child();
            while let Some(c) = next {
                if let Some(found) = find(&c, name) {
                    return Some(found);
                }
                next = c.next_sibling();
            }
            None
        }
        find(self.all.holder.upcast_ref(), name).is_some_and(|w| w.grab_focus())
    }

    /// The way to begin a new one, where there is an application to it.
    fn new_button(self: &Rc<Self>, k: &Entry) -> Option<gtk::Button> {
        let app = k
            .starts()
            .filter(|_| self.all.whom.borrow().is_none())?
            .clone();
        // a button's own label would be what it is called to a screen reader
        let new = gtk::Button::builder()
            .child(&gtk::Label::new(Some("New")))
            .css_classes(["text-button"])
            .tooltip_text(k.new_one())
            .valign(gtk::Align::Center)
            .build();
        new.set_widget_name(&format!("new-{}", k.key()));
        new.update_property(&[Property::Label(&k.new_one())]);
        let me = Rc::downgrade(self);
        new.connect_clicked(move |_| {
            if let Some(me) = me.upgrade() {
                me.naming(app.clone())
            }
        });
        Some(new)
    }

    /// An application, once, which leads to its own page; and below it the
    /// few of its spaces that stand here.
    fn kind(self: &Rc<Self>, l: &Listed) -> gtk::ListBox {
        let k = &l.entry;
        let list = boxed();
        list.update_property(&[Property::Label(&k.name)]);
        let head = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&k.name))
            .subtitle(glib::markup_escape_text(&k.says))
            .title_lines(8)
            .subtitle_lines(8)
            .activatable(true)
            .css_classes(["apps-kind"])
            .build();
        head.set_widget_name(&format!("app-{}", k.key()));
        head.add_prefix(&icon(k.app.as_deref(), 40));
        self.leads(&head, k);
        if let Some(new) = self.new_button(k) {
            head.add_suffix(&new);
        }
        if !k.places.is_empty() {
            head.add_suffix(&self.fold(&k.name, k.key(), l.folded));
        }
        list.append(&head);
        if l.folded {
            return list;
        }
        for p in &l.few {
            let r = adw::ActionRow::builder()
                .title(glib::markup_escape_text(&p.name))
                .subtitle(glib::markup_escape_text(&p.whose()))
                .title_lines(8)
                .activatable(true)
                .css_classes(["apps-place"])
                .build();
            r.add_suffix(&goes_on());
            r.set_widget_name(&p.id);
            let (me, p) = (Rc::downgrade(self), p.clone());
            r.connect_activated(move |_| {
                if let Some(me) = me.upgrade() {
                    me.opens(&p)
                }
            });
            list.append(&r);
        }
        if let Some(rest) = &l.rest {
            let r = adw::ActionRow::builder()
                .title(rest)
                .activatable(true)
                .css_classes(["apps-place", "apps-rest"])
                .build();
            r.add_suffix(&goes_on());
            r.set_widget_name(&format!("rest-{}", k.key()));
            called(&r, &format!("{rest}: {}", k.name));
            self.leads(&r, k);
            list.append(&r);
        }
        list
    }

    /// A row that leads to an application's own page.
    fn leads(self: &Rc<Self>, r: &adw::ActionRow, k: &Entry) {
        let (me, key) = (Rc::downgrade(self), k.key());
        r.connect_activated(move |_| {
            if let Some(me) = me.upgrade() {
                me.go_to_one(key.clone())
            }
        });
    }

    /// What other programs keep, under one heading: each application by its
    /// name, and how many of it there are.
    fn programs(self: &Rc<Self>, s: &Shown) -> gtk::ListBox {
        let list = boxed();
        list.update_property(&[Property::Label(Shown::HEADING)]);
        let head = adw::ActionRow::builder()
            .title(Shown::HEADING)
            .title_lines(8)
            .subtitle_lines(8)
            .activatable(true)
            .css_classes(["apps-kind"])
            .build();
        if !s.folded {
            head.set_subtitle(Shown::SAYS);
        }
        let fold = self.fold(Shown::HEADING, PROGRAMS.into(), s.folded);
        head.add_suffix(&fold);
        // there is no page of these to go to, so all of it is the arrow
        head.connect_activated(move |_| fold.emit_clicked());
        head.set_focusable(false);
        list.append(&head);
        for k in s.programs.iter().filter(|_| !s.folded) {
            let r = adw::ActionRow::builder()
                .title(glib::markup_escape_text(&k.name))
                .subtitle(glib::markup_escape_text(&k.says))
                .title_lines(8)
                .subtitle_lines(8)
                .activatable(true)
                .build();
            r.add_prefix(&icon(k.app.as_deref(), 32));
            let many = gtk::Label::new(Some(&k.places.len().to_string()));
            many.add_css_class("dim-label");
            r.add_suffix(&many);
            r.add_suffix(&goes_on());
            r.set_widget_name(&format!("app-{}", k.key()));
            called(&r, &k.counted());
            self.leads(&r, k);
            list.append(&r);
        }
        list
    }

    /// The arrow that folds the lines below a heading away.
    fn fold(self: &Rc<Self>, name: &str, key: String, folded: bool) -> gtk::Button {
        let (icon, does) = match folded {
            true => ("pan-end-symbolic", "Unfold"),
            false => ("pan-down-symbolic", "Fold"),
        };
        let b = gtk::Button::builder()
            .icon_name(icon)
            .css_classes(["flat", "circular"])
            .tooltip_text(does)
            .valign(gtk::Align::Center)
            .build();
        b.set_widget_name(&format!("fold-{key}"));
        b.update_property(&[Property::Label(&format!("{does}: {name}"))]);
        b.update_state(&[State::Expanded(Some(!folded))]);
        let me = Rc::downgrade(self);
        b.connect_clicked(move |_| {
            if let Some(me) = me.upgrade() {
                me.all.page.borrow_mut().fold(&me.way, &key, !folded);
                me.few();
            }
        });
        b
    }

    // ---- One application ----

    /// Draws its own page, unless there is no such application any more.
    fn one(self: &Rc<Self>) -> bool {
        let Some(key) = self.all.one.borrow().clone() else {
            return false;
        };
        let page = self.all.page.borrow();
        let Some(entry) = page.one(&self.way, &self.places.borrow(), &key) else {
            self.all.leave_one();
            return false;
        };
        self.all.finds.set_visible(entry.seeks());
        if !entry.seeks() {
            self.all.find.set_text("");
        }
        let was = self.all.entry.borrow().as_ref().map(|e| e.0.clone());
        if was.as_ref() != Some(&entry) {
            let shown = self.all.entry.take().map(|e| e.1);
            self.all
                .entry
                .replace(Some((entry, shown.unwrap_or_default())));
            self.fill();
        }
        true
    }

    /// Its spaces, or those with the words that are looked for. What stays
    /// is left as it is, and so where the page was turned to.
    fn fill(self: &Rc<Self>) {
        let all = &self.all;
        let (entry, was) = match &*all.entry.borrow() {
            Some(e) => e.clone(),
            None => return,
        };
        let now = entry.having(&all.find.text());
        let item = |i: Item| glib::BoxedAnyObject::new(i);
        let many = all.rows.n_items();
        let (none, said) = (now.is_empty(), many > 0 && was.is_empty());
        if many == 0 || none || said {
            let mut new = vec![item(Item::Head(entry.clone()))];
            new.extend(now.iter().cloned().map(Item::Place).map(item));
            if none {
                let words = match entry.places.is_empty() {
                    true => "None yet.",
                    false => "None of them has that name.",
                };
                new.push(item(Item::Words(words.into())));
            }
            new.push(item(Item::Foot));
            all.rows.splice(0, many, &new);
        } else {
            let same = |(a, b): &(&Place, &Place)| a == b;
            let top = now.iter().zip(&was).take_while(same).count();
            let end = now.len().min(was.len()) - top;
            let end = (now.iter().rev().zip(was.iter().rev()).take(end))
                .take_while(same)
                .count();
            let new: Vec<_> = (now[top..now.len() - end].iter().cloned())
                .map(Item::Place)
                .map(item)
                .collect();
            let gone = was.len() - end - top;
            if gone + new.len() > 0 {
                all.rows.splice(1 + top as u32, gone as u32, &new);
            }
        }
        all.entry.replace(Some((entry, now)));
    }

    /// The keyboard goes to a space there, if it is among those shown.
    fn stand_on(&self, id: &str) {
        let shown = self.all.entry.borrow();
        let at = (shown.as_ref()).and_then(|e| e.1.iter().position(|p| p.id == id));
        if let Some(at) = at {
            let ticks = Cell::new(0);
            // its row is there once the page has been laid out
            self.all.list.add_tick_callback(move |list, _| {
                list.scroll_to(1 + at as u32, gtk::ListScrollFlags::FOCUS, None);
                // which moves the keyboard only within the list
                list.grab_focus();
                match ticks.replace(ticks.get() + 1) {
                    0 | 1 => glib::ControlFlow::Continue,
                    _ => glib::ControlFlow::Break,
                }
            });
        }
    }

    fn head(self: &Rc<Self>, k: &Entry) -> gtk::Box {
        let b = gtk::Box::builder()
            .spacing(12)
            .css_classes(["apps-line", "apps-head"])
            .build();
        let icon = icon(k.app.as_deref(), 56);
        icon.set_valign(gtk::Align::Start);
        b.append(&icon);
        let both = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .hexpand(true)
            .spacing(2)
            .build();
        both.append(&words(&k.name, &["title-3"]));
        if !k.says.is_empty() {
            both.append(&words(&k.says, &["dim-label"]));
        }
        if let Some(kept) = k.kept() {
            both.append(&words(kept, &["dim-label"]));
        }
        if let Some(name) = self.all.with_whom() {
            both.append(&words(
                &format!("What you share with {name}."),
                &["dim-label"],
            ));
        }
        if let Some(new) = self.new_button(k) {
            // below the words, which so have the whole width where they are large
            new.set_halign(gtk::Align::Start);
            new.set_margin_top(8);
            both.append(&new);
        }
        b.append(&both);
        b
    }
}
