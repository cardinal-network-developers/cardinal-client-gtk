//! Keeping copies of each other's things, how many copies there are, and a
//! device that is full (D329 to D333, D353): the lines on a person's page,
//! the dialogs they lead to, and Preferences › Storage. The words are
//! `storing.rs`'s.

use super::*;
use crate::storing::{self, Enough, KeeperShown};

/// Preferences › Storage, above what this device holds of each space.
pub(super) struct Page {
    /// This device is over its room, and holds the only copy.
    full: adw::PreferencesGroup,
    full_says: gtk::Label,
    full_turn_on: gtk::Label,
    full_ways: gtk::Box,
    look_again: gtk::Button,
    full_said: gtk::Label,
    /// Whether there are enough, and the ways to more where there are not.
    says: gtk::Label,
    more: gtk::Label,
    ways: gtk::Box,
    keepers: gtk::ListBox,
    /// How many are wanted.
    wanted: gtk::SpinButton,
    wanted_row: adw::ActionRow,
    away: gtk::SpinButton,
    away_row: adw::ActionRow,
    choose_row: adw::ActionRow,
    choose: gtk::Button,
    wanted_said: gtk::Label,
    /// Set while a number the person is changing has not been sent.
    sending: RefCell<Option<glib::SourceId>>,
    drawing: Cell<bool>,
    /// For each other: whom the person keeps a copy for, and who for them.
    each: gtk::ListBox,
    can: gtk::Label,
    /// What each list was last drawn from.
    drawn: RefCell<(Vec<KeeperShown>, Option<iface::StoringReply>)>,
}

/// The two ways to another copy, one to a line so that both fit a narrow
/// window in large text.
fn add_ways(ui: &Rc<Ui>, to: &gtk::Box) {
    let add = gtk::Button::with_label(storing::ADD_A_DEVICE);
    let ask = gtk::Button::with_label(storing::ASK_SOMEONE);
    for b in [&add, &ask] {
        b.set_halign(gtk::Align::Start);
        to.append(b);
    }
    let u = ui.clone();
    add.connect_clicked(move |_| add_a_device(&u));
    let u = ui.clone();
    ask.connect_clicked(move |_| ask_someone(&u));
}

/// A list of rows as a group shows one, with nothing to select.
fn rows() -> gtk::ListBox {
    let l = gtk::ListBox::new();
    l.add_css_class("boxed-list");
    l.set_selection_mode(gtk::SelectionMode::None);
    l
}

fn number(name: &str, least: f64) -> (adw::ActionRow, gtk::SpinButton) {
    let n = gtk::SpinButton::with_range(least, 20.0, 1.0);
    n.set_valign(gtk::Align::Center);
    n.update_property(&[Property::Label(name)]);
    // Where it is typed in, not the middle of it, which is a button.
    if let Some(typed) = n.first_child() {
        note_words(&typed, &format!("{name} (number)"));
    }
    let r = adw::ActionRow::builder().title(name).build();
    r.set_title_lines(0);
    r.set_subtitle_lines(0);
    r.add_suffix(&n);
    (r, n)
}

