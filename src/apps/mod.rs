//! Apps: the spaces of applications, opened by Cardinal itself (D372). The
//! page they are listed on, and one of them on the screen, drawn by its look
//! (`node/crates/look`), with everything a person can do to what is in it,
//! which is the same in every look. The window's own frame stays around it.
//!
//! `cardinal-opens` speaks to the service; `ui_apps.rs` puts this in the
//! window, and asks there what is asked of the person about a space.

mod boxes;
mod bring;
mod chosen;
mod clock;
mod fields;
mod folder;
mod hands;
mod paint;
pub mod pin;
mod sheet;
mod style;
mod work;
mod wrap;

use adw::prelude::*;
use boxes::{sizes, Bx, Stage};
use gtk::{gio, glib};
use look::{AddAt, By, Did, Id, Room, Screen, Session, Tap};
use opens::{App, Can, Do, Entry, News, Place, Question, Service, Way};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use style::Sheet;

/// How long a tick is seen before its line goes.
const LINGER: Duration = Duration::from_millis(280);

/// So soon after a band was tapped it is not tapped again.
const REST: Duration = Duration::from_millis(450);

/// What the rest of the window does for this.
pub enum Wants {
    /// What stands above the page is another now.
    Head,
    /// To be where a space was opened from.
    Back(From),
    /// To ask whether to leave a space, or to delete it.
    Leave(Place),
    /// To ask for the person's own name for it.
    Rename(Place),
    /// To show who is in it.
    People(Place),
    /// To have a file opened by the program this computer opens such files with.
    Open(PathBuf),
    /// The same of an address or a number the person tapped, as a link.
    Link(String),
}

/// Told what a file of this computer's is in the space, once it is there, or
/// that it is not.
/// Where a space was opened from: a conversation, by the window's key for it,
/// with its Details beside it or not, and what it is called.
pub struct From {
    pub chat: String,
    pub details: bool,
    pub name: String,
}

type Put = Box<dyn FnOnce(Option<Id>)>;
type Does = Box<dyn Fn(&Rc<Apps>)>;

pub struct Apps {
    win: adw::ApplicationWindow,
    wants: Box<dyn Fn(Wants)>,
    /// The page: the list of them, or a space.
    pub page: adw::ToastOverlay,
    pages: gtk::Stack,
    list: gtk::ScrolledWindow,
    /// For what is above the page: the way back, the title or the field to
    /// find a word, and the buttons at the end.
    pub back: gtk::Button,
    pub head: gtk::Stack,
    pub end: gtk::Box,
    title: adw::WindowTitle,
    space: gtk::Overlay,
    stage: Rc<Stage>,
    scroll: gtk::ScrolledWindow,
    holder: gtk::Box,
    root: RefCell<Option<Bx>>,
    actions: gio::SimpleActionGroup,
    find: gtk::SearchEntry,
    seek: gtk::Button,
    change: gtk::Button,
    more: gtk::MenuButton,
    /// The part of the menu with the looks to pick from.
    looks: gio::Menu,
    /// The ways its lists can stand for this person.
    sorts: gio::Menu,
    add: gtk::Button,
    /// The line of the list the keyboard is to be on: the space just left.
    on: RefCell<Option<Id>>,
    sheet_css: Sheet,
    /// None until it is first wanted.
    service: RefCell<Option<Service>>,
    way: Way,
    places: RefCell<Vec<Place>>,
    /// The spaces have been told of, at least once.
    known: Cell<bool>,
    can: Cell<Can>,
    /// The space to open as soon as it is there, and what is said until then.
    want: RefCell<Option<(Id, String)>>,
    /// Where Back leads to from the space that is open or waited for (D384):
    /// none where that is the page of them all.
    pub from: RefCell<Option<From>>,
    /// The one the person was last asked about leaving.
    leaving: RefCell<Option<Id>>,
    /// The space that is open, and what is in it.
    open: RefCell<Option<Place>>,
    /// Whom what was written in it has not reached yet, in words.
    waits: RefCell<String>,
    session: RefCell<Option<Session>>,
    /// The part of the screen there are boxes for, from and to.
    near: Cell<(i32, i32)>,
    asked: RefCell<HashSet<Id>>,
    tickets: RefCell<Vec<(u64, Put)>>,
    ticket: Cell<u64>,
    linger: Cell<Option<Instant>>,
    drawing: Cell<bool>,
    undo_toast: RefCell<Option<adw::Toast>>,
    /// A sheet of this page's own, while one is up.
    dialog: RefCell<glib::WeakRef<adw::Dialog>>,
    /// Where the space, and what is open of it, was scrolled to, to come back to.
    left_at: RefCell<HashMap<Option<Id>, f64>>,
    /// When something that ticks was tapped last: a second tap of a tired hand
    /// is not taken.
    rested: Cell<Option<Instant>>,
    awake: work::Awake,
    /// Pages on their way into a space.
    bringing: bring::Bringing,
    /// The same for a folder of them.
    foldering: folder::Foldering,
}

fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}

fn button(icon: &str, action: &str, words: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .action_name(action)
        .tooltip_text(words)
        .visible(false)
        .build()
}

