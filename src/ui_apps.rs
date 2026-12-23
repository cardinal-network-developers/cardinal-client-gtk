//! Apps in the window (D372, `clients.md`): the ways into them, from a
//! conversation, a person and an icon, and what is asked about one of them.
//! The page itself is `apps`'.

use super::*;
use crate::apps::{Apps, Wants};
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
        Wants::Leave(p) => about(ui, p, asking_ui::leave_from_preferences),
        Wants::Rename(p) => about(ui, p, |ui, space, name, members| {
            asking_ui::rename_window(ui, space, name, crate::asking::others_in(members))
        }),
        Wants::People(p) => about(ui, p, |ui, space, name, _| {
            app_members_dialog(ui, space, name)
        }),
    }
}

/// Asks something about a space, by who is in it.
fn about(ui: &Rc<Ui>, p: Place, ask: fn(&Rc<Ui>, [u8; 32], &str, &[iface::Member])) {
    let Some(space) = p.whole else { return };
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(app_members(&space)).await {
            Ok(r) => ask(&ui, space, &p.name, &r.members),
            Err(why) => say(&ui, &why, None),
        }
    });
}

/// Opens a space, once it is here; `until` is said for as long as it is not.
fn go(ui: &Rc<Ui>, space: &str, until: &str) {
    ui.state.borrow_mut().call_aside = true;
    show(ui, View::Apps);
    ui.apps.go_to(space, until);
}

/// The person joined it: it opens at once.
pub(super) fn joined(ui: &Rc<Ui>, v: &iface::AppJoinReply, from: &str) {
    go(ui, &hex(&v.space), &on_its_way(&v.name, from));
}

/// Where a copy that came in a conversation is kept.
pub(super) fn kept(ui: &Rc<Ui>, at: &iface::AppSpace) {
    go(ui, &hex(&at.space), &soon(&at.name));
}

/// From an icon of its own: whether or not the window was there already.
pub fn open_space(app: &gtk::Application, space: &str) {
    activate(app, false);
    if let Some(ui) = WINDOW.with(|w| w.borrow().clone()) {
        go(&ui, space, "It opens here as soon as it is found.");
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
        r.connect_activated(move |_| go(&u, &p.id, &soon(&p.name)));
        list.append(&r);
    }
    ui.chat.apps_drawn.replace(now);
}