/// The groups of the page, in order: what is wrong first.
pub(super) fn build(to: &adw::PreferencesPage) -> Page {
    let dim = |text: &str| label(text, &["dim-label", "small"]);
    let full = adw::PreferencesGroup::new();
    let full_box = column(8);
    full_box.add_css_class("card");
    full_box.add_css_class("roomy");
    let full_says = label("", &[]);
    full_says.set_selectable(true);
    full_says.set_focusable(false);
    full_box.append(&full_says);
    let full_turn_on = label("", &[]);
    full_box.append(&full_turn_on);
    let full_ways = column(6);
    full_box.append(&full_ways);
    let look_again = gtk::Button::with_label(storing::LOOK_AGAIN);
    look_again.set_halign(gtk::Align::Start);
    full_box.append(&look_again);
    let full_said = dim("");
    full_said.set_visible(false);
    full_box.append(&full_said);
    full.add(&full_box);
    full.set_visible(false);
    to.add(&full);

    let count = adw::PreferencesGroup::builder()
        .title("Copies of your files")
        .build();
    let says_box = column(6);
    let says = label("", &[]);
    says.set_selectable(true);
    says.set_focusable(false);
    says_box.append(&says);
    let more = dim("");
    says_box.append(&more);
    let ways = column(6);
    ways.set_margin_top(4);
    says_box.append(&ways);
    says_box.set_margin_bottom(10);
    count.add(&says_box);
    let keepers = rows();
    count.add(&keepers);
    to.add(&count);

    let many = adw::PreferencesGroup::builder()
        .title("How many copies to keep")
        .build();
    let (wanted_row, wanted) = number(storing::WANTED, 1.0);
    many.add(&wanted_row);
    let (away_row, away) = number(storing::WANTED_AWAY, 0.0);
    many.add(&away_row);
    let choose_row = adw::ActionRow::new();
    let choose = gtk::Button::with_label(storing::LET_CHOOSE);
    choose.add_css_class("flat");
    choose.set_valign(gtk::Align::Center);
    choose_row.add_suffix(&choose);
    many.add(&choose_row);
    let wanted_said = dim("");
    wanted_said.set_visible(false);
    wanted_said.set_margin_top(6);
    many.add(&wanted_said);
    to.add(&many);

    let others = adw::PreferencesGroup::builder()
        .title("Keeping copies for each other")
        .build();
    let each = rows();
    others.add(&each);
    let can = dim("");
    can.set_margin_top(6);
    can.set_selectable(true);
    can.set_focusable(false);
    others.add(&can);
    to.add(&others);
    Page {
        full,
        full_says,
        full_turn_on,
        full_ways,
        look_again,
        full_said,
        says,
        more,
        ways,
        keepers,
        wanted,
        wanted_row,
        away,
        away_row,
        choose_row,
        choose,
        wanted_said,
        sending: RefCell::default(),
        drawing: Cell::new(false),
        each,
        can,
        drawn: RefCell::default(),
    }
}

pub(super) fn connect(ui: &Rc<Ui>) {
    let p = &ui.settings.storing;
    for n in [&p.wanted, &p.away] {
        let u = ui.clone();
        n.connect_value_changed(move |_| number_changed(&u));
    }
    let u = ui.clone();
    p.choose.connect_clicked(move |_| {
        let req = iface::CopiesArgs {
            unset: Some(true),
            ..iface::CopiesArgs::new()
        };
        want(&u, req);
    });
    add_ways(ui, &p.ways);
    add_ways(ui, &p.full_ways);
    let u = ui.clone();
    p.look_again.connect_clicked(move |b| {
        b.set_sensitive(false);
        let u = u.clone();
        glib::spawn_future_local(async move {
            let said = match service::asked(iface::FreeSpaceArgs::new()).await {
                Ok(r) => storing::looked_again(&r),
                Err(e) => e,
            };
            let p = &u.settings.storing;
            p.look_again.set_sensitive(true);
            // Greyed, it lost the keyboard: Escape would go nowhere.
            p.look_again.grab_focus();
            p.full_said.set_text(&said);
            p.full_said.set_visible(true);
            refresh(&u);
        });
    });
}

/// How long after the last press a number is sent: a person going from 2 to
/// 5 says 5, not each on the way.
const SETTLED_MS: u64 = 700;

fn number_changed(ui: &Rc<Ui>) {
    let p = &ui.settings.storing;
    if p.drawing.get() {
        return;
    }
    if let Some(id) = p.sending.borrow_mut().take() {
        id.remove();
    }
    let u = ui.clone();
    let id =
        glib::timeout_add_local_once(std::time::Duration::from_millis(SETTLED_MS), move || {
            let p = &u.settings.storing;
            p.sending.borrow_mut().take();
            // Only what differs from what stood, so that a number Cardinal
            // chose stays its own.
            let now = u.state.borrow().copies_wanted.clone();
            let (n, m) = (p.wanted.value() as u64, p.away.value() as u64);
            let (was, was_away) = now.map_or((None, None), |r| (Some(r.copies), Some(r.away)));
            let req = iface::CopiesArgs {
                copies: (Some(n) != was).then_some(n),
                away: (Some(m) != was_away).then_some(m),
                ..iface::CopiesArgs::new()
            };
            if req.copies.is_some() || req.away.is_some() {
                want(&u, req);
            }
        });
    *p.sending.borrow_mut() = Some(id);
}

