//! The small windows that ask whether to delete or leave something (D367),
//! and with whom to share it or whom to send a copy of it (D368); and the
//! card of a copy in a conversation. The words are `asking.rs`'s.

use super::*;
use crate::asking::{self, Keeping, Leaving, Offer};

/// How tall the part of such a window that scrolls grows, at the usual
/// text size; and how much of the screen's height is left for the rest.
const MOST_HEIGHT: i32 = 460;
const REST: i32 = 180;

/// As tall as that at the person's text size, where the screen has room.
fn most_height(ui: &Ui) -> i32 {
    let text = ui.state.borrow().text_size.max(100) as i32;
    let screens = gdk::Display::default().map(|d| d.monitors());
    let screen = screens
        .and_then(|m| m.item(0))
        .and_downcast::<gdk::Monitor>()
        .map_or(i32::MAX, |m| m.geometry().height());
    (MOST_HEIGHT * text / 100).min((screen - REST).max(240))
}

/// The window of a program's question, open.
pub(super) struct Open {
    form: Rc<Form>,
    /// Draws it anew where the question has changed.
    now: Rc<dyn Fn(&iface::AppQuestion)>,
}

/// A small window that asks one thing: what is asked, over what there is
/// to choose, which scrolls where it must; under it what goes on or went
/// wrong; and its answers at the foot, in sight whatever its height. It
/// stays until it is done, so that what goes wrong is said where it was
/// asked.
struct Form {
    win: gtk::Window,
    body: gtk::Box,
    going: gtk::Box,
    spinner: gtk::Spinner,
    says: gtk::Label,
    no: gtk::Button,
    yes: gtk::Button,
    /// What it needs is chosen; it has been up long enough to be read; and
    /// nothing is under way.
    ready: Cell<bool>,
    read: Cell<bool>,
    busy: Cell<bool>,
}

impl Form {
    fn new(ui: &Rc<Ui>, over: bool, title: &str, yes: &str) -> Rc<Form> {
        let win = gtk::Window::builder()
            .title(title)
            .default_width(420)
            .build();
        if over {
            win.set_transient_for(Some(&ui.window));
            win.set_modal(true);
        }
        // The question is the window's first words, whole, not its bar's,
        // which are cut short.
        let bar = adw::HeaderBar::builder()
            .title_widget(&gtk::Box::new(gtk::Orientation::Horizontal, 0))
            .decoration_layout(":close")
            .build();
        bar.add_css_class("flat");
        win.set_titlebar(Some(&bar));
        let body = column(10);
        margins(&body, 0, 18);
        body.set_margin_bottom(12);
        let all = column(0);
        let scrolls = bounded(&body, most_height(ui));
        scrolls.set_vexpand(true);
        // A line where there is more below.
        scrolls.add_css_class("undershoot-bottom");
        all.append(&scrolls);
        let foot = column(10);
        margins(&foot, 12, 18);
        let going = row(8);
        let spinner = gtk::Spinner::new();
        let says = words("", &[]);
        says.set_hexpand(true);
        going.append(&spinner);
        going.append(&says);
        going.set_visible(false);
        foot.append(&going);
        let buttons = row(8);
        buttons.set_halign(gtk::Align::End);
        let no = gtk::Button::with_label(asking::CANCEL);
        let yes = gtk::Button::with_label(yes);
        yes.set_sensitive(false);
        buttons.append(&no);
        buttons.append(&yes);
        foot.append(&buttons);
        all.append(&foot);
        win.set_child(Some(&all));
        closes_on_escape(&win);
        let form = Rc::new(Form {
            win,
            body,
            going,
            spinner,
            says,
            no,
            yes,
            ready: Cell::new(false),
            read: Cell::new(over),
            busy: Cell::new(false),
        });
        let f = Rc::downgrade(&form);
        glib::timeout_add_local_once(NOT_YET, move || {
            if let Some(f) = f.upgrade() {
                f.read.set(true);
                f.stand();
            }
        });
        form
    }

    fn ready(&self, ready: bool) {
        self.ready.set(ready);
        self.stand();
    }

    fn stand(&self) {
        let busy = self.busy.get();
        self.yes
            .set_sensitive(self.ready.get() && self.read.get() && !busy);
        self.no.set_sensitive(!busy);
        self.body.set_sensitive(!busy);
    }

    /// Under way, as `words` say.
    fn begins(&self, words: &str) {
        self.busy.set(true);
        self.says.remove_css_class("error");
        self.says.set_text(words);
        self.spinner.set_visible(true);
        self.spinner.start();
        self.going.set_visible(true);
        self.makes_room();
        self.stand();
    }

    /// As tall as it needs to be now, so that what is said under the
    /// question does not cover it.
    fn makes_room(&self) {
        self.win.set_default_size(self.win.width().max(1), -1);
    }