impl Apps {
    pub fn new(win: &adw::ApplicationWindow, wants: impl Fn(Wants) + 'static) -> Rc<Apps> {
        let (news, heard) = async_channel::unbounded();
        let stage: Rc<Stage> = Default::default();
        let holder = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&holder)
            .css_classes(["look-paper"])
            .build();
        let inside = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        inside.append(&gtk::Image::from_icon_name("go-previous-symbolic"));
        let back = gtk::Button::builder()
            .child(&inside)
            .action_name("apps.back")
            .visible(false)
            .build();
        let menu = gio::Menu::new();
        // each only where there is something to clear, to undo, to send, and so on
        let parts: [&[(&str, &str)]; 4] = [
            &[
                ("Add to this…", "apps.add-here"),
                ("Bring in from a PDF or photos…", "apps.bring"),
                ("Bring in a whole folder…", "apps.folder"),
                ("Clear finished", "apps.clear"),
                ("Undo", "apps.undo"),
                ("Start again", "apps.afresh"),
                ("Another one", "apps.another"),
                ("Delete this", "apps.delete-open"),
            ],
            &[
                ("Share…", "apps.share"),
                ("Send someone a copy…", "apps.send"),
                ("Make my own copy", "apps.copy"),
                ("Who is in it", "apps.people"),
            ],
            &[
                ("Give it an icon of its own", "apps.pin"),
                ("Take its icon away", "apps.unpin"),
                ("Rename…", "apps.rename"),
            ],
            &[
                ("Delete it…", "apps.delete-list"),
                ("Leave it…", "apps.leave-list"),
            ],
        ];
        let items = |part: &[(&str, &str)]| {
            let section = gio::Menu::new();
            for (words, action) in part {
                let i = gio::MenuItem::new(Some(words), Some(action));
                i.set_attribute_value("hidden-when", Some(&"action-disabled".to_variant()));
                section.append_item(&i);
            }
            section
        };
        for part in parts {
            menu.append_section(None, &items(part));
        }
        let sorts = gio::Menu::new();
        menu.append_section(Some("Sort"), &sorts);
        menu.append_section(
            None,
            &items(&[("Start again from the list order", "apps.as-listed")]),
        );
        let looks = gio::Menu::new();
        menu.append_section(Some("Look"), &looks);
        menu.append_section(
            None,
            &items(&[("Use this look for everyone", "apps.wear-all")]),
        );
        let more = gtk::MenuButton::builder()
            .icon_name("view-more-symbolic")
            .menu_model(&menu)
            .tooltip_text("More")
            .visible(false)
            .build();
        if let Some(p) = more.popover() {
            p.connect_map(|p| hands::name_items(p.upcast_ref()));
        }
        let change = button("document-edit-symbolic", "apps.change-open", "Change");
        let seek = button("system-search-symbolic", "apps.find", "Look for a word");
        let end = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        for w in [
            change.upcast_ref::<gtk::Widget>(),
            seek.upcast_ref(),
            more.upcast_ref(),
        ] {
            end.append(w);
        }
        let find = gtk::SearchEntry::builder()
            .placeholder_text("Look for a word")
            .hexpand(true)
            .build();
        let title = adw::WindowTitle::new("", "");
        let head = gtk::Stack::builder().hhomogeneous(false).build();
        head.add_named(&title, Some("title"));
        head.add_named(&find, Some("find"));
        let add = gtk::Button::builder()
            .icon_name("list-add-symbolic")
            .css_classes(["look-add"])
            .action_name("apps.add")
            .valign(gtk::Align::End)
            .visible(false)
            .build();
        let sizes = gtk::DrawingArea::new();
        let space = gtk::Overlay::builder().child(&sizes).build();
        space.add_overlay(&scroll);
        space.add_overlay(&add);
        let list = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let pages = gtk::Stack::builder().hhomogeneous(false).build();
        pages.add_named(&list, Some("list"));
        pages.add_named(&space, Some("space"));
        let page = adw::ToastOverlay::new();
        page.set_child(Some(&pages));
        let tell = move |n| drop(news.send_blocking(n));
        let way = Way {
            name: "Cardinal",
            apps: opens::apps(),
            dial: Arc::new(|| opens::own(&crate::service::socket())),
            tell: Arc::new(tell),
            dir: opens::room(),
            kept: glib::user_config_dir().join(crate::DIR).join("looks"),
        };
        let w = Rc::new(Apps {
            win: win.clone(),
            wants: Box::new(wants),
            page,
            pages,
            list,
            back,
            head,
            end,
            title,
            space,
            stage,
            scroll,
            holder,
            root: Default::default(),
            actions: Default::default(),
            find,
            seek,
            change,
            more,
            looks,
            sorts,
            add,
            on: Default::default(),
            sheet_css: Sheet::new(),
            service: Default::default(),
            way,
            places: Default::default(),
            known: Default::default(),
            can: Default::default(),
            want: Default::default(),
            from: Default::default(),
            leaving: Default::default(),
            open: Default::default(),
            waits: Default::default(),
            session: Default::default(),
            near: Default::default(),
            asked: Default::default(),
            tickets: Default::default(),
            ticket: Default::default(),
            linger: Default::default(),
            drawing: Default::default(),
            undo_toast: Default::default(),
            dialog: Default::default(),
            left_at: Default::default(),
            rested: Default::default(),
            awake: Default::default(),
            bringing: Default::default(),
            foldering: Default::default(),
        });
        w.actions();
        hands::on(&w);
        let me = Rc::downgrade(&w);
        sizes.connect_resize(move |_, _, _| {
            if let Some(me) = me.upgrade() {
                me.draw_soon()
            }
        });
        let me = Rc::downgrade(&w);
        w.stage.fetch.replace(Some(Box::new(move |file| {
            let Some(me) = me.upgrade() else { return };
            let first = me.asked.borrow_mut().insert(file.to_owned());
            if let (Some(p), Some(s)) = (
                me.open.borrow().as_ref().filter(|_| first),
                me.service.borrow().as_ref(),
            ) {
                s.picture(&p.id, file);
            };
        })));
        let me = Rc::downgrade(&w);
        w.scroll.vadjustment().connect_value_changed(move |_| {
            if let Some(me) = me.upgrade() {
                me.nearer()
            }
        });
        let me = Rc::downgrade(&w);
        w.find.connect_search_changed(move |f| {
            let Some(me) = me.upgrade() else { return };
            me.with(|s| s.view.find = f.text().into());
            me.draw(true);
        });
        let me = Rc::downgrade(&w);
        w.find.connect_stop_search(move |_| {
            if let Some(me) = me.upgrade() {
                me.finding(false)
            }
        });
        if let Some(s) = gtk::Settings::default() {
            let me = Rc::downgrade(&w);
            s.connect_gtk_xft_dpi_notify(move |_| {
                if let Some(me) = me.upgrade() {
                    me.draw_soon()
                }
            });
        }
        let me = Rc::downgrade(&w);
        adw::StyleManager::default().connect_dark_notify(move |_| {
            if let Some(me) = me.upgrade() {
                me.draw_soon()
            }
        });
        let me = Rc::downgrade(&w);
        glib::spawn_future_local(async move {
            while let Ok(n) = heard.recv().await {
                let Some(me) = me.upgrade() else { return };
                me.hear(n);
            }
        });
        w.list_them();
        w
    }

    /// Hears of the spaces from now on, if it does not yet.
    pub fn wake(&self) {
        if self.service.borrow().is_none() {
            style::fonts(&self.page);
            self.service.replace(Some(Service::start(self.way.clone())));
        }
    }

    /// The page is on the screen.
    pub fn shown(self: &Rc<Self>) {
        self.wake();
        self.ask(Do::Spaces);
    }

    /// Goes to a space, known by its whole id or the start of it: at once, or
    /// as it arrives, with `until` said for as long.
    pub fn go_to(self: &Rc<Self>, space: &str, until: &str) {
        let id: Id = space.chars().take(32).collect();
        if self.open.borrow().as_ref().is_some_and(|p| p.id == id) {
            return;
        }
        if self.open.borrow().is_some() {
            self.leave();
        }
        self.want.replace(Some((id, until.to_owned())));
        self.shown();
        self.choose();
    }

    /// The person goes on from the page of them all, wherever they came from.
    fn stay(&self) {
        self.from.replace(None);
    }

    /// Back to the list, whatever is open.
    pub fn close(self: &Rc<Self>) {
        if self.open.borrow().is_some() {
            self.leave();
        }
        self.want.replace(None);
        self.choose();
    }

    pub fn is_open(&self) -> bool {
        self.open.borrow().is_some()
    }

    /// Whether there is something here that Back leads out of.
    pub fn goes_back(&self) -> bool {
        self.is_open() || self.from.borrow().is_some()
    }

    /// The spaces somebody is in, by the start of their identity.
    pub fn with_them(&self, who: &str) -> Vec<Place> {
        let all = self.places.borrow();
        all.iter()
            .filter(|p| p.who.iter().any(|w| w.starts_with(who)))
            .cloned()
            .collect()
    }

    fn ask(&self, what: Do) {
        if let Some(s) = self.service.borrow().as_ref() {
            s.ask(what);
        }
    }

    /// Shows a sheet of this page's own.
    fn present(&self, d: &adw::Dialog) {
        self.dialog.replace(d.downgrade());
        d.present(Some(&self.win));
    }

    fn actions(self: &Rc<Self>) {
        self.win.insert_action_group("apps", Some(&self.actions));
        let add = |name: &str, f: Does| {
            let a = gio::SimpleAction::new(name, None);
            let me = Rc::downgrade(self);
            a.connect_activate(move |_, _| {
                if let Some(me) = me.upgrade() {
                    f(&me)
                }
            });
            self.actions.add_action(&a);
        };
        add("add", Box::new(|w| w.adding()));
        add("add-here", Box::new(|w| w.adding()));
        add("bring", Box::new(bring::begin));
        add("folder", Box::new(folder::begin));
        add(
            "afresh",
            Box::new(|w| {
                if let Some(id) = w.opened() {
                    w.act(|s| s.start_again(&id));
                }
            }),
        );
        add("another", Box::new(work::another));
        add("back", Box::new(|w| w.up()));
        add("find", Box::new(|w| w.finding(!w.seeks())));
        add("undo", Box::new(|w| w.act(Session::undo)));
        add("as-listed", Box::new(|w| w.act(Session::as_listed)));
        add(
            "clear",
            Box::new(|w| {
                w.act(|s| {
                    let all = s
                        .screen
                        .as_ref()
                        .map(|s| s.finished.clone())
                        .unwrap_or_default();
                    s.clear(&all)
                })
            }),
        );
        add(
            "share",
            Box::new(|w| {
                let Some(space) = w.id() else { return };
                let holds = w.with(|s| s.holds("")).flatten();
                w.ask(Do::Ask(Question::Share { space, holds }));
            }),
        );
        add(
            "send",
            Box::new(|w| {
                let Some(space) = w.id() else { return };
                // the one thing that is open, or all there is
                let thing = w
                    .opened()
                    .and_then(|id| Some((id.clone(), w.with(|s| s.called(&id)).flatten()?)));
                let holds = w
                    .with(|s| s.holds(thing.as_ref().map_or("", |t| &t.0)))
                    .flatten();
                w.ask(Do::Ask(Question::Send {
                    space,
                    thing,
                    holds,
                }));
            }),
        );
        type For = fn(Place) -> Wants;
        let asked: [(&str, For); 4] = [
            ("rename", Wants::Rename),
            ("delete-list", Wants::Leave),
            ("leave-list", Wants::Leave),
            ("people", Wants::People),
        ];
        for (name, what) in asked {
            add(
                name,
                Box::new(move |w| {
                    let place = w.open.borrow().clone();
                    if let Some(p) = place {
                        let wants = what(p.clone());
                        if matches!(wants, Wants::Leave(_)) {
                            w.leaving.replace(Some(p.id));
                        }
                        (w.wants)(wants);
                    }
                }),
            );
        }
        add("pin", Box::new(|w| w.pin(true)));
        add("unpin", Box::new(|w| w.pin(false)));
        add(
            "delete-open",
            Box::new(|w| {
                if let Some(id) = w.opened() {
                    w.go(None);
                    w.delete(&id);
                }
            }),
        );
        add(
            "change-open",
            Box::new(|w| {
                if let Some(id) = w.opened() {
                    w.changing(&id);
                }
            }),
        );
        add(
            "copy",
            Box::new(|w| {
                let (Some(of), Some(look)) =
                    (w.open.borrow().clone(), w.with(|s| s.wears().to_owned()))
                else {
                    return;
                };
                w.ask(Do::Ask(Question::Copy { of, look }));
            }),
        );
        add(
            "wear-all",
            Box::new(|w| {
                if let Some(look) = w.with(|s| s.wears().to_owned()) {
                    w.ask(Do::Wear(look));
                    w.say("Everyone sees it this way now, unless they picked a look of their own.");
                }
            }),
        );
        add(
            "tap-focus",
            Box::new(|w| {
                if let Some(b) = w.focused() {
                    hands::tap(w, &b);
                }
            }),
        );
        let a = gio::SimpleAction::new_stateful(
            "wear",
            Some(glib::VariantTy::INT32),
            &(-1).to_variant(),
        );
        let me = Rc::downgrade(self);
        a.connect_activate(move |_, which| {
            let (Some(me), Some(which)) = (me.upgrade(), which.and_then(|w| w.get::<i32>())) else {
                return;
            };
            let Some(place) = me.open.borrow().clone() else {
                return;
            };
            if let Some((look, kept)) = me.way.pick(&place, which as usize) {
                if me.with(|s| s.wear(look)) == Some(true) {
                    me.ask(Do::Wear(look.to_owned()));
                }
                me.draw(true);
                if let Err(why) = kept {
                    me.say(&why);
                }
            }
        });
        self.actions.add_action(&a);
        let a =
            gio::SimpleAction::new_stateful("sort", Some(glib::VariantTy::INT32), &0.to_variant());
        let me = Rc::downgrade(self);
        a.connect_activate(move |_, by| {
            if let (Some(me), Some(by)) = (me.upgrade(), by.and_then(|b| b.get::<i32>())) {
                me.act(|s| s.stand(By::from_number(by as u64)));
            }
        });
        self.actions.add_action(&a);
        let a = gio::SimpleAction::new("open-link", Some(glib::VariantTy::STRING));
        let me = Rc::downgrade(self);
        a.connect_activate(move |_, to| {
            if let (Some(me), Some(to)) = (me.upgrade(), to.and_then(|t| t.get::<String>())) {
                me.open_link(&to);
            }
        });
        self.actions.add_action(&a);
        for (name, by) in [("move-up", -1), ("move-down", 1)] {
            let a = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            let me = Rc::downgrade(self);
            a.connect_activate(move |_, id| {
                if let (Some(me), Some(id)) = (me.upgrade(), id.and_then(|i| i.get::<String>())) {
                    me.act(|s| s.step(&id, by));
                }
            });
            self.actions.add_action(&a);
        }
        for (name, change) in [("change-one", true), ("delete-one", false)] {
            let a = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            let me = Rc::downgrade(self);
            a.connect_activate(move |_, id| {
                let (Some(me), Some(id)) = (me.upgrade(), id.and_then(|i| i.get::<String>()))
                else {
                    return;
                };
                if change {
                    me.changing(&id)
                } else {
                    me.delete(&id)
                }
            });
            self.actions.add_action(&a);
        }
        // while the keyboard is on the page, and so not in a field of a sheet
        let keys = gtk::ShortcutController::new();
        for (key, action) in [
            ("<Control>z", "apps.undo"),
            ("<Alt>Left", "apps.back"),
            ("Insert", "apps.add"),
        ] {
            keys.add_shortcut(gtk::Shortcut::new(
                gtk::ShortcutTrigger::parse_string(key),
                Some(gtk::NamedAction::new(action)),
            ));
        }
        self.page.add_controller(keys);
    }

    /// What the keyboard is on goes a place up or down; or it is on nothing.
    pub fn step(self: &Rc<Self>, by: i32) -> bool {
        self.is_open() && hands::step(self, by)
    }

    /// Before Cardinal's window ends: what was sorted a moment ago is kept.
    pub fn settle(&self) {
        if let Some(s) = self.service.borrow().as_ref() {
            s.settle();
        }
    }

    fn enable(&self, name: &str, on: bool) {
        if let Some(a) = self
            .actions
            .lookup_action(name)
            .and_downcast::<gio::SimpleAction>()
        {
            a.set_enabled(on);
        }
    }

    // ---- What the service says ----

    fn hear(self: &Rc<Self>, n: News) {
        match n {
            News::Spaces { all, can, .. } => {
                self.can.set(can);
                self.known.set(true);
                self.places.replace(all.clone());
                let open = self.open.borrow().clone();
                // a copy opens in place of what it is of
                let copied = open.is_some()
                    && self
                        .want
                        .borrow()
                        .as_ref()
                        .is_some_and(|w| all.iter().any(|p| p.id == w.0));
                if copied {
                    self.leave();
                }
                if let Some(o) = open.filter(|_| !copied) {
                    match all.iter().find(|p| p.id == o.id) {
                        Some(p) => {
                            self.open.replace(Some(p.clone()));
                            self.draw_soon();
                        }
                        None => self.lost_it(&o),
                    }
                } else {
                    self.choose();
                }
                // who is in what may be another now
                (self.wants)(Wants::Head);
            }
            News::Named { space, name } => {
                for p in self
                    .places
                    .borrow_mut()
                    .iter_mut()
                    .chain(self.open.borrow_mut().as_mut())
                    .filter(|p| p.id == space)
                {
                    p.name.clone_from(&name);
                }
                self.draw_soon();
            }
            News::Gone { space, now } => {
                pin::moved(&space, now.as_deref());
                let open = self.open.borrow().clone().filter(|p| p.id == space);
                self.places.borrow_mut().retain(|p| p.id != space);
                match (open, now) {
                    // the other has the same things in it, and nothing here is to move for that
                    (Some(p), Some(now)) => {
                        self.open.replace(Some(Place { id: now, ..p }));
                    }
                    (Some(p), None) => self.lost_it(&p),
                    (None, _) if self.open.borrow().is_none() => self.choose(),
                    _ => {}
                }
            }
            News::Members(all) => {
                self.with(|s| s.members = all);
                self.draw_soon();
            }
            News::Waits(whom) => {
                self.waits.replace(whom);
                self.frame(self.opened().is_some());
            }
            News::Look { look, mine } => {
                self.with(|s| {
                    s.brings(look);
                    s.mine = mine;
                });
                self.draw_soon();
            }
            News::Sort { by, own, number } => {
                self.with(|s| s.sorts(by, own, number));
                self.draw(true);
            }
            News::Things {
                whole,
                now,
                gone,
                done,
                files,
            } => {
                self.with(|s| {
                    s.told_of(files);
                    s.told(whole, now, gone, done)
                });
                self.draw(true);
                bring::seen(self);
            }
            News::Refused { write, why } => {
                if self.open.borrow().is_some() {
                    self.with(|s| s.refused(write));
                    self.say(&format!("That could not be changed: {why}"));
                    self.draw(true);
                }
            }
            News::Picture { file, bytes } => {
                let bytes = glib::Bytes::from_owned(bytes);
                self.awake.pictured(&file, &bytes);
                let me = self.clone();
                glib::spawn_future_local(async move {
                    match gio::spawn_blocking(move || paint::texture(&bytes, paint::SCREEN)).await {
                        Ok(Some(t)) => me.pictured(file, t),
                        // then it is a file, to be opened by what knows it
                        _ => {
                            if me.with(|s| s.saw(&file, false)) == Some(true) {
                                me.draw_soon();
                            }
                            me.was_had(&file);
                        }
                    }
                });
            }
            News::File { path, .. } => {
                if let Some(path) = path {
                    crate::copies::wrote(&path);
                    (self.wants)(Wants::Open(path));
                }
            }
            News::NoPicture { file, why } => {
                let words = self.open.borrow().as_ref().map(|p| p.not_had(&why));
                if let Some(words) =
                    words.filter(|_| !self.stage.pictures.borrow().contains_key(&file))
                {
                    self.awake.missing(&file, &words);
                    self.stage.away.borrow_mut().insert(file.clone(), words);
                    self.redraw(&file);
                }
            }
            News::Put { ticket, file } => {
                let mut all = self.tickets.borrow_mut();
                if let Some(at) = all.iter().position(|(t, _)| *t == ticket) {
                    let f = all.swap_remove(at).1;
                    drop(all);
                    f(file);
                }
            }
            News::Answered { said, space } => {
                if let Some(words) = said {
                    self.say(&words);
                }
                if let Some(space) = space.filter(|_| self.open.borrow().is_none()) {
                    self.want.replace(Some((space, String::new())));
                    self.choose();
                }
            }
            News::Copied {
                of,
                space,
                name,
                short,
            } => {
                // unless the person has gone on to something else
                let words = if self.open.borrow().as_ref().is_some_and(|p| p.id == of)
                    && self.opened().is_none()
                    // one that is closed may still be held by somebody
                    && !self.dialog.borrow().upgrade().is_some_and(|d| d.is_mapped())
                {
                    self.want.replace(Some((space, String::new())));
                    short
                } else {
                    Some(
                        [format!("“{name}” is there."), short.unwrap_or_default()]
                            .join(" ")
                            .trim()
                            .to_owned(),
                    )
                };
                if let Some(words) = words {
                    // before what else waits to be said
                    self.toast(self.words(&words, adw::ToastPriority::High));
                }
            }
            News::Said(words) => self.say(&words),
            n @ (News::Bringing(..) | News::Brought { .. } | News::NotBrought(_)) => {
                bring::heard(self, n)
            }
            // the window says so itself; it is started again by the desktop, or
            // by the person
            News::Lost(_) => {
                let me = Rc::downgrade(self);
                glib::timeout_add_seconds_local_once(3, move || {
                    let Some(me) = me.upgrade() else { return };
                    me.service.replace(Some(Service::start(me.way.clone())));
                    // what was asked for is asked for anew
                    me.asked.borrow_mut().clear();
                    me.stage.away.borrow_mut().clear();
                    let place = me.open.borrow().clone();
                    if let Some((space, app)) = place.and_then(|p| Some((p.id, p.app?))) {
                        me.ask(Do::Open { space, app });
                    }
                });
            }
        }
    }

    fn pictured(self: &Rc<Self>, file: Id, t: gtk::gdk::Texture) {
        if self.with(|s| s.saw(&file, true)) == Some(true) {
            self.draw_soon();
        }
        self.stage.pictures.borrow_mut().insert(file.clone(), t);
        self.was_had(&file);
    }

    /// One is here: nothing is said in its place any more, and where it could
    /// not be had before, the others may be here now too.
    fn was_had(&self, file: &str) {
        let was = self.stage.away.borrow_mut().remove(file);
        self.redraw(file);
        if was.is_some() {
            let others: Vec<Id> = self.stage.away.borrow().keys().cloned().collect();
            others.iter().for_each(|f| self.again(f));
        }
    }

    /// Looks once more for a picture that could not be had.
    pub fn again(&self, file: &str) {
        match self.stage.away.borrow_mut().get_mut(file) {
            Some(words) if !words.is_empty() => words.clear(),
            _ => return,
        }
        self.redraw(file);
        if let (Some(p), Some(s)) = (self.open.borrow().as_ref(), self.service.borrow().as_ref()) {
            s.picture(&p.id, file);
        }
    }

    /// Draws a picture anew wherever it is.
    fn redraw(&self, file: &str) {
        if let Some(r) = self.root.borrow().as_ref() {
            let has = |n: &look::Node| match &n.is {
                look::Is::Picture { file: f, .. } => *f == file,
                look::Is::Box(b) => b.behind.as_ref().is_some_and(|b| b.file == file),
                _ => false,
            };
            r.down(&has).iter().for_each(|b| b.pictured());
        }
    }

    pub fn say(&self, words: &str) {
        self.toast(self.words(words, adw::ToastPriority::Normal));
    }

    fn words(&self, words: &str, when: adw::ToastPriority) -> adw::Toast {
        // on more lines where it is long: a toast's own title is cut off
        let all = gtk::Label::builder()
            .label(words)
            .wrap(true)
            .max_width_chars(32)
            .xalign(0.0)
            .css_classes(["heading"])
            .build();
        adw::Toast::builder()
            .custom_title(&all)
            .timeout(4 + words.len() as u32 / 40)
            .priority(when)
            .build()
    }

    /// Says it at the foot of the window, where the button for a new one goes up for it.
    fn toast(&self, t: adw::Toast) {
        self.add.add_css_class("up");
        let add = self.add.clone();
        t.connect_dismissed(move |_| add.remove_css_class("up"));
        self.page.add_toast(t);
    }

    // ---- Which space ----

    /// Opens the space that was asked for, or lists them.
    fn choose(self: &Rc<Self>) {
        let want = self.want.borrow().clone();
        let place = want.and_then(|w| self.places.borrow().iter().find(|p| p.id == w.0).cloned());
        match place {
            Some(p) if p.app.is_some() => self.enter(p),
            Some(p) if p.strange => {
                self.want.replace(None);
                self.say(&format!("Cardinal cannot show {}: what it holds is not described in a way this version can read.", p.name));
                self.list_them();
            }
            _ => self.list_them(),
        }
    }

    /// The open one is no longer the person's to see: they left it on another
    /// device. Left here, it was said already.
    fn lost_it(self: &Rc<Self>, p: &Place) {
        self.leave();
        self.want.replace(None);
        if self.leaving.take().is_none_or(|id| id != p.id) {
            self.toast(self.words(
                &format!("“{}” is no longer among your apps.", p.name),
                adw::ToastPriority::High,
            ));
        }
        self.choose();
    }

    fn id(&self) -> Option<Id> {
        self.open.borrow().as_ref().map(|p| p.id.clone())
    }

    fn enter(self: &Rc<Self>, p: Place) {
        let Some(app) = p.app.clone() else { return };
        self.want.replace(None);
        self.looks.remove_all();
        for (i, (name, _)) in app.looks.iter().enumerate() {
            let item = gio::MenuItem::new(Some(name), None);
            item.set_action_and_target_value(Some("apps.wear"), Some(&(i as i32).to_variant()));
            self.looks.append_item(&item);
        }
        let look = self.way.picked(&p).map(str::to_owned);
        let mut session = Session::new(app.doc.clone(), app.look.clone(), look);
        session.view.unfolded = self.way.unfolded(&p);
        self.session.replace(Some(session));
        self.asked.borrow_mut().clear();
        self.stage.away.borrow_mut().clear();
        self.ask(Do::Open {
            space: p.id.clone(),
            app,
        });
        let space = p.id.clone();
        self.open.replace(Some(p));
        self.pages.set_visible_child_name("space");
        self.frame(false);
        // what is today is another past midnight; a clock looked at now and
        // then also knows of it after the computer slept
        let me = Rc::downgrade(self);
        glib::timeout_add_seconds_local(30, move || {
            let Some(me) = me.upgrade().filter(|w| w.id().as_ref() == Some(&space)) else {
                return glib::ControlFlow::Break;
            };
            let past = |s: &mut Session| clock::now() >= s.view.zone.midnight(s.view.now);
            if me.with(past) == Some(true) {
                me.draw_soon();
            }
            glib::ControlFlow::Continue
        });
    }

    fn leave(&self) {
        if let Some(d) = self.dialog.borrow().upgrade() {
            d.force_close();
        }
        if let Some(t) = self.undo_toast.take() {
            t.dismiss();
        }
        self.on.replace(self.open.take().map(|p| p.id));
        self.session.replace(None);
        self.looks.remove_all();
        // the next one begins at its top
        self.seeking(false);
        clear(&self.holder);
        self.root.replace(None);
        self.left_at.borrow_mut().clear();
        self.awake.rest();
        self.scroll.vadjustment().set_value(0.0);
    }

    /// One step back: from looking for a word, from one thing to its list, and
    /// from the list to where it was opened, or the page of them all.
    pub fn up(self: &Rc<Self>) {
        if self.seeks() {
            self.finding(false);
        } else if self.opened().is_some() {
            self.go(self.with(|s| s.up()).flatten());
        } else if self.goes_back() {
            self.close();
            let from = self.from.take();
            if let Some(from) = from {
                (self.wants)(Wants::Back(from));
            }
        }
    }

    // ---- The list of them ----

    fn list_them(self: &Rc<Self>) {
        // it is made anew whenever something is heard, and the keyboard stays where it was
        let within = |f: &gtk::Widget| f.is_ancestor(&self.list);
        let at = gtk::prelude::GtkWindowExt::focus(&self.win)
            .filter(within)
            .map(|f| f.widget_name().into());
        let on = self.on.take().or(at);
        let page = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(18)
            .margin_top(18)
            .margin_bottom(24)
            .margin_start(18)
            .margin_end(18)
            .build();
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        top.append(
            &gtk::Label::builder()
                .label("Apps")
                .xalign(0.0)
                .hexpand(true)
                .css_classes(["title-2"])
                .build(),
        );
        let all = self.places.borrow().clone();
        let want = self.want.borrow().clone();
        page.append(&top);
        let mut rows: Vec<gtk::Widget> = Vec::new();
        if let Some((_, until)) = want.filter(|w| !w.1.is_empty()) {
            let wait = adw::StatusPage::builder()
                .title("On its way")
                .description(glib::markup_escape_text(&until))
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
            page.append(&wait);
        } else if self.known.get() {
            let waiting: Vec<adw::ActionRow> = [bring::waits(self), folder::waits(self)]
                .into_iter()
                .flatten()
                .collect();
            if !waiting.is_empty() {
                let list = boxed();
                for r in waiting {
                    list.append(&r);
                    rows.push(r.upcast());
                }
                page.append(&list);
            }
            if all.is_empty() {
                page.append(&gtk::Label::builder().label("Lists and more, for you alone or with people you know. Start with one of these.").wrap(true).xalign(0.0).css_classes(["dim-label"]).build());
            }
            for k in opens::kinds(&self.way.apps, &all) {
                page.append(&self.kind(&k, &mut rows));
            }
        }
        self.list.set_child(Some(
            &adw::Clamp::builder().maximum_size(620).child(&page).build(),
        ));
        if let Some(r) = rows
            .iter()
            .find(|r| on.as_deref() == Some(r.widget_name().as_str()))
        {
            r.grab_focus();
        }
        self.pages.set_visible_child_name("list");
        self.add.set_visible(false);
        let back = self.from.borrow().is_some();
        [
            "find",
            "undo",
            "clear",
            "share",
            "send",
            "rename",
            "people",
            "pin",
            "unpin",
            "delete-list",
            "leave-list",
            "wear",
            "wear-all",
            "sort",
            "as-listed",
            "delete-open",
            "change-open",
            "copy",
            "add",
            "add-here",
            "afresh",
            "another",
            "bring",
            "folder",
        ]
        .iter()
        .for_each(|a| self.enable(a, false));
        self.enable("back", back);
        self.frame(false);
    }

    /// An application, once, with the way to begin a new one; and below it
    /// the spaces of it.
    fn kind(self: &Rc<Self>, k: &Entry, rows: &mut Vec<gtk::Widget>) -> gtk::ListBox {
        let list = boxed();
        list.update_property(&[gtk::accessible::Property::Label(&k.name)]);
        let head = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&k.name))
            .subtitle(glib::markup_escape_text(&k.says))
            .title_lines(8)
            .subtitle_lines(8)
            .activatable(false)
            // its button is what the keyboard goes to
            .focusable(false)
            .css_classes(["apps-kind"])
            .build();
        head.add_prefix(&icon(k.app.as_deref(), 40));
        if let Some(app) = &k.app {
            // a button's own label would be what it is called to a screen reader
            let new = gtk::Button::builder()
                .child(&gtk::Label::new(Some("New")))
                .css_classes(["text-button"])
                .tooltip_text(k.new_one())
                .valign(gtk::Align::Center)
                .build();
            new.set_widget_name(&format!("new-{}", k.key()));
            new.update_property(&[gtk::accessible::Property::Label(&k.new_one())]);
            let (me, app) = (Rc::downgrade(self), app.clone());
            new.connect_clicked(move |_| {
                if let Some(me) = me.upgrade() {
                    me.naming(app.clone())
                }
            });
            head.add_suffix(&new);
            rows.push(new.upcast());
        }
        list.append(&head);
        for p in &k.places {
            let r = adw::ActionRow::builder()
                .title(glib::markup_escape_text(&p.name))
                .subtitle(glib::markup_escape_text(&p.whose()))
                .title_lines(8)
                .activatable(true)
                .css_classes(["apps-place"])
                .build();
            r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
            r.set_widget_name(&p.id);
            let (me, id, name) = (Rc::downgrade(self), p.id.clone(), p.name.clone());
            r.connect_activated(move |_| {
                if let Some(me) = me.upgrade() {
                    me.stay();
                    me.go_to(&id, &format!("“{name}” opens here as soon as it arrives."));
                }
            });
            list.append(&r);
            rows.push(r.upcast());
        }
        list
    }

    /// A new one: its name.
    fn naming(self: &Rc<Self>, app: Arc<App>) {
        let b = gtk::Box::new(gtk::Orientation::Vertical, 12);
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        let name = adw::EntryRow::builder()
            .title("Name")
            .text(&app.doc.name)
            .activates_default(true)
            .build();
        list.append(&name);
        b.append(&list);
        let make = gtk::Button::builder()
            .label("Start it")
            .css_classes(["suggested-action", "pill"])
            .halign(gtk::Align::Center)
            .build();
        b.append(&make);
        let d = small(&format!("New: {}", app.doc.name), &b);
        d.set_default_widget(Some(&make));
        let m = make.clone();
        name.connect_changed(move |n| {
            m.set_sensitive((1..=120).contains(&n.text().trim().chars().count()))
        });
        let (me, n, over) = (Rc::downgrade(self), name.downgrade(), d.downgrade());
        make.connect_clicked(move |_| {
            let (Some(me), Some(n), Some(d)) = (me.upgrade(), n.upgrade(), over.upgrade()) else {
                return;
            };
            let name = n.text().split_whitespace().collect::<Vec<_>>().join(" ");
            d.close();
            me.stay();
            let app = app.clone();
            me.ask(Do::Ask(Question::New { app, name }));
        });
        self.present(&d);
        name.grab_focus();
    }

    /// The icon of its own for the space that is open, on this computer.
    fn pin(&self, on: bool) {
        let Some(p) = self.open.borrow().clone() else {
            return;
        };
        let done = match (on, &p.app) {
            (true, Some(app)) => pin::set(&p.id, &p.name, &app.icon())
                .map(|()| format!("“{}” is among this computer’s applications now.", p.name)),
            _ => pin::take(&p.id).map(|()| "Its icon is gone.".into()),
        };
        self.say(&done.unwrap_or_else(|why| format!("That could not be done: {why}")));
        self.pinned(&p);
    }

    fn pinned(&self, p: &Place) {
        let is = pin::at(&p.id).exists();
        self.enable("pin", !is);
        self.enable("unpin", is);
    }

    // ---- Drawing ----

    /// The open space, if one is.
    pub fn with<T>(&self, f: impl FnOnce(&mut Session) -> T) -> Option<T> {
        self.session.borrow_mut().as_mut().map(f)
    }

    pub fn opened(&self) -> Option<Id> {
        self.with(|s| s.view.opened.clone()).flatten()
    }

    pub fn can_change(&self) -> bool {
        self.open
            .borrow()
            .as_ref()
            .is_some_and(|p| p.change && p.ended.is_none())
    }

    pub fn animated(&self) -> bool {
        adw::is_animations_enabled(&self.win)
    }

    /// Draws when what is going on now is over: many changes, one drawing.
    pub fn draw_soon(self: &Rc<Self>) {
        if self.drawing.replace(true) {
            return;
        }
        let me = self.clone();
        glib::idle_add_local_once(move || {
            me.drawing.set(false);
            me.draw(false);
        });
    }

    /// Draws the space as it is now; `moving`, what is elsewhere goes there.
    pub fn draw(self: &Rc<Self>, moving: bool) {
        // a line just ticked is seen ticked before it goes
        if let Some(until) = self.linger.get() {
            let left = until.saturating_duration_since(Instant::now());
            if !left.is_zero() {
                return;
            }
            self.linger.set(None);
        }
        let Some(place) = self.open.borrow().clone() else {
            return;
        };
        let (width, dpi) = (
            self.scroll.width(),
            gtk::Settings::default().map_or(-1, |s| s.gtk_xft_dpi()),
        );
        if width <= 0 {
            return;
        }
        let room = Room {
            width,
            height: self.scroll.height(),
            bar: 0,
        };
        let words = self.holder.pango_context();
        let trouble = self.with(|s| {
            s.view.text = if dpi > 0 {
                dpi as f32 / (96.0 * 1024.0)
            } else {
                1.0
            };
            s.view.dark = adw::StyleManager::default().is_dark();
            clock::set(&mut s.view);
            s.change = place.change && place.ended.is_none();
            s.view.says = place.says();
            s.name = place.name;
            s.draw(room, &mut |all| sizes(&words, all))
        });
        if let Some(why) = trouble.flatten() {
            self.say(&why);
        }
        let held = self.session.borrow();
        let Some((session, screen)) = held.as_ref().and_then(|s| Some((s, s.screen.as_ref()?)))
        else {
            return;
        };
        self.sheet_css.set(style::css(screen));
        self.stage.focus.set(screen.theme.accent);
        self.stage.paper.set(screen.paper);
        self.stage.bar.set(screen.down);
        self.holder.set_margin_top(screen.down);
        self.holder
            .set_margin_bottom(if screen.add.is_some() { 96 } else { 32 });
        if moving && self.animated() {
            self.stage.move_next();
        }
        self.around(session, screen);
        let work = session.at_work();
        drop(held);
        self.show();
        self.awake.set(&self.win, work);
    }

    /// Has boxes for what is near the part of the screen that is seen, and
    /// for what the person has in hand wherever it is.
    fn show(&self) {
        let (at, high) = (
            self.scroll.vadjustment().value() as i32,
            self.scroll.height(),
        );
        let near = (at - high, at + 2 * high);
        let keep: Vec<Id> = self
            .focused()
            .and_then(|b| hands::line_of(&b))
            .map(|l| hands::id_of(&l))
            .into_iter()
            .collect();
        let tree = self.with(|s| {
            let v = &s.view;
            let keep: Vec<Id> = keep
                .into_iter()
                .chain(v.held.iter().map(|h| h.0.clone()))
                .collect();
            s.screen
                .as_ref()
                .map(|s| s.root.near(near.0 - s.down, near.1, &keep))
        });
        let Some(tree) = tree.flatten() else { return };
        self.near.set(near);
        let old = self.root.borrow().clone();
        match old {
            Some(r) if r.node().key == tree.key => {
                let kept = self.keep_focus(&r);
                r.show(tree);
                self.give_focus(&r, kept);
            }
            _ => {
                clear(&self.holder);
                let r = Bx::new(tree, &self.stage);
                self.holder.append(&r);
                self.root.replace(Some(r));
            }
        }
    }

    /// The page was turned: there may be other boxes near now.
    fn nearer(&self) {
        let (at, high) = (
            self.scroll.vadjustment().value() as i32,
            self.scroll.height(),
        );
        let (from, to) = self.near.get();
        if self.root.borrow().is_some() && (at - high / 2 < from || at + high + high / 2 > to) {
            self.show();
        }
    }

    /// What stands above the page: with nothing open, only that it is Apps.
    fn frame(&self, one: bool) {
        let open = self.open.borrow().clone();
        // where it goes
        let from = self.from.borrow().as_ref().map(|f| f.name.clone());
        self.back.set_visible(self.goes_back() && !self.seeks());
        self.back.set_tooltip_text(Some(&match (&open, from) {
            (Some(p), _) if one => format!("Back to {}", p.name),
            (_, Some(name)) => format!("Back to {name}"),
            _ => "All apps".into(),
        }));
        self.title.set_title(open.as_ref().map_or("", |p| &p.name));
        self.title
            .set_subtitle(&match self.waits.borrow().as_str() {
                "" => open.as_ref().map(Place::under).unwrap_or_default(),
                whom if open.is_some() => whom.to_owned(),
                _ => String::new(),
            });
        self.more.set_visible(open.is_some());
        self.seek.set_visible(open.is_some() && !one);
        if open.is_none() {
            self.change.set_visible(false);
        }
        (self.wants)(Wants::Head);
    }

    /// The window's own things round the screen.
    fn around(&self, space: &Session, s: &Screen) {
        let opened = space.view.opened.is_some();
        let Some(place) = self.open.borrow().clone() else {
            return;
        };
        self.frame(opened);
        self.change.set_visible(opened && space.change);
        self.enable("find", !opened);
        self.enable("clear", space.change && !s.finished.is_empty());
        self.enable("undo", space.can_undo());
        self.enable("wear", true);
        if let (Some(a), Some(app)) = (
            self.actions
                .lookup_action("wear")
                .and_downcast::<gio::SimpleAction>(),
            &place.app,
        ) {
            let now = app.looks.iter().position(|l| l.1 == space.wears());
            a.set_state(&now.map_or(-1, |i| i as i32).to_variant());
        }
        self.enable("wear-all", !opened && space.for_everyone());
        let ways = space.ways();
        self.enable("sort", !ways.is_empty());
        self.enable("as-listed", space.arranged());
        // only where they are others: the menu may be open
        let same = |i: usize, by: By| {
            let has = (self.sorts).item_attribute_value(i as i32, "label", None);
            has.and_then(|v| v.get::<String>()).as_deref() == Some(by.called())
        };
        if self.sorts.n_items() as usize != ways.len()
            || !ways.iter().enumerate().all(|(i, w)| same(i, w.0))
        {
            self.sorts.remove_all();
            for (by, _) in &ways {
                let item = gio::MenuItem::new(Some(by.called()), None);
                let by = by.number() as i32;
                item.set_action_and_target_value(Some("apps.sort"), Some(&by.to_variant()));
                self.sorts.append_item(&item);
            }
        }
        let sort = self.actions.lookup_action("sort");
        if let Some(a) = sort.and_downcast::<gio::SimpleAction>() {
            let now = ways.iter().find(|w| w.1).map_or(0, |w| w.0.number());
            a.set_state(&(now as i32).to_variant());
        }
        // what is done with all of it is not among what is done with one thing
        let leaves = !opened && self.can.get().leave;
        // one that ended for them is only theirs to delete, whoever goes on in it
        let theirs = space.alone() || place.ended.is_some();
        self.enable("share", !opened && space.change);
        self.enable(
            "send",
            match &space.view.opened {
                Some(id) => space.called(id).is_some(),
                None => space.holds("").is_some(),
            },
        );
        self.enable("rename", !opened);
        self.enable("people", !opened && !place.with.is_empty());
        self.enable("delete-list", leaves && theirs);
        self.enable("leave-list", leaves && !theirs);
        self.enable("back", true);
        self.enable("delete-open", opened && space.change);
        self.enable("change-open", opened && space.change);
        self.enable("copy", !opened);
        if opened {
            self.enable("pin", false);
            self.enable("unpin", false);
        } else {
            self.pinned(&place);
        }
        self.enable("add", s.add.is_some());
        // where a hand ticks, it is in the menu
        let work = space.at_work();
        self.add.set_visible(s.add.is_some() && !work);
        self.enable("add-here", s.add.is_some() && work);
        let one = space.view.opened.as_ref().filter(|_| work && space.change);
        self.enable("afresh", one.is_some_and(|id| space.ticked(id) > 0));
        self.enable("another", one.is_some() && space.another().is_some());
        let brings = place.app.as_ref().is_some_and(|a| opens::brings(a));
        self.enable("bring", !opened && space.change && brings);
        self.enable("folder", !opened && space.change && brings);
        if let Some(a) = &s.add {
            let edge = if space.view.width >= 760.0 { 30 } else { 18 };
            self.add.set_halign(match a.at {
                AddAt::Left => gtk::Align::Start,
                AddAt::Right => gtk::Align::End,
                AddAt::Bar => gtk::Align::Fill,
            });
            self.add.set_margin_start(edge);
            self.add.set_margin_end(edge);
            self.add
                .set_margin_bottom(if space.view.width >= 760.0 { 28 } else { 22 });
            let words = match space.doc.kind(a.kinds[0]) {
                Some(k) if a.kinds.len() == 1 => format!("New {}", k.name),
                _ => "Add to this".into(),
            };
            self.add.set_tooltip_text(Some(&words));
            self.add
                .update_property(&[gtk::accessible::Property::Label(&words)]);
        }
    }

    // ---- The keyboard's place ----

    pub fn focused(&self) -> Option<Bx> {
        gtk::prelude::GtkWindowExt::focus(&self.win).and_downcast::<Bx>()
    }

    /// Where the keyboard is, by the thing it is in and those after it.
    fn keep_focus(&self, root: &Bx) -> Option<Vec<Id>> {
        let b = self.focused()?;
        let line = b.up(|n| n.thing.is_some())?;
        let id = line.node().thing.clone()?;
        let all: Vec<Id> = root
            .down(&|n| n.thing.is_some())
            .iter()
            .filter_map(|b| b.node().thing.clone())
            .collect();
        let at = all.iter().position(|t| *t == id)?;
        // itself, then the nearest below, then the nearest above
        Some(
            all[at..]
                .iter()
                .chain(all[..at].iter().rev())
                .cloned()
                .collect(),
        )
    }

    fn give_focus(&self, root: &Bx, kept: Option<Vec<Id>>) {
        let Some(kept) = kept else { return };
        if self.focused().is_some_and(|b| b.is_ancestor(root)) {
            return;
        }
        let there = root.down(&|n| n.thing.is_some());
        let next = kept
            .iter()
            .find_map(|id| there.iter().find(|b| b.node().thing.as_ref() == Some(id)));
        if let Some(b) = next {
            let to = b
                .down(&|n| matches!(n.is, look::Is::Tick { .. }))
                .into_iter()
                .chain(b.down(&|n| n.tap.is_some()))
                .next();
            if let Some(t) = to {
                t.grab_focus();
            }
        }
    }

    // ---- What the person does ----

    /// Does something to the space: it shows now, and goes to the service.
    pub fn act(self: &Rc<Self>, f: impl FnOnce(&mut Session) -> Did) {
        let Some(did) = self.with(f) else { return };
        if let Some((n, ops)) = did.writes {
            if let Some(t) = self.undo_toast.take() {
                t.dismiss();
            }
            self.ask(Do::Write(n, ops));
        }
        if let Some(sort) = did.sort {
            self.ask(Do::Sort(sort));
        }
        self.draw(true);
        match did.said {
            Some(words) if did.undo => self.undoable(&words),
            Some(words) => self.say(&words),
            None => {}
        }
    }

    pub fn delete(self: &Rc<Self>, id: &str) {
        self.act(|s| s.delete(id));
    }

    fn undoable(&self, words: &str) {
        let t = adw::Toast::builder()
            .title(glib::markup_escape_text(words))
            .button_label("Undo")
            .action_name("apps.undo")
            .timeout(8)
            .build();
        self.undo_toast.replace(Some(t.clone()));
        self.toast(t);
    }

    /// Opens one thing, or goes back to the space.
    pub fn go(self: &Rc<Self>, to: Option<Id>) {
        let was = self.opened();
        if was == to {
            return;
        }
        let at = self.scroll.vadjustment();
        self.finding(false);
        let back = to.is_none() || to == self.with(|s| s.up()).flatten();
        if !back {
            self.left_at.borrow_mut().insert(was.clone(), at.value());
        }
        let left = self.left_at.borrow_mut().remove(&to);
        self.with(|s| s.view.opened = to);
        // another screen, and not this one changed
        clear(&self.holder);
        self.root.replace(None);
        self.draw(false);
        if self.animated() {
            let target = adw::PropertyAnimationTarget::new(&self.holder, "opacity");
            adw::TimedAnimation::new(&self.holder, 0.0, 1.0, 160, target).play();
        }
        let (me, to) = (self.clone(), left.filter(|_| back).unwrap_or_default());
        // once it has been laid out, and so is as long as it was
        self.holder.add_tick_callback(move |_, _| {
            at.set_value(to);
            if let (true, Some(r), Some(was)) = (back, me.root.borrow().as_ref(), &was) {
                if let Some(b) = r
                    .down(&|n| n.thing.as_ref() == Some(was) && n.tap.is_some())
                    .first()
                {
                    b.grab_focus();
                }
            }
            glib::ControlFlow::Break
        });
    }

    fn seeks(&self) -> bool {
        self.head.visible_child_name().as_deref() == Some("find")
    }

    /// The field to find a word in, in place of the title or away again.
    fn seeking(&self, on: bool) {
        self.head
            .set_visible_child_name(if on { "find" } else { "title" });
        if !on {
            self.find.set_text("");
        }
    }

    pub fn finding(self: &Rc<Self>, on: bool) {
        if on == self.seeks() || self.open.borrow().is_none() {
            return;
        }
        self.seeking(on);
        self.frame(self.opened().is_some());
        if on {
            self.find.grab_focus();
        } else {
            self.with(|s| s.view.find.clear());
            self.draw(true);
        }
    }

    fn adding(self: &Rc<Self>) {
        if let Some(a) = self.with(|s| s.screen.as_ref()?.add.clone()).flatten() {
            sheet::add(self, &a.kinds, &a.within);
        }
    }

    pub fn changing(self: &Rc<Self>, id: &str) {
        if let Some(t) = self.with(|s| s.thing(id).cloned()).flatten() {
            sheet::change(self, t);
        }
    }

    /// Puts a file of this computer's in the space, and says what it is there:
    /// nothing, where it cannot be. A picture goes with nothing in it that a
    /// camera wrote beside it, and without its name; any other file as it is,
    /// by its name.
    pub fn put(self: &Rc<Self>, path: PathBuf, then: impl FnOnce(Option<Id>) + 'static) {
        let ticket = self.ticket.get() + 1;
        self.ticket.set(ticket);
        // there for a moment: it is gone once it is in the space
        let name = format!("look-chosen-{}-{ticket}", std::process::id());
        let (w, to) = (self.clone(), self.way.dir.join(name));
        glib::spawn_future_local(async move {
            let at = to.clone();
            let made = gio::spawn_blocking(move || chosen::take(&path, &at)).await;
            let called = match made {
                Ok(Ok(called)) => called,
                other => {
                    let _ = std::fs::remove_file(&to);
                    let why = other.ok().and_then(Result::err);
                    w.say(&why.unwrap_or_else(|| "That file cannot be read.".into()));
                    return then(None);
                }
            };
            let about = called.as_ref().map(|c| look::About {
                name: Some(c.name.clone()),
                media: c.media.clone(),
                picture: Some(false),
            });
            let me = w.clone();
            let then = move |file: Option<Id>| {
                if let (Some(file), Some(about)) = (&file, about) {
                    me.with(|s| s.told_of(vec![(file.clone(), about)]));
                }
                then(file)
            };
            w.tickets.borrow_mut().push((ticket, Box::new(then)));
            w.ask(Do::Put {
                ticket,
                path: to,
                called,
            });
        });
    }

    /// What the person tapped goes to this computer's own program for it.
    pub fn open_link(&self, to: &str) {
        self.awake.stirred();
        (self.wants)(Wants::Link(to.to_owned()));
    }

    /// Opens a file of the space's outside of it: a copy, in a folder of its own.
    fn open_file(&self, file: &str) {
        let Some(space) = self.id() else { return };
        let name = self
            .with(|s| s.files.get(file).map(|a| a.called().to_owned()))
            .flatten();
        let name = name.unwrap_or_else(|| look::About::default().called().to_owned());
        let dir = glib::user_cache_dir().join(crate::DIR).join("open");
        let dir = dir.join(format!("app-{}", glib::real_time()));
        if let Err(e) = std::fs::create_dir_all(&dir) {
            return self.say(&format!("The file could not be opened: {e}"));
        }
        if let Some(s) = self.service.borrow().as_ref() {
            s.file(&space, file, dir.join(file_name(&name)));
        }
    }

    pub fn do_tap(self: &Rc<Self>, b: &Bx, tap: Tap) {
        if boxes::is_band(&b.node()) {
            let now = Instant::now();
            let last = self.rested.get();
            if last.is_some_and(|r| now.duration_since(r) < REST) {
                return;
            }
            self.rested.set(Some(now));
        }
        self.awake.stirred();
        let page = match &b.node().is {
            look::Is::Picture { file, .. } => Some(file.clone()),
            _ => None,
        };
        match &tap {
            Tap::Do {
                thing,
                field,
                does: look::Does::Here,
            } => return work::here(self, thing.clone(), *field),
            Tap::Change { .. } if page.is_some() => {
                let file = page.unwrap_or_default();
                // what is not there is looked for, and not looked at
                let away = self.stage.away.borrow().contains_key(&file);
                return if away {
                    self.again(&file)
                } else {
                    work::large(self, &file)
                };
            }
            Tap::Tick { on, .. } => {
                b.ticked(*on);
                if self.animated() {
                    self.linger.set(Some(Instant::now() + LINGER));
                    let me = self.clone();
                    glib::timeout_add_local_once(LINGER + Duration::from_millis(5), move || {
                        me.draw(true)
                    });
                }
            }
            Tap::Change { thing } => return self.changing(thing),
            Tap::Open { thing } => return self.go(Some(thing.clone())),
            Tap::File { file } => return self.open_file(file),
            _ => {}
        }
        self.act(|s| s.tap(&tap));
        if let (Tap::Fold { .. }, Some(p)) = (&tap, self.open.borrow().as_ref()) {
            self.with(|s| self.way.keep_unfolded(p, &s.view.unfolded));
        }
    }
}