fn want(ui: &Rc<Ui>, req: iface::CopiesArgs) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let done = service::asked(req).await;
        let p = &u.settings.storing;
        p.wanted_said.set_visible(done.is_err());
        p.wanted_said
            .set_text(done.as_ref().err().map_or("", |e| e.as_str()));
        draw_wanted(&u, done.ok());
        refresh(&u);
    });
}

fn draw_wanted(ui: &Rc<Ui>, now: Option<iface::CopiesReply>) {
    let p = &ui.settings.storing;
    // What the person is changing is theirs until it is sent.
    if p.sending.borrow().is_some() {
        return;
    }
    if now.is_some() {
        ui.state.borrow_mut().copies_wanted = now;
    }
    let Some(r) = ui.state.borrow().copies_wanted.clone() else {
        return;
    };
    p.drawing.set(true);
    for (n, now) in [(&p.wanted, r.copies), (&p.away, r.away)] {
        // Set again to what it is, it would write over what is being typed.
        if n.value() as u64 != now {
            n.set_value(now as f64);
        }
    }
    p.drawing.set(false);
    p.wanted_row
        .set_subtitle(&storing::chosen_line(r.copies_chosen, storing::WANTED_WHY));
    p.away_row
        .set_subtitle(&storing::chosen_line(r.away_chosen, ""));
    p.choose_row.set_visible(!r.copies_chosen || !r.away_chosen);
}

/// Draws the page from what `status`, `copies` and `storing` say, while
/// Preferences is open.
pub(super) async fn draw_page(ui: &Rc<Ui>) {
    draw_wanted(ui, service::asked(iface::CopiesArgs::new()).await.ok());
    let p = &ui.settings.storing;
    let (copies, full, list) = {
        let s = ui.state.borrow();
        (s.copies.clone(), s.full.clone(), s.storing.clone())
    };
    p.full.set_visible(full.is_some());
    if let Some(f) = &full {
        p.full_says.set_text(&f.says);
        p.full_turn_on.set_text(f.turn_on.as_deref().unwrap_or(""));
        p.full_turn_on.set_visible(f.turn_on.is_some());
    } else {
        p.full_said.set_visible(false);
    }
    let Enough { says, more, short } = storing::enough(copies.as_ref());
    p.says.set_text(&says);
    p.more.set_text(&more.join("\n"));
    p.more.set_visible(!more.is_empty());
    // Said once where the device is full: the same two ways are there.
    p.ways.set_visible(short && full.is_none());
    let keepers = storing::keepers(copies.as_ref(), list.as_ref());
    let same = {
        let d = p.drawn.borrow();
        (d.0 == keepers, d.1 == list)
    };
    if !same.0 {
        p.keepers.remove_all();
        p.keepers.set_visible(!keepers.is_empty());
        for k in &keepers {
            let r = adw::ActionRow::builder()
                .title(glib::markup_escape_text(&k.name))
                .subtitle(glib::markup_escape_text(&k.says))
                .build();
            r.set_title_lines(0);
            r.set_subtitle_lines(0);
            r.add_prefix(&gtk::Image::from_icon_name("computer-symbolic"));
            p.keepers.append(&r);
            if let Some(why) = &k.failed {
                let l = label(why, &["warning"]);
                margins(&l, 8, 12);
                let r = gtk::ListBoxRow::new();
                r.set_activatable(false);
                r.set_child(Some(&l));
                p.keepers.append(&r);
            }
        }
        p.drawn.borrow_mut().0 = keepers;
    }
    if !same.1 {
        p.each.remove_all();
        let standing: Vec<&iface::Storing> = list
            .iter()
            .flat_map(|l| l.storing.iter().filter(|s| !s.ended))
            .collect();
        for s in &standing {
            p.each.append(&agreement_row(ui, s));
        }
        if standing.is_empty() {
            let r = adw::ActionRow::builder().title(storing::NOBODY).build();
            r.set_title_lines(0);
            p.each.append(&r);
        }
        let can = list.as_ref().map(storing::can_line).unwrap_or_default();
        p.can.set_text(&can);
        p.can.set_visible(!can.is_empty());
        p.drawn.borrow_mut().1 = list;
    }
}