    /// It is over, and this went wrong, where anything did.
    fn ends(&self, wrong: Option<&str>) {
        self.busy.set(false);
        self.spinner.stop();
        self.spinner.set_visible(false);
        self.says.set_text(wrong.unwrap_or_default());
        self.says.add_css_class("error");
        self.going.set_visible(wrong.is_some());
        self.makes_room();
        self.stand();
    }
}

/// The questions that come in a window of their own: each comes up by
/// itself once. Closed unanswered it waits, and a card says so, with
/// Answer….
pub(super) fn draw(ui: &Rc<Ui>, q: &iface::AppQuestion, list: &[Conversation]) {
    let now = ui.state.borrow().asking.get(&q.id).map(|o| o.now.clone());
    if let Some(now) = now {
        now(q);
        return;
    }
    // Answered from a window closed since: it says how it went.
    let doing = ui.state.borrow().answering.get(&q.id).cloned();
    if let Some(doing) = doing {
        waiting_card(ui, &[asking::waits_line(q), doing], Vec::new());
        return;
    }
    if ui.state.borrow_mut().allow_shown.insert(q.id) {
        open(ui, q, list);
        return;
    }
    let (u, asked, list) = (ui.clone(), q.clone(), list.to_vec());
    let answer: CardAct = Rc::new(move |_| open(&u, &asked, &list));
    waiting_card(
        ui,
        &[asking::waits_line(q)],
        vec![(programs::ANSWER, answer)],
    );
}

/// Closes the windows of questions that wait no more: answered elsewhere,
/// the space left on another device, or the program gone. One under way
/// closes itself.
pub(super) fn close_answered(ui: &Rc<Ui>, questions: &[iface::AppQuestion]) {
    let gone: Vec<Rc<Form>> = {
        let s = ui.state.borrow();
        let waits = |id: &u64| questions.iter().any(|q| q.id == *id);
        let open = s.asking.iter().filter(|(id, _)| !waits(id));
        open.map(|(_, o)| o.form.clone()).collect()
    };
    for f in gone.iter().filter(|f| !f.busy.get()) {
        f.win.close();
    }
}

fn open(ui: &Rc<Ui>, q: &iface::AppQuestion, list: &[Conversation]) {
    let already = ui.state.borrow().asking.get(&q.id).map(|o| o.form.clone());
    if let Some(f) = already {
        f.win.present();
        return;
    }
    let asked = if &*q.asks == "leave" {
        leave_window(ui, Asker::Program(Box::new(q.clone())), Leaving::asked(q))
    } else {
        share_window(ui, q, list)
    };
    let id = q.id;
    let u = ui.clone();
    let win = asked.form.win.clone();
    win.connect_close_request(move |_| {
        u.state.borrow_mut().asking.remove(&id);
        refresh(&u);
        glib::Propagation::Proceed
    });
    ui.state.borrow_mut().asking.insert(id, asked);
    win.present();
}

/// Sends the yes of a program's question, with `doing` in its window until
/// the reply; the window closes once it is done.
fn answer(
    ui: &Rc<Ui>,
    form: &Rc<Form>,
    args: iface::AppAnswerArgs,
    doing: &str,
    refused: impl Fn(&crate::api::Refused) -> bool + 'static,
) {
    let id = args.id.unwrap_or_default();
    form.begins(doing);
    let mut s = ui.state.borrow_mut();
    s.answering.insert(id, doing.to_owned());
    drop(s);
    let (u, f) = (ui.clone(), form.clone());
    glib::spawn_future_local(async move {
        let r = service::refused_typed(args).await;
        u.state.borrow_mut().answering.remove(&id);
        match r {
            Ok(_) => {
                f.busy.set(false);
                f.win.close();
            }
            Err(r) => {
                let why = asking::failed_line(&r.why);
                if !f.win.is_visible() {
                    say(&u, &why, None);
                } else if refused(&r) {
                    f.ends(None);
                } else {
                    f.ends(Some(&why));
                }
            }
        }
        refresh(&u);
    });
}

/// The no of a program's question.
fn no(ui: &Rc<Ui>, form: &Rc<Form>, id: u64) {
    let (u, f) = (ui.clone(), Rc::downgrade(form));
    form.no.connect_clicked(move |b| {
        b.set_sensitive(false);
        answer_app(&u, app_answer(id, false, None, &[], None));
        if let Some(f) = f.upgrade() {
            f.win.close();
        }
    });
}

/// Words that can be selected, and take no keyboard for it.
fn words(text: &str, classes: &[&str]) -> gtk::Label {
    let l = label(text, classes);
    l.set_selectable(true);
    l.set_focusable(false);
    l
}

