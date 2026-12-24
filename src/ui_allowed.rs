//! Preferences › Programs: the first page, whose rows open the others, and
//! the pages over it, each with its way back, as Preferences has them
//! (`AdwPreferencesDialog::push_subpage`). What each shows, and what it
//! asks of the service, is `allowed.rs`'s.
//!
//! A page is drawn again only when what it shows changes, and stays where
//! it was. What the person changes is shown at once, and the service is
//! told of one change after another; what it says of them meanwhile, which
//! would show the old for a moment, is let pass.

use std::collections::{HashMap, VecDeque};

use super::*;
use crate::allowed::{self, Allowed, At, By, First, Held, Key, Want};

pub(super) struct Page {
    page: adw::PreferencesPage,
    /// The first page's groups, and what they were drawn from.
    groups: RefCell<Vec<adw::PreferencesGroup>>,
    first: RefCell<Option<First>>,
    held: RefCell<Held>,
    /// The pages over it, the last on top.
    open: RefCell<Vec<Rc<Open>>>,
    /// How many changes the person made, and those not sent yet.
    changes: Cell<u64>,
    to_send: RefCell<VecDeque<Job>>,
    sending: Cell<bool>,
}

struct Open {
    at: At,
    nav: adw::NavigationPage,
    title: adw::WindowTitle,
    body: adw::PreferencesPage,
    groups: RefCell<Vec<adw::PreferencesGroup>>,
    drawn: RefCell<Option<Drawn>>,
}

/// What a page shows, and whom in it the person has invited.
type Drawn = (allowed::Page, Vec<[u8; 8]>);

/// A change of the person's, to send.
#[derive(Clone, PartialEq)]
enum Job {
    /// What a program has of a kind, as it is when it is sent.
    Kind(Key, [u8; 32]),
    Revoke([u8; 16]),
    Taken([u8; 16]),
}

pub(super) fn build() -> Page {
    Page {
        page: adw::PreferencesPage::builder()
            .title("Programs")
            .icon_name("application-x-executable-symbolic")
            .build(),
        groups: RefCell::default(),
        first: RefCell::default(),
        held: RefCell::default(),
        open: RefCell::default(),
        changes: Cell::default(),
        to_send: RefCell::default(),
        sending: Cell::default(),
    }
}

impl Page {
    pub(super) fn page(&self) -> &adw::PreferencesPage {
        &self.page
    }
}

/// Preferences closed: it opens at its first page again.
pub(super) fn closed(ui: &Rc<Ui>) {
    let open = std::mem::take(&mut *ui.settings.allowed.open.borrow_mut());
    for _ in open {
        ui.prefs.pop_subpage();
    }
}

/// Asks for all of it, and draws what changed.
pub(super) async fn load(ui: &Rc<Ui>, reviews: u64) {
    let p = &ui.settings.allowed;
    let seen = p.changes.get();
    let Ok(allowed) = service::asked(iface::ApprovalsArgs::new()).await else {
        return;
    };
    // A service from before D366 does not say who is in a space.
    let older = allowed.refused.is_none();
    let (refused, approvals) = (allowed.refused.unwrap_or_default(), allowed.approvals);
    let taken = service::asked(iface::AppTakenArgs::new()).await.ok();
    let taken = taken.map(|t| t.taken).unwrap_or_default();
    // Who is in each, and whether it ended.
    let single = |a: &iface::ApprovalShown| a.space.filter(|_| a.under.is_none() && !a.revoked);
    let of_kinds = approvals.iter().filter_map(|a| a.spaces.as_ref());
    let of_kinds = of_kinds.chain(refused.iter().map(|r| &r.spaces));
    let spaces = of_kinds.flatten().map(|s| s.space);
    let spaces = spaces.chain(approvals.iter().filter_map(single));
    let joined = taken.iter().filter(|t| t.left != Some(true));
    let mut asked: HashMap<[u8; 32], Option<iface::AppMembersReply>> = HashMap::new();
    for space in spaces.chain(joined.map(|t| t.space)) {
        if let std::collections::hash_map::Entry::Vacant(e) = asked.entry(space) {
            e.insert(service::asked(app_members(&space)).await.ok());
        }
    }
    let members = |s: &[u8; 32]| asked.get(s).and_then(Option::as_ref);
    let programs = allowed::programs(&approvals, &refused, |s| older || members(s).is_some());
    let things = allowed::things(&programs, &taken).into_iter();
    let things = things.map(|t| match members(&t.space) {
        Some(r) => allowed::with_members(t, r),
        None => t,
    });
    let held = Held {
        things: things.collect(),
        programs,
        deleted: deleted_ui::rows(reviews).await,
    };
    // Asked before the person changed something: asked again after it.
    if p.changes.get() == seen && !p.sending.get() {
        *p.held.borrow_mut() = held;
        redraw(ui);
    }
}