/// A line of what stands, which leads to what can be done about it.
fn agreement_row(ui: &Rc<Ui>, s: &iface::Storing) -> adw::ActionRow {
    let r = adw::ActionRow::builder()
        .title(glib::markup_escape_text(&storing::line(s)))
        .activatable(true)
        .build();
    r.set_title_lines(0);
    r.add_prefix(&gtk::Image::from_icon_name("drive-multidisk-symbolic"));
    r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    note_words(&r, &storing::line(s));
    let (u, who, mine) = (ui.clone(), hex(&s.who), s.mine);
    r.connect_activated(move |_| agreement(&u, &who, mine));
    r
}

/// On a trusted contact's page, under Keeping in touch: what each keeps of
/// the other's, the offer to keep a copy, and what is left here of theirs
/// after a Stop. Gives the rows, in order.
pub(super) fn person_rows(ui: &Rc<Ui>, c: &Conversation) -> Vec<gtk::ListBoxRow> {
    let Some(list) = ui.state.borrow().storing.clone() else {
        return Vec::new();
    };
    let mut out: Vec<gtk::ListBoxRow> = Vec::new();
    for mine in [false, true] {
        if let Some(s) = storing::standing(&list, &c.id, mine) {
            out.push(agreement_row(ui, s).upcast());
        }
    }
    if let Some((s, n)) = storing::left_behind(&list, &c.id) {
        let r = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&storing::left_line(
                &c.name, n, s.days,
            )))
            .build();
        r.set_title_lines(0);
        let b = gtk::Button::with_label(storing::DELETE_NOW);
        b.add_css_class("flat");
        b.add_css_class("destructive-text");
        b.set_valign(gtk::Align::Center);
        let (u, who, name) = (ui.clone(), hex(&s.who), c.name.clone());
        b.connect_clicked(move |b| {
            b.set_sensitive(false);
            end(&u, &who, &name, true, true, None);
        });
        r.add_suffix(&b);
        out.push(r.upcast());
    }
    if storing::standing(&list, &c.id, true).is_none() && c.trusted && c.open() {
        let why = list.why_not.as_deref().filter(|_| list.can.is_empty());
        let r = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&storing::offer_button(&c.name)))
            .subtitle(glib::markup_escape_text(
                &why.map_or_else(|| storing::offer_why(&c.name), str::to_owned),
            ))
            .activatable(why.is_none())
            .build();
        r.set_title_lines(0);
        r.set_subtitle_lines(0);
        r.set_sensitive(why.is_none());
        note_words(&r, &storing::offer_button(&c.name));
        let (u, id, name) = (ui.clone(), c.id.clone(), c.name.clone());
        r.connect_activated(move |_| offer_dialog(&u, &id, &name, None));
        out.push(r.upcast());
    }
    out
}

/// Whether the page about someone is shown that says how much one of the two
/// keeps of the other's.
pub(super) fn on_show(ui: &Ui) -> bool {
    let s = ui.state.borrow();
    let View::Chat(who) = &s.view else {
        return false;
    };
    let kept = |l: &iface::StoringReply| {
        let one = |mine| storing::standing(l, who, mine).is_some_and(|s| s.accepted);
        one(true) || one(false)
    };
    ui.chat.panel.shows_sidebar() && s.storing.as_ref().is_some_and(kept)
}