/// What the window asks, and what it says of it.
fn head(form: &Form, title: &str, says: &[&str]) {
    let t = words(title, &["title-3"]);
    form.body.append(&t);
    for s in says {
        form.body.append(&words(s, &["dim-label"]));
    }
}

/// Which program asks, last and small, and its file for whoever wants it.
fn asked_by(form: &Form, q: &iface::AppQuestion) {
    let by = words(&programs::asked_by(q), &["dim-label", "caption"]);
    by.set_margin_top(6);
    form.body.append(&by);
    if let Some(d) = program_details(q) {
        form.body.append(&d);
    }
}

// ---- Deleting and leaving ----

/// Who asks whether to delete or leave something.
enum Asker {
    Program(Box<iface::AppQuestion>),
    /// The person, from Preferences.
    Person([u8; 32]),
}

/// Whether to delete or leave something, the one question however it is
/// reached: Cancel, and Delete or Leave. What the service asks back is
/// asked in the same window, and sent with the next yes.
fn leave_window(ui: &Rc<Ui>, asker: Asker, leaving: Leaving) -> Open {
    let over = matches!(asker, Asker::Person(_));
    let form = Form::new(ui, over, &leaving.title(), leaving.yes());
    form.yes.add_css_class("destructive-action");
    let asker = Rc::new(asker);
    let shown = Rc::new(RefCell::new(leaving));
    let chosen: Ticked<[u8; 8]> = Rc::default();
    let draw: Rc<dyn Fn()> = {
        let (f, shown, chosen) = (Rc::downgrade(&form), shown.clone(), chosen.clone());
        let asker = asker.clone();
        Rc::new(move || {
            if let Some(f) = f.upgrade() {
                draw_leaving(&f, &shown.borrow(), &chosen);
                if let Asker::Program(q) = &*asker {
                    asked_by(&f, q);
                }
            }
        })
    };
    draw();
    let again = {
        let (shown, draw) = (shown.clone(), draw.clone());
        move |r: &crate::api::Refused| {
            let Some(now) = shown.borrow().again(r) else {
                return false;
            };
            // Asked the same again, the person needs the service's words.
            if *shown.borrow() == now {
                return false;
            }
            *shown.borrow_mut() = now;
            draw();
            true
        }
    };
    let (u, f, l, a) = (
        ui.clone(),
        Rc::downgrade(&form),
        shown.clone(),
        asker.clone(),
    );
    form.yes.connect_clicked(move |_| {
        let Some(f) = f.upgrade() else { return };
        let admins = chosen.borrow().clone();
        let (doing, told) = (l.borrow().doing(), !l.borrow().relayed.is_empty());
        match &*a {
            Asker::Program(q) => {
                let args = asking::leave_it(q.id, &admins, told);
                answer(&u, &f, args, doing, again.clone());
            }
            Asker::Person(space) => {
                let left = l.borrow().clone();
                f.begins(doing);
                let (u, space, again) = (u.clone(), *space, again.clone());
                glib::spawn_future_local(async move {
                    leave_app(
                        &u,
                        &f,
                        space,
                        &left,
                        app_leave(&space, &admins, told),
                        again,
                    )
                    .await
                });
            }
        }
    });
    match &*asker {
        Asker::Program(q) => no(ui, &form, q.id),
        Asker::Person(_) => {
            let f = Rc::downgrade(&form);
            form.no.connect_clicked(move |_| {
                if let Some(f) = f.upgrade() {
                    f.win.close();
                }
            });
        }
    }
    // Someone joined it, or left it, while it was asked.
    let f = Rc::downgrade(&form);
    let now: Rc<dyn Fn(&iface::AppQuestion)> = Rc::new(move |q| {
        let mut new = Leaving::asked(q);
        let busy = f.upgrade().is_none_or(|f| f.busy.get());
        if new.relayed.is_empty() {
            new.relayed = shown.borrow().relayed.clone();
        }
        if !busy && *shown.borrow() != new {
            *shown.borrow_mut() = new;
            draw();
        }
    });
    Open { form, now }
}

fn draw_leaving(form: &Rc<Form>, l: &Leaving, chosen: &Ticked<[u8; 8]>) {
    clear(&form.body);
    form.win.set_title(Some(&l.title()));
    form.yes.set_label(l.yes());
    head(form, &l.title(), &[l.says()]);
    {
        let mut c = chosen.borrow_mut();
        c.retain(|id| l.choose.iter().any(|(x, _)| x == id));
        if let ([(only, _)], true) = (&l.choose[..], c.is_empty()) {
            c.push(*only);
        }
    }
    form.ready(l.choose.is_empty() || !chosen.borrow().is_empty());
    if !l.choose.is_empty() {
        let who = words(asking::WHO_LOOKS_AFTER, &["heading"]);
        who.set_margin_top(6);
        form.body.append(&who);
        for (id, name) in &l.choose {
            let tick = wrapping_tick(name);
            tick.set_active(chosen.borrow().contains(id));
            let (f, chosen, id) = (Rc::downgrade(form), chosen.clone(), *id);
            tick.connect_toggled(move |t| {
                let mut c = chosen.borrow_mut();
                c.retain(|x| *x != id);
                if t.is_active() {
                    c.push(id);
                }
                if let Some(f) = f.upgrade() {
                    f.ready(!c.is_empty());
                }
            });
            form.body.append(&tick);
        }
    }
    for line in l.may_lose_touch() {
        form.body.append(&words(&line, &["warning"]));
    }
}