/// Draws the pages open over the first one again, whatever is on them.
pub(super) fn draw_again(ui: &Rc<Ui>) {
    for o in ui.settings.allowed.open.borrow().iter() {
        *o.drawn.borrow_mut() = None;
    }
    redraw(ui);
}

/// Draws what changed, on the first page and on those over it. One whose
/// program, or whose thing, is gone closes.
fn redraw(ui: &Rc<Ui>) {
    let p = &ui.settings.allowed;
    let first = p.held.borrow().first();
    if p.first.borrow().as_ref() != Some(&first) {
        *p.first.borrow_mut() = Some(first.clone());
        fill(ui, &p.page, &p.groups, first_groups(ui, &first));
    }
    loop {
        let Some(top) = p.open.borrow().last().cloned() else {
            return;
        };
        if shown(ui, &top.at).is_some() {
            break;
        }
        p.open.borrow_mut().pop();
        ui.prefs.pop_subpage();
    }
    let open = p.open.borrow().clone();
    for o in open {
        let Some(now) = shown(ui, &o.at) else {
            continue;
        };
        if o.drawn.borrow().as_ref() == Some(&now) {
            continue;
        }
        o.nav.set_title(now.0.title());
        o.title.set_title(now.0.title());
        if let allowed::Page::Kind { program, .. } = &now.0 {
            o.title.set_subtitle(program);
        }
        *o.drawn.borrow_mut() = Some(now.clone());
        fill(ui, &o.body, &o.groups, groups(ui, &o.at, &now));
    }
}

fn shown(ui: &Rc<Ui>, at: &At) -> Option<Drawn> {
    let held = ui.settings.allowed.held.borrow();
    let others = |t: &allowed::Thing| -> Vec<String> {
        let named = named_members(ui, &t.name, &t.members);
        let there = t.members.iter().zip(named);
        there
            .filter(|(m, _)| !m.you && model::still_in(m))
            .map(|(_, n)| n.said())
            .collect()
    };
    let page = held.page(at, others)?;
    let invited = match &page {
        allowed::Page::Thing { thing, .. } => {
            let listed = &ui.state.borrow().space_invitations;
            let mine = |m: &&iface::Member| {
                crate::invited::mine_for(listed, &thing.space, &m.id).is_some()
            };
            thing.members.iter().filter(mine).map(|m| m.id).collect()
        }
        _ => Vec::new(),
    };
    Some((page, invited))
}

/// Puts `new` in place of a page's groups. What had the keyboard has it
/// again, drawn anew, by its name.
fn fill(
    ui: &Rc<Ui>,
    page: &adw::PreferencesPage,
    had: &RefCell<Vec<adw::PreferencesGroup>>,
    new: Vec<adw::PreferencesGroup>,
) {
    let focus = gtk::prelude::GtkWindowExt::focus(&ui.window).filter(|f| f.is_ancestor(page));
    let mut used = None;
    let mut at = focus.clone();
    while let Some(w) = at.filter(|w| w != page.upcast_ref::<gtk::Widget>()) {
        if w.widget_name().starts_with(NAMED) {
            used = Some(w.widget_name());
            break;
        }
        at = w.parent();
    }
    if focus.is_some() {
        gtk::prelude::GtkWindowExt::set_focus(&ui.window, None::<&gtk::Widget>);
    }
    for g in had.borrow().iter() {
        page.remove(g);
    }
    for g in &new {
        page.add(g);
    }
    *had.borrow_mut() = new;
    if let Some(w) = used.and_then(|n| find(page.upcast_ref(), &n)) {
        w.grab_focus();
    }
}