/// Offers to keep a copy of someone's things, or changes what stands: what
/// the one who keeps is told, how much, on which devices that can, and
/// what the other is told.
fn offer_dialog(ui: &Rc<Ui>, who: &str, name: &str, standing: Option<iface::Storing>) {
    let (list, room) = {
        let s = ui.state.borrow();
        let room = s.copies.as_ref().and_then(|c| c.tally.as_ref());
        (
            s.storing.clone(),
            room.map(|t| t.room).zip(s.this_device.clone()),
        )
    };
    let Some(list) = list else { return };
    let title = storing::offer_button(name).trim_end_matches('…').to_owned();
    let win = gtk::Window::builder()
        .title(&title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .build();
    closes_on_escape(&win);
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label(&title, &["heading"]));
    let said = |text: &str, classes: &[&str]| {
        let l = label(text, classes);
        l.set_selectable(true);
        l.set_focusable(false);
        l
    };
    if let Some(k) = &list.keeps {
        col.append(&said(k, &[]));
    }
    let line = row(8);
    line.append(&label(storing::UP_TO, &[]));
    let much = gtk::Entry::new();
    much.set_width_chars(10);
    much.update_property(&[Property::Label(storing::UP_TO)]);
    note_words(&much, &format!("{} (size)", storing::UP_TO));
    let first = standing.as_ref().and_then(|s| s.bytes);
    much.set_text(&first.map_or_else(|| storing::SIZE_FIRST.to_owned(), storing::size_field));
    line.append(&much);
    col.append(&line);
    let on = column(4);
    on.append(&label(storing::ON_EACH, &[]));
    let mut picks: Vec<(gtk::CheckButton, String)> = Vec::new();
    // Those that keep it already stay: adding is all a change does.
    let has: Vec<String> = standing
        .iter()
        .flat_map(|s| s.devices.iter().map(|d| d.name.clone()))
        .collect();
    let new = list.can.iter().filter(|d| !has.contains(d));
    for device in has.iter().chain(new) {
        let b = choice(device);
        b.set_active(standing.is_none() || has.contains(device));
        b.set_sensitive(!has.contains(device));
        on.append(&b);
        if let Some((n, _)) = room.as_ref().filter(|(_, d)| d == device) {
            let l = label(&storing::room_line(device, *n), &["dim-label", "small"]);
            l.set_margin_start(28);
            on.append(&l);
        }
        if !has.contains(device) {
            picks.push((b, device.clone()));
        }
    }
    col.append(&on);
    if let Some(sees) = &list.sees {
        col.append(&said(&storing::told(name, sees), &["dim-label", "small"]));
    }
    let wrong = label("", &["error", "small"]);
    wrong.set_visible(false);
    col.append(&wrong);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(560)
        .child(&col)
        .build();
    let whole = column(0);
    whole.append(&scroll);
    let buttons = row(8);
    margins(&buttons, 12, 16);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let changing = standing.is_some();
    let go = gtk::Button::with_label(if changing {
        model::HOST_SAVE
    } else {
        model::HOST_OFFER
    });
    go.add_css_class("suggested-action");
    buttons.append(&cancel);
    buttons.append(&go);
    whole.append(&buttons);
    win.set_child(Some(&whole));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w, who, name) = (ui.clone(), win.clone(), who.to_owned(), name.to_owned());
    let much2 = much.clone();
    go.connect_clicked(move |go| {
        let say_wrong = |why: &str| {
            wrong.set_text(why);
            wrong.set_visible(true);
        };
        let Some(bytes) = storing::size_typed(&much2.text()) else {
            say_wrong(storing::SIZE_WRONG);
            much2.grab_focus();
            return;
        };
        let chosen: Vec<String> = picks
            .iter()
            .filter(|(b, _)| b.is_active())
            .map(|(_, d)| d.clone())
            .collect();
        if chosen.is_empty() && !changing {
            say_wrong(model::HOST_PICK_ONE);
            return;
        }
        let req = store_offer(&who, &chosen, bytes);
        go.set_sensitive(false);
        let (u, w, name) = (u.clone(), w.clone(), name.clone());
        let (go, wrong) = (go.clone(), wrong.clone());
        glib::spawn_future_local(async move {
            match service::asked(req).await {
                Ok(_) => {
                    w.close();
                    say(&u, &storing::offered(&name, changing), None);
                }
                // Beside the form, which keeps what was typed.
                Err(e) => {
                    go.set_sensitive(true);
                    wrong.set_text(&model::sentence(e.trim()));
                    wrong.set_visible(true);
                }
            }
            refresh(&u);
        });
    });
    win.present();
    much.grab_focus();
}