/// `app-leave`, from Preferences: said there once it is done.
async fn leave_app(
    ui: &Rc<Ui>,
    form: &Rc<Form>,
    space: [u8; 32],
    left: &Leaving,
    args: iface::AppLeaveArgs,
    again: impl Fn(&crate::api::Refused) -> bool,
) {
    match service::refused_typed(args).await {
        Ok(v) => {
            let p = &ui.settings;
            p.taken_left.borrow_mut().insert(space, left.name.clone());
            *p.taken_drawn.borrow_mut() = None;
            form.ends(None);
            form.win.close();
            say(
                ui,
                &programs::left_line(&left.name, left.alone, &v.admins),
                None,
            );
            refresh(ui);
        }
        Err(r) if again(&r) => form.ends(None),
        Err(r) => form.ends(Some(&asking::failed_line(&r.why))),
    }
}

/// Leave…, from Preferences: asked by who is in it.
pub(super) fn leave_from_preferences(
    ui: &Rc<Ui>,
    space: [u8; 32],
    name: &str,
    members: &[iface::Member],
) {
    let form = leave_window(ui, Asker::Person(space), Leaving::of(name, members)).form;
    form.no.grab_focus();
    held_while_open(&form);
}

/// Shows a window of the person's own asking. Its buttons act while it is
/// open, and hold on to nothing after.
fn held_while_open(form: &Rc<Form>) {
    form.win.present();
    let held = Cell::new(Some(form.clone()));
    form.win.connect_close_request(move |_| {
        let form = held.take();
        glib::idle_add_local_once(move || drop(form));
        glib::Propagation::Proceed
    });
}

/// Rename…, from Preferences: the person's own name for something a program
/// keeps, and, where `others` are in it, whom it reaches.
pub(super) fn rename_window(ui: &Rc<Ui>, space: [u8; 32], name: &str, others: bool) {
    let title = asking::rename_title(name);
    let form = Form::new(ui, true, &title, asking::RENAME);
    form.yes.add_css_class("suggested-action");
    head(&form, &title, &[]);
    let of = label(asking::YOUR_NAME, &["heading"]);
    form.body.append(&of);
    let entry = gtk::Entry::builder()
        .max_length(asking::LONGEST_NAME)
        .truncate_multiline(false)
        .activates_default(true)
        .text(name)
        .build();
    entry.update_property(&[Property::Label(asking::YOUR_NAME)]);
    of.set_mnemonic_widget(Some(&entry));
    form.body.append(&entry);
    if others {
        form.body
            .append(&words(asking::RENAME_SAYS, &["dim-label"]));
    }
    form.win.set_default_widget(Some(&form.yes));
    let named = |e: &gtk::Entry| !e.text().trim().is_empty();
    form.ready(named(&entry));
    let f = Rc::downgrade(&form);
    entry.connect_changed(move |e| {
        if let Some(f) = f.upgrade() {
            f.ready(named(e));
        }
    });
    let f = Rc::downgrade(&form);
    form.no.connect_clicked(move |_| {
        if let Some(f) = f.upgrade() {
            f.win.close();
        }
    });
    let (u, f, e) = (ui.clone(), Rc::downgrade(&form), entry.downgrade());
    form.yes.connect_clicked(move |_| {
        let (Some(f), Some(e)) = (f.upgrade(), e.upgrade()) else {
            return;
        };
        let args = asking::rename(&space, &e.text());
        f.begins(asking::RENAMING);
        let u = u.clone();
        glib::spawn_future_local(async move {
            match service::asked(args).await {
                Ok(_) => {
                    f.ends(None);
                    f.win.close();
                }
                Err(why) => f.ends(Some(&asking::failed_line(&why))),
            }
            refresh(&u);
        });
    });
    held_while_open(&form);
    // Whole, so that a new one is typed over it.
    entry.grab_focus();
}

/// A tick whose words take as many lines as they need.
fn wrapping_tick(words: &str) -> gtk::CheckButton {
    let l = label(words, &[]);
    l.set_margin_start(4);
    let tick = gtk::CheckButton::builder().child(&l).build();
    note_words(&tick, words);
    tick.update_property(&[Property::Label(words)]);
    tick
}

