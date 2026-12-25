//! Apps in the window (D372, `clients.md`): the ways into them, from a
//! conversation, a person and an icon, and what is asked about one of them.
//! The page itself is `apps`'.

use super::*;
use crate::apps::{Apps, From, Wants};
use opens::Place;

fn soon(name: &str) -> String {
    format!("“{name}” opens here as soon as it arrives.")
}

/// Said while a space just joined is not here yet.
fn on_its_way(name: &str, from: &str) -> String {
    format!("“{name}” is coming from {from}. It opens here as soon as it arrives.")
}

pub(super) fn make(window: &adw::ApplicationWindow) -> Rc<Apps> {
    Apps::new(window, |w| {
        if let Some(ui) = WINDOW.with(|x| x.borrow().clone()) {
            wants(&ui, w);
        }
    })
}

fn wants(ui: &Rc<Ui>, w: Wants) {
    match w {
        Wants::Head => {
            let page = ui.stack.visible_child_name();
            match page.as_deref() {
                Some("apps") => head_for_page(ui),
                Some("chat") => draw_shared(ui),
                _ => {}
            }
        }
        Wants::Back(to) => back(ui, to),
        Wants::Leave(p) => about(ui, p, asking_ui::leave_from_preferences),
        Wants::Rename(p) => about(ui, p, |ui, space, name, of| {
            asking_ui::rename_window(ui, space, name, crate::asking::others_in(&of.members))
        }),
        Wants::People(p) => about(ui, p, people),
        Wants::Open(file) => launch(ui, &file),
        Wants::Link(to) => {
            // a link is one of these three, whoever wrote it
            let what = match to.split_once(':').map_or("", |t| t.0) {
                "https" | "http" => "web addresses",
                "mailto" => "email addresses",
                "tel" => "telephone numbers",
                _ => return,
            };
            if !noted(ui, &to) && launch_uri(&to).is_err() {
                let words = format!("This computer has no program for {what}.");
                say(ui, &words, None);
            }
        }
    }
}

/// Asks something about a space, by who is in it.
fn about(ui: &Rc<Ui>, p: Place, ask: fn(&Rc<Ui>, [u8; 32], &str, &iface::AppMembersReply)) {
    let Some(space) = p.whole else { return };
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(app_members(&space)).await {
            Ok(r) => ask(&ui, space, &p.name, &r),
            Err(why) => say(&ui, &why, None),
        }
    });
}

/// Who is in it, as the page of it in Preferences says it.
fn people(ui: &Rc<Ui>, space: [u8; 32], name: &str, r: &iface::AppMembersReply) {
    let t = crate::allowed::Thing {
        space,
        name: name.to_owned(),
        kind: String::new(),
        alone: false,
        ended: false,
        members: Vec::new(),
        taken: None,
    };
    let page = adw::PreferencesPage::new();
    page.add(&allowed_ui::who(ui, &crate::allowed::with_members(t, r)));
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&page));
    let d = adw::Dialog::builder().title(name).content_width(440);
    let d = d.content_height(420).child(&view).build();
    d.present(Some(&ui.window));
}

/// Opens a space, once it is here; `until` is said for as long as it is not.
/// Back leads from it to `from`.
fn go(ui: &Rc<Ui>, space: &str, until: &str, from: Option<From>) {
    ui.state.borrow_mut().call_aside = true;
    show(ui, View::Apps);
    ui.apps.from.replace(from);
    ui.apps.go_to(space, until);
}

/// The conversation on show, and whether its Details are beside it, to come
/// back to.
fn here(ui: &Ui) -> Option<From> {
    let chat = who(ui)?;
    let name = person(ui, &chat)?.name;
    let details = ui.chat.about.is_active();
    Some(From {
        chat,
        details,
        name,
    })
}

/// Back to the conversation a space was opened from. Where that is gone, the
/// page of them all is on show.
fn back(ui: &Rc<Ui>, to: From) {
    // a group may have moved on meanwhile
    let now = model::moved_to(&ui.state.borrow().conversations, &to.chat);
    let chat = now.unwrap_or(to.chat);
    if person(ui, &chat).is_none() {
        return;
    }
    show(ui, View::Chat(chat));
    ui.chat.about.set_active(to.details);
}

/// The person joined it: it opens at once.
pub(super) fn joined(ui: &Rc<Ui>, v: &iface::AppJoinReply, from: &str) {
    go(ui, &hex(&v.space), &on_its_way(&v.name, from), here(ui));
}

/// Where a copy that came in a conversation is kept.
pub(super) fn kept(ui: &Rc<Ui>, at: &iface::AppSpace) {
    go(ui, &hex(&at.space), &soon(&at.name), here(ui));
}

/// From an icon of its own: whether or not the window was there already.
pub fn open_space(app: &gtk::Application, space: &str) {
    activate(app, false);
    if let Some(ui) = WINDOW.with(|w| w.borrow().clone()) {
        go(&ui, space, "It opens here as soon as it is found.", None);
    }
}

/// Nothing of an application's is on the screen while the person is asked
/// for their recovery words.
pub(super) fn step_aside(ui: &Rc<Ui>) {
    if ui.apps.is_open() {
        ui.apps.close();
    }
}

/// On the page of someone: what is shared with them, to open.
pub(super) fn draw_shared(ui: &Rc<Ui>) {
    let list = &ui.chat.apps_shared;
    let person = who(ui)
        .and_then(|id| person(ui, &id))
        .and_then(|c| c.chat.person());
    let all = person
        .map(|p| ui.apps.with_them(&hex(&p)))
        .unwrap_or_default();
    let now = all
        .iter()
        .map(|p| (p.id.clone(), p.name.clone(), p.under()))
        .collect();
    if *ui.chat.apps_drawn.borrow() == now {
        return;
    }
    list.set_visible(!all.is_empty());
    clear_list(list);
    for p in all {
        let r = crate::apps::row(p.app.as_deref(), &p.name, &p.under());
        let (u, p) = (ui.clone(), p.clone());
        r.connect_activated(move |_| go(&u, &p.id, &soon(&p.name), here(&u)));
        list.append(&r);
    }
    ui.chat.apps_drawn.replace(now);
}