/// Before the names of what can have the keyboard.
const NAMED: &str = "allowed: ";

fn find(w: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    if w.widget_name() == name {
        return Some(w.clone());
    }
    let mut child = w.first_child();
    while let Some(c) = child {
        if let Some(found) = find(&c, name) {
            return Some(found);
        }
        child = c.next_sibling();
    }
    None
}

/// Opens a page over what is shown.
fn open(ui: &Rc<Ui>, at: &At) {
    if shown(ui, at).is_none() {
        return;
    }
    let title = adw::WindowTitle::new("", "");
    let head = adw::HeaderBar::builder().title_widget(&title).build();
    let body = adw::PreferencesPage::new();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&head);
    view.set_content(Some(&body));
    let nav = adw::NavigationPage::builder().child(&view).build();
    let one = Rc::new(Open {
        at: at.clone(),
        nav: nav.clone(),
        title,
        body,
        groups: RefCell::default(),
        drawn: RefCell::default(),
    });
    ui.settings.allowed.open.borrow_mut().push(one);
    redraw(ui);
    // Gone back from, it is drawn no more; covered by another, it is.
    let u = Rc::downgrade(ui);
    nav.connect_hidden(move |n| {
        let (u, n) = (u.clone(), n.clone());
        glib::idle_add_local_once(move || {
            if let Some(u) = u.upgrade().filter(|_| n.parent().is_none()) {
                u.settings.allowed.open.borrow_mut().retain(|o| o.nav != n);
            }
        });
    });
    ui.prefs.push_subpage(&nav);
}

// ---- What the person changes ----

fn act(ui: &Rc<Ui>, key: &Key, application: &[u8; 32], want: Want, quiet: bool) {
    let p = &ui.settings.allowed;
    let note = {
        let mut held = p.held.borrow_mut();
        let all = |h: &Held| {
            let k = h.kind(key, application)?;
            (k.allowed == Allowed::All).then(|| k.title.clone())
        };
        let kind = all(&held).filter(|_| matches!(want, Want::Take(_)));
        held.set(key, application, &want);
        kind.map(|kind| allowed::no_new_ones(&key.name, &kind))
    };
    if let Some(note) = note {
        say(ui, &note, None);
    }
    // The switch, or the tick, is already as the page would show it.
    let top = p.open.borrow().last().cloned();
    if let Some(top) = top.filter(|_| quiet) {
        *top.drawn.borrow_mut() = shown(ui, &top.at);
    }
    send(ui, Job::Kind(key.clone(), *application));
}

fn send(ui: &Rc<Ui>, job: Job) {
    let p = &ui.settings.allowed;
    p.changes.set(p.changes.get() + 1);
    let mut waiting = p.to_send.borrow_mut();
    if !waiting.contains(&job) {
        waiting.push_back(job);
    }
    drop(waiting);
    // Not while what was clicked is still being told of it.
    let u = ui.clone();
    glib::idle_add_local_once(move || redraw(&u));
    if p.sending.replace(true) {
        return;
    }
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let p = &u.settings.allowed;
        loop {
            let Some(job) = p.to_send.borrow_mut().pop_front() else {
                break;
            };
            if let Err(e) = sent(&u, job).await {
                say(&u, &e, None);
            }
        }
        p.sending.set(false);
        refresh(&u);
    });
}