// ---- Sharing, and sending a copy ----

/// One of two ways, with what it means under it.
fn way(title: &str, says: &str) -> gtk::CheckButton {
    let both = column(2);
    both.set_margin_start(4);
    both.append(&label(title, &["heading"]));
    both.append(&label(says, &["dim-label"]));
    let b = gtk::CheckButton::builder().child(&both).build();
    b.update_property(&[Property::Label(title), Property::Description(says)]);
    note_words(&b, title);
    b
}

/// Whether to share something or to send a copy of it, then with whom: a
/// program's `share`, or `send-copy`, which is the second alone.
fn share_window(ui: &Rc<Ui>, q: &iface::AppQuestion, list: &[Conversation]) -> Open {
    let id = q.id;
    let people: Vec<([u8; 8], String)> = list
        .iter()
        .filter(|c| !c.is_group() && c.open())
        .filter_map(|c| c.chat.person().map(|p| (p, c.name.clone())))
        .collect();
    let to = q.spaces.clone().unwrap_or_default();
    let may_share = &*q.asks == "share";
    let may_copy = q.copy.is_some();
    let (nobody, nowhere) = (people.is_empty(), to.is_empty());
    let form = Form::new(ui, false, &asking::share_title(q), model::APP_SHARE);
    form.yes.add_css_class("suggested-action");
    let holds = q
        .copy
        .as_ref()
        .and_then(|c| asking::holds_line(c.holds.as_deref(), c.size));
    let title = words(&asking::share_title(q), &["title-3"]);
    form.body.append(&title);
    if let Some(h) = &holds {
        form.body.append(&words(h, &["dim-label"]));
    }
    no(ui, &form, id);
    // The person may rename it meanwhile, here or on another device.
    let name = Rc::new(RefCell::new(q.space_name.clone()));

    // With whom, for each way: as tall as the taller of the two from the
    // start, since a window keeps the height it opened with.
    let whom = gtk::Stack::new();
    whom.set_vhomogeneous(true);
    whom.set_hhomogeneous(true);
    let picked: Ticked<[u8; 8]> = Rc::default();
    let role = Rc::new(Cell::new(model::app_role_at(q.role.as_deref())));
    let going: Rc<Cell<Option<usize>>> = Rc::default();
    let copying = Rc::new(Cell::new(!may_share || (nobody && !nowhere)));
    let stands: Rc<dyn Fn()> = {
        let (f, picked, going) = (Rc::downgrade(&form), picked.clone(), going.clone());
        let (copying, whom) = (copying.clone(), whom.downgrade());
        Rc::new(move || {
            let (Some(f), Some(whom)) = (f.upgrade(), whom.upgrade()) else {
                return;
            };
            let copy = copying.get();
            whom.set_visible_child_name(if copy { "copy" } else { "share" });
            f.yes
                .set_label(if copy { asking::SEND } else { model::APP_SHARE });
            f.ready(if copy {
                going.get().is_some()
            } else {
                !picked.borrow().is_empty()
            });
        })
    };
    let share = column(4);
    let mut note = None;
    if nobody {
        share.append(&words(programs::NOBODY_TO_SHARE_WITH, &[]));
    } else {
        note = Some(whom_to_share_with(
            &share, &name, &people, &picked, &role, &stands,
        ));
    }
    let now: Rc<dyn Fn(&iface::AppQuestion)> = {
        let f = Rc::downgrade(&form);
        Rc::new(move |q| {
            let says = asking::share_title(q);
            title.set_text(&says);
            if let Some(f) = f.upgrade() {
                f.win.set_title(Some(&says));
            }
            name.replace(q.space_name.clone());
            if let Some(note) = &note {
                note();
            }
        })
    };
    if may_share {
        whom.add_named(&share, Some("share"));
    }
    let copy = column(4);
    if nowhere {
        copy.append(&words(asking::NOBODY_TO_SEND_TO, &[]));
    } else {
        copy.append(&words(asking::SEND_TO, &["heading"]));
        let mut first: Option<gtk::CheckButton> = None;
        for (i, sp) in to.iter().enumerate() {
            let pick = wrapping_tick(&programs::target_words(sp));
            match &first {
                Some(f) => pick.set_group(Some(f)),
                None => first = Some(pick.clone()),
            }
            let (going, stands) = (going.clone(), stands.clone());
            pick.connect_toggled(move |b| {
                if b.is_active() {
                    going.set(Some(i));
                    stands();
                }
            });
            copy.append(&pick);
        }
    }
    if may_copy {
        whom.add_named(&copy, Some("copy"));
    }
    if may_share && may_copy {
        let one = way(asking::SHARE_IT, asking::SHARE_IT_SAYS);
        let other = way(asking::SEND_COPY, asking::SEND_COPY_SAYS);
        other.set_group(Some(&one));
        if copying.get() {
            other.set_active(true);
        } else {
            one.set_active(true);
        }
        let (copying, stands) = (copying.clone(), stands.clone());
        other.connect_toggled(move |b| {
            copying.set(b.is_active());
            stands();
        });
        form.body.append(&one);
        form.body.append(&other);
    } else if may_copy {
        form.body.append(&words(asking::SEND_COPY_SAYS, &[]));
    }
    whom.set_margin_top(6);
    form.body.append(&whom);
    stands();
    asked_by(&form, q);

    // With nobody at all there is one thing to do first.
    if nobody && nowhere {
        form.no.set_label(programs::NOT_NOW);
        form.yes.set_label(programs::INVITE_SOMEONE);
        form.ready(true);
        let (u, f) = (ui.clone(), Rc::downgrade(&form));
        form.yes.connect_clicked(move |_| {
            answer_app(&u, app_answer(id, false, None, &[], None));
            gio::prelude::ActionGroupExt::activate_action(&u.app, "invite", None);
            if let Some(f) = f.upgrade() {
                f.win.close();
            }
        });
        return Open { form, now };
    }
    let (u, f, asked) = (ui.clone(), Rc::downgrade(&form), q.clone());
    form.yes.connect_clicked(move |_| {
        let Some(f) = f.upgrade() else { return };
        let (args, doing) = if copying.get() {
            let Some(sp) = going.get().and_then(|i| to.get(i)) else {
                return;
            };
            (asking::copy_to(&asked, &sp.space), asking::SENDING)
        } else {
            let role = model::APP_ROLES.get(role.get() as usize).map(|r| r.0);
            let args = app_answer(id, true, None, &picked.borrow(), role);
            (args, asking::SHARING)
        };
        answer(&u, &f, args, doing, |_| false);
    });
    Open { form, now }
}