pub(crate) fn store_offer(who: &str, devices: &[String], bytes: u64) -> iface::StoreOfferArgs {
    iface::StoreOfferArgs {
        who: Some(records::held(who)),
        devices: Some(devices.to_vec()),
        bytes: Some(bytes),
        ..iface::StoreOfferArgs::new()
    }
}

pub(crate) fn store_end(who: &str, mine: bool, delete: bool) -> iface::StoreEndArgs {
    iface::StoreEndArgs {
        who: Some(records::held(who)),
        mine: Some(mine),
        delete: delete.then_some(true),
    }
}

/// What stands between the two, one way, and what can be done about it: a
/// dialog, from the person's page, the conversation and Preferences.
pub(super) fn agreement(ui: &Rc<Ui>, who: &str, mine: bool) {
    let s = {
        let st = ui.state.borrow();
        let list = st.storing.as_ref();
        list.and_then(|l| storing::standing(l, who, mine)).cloned()
    };
    let Some(s) = s else { return };
    let col = column(12);
    margins(&col, 18, 18);
    let words = |text: &str, classes: &[&str]| {
        let l = label(text, classes);
        l.set_selectable(true);
        l.set_focusable(false);
        l
    };
    col.append(&words(&storing::line(&s), &[]));
    if s.accepted {
        if let Some(d) = storing::days_line(&s) {
            col.append(&words(&d, &["dim-label"]));
        }
    }
    let told = if mine { &s.keeps } else { &s.sees };
    col.append(&words(told, &["dim-label"]));
    let buttons = column(8);
    buttons.set_halign(gtk::Align::Fill);
    let d = adw::Dialog::builder()
        .title(if mine {
            format!("{}'s things", s.name)
        } else {
            "A copy of your things".to_owned()
        })
        .content_width(440)
        .build();
    let button = |text: &str, act: Box<dyn Fn()>| {
        let b = gtk::Button::with_label(text);
        let d = d.clone();
        b.connect_clicked(move |_| {
            d.close();
            act();
        });
        buttons.append(&b);
        b
    };
    if !mine && !s.accepted {
        let (u, w, n) = (ui.clone(), who.to_owned(), s.name.clone());
        button(storing::YES, Box::new(move || accept(&u, &w, &n, None)))
            .add_css_class("suggested-action");
        let (u, w, n) = (ui.clone(), who.to_owned(), s.name.clone());
        button(storing::NO, Box::new(move || decline(&u, &w, &n, None)));
    } else {
        if mine {
            let (u, s2) = (ui.clone(), s.clone());
            button(
                storing::CHANGE,
                Box::new(move || offer_dialog(&u, &hex(&s2.who), &s2.name, Some(s2.clone()))),
            );
            if s.accepted {
                let (u, s2) = (ui.clone(), s.clone());
                button(
                    storing::SHOW_SHEET,
                    Box::new(move || show_sheet(&u, &hex(&s2.who), &s2.name)),
                );
            }
        }
        let (u, s2) = (ui.clone(), s.clone());
        button(storing::STOP, Box::new(move || ask_stop(&u, &s2)))
            .add_css_class("destructive-text");
    }
    col.append(&buttons);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&col)
            .build(),
    ));
    d.set_child(Some(&view));
    present_over(ui, &d);
}

/// Over Preferences where it is open, which is a dialog itself.
fn present_over(ui: &Ui, d: &impl IsA<adw::Dialog>) {
    if ui.state.borrow().prefs_open {
        d.present(Some(&ui.prefs));
    } else {
        d.present(Some(&ui.window));
    }
}