/// A line for a space or for an application, with its icon.
/// What a file somebody named is called in a folder of this computer's.
fn file_name(name: &str) -> &str {
    match Path::new(name).file_name() {
        Some(n) if n == name => name,
        _ => "file",
    }
}

pub fn row(app: Option<&App>, name: &str, under: &str) -> adw::ActionRow {
    let r = adw::ActionRow::builder()
        .title(glib::markup_escape_text(name))
        .subtitle(glib::markup_escape_text(under))
        .activatable(true)
        .build();
    r.add_prefix(&icon(app, 40));
    r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    r
}

fn icon(app: Option<&App>, size: i32) -> gtk::Image {
    let svg = app
        .map_or(
            opens::Icon {
                fill: 0xff77767b,
                ink: 0xffffffff,
                glyph: look::GLYPH,
            },
            App::icon,
        )
        .svg();
    let picture = gio::BytesIcon::new(&glib::Bytes::from_owned(svg.into_bytes()));
    gtk::Image::builder()
        .gicon(&picture)
        .pixel_size(size)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build()
}

fn boxed() -> gtk::ListBox {
    gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build()
}

/// A small dialog with a bar and this in it.
fn small(title: &str, inside: &impl IsA<gtk::Widget>) -> adw::Dialog {
    let b = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .margin_top(6)
        .margin_bottom(18)
        .margin_start(18)
        .margin_end(18)
        .build();
    b.append(inside);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&b));
    adw::Dialog::builder()
        .title(title)
        .content_width(420)
        .child(&view)
        .build()
}