async fn sent(ui: &Rc<Ui>, job: Job) -> Result<(), String> {
    let p = &ui.settings.allowed;
    let (key, application) = match job {
        Job::Revoke(id) => return service::asked(approval_revoke(&id)).await.map(|_| ()),
        Job::Taken(id) => return service::asked(app_taken_revoke(&id)).await.map(|_| ()),
        Job::Kind(key, application) => (key, application),
    };
    let Some(k) = p.held.borrow().kind(&key, &application).cloned() else {
        return Ok(());
    };
    match k.allowed {
        Allowed::Refused => return Ok(()),
        Allowed::None => return service::asked(approval_revoke(&k.id)).await.map(|_| ()),
        Allowed::All | Allowed::Some => {
            let chosen = allowed::chosen(&k);
            service::asked(approval_set(&k.id, chosen.as_deref())).await?;
        }
    }
    if k.asked_no_more {
        // Allowed after all, it has an approval, with an id of its own.
        let now = service::asked(iface::ApprovalsArgs::new()).await?;
        let now = allowed::programs(&now.approvals, &[], |_| true);
        let now = Held {
            programs: now,
            ..Held::default()
        };
        if let Some(id) = now.kind(&key, &application).map(|k| k.id) {
            p.held.borrow_mut().now_allowed(&key, &application, id);
        }
    }
    Ok(())
}

fn take_back(ui: &Rc<Ui>, by: &By) {
    ui.settings.allowed.held.borrow_mut().without(by);
    match by {
        By::Single(id) => send(ui, Job::Revoke(*id)),
        By::Taken(id) => send(ui, Job::Taken(*id)),
        By::Kind(..) => {}
    }
}

fn take_all(ui: &Rc<Ui>, key: &Key) {
    let p = &ui.settings.allowed;
    let program = {
        let held = p.held.borrow();
        held.programs.iter().find(|p| p.key == *key).cloned()
    };
    let Some(program) = program else { return };
    for k in program.kinds.iter().filter(|k| k.allowed.any()) {
        act(ui, key, &k.application, Want::None, false);
    }
    for s in &program.singles {
        take_back(ui, &By::Single(s.id));
    }
    say(ui, &allowed::took_all(&key.name), None);
}

// ---- What is drawn ----

fn group(title: &str, says: &str) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    g.set_title(&glib::markup_escape_text(title));
    g.set_description(Some(says).filter(|s| !s.is_empty()));
    g
}

/// A row, by its words, which may be anybody's: never markup.
fn named(title: &str, under: Option<&str>) -> adw::ActionRow {
    let r = adw::ActionRow::new();
    r.set_use_markup(false);
    r.set_title(title);
    r.set_subtitle(under.unwrap_or_default());
    r.set_widget_name(&format!("{NAMED}{title}"));
    r
}

/// A row that opens a page.
fn opens(ui: &Rc<Ui>, r: &allowed::Row) -> adw::ActionRow {
    let line = named(&r.title, r.under.as_deref());
    line.set_widget_name(&format!("{NAMED}{:?}", r.opens));
    if let Some(end) = &r.end {
        let end_label = label(end, &["dim-label"]);
        end_label.set_wrap(false);
        line.add_suffix(&end_label);
        line.upcast_ref::<gtk::Widget>()
            .update_property(&[Property::Description(end)]);
    }
    let go = gtk::Image::from_icon_name("go-next-symbolic");
    go.add_css_class("dim-label");
    line.add_suffix(&go);
    line.set_activatable(true);
    let (u, at) = (ui.clone(), r.opens.clone());
    line.connect_activated(move |_| open(&u, &at));
    line
}

/// A row that does something, by the words a screen reader says.
fn does(words: &str, says: &str, red: bool, act: impl Fn() + 'static) -> adw::ActionRow {
    let line = named(words, None);
    line.set_activatable(true);
    if red {
        line.add_css_class("error");
    }
    line.upcast_ref::<gtk::Widget>()
        .update_property(&[Property::Label(says)]);
    note_words(&line, says);
    line.connect_activated(move |_| act());
    line
}