/// Before a Stop: what it leaves; and, for the one who keeps a copy,
/// whether it goes from this device at once.
fn ask_stop(ui: &Rc<Ui>, s: &iface::Storing) {
    let only = {
        let st = ui.state.borrow();
        storing::one_copy_without(st.copies.as_ref(), &s.who)
    };
    let d = adw::AlertDialog::new(
        Some(&storing::stop_title(s)),
        Some(&storing::stop_says(s, only.filter(|_| !s.mine))),
    );
    // Only where this device has some of it.
    let now =
        (s.mine && storing::held(s).is_some_and(|n| n > 0)).then(|| choice(storing::DELETE_NOW));
    if let Some(b) = &now {
        d.set_extra_child(Some(b));
    }
    d.add_response("cancel", "Cancel");
    d.add_response("stop", storing::STOP_YES);
    d.set_response_appearance("stop", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    let (u, who, name, mine) = (ui.clone(), hex(&s.who), s.name.clone(), s.mine);
    d.connect_response(Some("stop"), move |_, _| {
        let delete = now.as_ref().is_some_and(|b| b.is_active());
        end(&u, &who, &name, mine, delete, None);
    });
    present_over(ui, &d);
}

fn end(ui: &Rc<Ui>, who: &str, name: &str, mine: bool, delete: bool, failed: Failed) {
    send(
        ui,
        store_end(who, mine, delete),
        {
            let name = name.to_owned();
            move |r: iface::StoreEndReply| storing::stopped(&name, mine, r.deleted)
        },
        failed,
    );
}

pub(super) fn accept(ui: &Rc<Ui>, who: &str, name: &str, failed: Failed) {
    let req = iface::StoreAcceptArgs {
        who: Some(records::held(who)),
    };
    let name = name.to_owned();
    send(ui, req, move |_| storing::accepted(&name), failed);
}

pub(super) fn decline(ui: &Rc<Ui>, who: &str, name: &str, failed: Failed) {
    let name = name.to_owned();
    let req = store_end(who, false, false);
    send(ui, req, move |_| storing::declined(&name), failed);
}

fn send<A>(ui: &Rc<Ui>, req: A, done: impl Fn(A::Reply) -> String + 'static, failed: Failed)
where
    A: iface::typed::Ask + 'static,
{
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match (service::asked(req).await, failed) {
            (Ok(r), _) => say(&u, &done(r), None),
            (Err(e), Some(f)) => f(e),
            (Err(e), None) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

/// The address and key of each device that keeps a copy for someone, to
/// read out or show them (`store-sheet`, D333).
fn show_sheet(ui: &Rc<Ui>, who: &str, name: &str) {
    let (u, who, name) = (ui.clone(), who.to_owned(), name.to_owned());
    glib::spawn_future_local(async move {
        let req = iface::StoreSheetArgs {
            who: Some(records::held(&who)),
        };
        let title = storing::sheet_title(&name);
        let devices = match service::asked(req).await {
            Ok(r) => storing::sheet_text(&r.devices),
            Err(e) => {
                show_refused(&u, &title, &title, &model::sentence(e.trim()));
                return;
            }
        };
        let win = gtk::Window::builder()
            .title(&title)
            .transient_for(&u.window)
            .modal(true)
            .default_width(420)
            .build();
        closes_on_escape(&win);
        let col = column(10);
        margins(&col, 16, 16);
        col.append(&label(&title, &["heading"]));
        col.append(&label(&storing::sheet_how(&name), &[]));
        col.append(&label(storing::SHEET_WORDS, &[]));
        let mono = |text: &str| {
            let l = label(text, &["monospace"]);
            l.set_wrap_mode(gtk::pango::WrapMode::Char);
            l.set_selectable(true);
            l.set_focusable(false);
            l
        };
        let mut text = Vec::new();
        for (device, addresses, key) in &devices {
            let one = column(4);
            one.add_css_class("card");
            one.add_css_class("roomy");
            one.append(&label(device, &["heading"]));
            one.append(&label(storing::ADDRESS, &["dim-label", "small"]));
            if addresses.is_empty() {
                one.append(&label(storing::NO_ADDRESS, &[]));
            }
            for a in addresses {
                one.append(&mono(a));
            }
            one.append(&label(storing::KEY, &["dim-label", "small"]));
            one.append(&mono(key));
            col.append(&one);
            text.push(format!(
                "{device}\n{}: {}\n{}: {key}",
                storing::ADDRESS,
                addresses.join(", "),
                storing::KEY
            ));
        }
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(560)
            .child(&col)
            .build();
        let whole = column(0);
        whole.append(&scroll);
        let buttons = row(8);
        margins(&buttons, 12, 16);
        buttons.set_halign(gtk::Align::End);
        let copy = gtk::Button::with_label("Copy");
        let close = gtk::Button::with_label("Done");
        close.add_css_class("suggested-action");
        buttons.append(&copy);
        buttons.append(&close);
        whole.append(&buttons);
        win.set_child(Some(&whole));
        let text = text.join("\n\n");
        copy.connect_clicked(move |b| b.clipboard().set_text(&text));
        let w = win.clone();
        close.connect_clicked(move |_| w.close());
        win.present();
        close.grab_focus();
    });
}

/// Your devices, with the field for a new one's code ready.
fn add_a_device(ui: &Rc<Ui>) {
    ui.prefs.close();
    show(ui, View::Devices);
    ui.devices.code.grab_focus();
}

/// Whom to ask to keep a copy, then the conversation with them, the words
/// in its field for the person to send or change: nothing is sent here.
/// Those who keep the person's messages come first: they have a device
/// that is always on.
fn ask_someone(ui: &Rc<Ui>) {
    let mut people = trusted_people(ui, &[]);
    {
        let s = ui.state.borrow();
        if let Some(l) = &s.storing {
            people.retain(|c| storing::standing(l, &c.id, false).is_none());
        }
        let keeps = |c: &Conversation| {
            let h = s.hosting.as_ref().and_then(|h| h.hosted_by(&c.id));
            h.is_some_and(|h| h.accepted)
        };
        people.sort_by_key(|c| !keeps(c));
    }
    if people.is_empty() {
        say_nobody(ui);
        return;
    }
    pick_people(
        ui,
        storing::ASK_TITLE,
        storing::ASK_WRITE,
        false,
        true,
        1,
        people,
        |ui, _, chosen| {
            let Some(c) = chosen.first() else { return };
            ui.prefs.close();
            open_conversation(ui, &c.id);
            let entry = &ui.chat.entry;
            entry.set_text(&model::put_back(storing::ASK_MESSAGE, &entry.text()));
            entry.to_end();
            entry.grab_focus();
        },
    );
}

fn say_nobody(ui: &Rc<Ui>) {
    show_refused(
        ui,
        storing::ASK_TITLE,
        storing::ASK_TITLE,
        storing::ASK_NOBODY,
    );
}

/// Notes what `status` says of the copies and of this device being full,
/// for everything here that shows it; whether it is newly full.
pub(super) fn note_status(ui: &Ui, status: &iface::StatusReply) {
    let this = status.devices.iter().find(|d| d.this);
    let this = this.map(|d| d.name.clone()).unwrap_or_default();
    let off: Vec<String> = status
        .devices
        .iter()
        .filter(|d| !d.this && !d.online)
        .map(|d| d.name.clone())
        .collect();
    let full = storing::full(
        status.old.only_here.as_ref(),
        status.old.unchecked,
        &this,
        &off,
    );
    let mut s = ui.state.borrow_mut();
    if full.is_none() {
        s.full_seen = false;
    }
    s.copies = status.copies.clone();
    s.this_device = Some(this).filter(|n| !n.is_empty());
    s.full = full;
}

/// Preferences, at Storage.
pub(super) fn open_page(ui: &Rc<Ui>) {
    open_prefs(ui);
    ui.prefs.set_visible_page(&ui.settings.storage_page);
}