/// The people it may be shared with, what they will see of it, and what
/// they may do. Answers what says that anew, by the `name` it has then.
fn whom_to_share_with(
    col: &gtk::Box,
    name: &Rc<RefCell<Option<String>>>,
    people: &[([u8; 8], String)],
    picked: &Ticked<[u8; 8]>,
    role: &Rc<Cell<u32>>,
    stands: &Rc<dyn Fn()>,
) -> Rc<dyn Fn()> {
    col.append(&words(model::APP_WITH, &["heading"]));
    // The note on every add (D241, D254), of whoever is ticked.
    let note = words("", &["dim-label", "small"]);
    let says: Rc<dyn Fn()> = {
        let (people, name) = (people.to_vec(), name.clone());
        let (note, picked) = (note.clone(), picked.clone());
        Rc::new(move || {
            let at = |p: &[u8; 8]| people.iter().find(|(x, _)| x == p);
            let picked = picked.borrow();
            let names = picked.iter().filter_map(|p| at(p).map(|(_, n)| n.clone()));
            let names: Vec<String> = names.collect();
            note.set_text(&model::app_history_note(&names, name.borrow().as_deref()));
        })
    };
    says();
    for (p, name) in people.iter().cloned() {
        let tick = wrapping_tick(&name);
        let (picked, stands) = (picked.clone(), stands.clone());
        let says = says.clone();
        tick.connect_toggled(move |t| {
            {
                let mut now = picked.borrow_mut();
                now.retain(|x| *x != p);
                if t.is_active() {
                    now.push(p);
                }
            }
            says();
            stands();
        });
        col.append(&tick);
    }
    col.append(&note);
    // The program's suggestion first.
    let mut first: Option<gtk::CheckButton> = None;
    for (i, (_, words)) in model::APP_ROLES.iter().enumerate() {
        let b = wrapping_tick(words);
        match &first {
            Some(f) => b.set_group(Some(f)),
            None => {
                b.set_margin_top(6);
                first = Some(b.clone());
            }
        }
        b.set_active(i as u32 == role.get());
        let role = role.clone();
        b.connect_toggled(move |b| {
            if b.is_active() {
                role.set(i as u32);
            }
        });
        col.append(&b);
    }
    says
}

// ---- A copy in a conversation ----

/// What opens a kept copy on this device.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Opener {
    /// A program here has the person's things of its application.
    here: bool,
    /// The desktop entry it is started by, where one is known.
    entry: Option<String>,
}

/// What opens each application's things, by the application.
pub(super) type Openers = std::collections::HashMap<[u8; 32], Opener>;