fn first_groups(ui: &Rc<Ui>, f: &First) -> Vec<adw::PreferencesGroup> {
    let mut all = Vec::new();
    if f.programs.is_empty() {
        all.push(group("", allowed::NONE_YET));
    } else {
        let g = group(allowed::PROGRAMS, "");
        for (r, file) in &f.programs {
            let line = opens(ui, r);
            line.add_prefix(&icon_of(file.as_deref()));
            g.add(&line);
        }
        all.push(g);
    }
    if !f.things.is_empty() {
        let g = group(allowed::THINGS, "");
        for r in &f.things {
            g.add(&opens(ui, r));
        }
        all.push(g);
    }
    if let Some(r) = &f.deleted {
        let g = group("", "");
        g.add(&opens(ui, r));
        all.push(g);
    }
    all
}

/// The icon a program on this device has in the desktop's menu, where one
/// there runs that very file and no other.
fn icon_of(file: Option<&str>) -> gtk::Image {
    let real = |p: &std::path::Path| std::fs::canonicalize(p).ok();
    let wanted = file.and_then(|f| real(std::path::Path::new(f)));
    let runs = |a: &gio::AppInfo| {
        // A program run with something to open is not that something.
        let alone = a.commandline().is_some_and(|c| {
            let c = c.to_string_lossy().into_owned();
            c.split_whitespace().skip(1).all(|w| w.starts_with('%'))
        });
        let file = glib::find_program_in_path(a.executable());
        alone && file.and_then(|f| real(&f)) == wanted
    };
    let found = wanted.is_some().then(gio::AppInfo::all);
    let found = found
        .into_iter()
        .flatten()
        .find(|a| a.should_show() && runs(a));
    let i = match found.and_then(|a| a.icon()) {
        Some(icon) => gtk::Image::from_gicon(&icon),
        None => gtk::Image::from_icon_name("application-x-executable-symbolic"),
    };
    i.set_pixel_size(32);
    i
}

fn groups(ui: &Rc<Ui>, at: &At, (page, _): &Drawn) -> Vec<adw::PreferencesGroup> {
    match (page, at) {
        (
            allowed::Page::Program {
                kinds,
                singles,
                any,
                details,
                ..
            },
            At::Program(key),
        ) => program(ui, key, kinds, singles, *any, details),
        (
            allowed::Page::Kind {
                asks,
                allowed,
                things,
                says,
                ..
            },
            At::Kind(key, application),
        ) => kind(ui, key, application, (asks, says), *allowed, things),
        (allowed::Page::Things { rows, .. }, _) => {
            let g = group("", "");
            for r in rows {
                g.add(&opens(ui, r));
            }
            vec![g]
        }
        (allowed::Page::Thing { thing, may_see }, _) => self::thing(ui, thing, may_see),
        (allowed::Page::Deleted(rows), _) => {
            if rows.is_empty() {
                return vec![group("", crate::deleted::NONE)];
            }
            let g = group("", crate::deleted::WHY);
            for r in rows {
                g.add(&deleted_ui::one(ui, r.clone()));
            }
            vec![g]
        }
        _ => Vec::new(),
    }
}

fn program(
    ui: &Rc<Ui>,
    key: &Key,
    kinds: &[allowed::Row],
    singles: &[allowed::Single],
    any: bool,
    details: &[String],
) -> Vec<adw::PreferencesGroup> {
    let mut all = Vec::new();
    if !kinds.is_empty() {
        let g = group("", "");
        for k in kinds {
            g.add(&opens(ui, k));
        }
        all.push(g);
    }
    if !singles.is_empty() {
        let g = group("", "");
        for s in singles {
            let may = s.space.map(|_| allowed::may(s.change));
            let line = named(&s.name, may);
            line.add_suffix(&back_button(ui, &key.name, &s.name, By::Single(s.id)));
            g.add(&line);
        }
        all.push(g);
    }
    let last = group("", "");
    if any {
        let (u, k) = (ui.clone(), key.clone());
        last.add(&does(
            allowed::TAKE_ALL,
            &format!("{} from {}", allowed::TAKE_ALL, key.name),
            true,
            move || take_all(&u, &k),
        ));
    }
    let more = adw::ExpanderRow::builder().title(allowed::DETAILS).build();
    more.set_widget_name(&format!("{NAMED}details"));
    for d in details {
        let line = named(d, None);
        line.set_title_selectable(true);
        more.add_row(&line);
    }
    last.add(&more);
    all.push(last);
    all
}

