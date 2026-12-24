//! Preferences › Programs, "Recently deleted" (D369): each with Bring back
//! and Erase now…, and the window that asks for the recovery words. The
//! words are `deleted.rs`'s.

use super::asking_ui::{head, held_while_open, words, Form};
use super::*;
use crate::deleted::{self, Row};

pub(super) struct Page {
    pub(super) group: adw::PreferencesGroup,
    list: gtk::Box,
    drawn: RefCell<Option<Vec<Row>>>,
}

pub(super) fn build() -> Page {
    let group = adw::PreferencesGroup::builder()
        .title(deleted::TITLE)
        .description(deleted::WHY)
        .visible(false)
        .build();
    let list = column(12);
    group.add(&list);
    Page {
        group,
        list,
        drawn: RefCell::default(),
    }
}

/// Always there, so that who deletes something finds where it went; but not
/// with a service that keeps nothing of it.
pub(super) async fn draw(ui: &Rc<Ui>, reviews: u64) {
    let p = &ui.settings.deleted;
    let all = service::asked(iface::DeletedSpacesArgs::new()).await.ok();
    p.group.set_visible(all.is_some());
    let Some(all) = all else { return };
    let rows: Vec<Row> = all
        .spaces
        .iter()
        .map(|s| deleted::row(s, reviews > 0))
        .collect();
    if p.drawn.borrow().as_ref() == Some(&rows) {
        return;
    }
    *p.drawn.borrow_mut() = Some(rows.clone());
    clear_unfocused(ui, &p.list);
    if rows.is_empty() {
        p.list.append(&label(deleted::NONE, &["dim-label"]));
    }
    for r in rows {
        p.list.append(&one(ui, r));
    }
}

fn one(ui: &Rc<Ui>, r: Row) -> gtk::Box {
    let line = column(4);
    let words = column(2);
    let name = label(&r.name, &[]);
    name.set_selectable(true);
    words.append(&name);
    words.append(&label(&r.line, &["dim-label", "small"]));
    if let Some(back) = &r.back {
        words.append(&label(back, &["dim-label", "small"]));
    }
    line.append(&words);
    // Under it: the lines are long, and a narrow window has no room beside.
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    line.append(&buttons);
    if r.may_clear {
        let b = button(&buttons, deleted::CLEAR_AWAY, &r.name);
        let (u, space) = (ui.clone(), r.space);
        b.connect_clicked(move |b| {
            does(&u, b, app_leave(&space, &[], false), None);
        });
    }
    if r.may_bring_back {
        let b = button(&buttons, deleted::BRING_BACK, &r.name);
        let (u, space) = (ui.clone(), r.space);
        let done = deleted::back_line(&r.name);
        b.connect_clicked(move |b| {
            does(&u, b, deleted::bring_back(&space), Some(done.clone()));
        });
    }
    if r.may_erase {
        let b = button(&buttons, deleted::ERASE, &r.name);
        b.add_css_class("error");
        let (u, r) = (ui.clone(), r.clone());
        b.connect_clicked(move |_| {
            let (u, r) = (u.clone(), r.clone());
            glib::spawn_future_local(async move {
                let stored = service::asked(iface::StoringArgs::new()).await;
                let stored = stored.map(|s| s.storing).unwrap_or_default();
                erase_window(&u, &r, &deleted::erase_says(&r, &stored));
            });
        });
    }
    line
}

/// A button of one of them, named whole for who hears it.
fn button(to: &gtk::Box, words: &str, name: &str) -> gtk::Button {
    let b = gtk::Button::with_label(words);
    b.add_css_class("flat");
    let tells = format!("{} {name}", words.trim_end_matches('…'));
    b.update_property(&[Property::Label(&tells)]);
    note_words(&b, &tells);
    to.append(&b);
    b
}

/// Sends what a button asks for, and says how it went.
fn does<A: iface::typed::Ask + 'static>(ui: &Rc<Ui>, b: &gtk::Button, args: A, done: Option<String>)
where
    A::Reply: 'static,
{
    b.set_sensitive(false);
    let (u, b) = (ui.clone(), b.downgrade());
    glib::spawn_future_local(async move {
        match service::asked(args).await {
            Ok(_) => {
                if let Some(done) = done {
                    say(&u, &done, None);
                }
            }
            Err(e) => {
                say(&u, &crate::asking::failed_line(&e), None);
                if let Some(b) = b.upgrade() {
                    b.set_sensitive(true);
                }
            }
        }
        refresh(&u);
    });
}

/// Erase now…: what it does, and the recovery words, which are kept nowhere
/// but in the field, hidden, and go with it. Wrong ones are said to be, in
/// the window, and can be put right.
fn erase_window(ui: &Rc<Ui>, r: &Row, says: &[String]) {
    apps_ui::step_aside(ui);
    let title = deleted::erase_title(&r.name);
    let form = Form::new(ui, true, &title, deleted::ERASE_NOW);
    form.yes.add_css_class("destructive-action");
    let says: Vec<&str> = says.iter().map(String::as_str).collect();
    head(&form, &title, &[&says.join(" ")]);
    let enter = words(deleted::ENTER_WORDS, &["heading"]);
    form.body.append(&enter);
    let field = gtk::PasswordEntry::builder()
        .show_peek_icon(true)
        .activates_default(true)
        .build();
    field.update_property(&[Property::Label("Your 24 recovery words")]);
    note_words(&field, "Your 24 recovery words");
    form.body.append(&field);
    form.win.set_default_widget(Some(&form.yes));
    let f = Rc::downgrade(&form);
    field.connect_changed(move |e| {
        if let Some(f) = f.upgrade() {
            f.ready(!e.text().trim().is_empty());
        }
    });
    let f = Rc::downgrade(&form);
    form.no.connect_clicked(move |_| {
        if let Some(f) = f.upgrade() {
            f.win.close();
        }
    });
    let e = field.downgrade();
    form.win.connect_close_request(move |_| {
        if let Some(e) = e.upgrade() {
            e.set_text("");
        }
        glib::Propagation::Proceed
    });
    let (u, f, e) = (ui.clone(), Rc::downgrade(&form), field.downgrade());
    let (space, name) = (r.space, r.name.clone());
    form.yes.connect_clicked(move |_| {
        let (Some(f), Some(e)) = (f.upgrade(), e.upgrade()) else {
            return;
        };
        let args = deleted::erase(&space, &e.text());
        f.begins(deleted::ERASING);
        let (u, name) = (u.clone(), name.clone());
        glib::spawn_future_local(async move {
            match service::asked(args).await {
                Ok(_) => {
                    f.ends(None);
                    f.win.close();
                    say(&u, &deleted::erased_line(&name), None);
                }
                Err(why) => {
                    let why = crate::storing::words_refused(&why);
                    f.ends(Some(&crate::asking::failed_line(&why)));
                    // To be put right where the person is: not chosen, so
                    // that a key does not take them all away.
                    e.grab_focus();
                    e.set_position(-1);
                }
            }
            refresh(&u);
        });
    });
    held_while_open(&form);
    field.grab_focus();
}