/// What opens each application's things on this computer, where the conversation shows a copy that is kept.
pub(super) async fn openers(ui: &Rc<Ui>, chat: &str, said: &[Message]) -> Openers {
    let kept = |m: &Message| m.copy.as_ref().is_some_and(|c| c.kept.is_some());
    if !said.iter().any(kept) {
        return Openers::new();
    }
    let Ok(all) = service::asked(iface::ApprovalsArgs::new()).await else {
        return Openers::new();
    };
    // Looked for once while the conversation is on show: it goes through
    // everything installed.
    let mut found = ui.chat.starts.borrow_mut();
    if found.0 != chat {
        *found = (chat.to_owned(), Default::default());
    }
    let mut entry = |p: &String| {
        let known = found.1.entry(p.clone());
        known.or_insert_with(|| starts(p)).clone()
    };
    asking::programs_of(&all.approvals)
        .into_iter()
        .map(|(app, programs)| {
            let entry = programs.iter().find_map(&mut entry);
            (app, Opener { here: true, entry })
        })
        .collect()
}

/// The desktop entry that starts the program at `path`: the one whose
/// command is that file. Where several are, as of an interpreter that runs
/// them all, none is known to be it.
fn starts(path: &str) -> Option<String> {
    let real = std::fs::canonicalize(path).ok()?;
    let runs = |a: &gio::AppInfo| {
        // Its command line and not its `executable`, which some entries
        // have none of.
        a.commandline()
            .and_then(|c| glib::shell_parse_argv(c).ok())
            .and_then(|c| c.into_iter().next())
            .and_then(glib::find_program_in_path)
            .and_then(|p| std::fs::canonicalize(p).ok())
            .is_some_and(|p| p == real)
    };
    let all = gio::AppInfo::all();
    let mut of = all.iter().filter(|a| a.should_show() && runs(a));
    match (of.next(), of.next()) {
        (Some(a), None) => a.id().map(|id| id.to_string()),
        _ => None,
    }
}

fn start(ui: &Rc<Ui>, entry: &str) {
    let app = gio::AppInfo::all()
        .into_iter()
        .find(|a| a.id().is_some_and(|id| id == entry));
    let started = app.map(|a| a.launch(&[], None::<&gio::AppLaunchContext>));
    if !matches!(started, Some(Ok(()))) {
        say(ui, programs::LINK_GONE, None);
    }
}

/// What a copy's card is drawn from beside its message: how keeping it
/// goes, and what opens it here.
pub(super) type Drawn = (Option<Keeping>, Opener);

pub(super) fn drawn_from(ui: &Ui, m: &Message) -> Option<Drawn> {
    let c = m.copy.as_ref()?;
    let opener = ui.chat.openers.borrow().get(&c.application).cloned();
    Some((
        ui.state.borrow().keeping.get(&m.id).cloned(),
        opener.unwrap_or_default(),
    ))
}

/// The card of a copy (D368): what it is of, what it holds, and what can
/// be done with it. `from` sent it.
pub(super) fn copy_card(ui: &Rc<Ui>, m: &Message, from: &str) -> Option<gtk::Box> {
    let c = m.copy.as_deref()?;
    let (keeping, opener) = drawn_from(ui, m)?;
    let card = column(8);
    card.add_css_class("copy-card");
    let top = row(10);
    let icon = gtk::Image::from_icon_name(if c.thing {
        "text-x-generic-symbolic"
    } else {
        "view-list-symbolic"
    });
    icon.set_pixel_size(24);
    icon.set_valign(gtk::Align::Center);
    top.append(&icon);
    let of = column(0);
    of.append(&words(&asking::copy_title(c), &["heading"]));
    if let Some(h) = asking::holds_line(c.holds.as_deref(), c.size) {
        of.append(&words(&h, &["dim-label", "small"]));
    }
    top.append(&of);
    card.append(&top);

    let pressed = |b: &gtk::Button, says: &str, does: Box<dyn Fn()>| {
        b.set_halign(gtk::Align::Start);
        let whole = format!("{says}: {}", asking::copy_title(c));
        b.update_property(&[Property::Label(&whole)]);
        note_words(b, says);
        b.connect_clicked(move |_| does());
    };
    // A button whose words wrap, for a list's name may be long.
    let button = |says: &str| {
        let l = label(says, &[]);
        l.set_justify(gtk::Justification::Center);
        gtk::Button::builder().child(&l).build()
    };
    let keeps = |into: Option<[u8; 32]>| -> Box<dyn Fn()> {
        let (u, id, from) = (ui.clone(), m.id, from.to_owned());
        Box::new(move || keep(&u, id, into, false, &from))
    };
    let offer = asking::offer(c, m.mine);
    match (&offer, &keeping) {
        (Offer::Nothing, _) => {}
        (Offer::In(at), _) => {
            let says = asking::kept_in(at);
            match &opener.entry {
                Some(entry) => {
                    let b = button(&says);
                    let (u, entry) = (ui.clone(), entry.clone());
                    pressed(&b, &says, Box::new(move || start(&u, &entry)));
                    card.append(&b);
                }
                None => card.append(&words(&says, &[])),
            }
            if !opener.here {
                card.append(&words(&asking::opens_with(from), &["dim-label", "small"]));
            }
        }
        (_, Some(Keeping::Fetching)) => {
            let going = row(8);
            let spinner = gtk::Spinner::new();
            spinner.start();
            going.append(&spinner);
            going.append(&words(asking::FETCHING, &["dim-label"]));
            card.append(&going);
        }
        (_, Some(Keeping::Damaged)) => {
            card.append(&words(asking::DAMAGED, &["dim-label"]));
        }
        (Offer::Keep, _) => {
            let b = button(asking::KEEP);
            pressed(&b, asking::KEEP, keeps(None));
            card.append(&b);
        }
        (Offer::AddTo(at), _) => {
            let says = asking::add_to(at);
            let b = button(&says);
            pressed(&b, &says, keeps(Some(at.space)));
            card.append(&b);
        }
        (Offer::Which(all), _) => card.append(&which(ui, m, c, all, from)),
    }
    if let (Offer::Keep | Offer::AddTo(_) | Offer::Which(_), Some(Keeping::Failed(why))) =
        (&offer, &keeping)
    {
        card.append(&words(why, &["dim-label", "small"]));
    }
    Some(card)
}