/// Take back, beside what a program was given and can only lose.
fn back_button(ui: &Rc<Ui>, program: &str, thing: &str, by: By) -> gtk::Button {
    let b = gtk::Button::with_label(allowed::TAKE_BACK);
    b.add_css_class("flat");
    b.set_valign(gtk::Align::Center);
    let says = format!("{} {thing} from {program}", allowed::TAKE_BACK);
    b.update_property(&[Property::Label(&says)]);
    note_words(&b, &says);
    let u = ui.clone();
    b.connect_clicked(move |b| {
        b.set_sensitive(false);
        take_back(&u, &by);
    });
    b
}

fn kind(
    ui: &Rc<Ui>,
    key: &Key,
    application: &[u8; 32],
    (asks, says): (&str, &str),
    now: Allowed,
    things: &[allowed::Tick],
) -> Vec<adw::PreferencesGroup> {
    let g = group("", asks);
    let mut first: Option<gtk::CheckButton> = None;
    for (words, want, on) in [
        (allowed::ALL, Want::All, now == Allowed::All),
        (allowed::SOME, Want::Some, now == Allowed::Some),
        (allowed::NONE, Want::None, !now.any()),
    ] {
        let pick = gtk::CheckButton::builder().active(on).build();
        pick.set_valign(gtk::Align::Center);
        match &first {
            Some(f) => pick.set_group(Some(f)),
            None => first = Some(pick.clone()),
        }
        let (u, k, a) = (ui.clone(), key.clone(), *application);
        pick.connect_toggled(move |b| {
            if b.is_active() {
                act(&u, &k, &a, want.clone(), false);
            }
        });
        g.add(&ticked(words, &pick));
    }
    let mut all = vec![g];
    if !says.is_empty() || !things.is_empty() {
        let g = group("", says);
        for t in things {
            let tick = gtk::CheckButton::builder().active(t.on).build();
            tick.set_valign(gtk::Align::Center);
            let (u, k, a, space) = (ui.clone(), key.clone(), *application, t.space);
            tick.connect_toggled(move |b| act(&u, &k, &a, give(b.is_active(), space), true));
            g.add(&ticked(&t.name, &tick));
        }
        all.push(g);
    }
    all
}

fn give(on: bool, space: [u8; 32]) -> Want {
    match on {
        true => Want::Give(space),
        false => Want::Take(space),
    }
}

fn ticked(words: &str, tick: &gtk::CheckButton) -> adw::ActionRow {
    let line = named(words, None);
    line.add_prefix(tick);
    line.set_activatable_widget(Some(tick));
    line
}

fn thing(
    ui: &Rc<Ui>,
    t: &allowed::Thing,
    may_see: &[allowed::MaySee],
) -> Vec<adw::PreferencesGroup> {
    let mut all = Vec::new();
    if t.ended {
        all.push(group("", programs::ENDED));
    }
    all.push(who(ui, t));

    let g = group(allowed::MAY_SEE, "");
    if may_see.is_empty() {
        g.add(&named(allowed::NO_PROGRAM, None));
    }
    for m in may_see {
        let By::Kind(key, application) = &m.by else {
            let line = named(&m.name, m.under.as_deref());
            line.add_suffix(&back_button(ui, &m.name, &t.name, m.by.clone()));
            g.add(&line);
            continue;
        };
        let line = adw::SwitchRow::new();
        line.set_use_markup(false);
        line.set_title(&m.name);
        line.set_subtitle(m.under.as_deref().unwrap_or_default());
        line.set_active(m.on);
        line.set_widget_name(&format!("{NAMED}{key:?} {application:?}"));
        let (u, k, a, space) = (ui.clone(), key.clone(), *application, t.space);
        line.connect_active_notify(move |l| act(&u, &k, &a, give(l.is_active(), space), true));
        g.add(&line);
    }
    all.push(g);

    let g = group("", "");
    let (u, space, name, others) = (
        ui.clone(),
        t.space,
        t.name.clone(),
        crate::asking::others_in(&t.members),
    );
    let says = crate::asking::rename_title(&t.name);
    g.add(&does(programs::RENAME, &says, false, move || {
        asking_ui::rename_window(&u, space, &name, others);
    }));
    let (words, short) = match t.alone {
        true => (programs::DELETE, crate::asking::DELETE),
        false => (programs::TAKEN_LEAVE, crate::asking::LEAVE),
    };
    let (u, name) = (ui.clone(), t.name.clone());
    g.add(&does(
        words,
        &format!("{short} {}", t.name),
        true,
        move || {
            let (u, name) = (u.clone(), name.clone());
            glib::spawn_future_local(async move {
                // Who else is in it now: with nobody it is deleted, not left.
                match service::asked(app_members(&space)).await {
                    Ok(r) => asking_ui::leave_from_preferences(&u, space, &name, &r),
                    Err(e) => say(&u, &e, None),
                }
            });
        },
    ));
    all.push(g);
    all
}

/// Who is in it (`app-members`): each by the name this person sees, a
/// contact with the check mark, with their role; and beside each who is
/// not a contact Add as a contact, or, once invited, Withdraw, as a group's
/// Details offers (D324).
pub(super) fn who(ui: &Rc<Ui>, t: &allowed::Thing) -> adw::PreferencesGroup {
    let g = group(allowed::WHO, "");
    if !crate::asking::others_in(&t.members) {
        g.add(&named(allowed::ONLY_YOU, None));
        return g;
    }
    let names = named_members(ui, &t.name, &t.members);
    let there = t.members.iter().zip(&names);
    for (m, n) in there.filter(|(m, _)| model::still_in(m)) {
        let line = row(8);
        margins(&line, 8, 12);
        let picture = picture_here(ui, m.you, m.picture.as_deref());
        line.append(&face(&initial_of(&n.lead.name), picture.as_deref(), 28));
        let mut shown = n.lead.markup();
        if let Some(role) = model::role_label(&m.role) {
            shown = format!("{shown} · {role}");
        }
        let words = column(0);
        words.set_hexpand(true);
        words.set_valign(gtk::Align::Center);
        let top = row(6);
        let lead = one_line(&n.lead.text(), &[]);
        lead.set_markup(&shown);
        top.append(&lead);
        if n.contact {
            top.append(&contact_mark());
        }
        words.append(&top);
        if let Some(b) = &n.beneath {
            let l = one_line(&b.whole(), &["dim-label", "caption"]);
            l.set_markup(&b.whole_markup());
            words.append(&l);
        }
        if let Some(same) = &n.same {
            words.append(&label(same, &["warning", "caption"]));
        }
        for untrusted in model::member_untrusted_lines(m) {
            words.append(&label(&untrusted, &["warning", "caption"]));
        }
        let invite = invite_button(ui, &t.space, m, &n.said(), true, &words);
        line.append(&words);
        if let Some(b) = invite {
            b.set_valign(gtk::Align::Center);
            line.append(&b);
            g.set_description(Some(allowed::ADDING));
        }
        let holder = adw::PreferencesRow::builder()
            .child(&line)
            .activatable(false)
            .build();
        g.add(&holder);
    }
    if let Some(left) = model::left_line(&t.members) {
        g.add(&named(&left, None));
    }
    g
}