/// Keep it in…, and those to choose from, and a new one.
fn which(
    ui: &Rc<Ui>,
    m: &Message,
    c: &iface::MessageCopy,
    all: &[iface::AppSpace],
    from: &str,
) -> gtk::MenuButton {
    let choices = column(2);
    let menu = gtk::Popover::new();
    let b = gtk::MenuButton::builder()
        .label(asking::KEEP_IN)
        .popover(&menu)
        .halign(gtk::Align::Start)
        .build();
    let whole = format!("{}: {}", asking::KEEP_IN, asking::copy_title(c));
    b.update_property(&[Property::Label(&whole)]);
    note_words(&b, asking::KEEP_IN);
    let choice = |says: &str, into: Option<[u8; 32]>| {
        let one = gtk::Button::builder().child(&label(says, &[])).build();
        one.add_css_class("flat");
        one.update_property(&[Property::Label(says)]);
        note_words(&one, says);
        let (u, id, from, menu) = (ui.clone(), m.id, from.to_owned(), menu.downgrade());
        one.connect_clicked(move |_| {
            if let Some(menu) = menu.upgrade() {
                menu.popdown();
            }
            keep(&u, id, into, into.is_none(), &from);
        });
        choices.append(&one);
    };
    for s in all {
        choice(asking::place(s), Some(s.space));
    }
    choices.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    choice(asking::A_NEW_ONE, None);
    menu.set_child(Some(&bounded(&choices, 320)));
    // As wide as its longest name, within reason.
    choices.set_size_request(220, -1);
    b
}

/// `copy-keep`: fetches the copy and keeps it, the card saying so
/// meanwhile, and why not where it could not be.
fn keep(ui: &Rc<Ui>, message: [u8; 16], into: Option<[u8; 32]>, new: bool, from: &str) {
    let Some(c) = who(ui).and_then(|id| person(ui, &id)) else {
        return;
    };
    {
        let mut s = ui.state.borrow_mut();
        if s.keeping.get(&message) == Some(&Keeping::Fetching) {
            return;
        }
        s.keeping.insert(message, Keeping::Fetching);
    }
    // Once the press is over: what is pressed goes with the drawing.
    let (u, now) = (ui.clone(), c.clone());
    glib::idle_add_local_once(move || redraw_copies(&u, &now));
    let args = copy_keep(c.chat.who().or_else(|| c.chat.group()), &message, into, new);
    let (u, from) = (ui.clone(), from.to_owned());
    glib::spawn_future_local(async move {
        let kept = service::asked(args).await;
        let kept_now = kept.is_ok();
        {
            let mut s = u.state.borrow_mut();
            match kept {
                Ok(_) => s.keeping.remove(&message),
                Err(why) => s.keeping.insert(message, asking::not_kept(&why, &from)),
            };
        }
        if !kept_now || !load_messages(&u, &c.id).await {
            redraw_copies(&u, &c);
        }
    });
}

/// The conversation as it is, drawn again for how keeping a copy goes.
fn redraw_copies(ui: &Rc<Ui>, c: &Conversation) {
    let said = ui.chat.shown.borrow().clone();
    let on_show = who(ui).as_deref() == Some(c.id.as_str());
    if let Some(said) = said.filter(|_| on_show) {
        draw_chat(ui, c, said);
    }
}
