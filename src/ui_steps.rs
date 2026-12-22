//! Recovery, step by step (clients.md), as the window draws it: one guided
//! sequence drawn from `recover`, `status` and `contacts` (`crate::steps`),
//! from first setup's "I lost my devices". Steps 1 to 3 are the pages the
//! window had (`recover`, `reading`), 4 the new words and their proof, 5 to
//! 7 one page with each, and a removed device's offer to pair again
//! (D268). It lands on the same step after the window is closed and opened
//! again: the service holds where the recovery has got to, and the window's
//! own notes what the person chose of steps 5 to 7.

use std::collections::BTreeMap;

use super::*;
use crate::steps::{self, After, Left, Notes, Pairing, Seen, Step};

/// The pages this module adds to first setup's, and what it keeps between
/// one look and the next.
pub(super) struct Pages {
    /// "I lost my devices": my guardians can help, or I have my sheet.
    guardians: gtk::Button,
    sheet: gtk::Button,
    lost_back: gtk::Button,
    /// The sheet's way (`restore-from-host`).
    sheet_words: gtk::Entry,
    sheet_at: gtk::Entry,
    sheet_key: gtk::Entry,
    restore: gtk::Button,
    sheet_said: gtk::Label,
    sheet_back: gtk::Button,
    /// Step 4's proof: two of the words asked back.
    first_asks: gtk::Label,
    first: gtk::Entry,
    second_asks: gtk::Label,
    second: gtk::Entry,
    check: gtk::Button,
    check_said: gtk::Label,
    again: gtk::Button,
    /// Steps 5 to 7.
    after_step: gtk::Label,
    tabs: gtk::Box,
    after_title: gtk::Label,
    after_says: gtk::Label,
    /// Step 5's code, typed from the device pairing again.
    pair_line: gtk::Box,
    code: gtk::Entry,
    pair: gtk::Button,
    /// The device's address, under Advanced (`pair-type`, `at`).
    pair_more: gtk::Expander,
    at: gtk::Entry,
    after_said: gtk::Label,
    list: gtk::Box,
    aside: gtk::Button,
    away: gtk::Button,
    /// A removed device (D268).
    removed_said: gtk::Label,
    pair_again: gtk::Button,
    not_now: gtk::Button,
    state: RefCell<Kept>,
}

/// What the window keeps between looks.
#[derive(Default)]
struct Kept {
    /// The window's notes, by identity, as read from its folder.
    notes: Option<BTreeMap<String, Notes>>,
    /// The identity the notes now are of.
    me: Option<String>,
    /// The new words, as `recover-finish` gave them, until proved; and
    /// whether it was asked for them since the window started.
    words: Option<Vec<String>>,
    words_asked: bool,
    /// What steps 5 to 7 were last drawn from, so that a look that
    /// changed nothing draws nothing.
    drawn: Option<String>,
    /// The last `recover`, for the lines of what was set aside.
    recover: Option<iface::RecoverReply>,
    /// Those the person asked a contact to put them back in touch with,
    /// and whom they asked (D244), while the window is open.
    asked: BTreeMap<[u8; 8], String>,
    /// This device asked to pair again: the name to show a code under,
    /// once the service starts again with no identity (D268).
    pairing_again: Option<String>,
    /// The person said Not now to pairing again, until the window closes.
    not_now: bool,
    /// What the replies said at the last look.
    seen: Option<Seen>,
}

/// What the person said of steps 5 to 7, held in their account
/// (`recover-steps`, D296); a service that cannot hold it, in this
/// window's notes instead.
fn hold(ui: &Rc<Ui>, args: iface::RecoverStepsArgs, instead: impl FnOnce(&mut Notes) + 'static) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if service::asked(args).await.is_err() {
            note(&u, instead);
        }
        u.setup.more.state.borrow_mut().drawn = None;
        refresh(&u);
    });
}

/// The bytes of a key's start as the steps keep it, in hex.
fn key_bytes(key: &str) -> Vec<u8> {
    hex::decode(key).unwrap_or_default()
}

/// Where the notes are kept: the window's config directory.
fn notes_at() -> std::path::PathBuf {
    glib::user_config_dir()
        .join(crate::DIR)
        .join("recovery.json")
}

fn notes(ui: &Ui) -> Notes {
    let p = &ui.setup.more;
    let mut k = p.state.borrow_mut();
    let me = k.me.clone().unwrap_or_default();
    let all = k.notes.get_or_insert_with(|| {
        steps::read_notes(&std::fs::read_to_string(notes_at()).unwrap_or_default())
    });
    all.get(&me).cloned().unwrap_or_default()
}

/// Changes the notes of the person, and keeps them.
fn note(ui: &Ui, change: impl FnOnce(&mut Notes)) {
    let p = &ui.setup.more;
    let mut k = p.state.borrow_mut();
    let Some(me) = k.me.clone() else { return };
    let all = k.notes.get_or_insert_with(|| {
        steps::read_notes(&std::fs::read_to_string(notes_at()).unwrap_or_default())
    });
    let n = all.entry(me).or_default();
    let was = n.clone();
    change(n);
    if *n != was {
        let at = notes_at();
        if let Some(dir) = at.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&at, steps::write_notes(all));
    }
}

/// What a button is called, for a screen reader and for a test that
/// clicks it by its words: more than its label says.
fn called(w: &impl IsA<gtk::Widget>, words: &str) {
    w.as_ref().update_property(&[Property::Label(words)]);
    note_words(w, words);
}

/// A step's page: which of the seven it is, above its title.
pub(super) fn step_mark() -> gtk::Label {
    label("", &["dim-label", "caption"])
}

/// The pages, added to first setup's.
pub(super) fn build(steps_: &gtk::Stack) -> Pages {
    let wide = |l: &gtk::Label| {
        l.set_max_width_chars(WORDS_WIDE);
    };
    // I lost my devices.
    let lost = column(14);
    lost.append(&label("I lost my devices", &["title-2"]));
    let how = label(
        "Your guardians can bring you back, or your recovery sheet can, with its 24 words and \
         the always-on device written on it.",
        &["dim-label"],
    );
    wide(&how);
    lost.append(&how);
    let guardians = gtk::Button::with_label("My guardians can help");
    guardians.add_css_class("suggested-action");
    lost.append(&guardians);
    let sheet = gtk::Button::with_label("I have my recovery sheet");
    lost.append(&sheet);
    let lost_back = gtk::Button::with_label("Back");
    lost_back.add_css_class("flat");
    lost_back.set_halign(gtk::Align::Start);
    lost.append(&lost_back);
    steps_.add_named(&lost, Some("lost"));

    // The sheet's way.
    let restoring = column(10);
    restoring.append(&label("Back with your recovery sheet", &["title-2"]));
    let how = label(
        "Type the 24 words, and the address and key of the always-on device your sheet names. \
         This device then becomes one of yours, and you carry on from pairing your devices \
         again.",
        &["dim-label"],
    );
    wide(&how);
    restoring.append(&how);
    let entry = |placeholder: &str, name: &str| {
        let e = gtk::Entry::new();
        e.set_placeholder_text(Some(placeholder));
        e.update_property(&[Property::Label(name)]);
        e
    };
    let sheet_words = entry("Your 24 recovery words", "Your 24 recovery words");
    restoring.append(&sheet_words);
    let sheet_at = entry("192.168.1.20:7171", "The always-on device's address");
    restoring.append(&sheet_at);
    let sheet_key = entry(
        "Its key, as the sheet writes it",
        "The always-on device's key",
    );
    restoring.append(&sheet_key);
    let restore = gtk::Button::with_label("Restore");
    restore.add_css_class("suggested-action");
    restoring.append(&restore);
    let sheet_said = label("", &["dim-label"]);
    wide(&sheet_said);
    restoring.append(&sheet_said);
    let sheet_back = gtk::Button::with_label("Back");
    sheet_back.add_css_class("flat");
    sheet_back.set_halign(gtk::Align::Start);
    restoring.append(&sheet_back);
    steps_.add_named(&restoring, Some("sheet"));

    // Step 4, the proof.
    let prove = column(10);
    prove.append(&label(&steps::step_of(4), &["dim-label", "caption"]));
    prove.append(&label("Check your new words", &["title-2"]));
    let first_asks = label("", &[]);
    let first = gtk::Entry::new();
    first.set_placeholder_text(Some("Word"));
    let second_asks = label("", &[]);
    let second = gtk::Entry::new();
    second.set_placeholder_text(Some("Word"));
    second.set_activates_default(true);
    let check = gtk::Button::with_label("Check");
    check.add_css_class("suggested-action");
    let check_said = label("", &["dim-label"]);
    wide(&check_said);
    let again = gtk::Button::with_label("Show the words again");
    again.add_css_class("flat");
    again.set_halign(gtk::Align::Start);
    for w in [
        first_asks.upcast_ref::<gtk::Widget>(),
        first.upcast_ref(),
        second_asks.upcast_ref(),
        second.upcast_ref(),
        check.upcast_ref(),
        check_said.upcast_ref(),
        again.upcast_ref(),
    ] {
        prove.append(w);
    }
    steps_.add_named(&prove, Some("prove"));

    // Steps 5 to 7.
    let after = column(12);
    let after_step = step_mark();
    after.append(&after_step);
    let tabs = row(6);
    after.append(&tabs);
    let after_title = label("", &["title-2"]);
    after.append(&after_title);
    let after_says = label("", &["dim-label"]);
    wide(&after_says);
    after.append(&after_says);
    let pair_line = row(8);
    let code = gtk::Entry::new();
    code.set_hexpand(true);
    code.set_placeholder_text(Some("The code it shows"));
    code.update_property(&[Property::Label("The code your device shows")]);
    let pair = gtk::Button::with_label("Pair");
    pair_line.append(&code);
    pair_line.append(&pair);
    after.append(&pair_line);
    let (pair_more, at) = pair_at_field();
    after.append(&pair_more);
    let after_said = label("", &["dim-label"]);
    wide(&after_said);
    after.append(&after_said);
    let list = column(8);
    after.append(&list);
    let foot = row(8);
    let aside = gtk::Button::with_label("Set this aside");
    aside.add_css_class("flat");
    let away = gtk::Button::with_label("Go to your conversations");
    away.add_css_class("flat");
    foot.append(&aside);
    foot.append(&away);
    after.append(&foot);
    steps_.add_named(&after, Some("after"));

    // A removed device (D268).
    let removed = column(14);
    removed.append(&label("This device was removed", &["title-2"]));
    let removed_said = label(
        "It is no longer one of your devices: it can no longer read or change anything of \
         yours. Pair it again, as a new device, from one you use; it keeps what it holds.",
        &[],
    );
    wide(&removed_said);
    removed.append(&removed_said);
    let pair_again = gtk::Button::with_label("Pair it again");
    pair_again.add_css_class("suggested-action");
    removed.append(&pair_again);
    let not_now = gtk::Button::with_label("Not now");
    not_now.add_css_class("flat");
    not_now.set_halign(gtk::Align::Start);
    removed.append(&not_now);
    steps_.add_named(&removed, Some("removed"));

    Pages {
        guardians,
        sheet,
        lost_back,
        sheet_words,
        sheet_at,
        sheet_key,
        restore,
        sheet_said,
        sheet_back,
        first_asks,
        first,
        second_asks,
        second,
        check,
        check_said,
        again,
        after_step,
        tabs,
        after_title,
        after_says,
        pair_line,
        code,
        pair,
        pair_more,
        at,
        after_said,
        list,
        aside,
        away,
        removed_said,
        pair_again,
        not_now,
        state: RefCell::new(Kept::default()),
    }
}

/// The new words, from `recover-finish`: shown at step 4 until proved.
pub(super) fn finished(ui: &Rc<Ui>, words: &[String]) {
    let mut k = ui.setup.more.state.borrow_mut();
    k.words = (!words.is_empty()).then(|| words.to_vec());
    k.words_asked = true;
}

/// Where the recovery has got to, drawn: true where a page of the steps is
/// shown, so that nothing else is.
pub(super) async fn land(ui: &Rc<Ui>, status: &iface::StatusReply) -> bool {
    let p = &ui.setup.more;
    let me = status.identity.map(|i| hex(&i));
    // This device asked to pair again, and starts again with no identity:
    // a code, under the name it had (D268).
    if me.is_none() {
        if let Some(name) = p.state.borrow_mut().pairing_again.take() {
            ui.setup.device.set_text(&name);
            ui.whole.set_visible_child_name("setup");
            join_devices(ui);
            return true;
        }
    }
    if let Some(me) = &me {
        p.state.borrow_mut().me = Some(me.clone());
    }
    // Removed from the person's devices: an offer to pair again.
    if status.removed && me.is_some() && !p.state.borrow().not_now {
        ui.whole.set_visible_child_name("setup");
        ui.setup.steps.set_visible_child_name("removed");
        return true;
    }
    if ui.setup.busy.get() {
        return true;
    }
    let r = service::asked(iface::RecoverArgs::new()).await.ok();
    let contacts = match me {
        Some(_) => service::asked(iface::ContactsArgs::new())
            .await
            .map(|c| c.contacts)
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let seen = Seen::of(r.as_ref(), status, &contacts);
    p.state.borrow_mut().seen = Some(seen.clone());
    // The names `recover` gives the devices to pair again, noted: once one
    // is paired again, the service names its old key no more.
    if me.is_some() && !seen.pair_again.is_empty() {
        let named: Vec<(String, String)> = seen
            .pair_again
            .iter()
            .filter_map(|d| Some((d.key.clone(), d.name.clone()?)))
            .collect();
        note(ui, |n| {
            for (k, v) in named {
                n.names.entry(k).or_insert(v);
            }
        });
    }
    // What the account holds of steps 5 to 7 stands in for the notes
    // (D296), read the same on every device of the person's.
    let mut notes = steps::held(&notes(ui), &seen);
    // The new words, kept by the service until the person says they wrote
    // them down (D199), asked for once a start after a recovery here.
    let ask_words = {
        let k = p.state.borrow();
        me.is_some() && !k.words_asked && !notes.over && !seen.pair_again.is_empty()
    };
    if ask_words {
        let again = service::asked(recover_finish(false)).await.ok();
        let mut k = p.state.borrow_mut();
        k.words_asked = true;
        if let Some(v) = again {
            let w: Vec<String> = v.words.split_whitespace().map(str::to_owned).collect();
            k.words = (!w.is_empty()).then_some(w);
        }
    }
    if let Some(w) = &seen.words {
        let mut k = p.state.borrow_mut();
        if k.words.is_none() {
            k.words = Some(w.split_whitespace().map(str::to_owned).collect());
        }
    }
    let words = p.state.borrow().words.as_ref().map(|w| w.join(" "));
    p.state.borrow_mut().recover = r.clone();
    let step = steps::step(&seen, words.as_deref(), &notes);
    // The sequence ended: never shown again.
    if step == Step::None && me.is_some() && !notes.over {
        let recovered = notes.sheet || !seen.pair_again.is_empty() || !seen.unreached.is_empty();
        if recovered {
            note(ui, |n| n.over = true);
            notes.over = true;
        }
    }
    ui.getting_back.set_visible(false);
    let page = |name: &str| {
        ui.whole.set_visible_child_name("setup");
        if ui.setup.steps.visible_child_name().as_deref() != Some(name) {
            ui.setup.steps.set_visible_child_name(name);
        }
    };
    match &step {
        Step::None => false,
        Step::Ask => {
            ui.setup.recover_step.set_text(&steps::step_of(1));
            page("recover");
            true
        }
        Step::Read | Step::Wait { .. } => {
            if let Some(r) = &r {
                draw_progress(ui, r);
            }
            let n = step.number().unwrap_or(2);
            ui.setup.reading_step.set_text(&steps::step_of(n));
            ui.setup.reading_title.set_text(match step {
                Step::Wait { in_effect: true } => "Your recovery is in effect",
                Step::Wait { .. } => steps::title(3),
                _ => steps::title(2),
            });
            ui.setup
                .wait_says
                .set_visible(step == Step::Wait { in_effect: false });
            // About how long is left (`confirm_from_ms`, clients.md step 3).
            let says = match steps::wait_line(&seen) {
                Some(left) => format!("{} {left}", steps::WAIT_SAYS),
                None => steps::WAIT_SAYS.to_owned(),
            };
            if ui.setup.wait_says.text() != says {
                ui.setup.wait_says.set_text(&says);
            }
            page("reading");
            true
        }
        Step::Words => {
            let shown = ui.setup.steps.visible_child_name();
            if !matches!(shown.as_deref(), Some("recovered" | "prove")) {
                let words = p.state.borrow().words.clone().unwrap_or_default();
                show_words(ui, &words);
                page("recovered");
            } else {
                ui.whole.set_visible_child_name("setup");
            }
            true
        }
        Step::After(a) if a.away => {
            ui.getting_back.set_label(&steps::away_line(a));
            if let Some(l) = ui.getting_back.child().and_downcast::<gtk::Label>() {
                l.set_wrap(true);
                l.set_xalign(0.0);
            }
            ui.getting_back.set_visible(true);
            false
        }
        Step::After(a) => {
            draw_after_loss(ui, status).await;
            draw_after(ui, a, &seen, &notes);
            page("after");
            true
        }
    }
}

/// Step 4: the new words, then their proof.
fn show_words(ui: &Rc<Ui>, words: &[String]) {
    let s = &ui.setup;
    let grid = &s.new_words;
    while let Some(c) = grid.first_child() {
        grid.remove(&c);
    }
    for (i, w) in words.iter().enumerate() {
        let cell = label(&format!("{}. {w}", i + 1), &["mono"]);
        grid.attach(&cell, (i / 8) as i32, (i % 8) as i32, 1, 1);
    }
}

/// From the words to their proof: two of them asked back, off the screen.
fn ask_back(ui: &Rc<Ui>) {
    let p = &ui.setup.more;
    let words = p.state.borrow().words.clone().unwrap_or_default();
    let at = steps::proof_at(&words);
    for (l, e, i) in [
        (&p.first_asks, &p.first, at[0]),
        (&p.second_asks, &p.second, at[1]),
    ] {
        let says = format!("Word number {}", i + 1);
        l.set_text(&says);
        e.update_property(&[Property::Label(&says)]);
        e.set_text("");
    }
    p.check_said.set_text("");
    let grid = &ui.setup.new_words;
    while let Some(c) = grid.first_child() {
        grid.remove(&c);
    }
    ui.setup.steps.set_visible_child_name("prove");
    p.first.grab_focus();
}

/// Checks the two words; once right, tells the service they are written
/// down (`recover-words-written`, D199), and the steps go on.
fn check_words(ui: &Rc<Ui>) {
    let p = &ui.setup.more;
    let words = p.state.borrow().words.clone().unwrap_or_default();
    let at = steps::proof_at(&words);
    let typed = [p.first.text().to_string(), p.second.text().to_string()];
    if !steps::proved(&words, at, [&typed[0], &typed[1]]) {
        p.check_said.set_text(&steps::not_proved(at));
        return;
    }
    p.check.set_sensitive(false);
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let done = service::asked(iface::RecoverWordsWrittenArgs::new()).await;
        let p = &u.setup.more;
        p.check.set_sensitive(true);
        match done {
            Ok(_) => {
                p.first.set_text("");
                p.second.set_text("");
                p.state.borrow_mut().words = None;
                refresh(&u);
            }
            Err(e) => p.check_said.set_text(&e),
        }
    });
}

/// Steps 5 to 7, the one shown with what is left of each; drawn again
/// only when something it is drawn from changed.
fn draw_after(ui: &Rc<Ui>, a: &After, seen: &Seen, notes: &Notes) {
    let p = &ui.setup.more;
    let asked = p.state.borrow().asked.clone();
    let lost = p
        .state
        .borrow()
        .recover
        .as_ref()
        .map(|r| model::recovered(r).set_aside)
        .unwrap_or_default();
    let key = format!("{a:?}{seen:?}{notes:?}{asked:?}{lost:?}");
    if p.state.borrow().drawn.as_deref() == Some(key.as_str()) {
        return;
    }
    p.state.borrow_mut().drawn = Some(key);
    let n = a.shown;
    p.after_step.set_text(&steps::step_of(n));
    clear(&p.tabs);
    for t in 5..=7u8 {
        let b = gtk::Button::new();
        let inner = column(0);
        inner.append(&one_line(&format!("{t}. {}", steps::title(t)), &[]));
        inner.append(&one_line(
            &steps::left_words(t, a.left(t)),
            &["dim-label", "caption"],
        ));
        b.set_child(Some(&inner));
        called(&b, &format!("{t}. {}", steps::title(t)));
        if t == n {
            b.add_css_class("suggested-action");
        } else {
            b.add_css_class("flat");
        }
        let u = ui.clone();
        b.connect_clicked(move |_| {
            note(&u, |x| x.at = Some(t));
            refresh(&u);
        });
        p.tabs.append(&b);
    }
    p.after_title.set_text(steps::title(n));
    p.after_says.set_text(steps::says(n, notes.sheet));
    p.pair_line.set_visible(n == 5 && !notes.sheet);
    p.pair_more.set_visible(n == 5 && !notes.sheet);
    if n != 5 {
        p.after_said.set_text("");
    }
    clear(&p.list);
    match n {
        5 => draw_pairing(ui, seen, notes),
        6 => draw_reach(ui, seen, &asked),
        _ => draw_reviews(ui, seen, &lost),
    }
    let left = a.left(n);
    p.aside.set_visible(left != Left::Done);
    p.aside.set_label(match left {
        Left::Aside => "Take this up again",
        _ => "Set this aside",
    });
}

/// Step 5: each device the account remembers, as it stands.
fn draw_pairing(ui: &Rc<Ui>, seen: &Seen, notes: &Notes) {
    let p = &ui.setup.more;
    if notes.sheet && seen.devices.is_empty() {
        p.list.append(&label(steps::ARRIVING, &["dim-label"]));
    }
    for (d, state) in steps::to_pair(seen, notes) {
        let line = row(12);
        line.add_css_class("rule");
        line.append(&gtk::Image::from_icon_name("computer-symbolic"));
        let words = column(0);
        words.set_hexpand(true);
        let name = steps::device_name(d, notes);
        words.append(&one_line(&name, &["heading"]));
        words.append(&label(
            steps::pairing_words(state, notes.sheet),
            &["dim-label", "small"],
        ));
        line.append(&words);
        let key = d.key.clone();
        match (state, notes.sheet) {
            (Pairing::Waiting, false) => {
                let b = gtk::Button::with_label("I no longer have it");
                b.add_css_class("flat");
                b.set_valign(gtk::Align::Center);
                called(&b, &format!("I no longer have {name}"));
                let u = ui.clone();
                b.connect_clicked(move |_| {
                    let k = key.clone();
                    let req = recover_device(&key_bytes(&k), false);
                    hold(&u, req, move |n| n.settled.push(k));
                });
                line.append(&b);
            }
            (Pairing::Settled, false) => {
                let b = gtk::Button::with_label("I have it after all");
                called(&b, &format!("I have {name} after all"));
                b.add_css_class("flat");
                b.set_valign(gtk::Align::Center);
                let u = ui.clone();
                b.connect_clicked(move |_| {
                    let k = key.clone();
                    let req = recover_device(&key_bytes(&k), true);
                    hold(&u, req, move |n| n.settled.retain(|x| *x != k));
                });
                line.append(&b);
            }
            (Pairing::Waiting, true) => {
                let keep = gtk::Button::with_label("I still have it");
                called(&keep, &format!("I still have {name}"));
                keep.add_css_class("flat");
                keep.set_valign(gtk::Align::Center);
                let (u, k) = (ui.clone(), key.clone());
                keep.connect_clicked(move |_| {
                    let k = k.clone();
                    let req = recover_device(&key_bytes(&k), true);
                    hold(&u, req, move |n| n.settled.push(k));
                });
                line.append(&keep);
                let remove = gtk::Button::with_label(model::REMOVE_DEVICE);
                remove.add_css_class("flat");
                remove.set_valign(gtk::Align::Center);
                called(&remove, &format!("Remove {name}"));
                let (u, n) = (ui.clone(), name.clone());
                remove.connect_clicked(move |_| remove_device(&u, &key, &n));
                line.append(&remove);
            }
            _ => {}
        }
        p.list.append(&line);
    }
}

/// Step 6: every contact not reached yet, with the device that recorded
/// them, an invitation, asking someone already reached, and a refusal
/// beside each (D242, D244).
fn draw_reach(ui: &Rc<Ui>, seen: &Seen, asked: &BTreeMap<[u8; 8], String>) {
    let p = &ui.setup.more;
    if seen.unreached.is_empty() {
        p.list
            .append(&label("Everyone is back in touch.", &["dim-label"]));
    }
    for c in &seen.unreached {
        let line = row(10);
        line.add_css_class("rule");
        let words = column(0);
        words.set_hexpand(true);
        words.append(&one_line(&c.name, &["heading"]));
        words.append(&label(&steps::recorded_by(c), &["dim-label", "small"]));
        if let Some(via) = asked.get(&c.id) {
            words.append(&label(
                &steps::asked_via(via, &c.name),
                &["dim-label", "small"],
            ));
        }
        line.append(&words);
        let invite = gtk::Button::with_label("Invite…");
        called(&invite, &format!("Invite {}", c.name));
        let (u, name) = (ui.clone(), c.name.clone());
        invite.connect_clicked(move |_| invite_again(&u, &name));
        let ask = gtk::Button::with_label("Ask someone…");
        called(
            &ask,
            &format!("Ask someone to put you back in touch with {}", c.name),
        );
        ask.set_sensitive(!seen.reached.is_empty());
        if seen.reached.is_empty() {
            ask.set_tooltip_text(Some("Nobody is back in touch yet"));
        }
        let (u, who, reached) = (ui.clone(), c.clone(), seen.reached.clone());
        ask.connect_clicked(move |_| ask_someone(&u, &who, &reached));
        let refuse = gtk::Button::with_label("Refuse");
        refuse.add_css_class("flat");
        called(&refuse, &format!("Refuse {}", c.name));
        let (u, id, name) = (ui.clone(), c.id, c.name.clone());
        refuse.connect_clicked(move |_| refuse_unreached(&u, &id, &name));
        for b in [&invite, &ask, &refuse] {
            b.set_valign(gtk::Align::Center);
            line.append(b);
        }
        p.list.append(&line);
    }
}

/// Step 7: how many spaces wait, and the review (piece 3's).
fn draw_reviews(ui: &Rc<Ui>, seen: &Seen, lost: &[String]) {
    let p = &ui.setup.more;
    let says = model::reviews_waiting_line(seen.reviews)
        .unwrap_or_else(|| "Nothing waits for your review.".to_owned());
    p.list.append(&label(&says, &[]));
    for l in lost {
        p.list.append(&label(l, &["dim-label", "small"]));
    }
    if seen.reviews > 0 {
        let open = gtk::Button::with_label(model::REVIEW_TITLE);
        open.add_css_class("suggested-action");
        open.set_halign(gtk::Align::Start);
        let u = ui.clone();
        open.connect_clicked(move |_| open_review(&u));
        p.list.append(&open);
    }
}

/// An invitation for a contact to reach again: sent by whatever way the
/// person shares; it reaches them in the same conversation.
fn invite_again(ui: &Rc<Ui>, name: &str) {
    invite_so(ui, name, None);
}

/// The same; `over` is the window that shows the one made before, where
/// the person said yes to a friend's device passing this one on (D348).
fn invite_so(ui: &Rc<Ui>, name: &str, over: Option<gtk::Window>) {
    let far = over.is_some();
    let req = iface::InviteArgs {
        from_afar: far.then_some(true),
        ..invite_for(false, "", name)
    };
    let (u, name) = (ui.clone(), name.to_owned());
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(v) => {
                let reach = column(8);
                let shown: Rc<RefCell<Option<gtk::Window>>> = Rc::default();
                let (n, w) = (name.clone(), shown.clone());
                draw_reach_of(&u, &reach, &model::invite_reach(&v, far), move |u| {
                    invite_so(u, &n, w.borrow().clone())
                });
                if let Some(w) = over {
                    w.close();
                }
                let win = show_code_for(
                    &u,
                    &format!("An invitation for {name}"),
                    &format!("For {name}"),
                    &format!(
                        "Send it to {name} by whatever way you share. Once they take it up, you \
                         are back in touch, in the same conversation."
                    ),
                    &v.code,
                    Some(reach.upcast_ref()),
                );
                shown.replace(Some(win));
            }
            Err(e) => {
                if let Some(w) = over {
                    w.close();
                }
                u.setup.more.after_said.set_text(&e)
            }
        }
    });
}

/// Asking a contact already reached to put the person back in touch with
/// one not reached (`group-connect` `via`, D244, D256).
fn ask_someone(ui: &Rc<Ui>, who: &steps::Unreached, reached: &[([u8; 8], String)]) {
    let title = format!("Back in touch with {}", who.name);
    let win = gtk::Window::builder()
        .title(&title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(
        &format!(
            "Whom should we ask to put you back in touch with {}?",
            who.name
        ),
        &["heading"],
    ));
    col.append(&label(
        &format!(
            "They are told you know each other, and that you want to reach {} again.",
            who.name
        ),
        &["dim-label"],
    ));
    let note_entry = gtk::Entry::new();
    note_entry.set_placeholder_text(Some("A few words for them (optional)"));
    note_entry.update_property(&[Property::Label("A few words for them")]);
    let said = label("", &["dim-label"]);
    for (id, name) in reached {
        let b = gtk::Button::with_label(&format!("Ask {name}"));
        let (u, w, via, via_name, to, to_name, n, s) = (
            ui.clone(),
            win.clone(),
            *id,
            name.clone(),
            who.id,
            who.name.clone(),
            note_entry.clone(),
            said.clone(),
        );
        b.connect_clicked(move |_| {
            let req = reconnect_via(&via, &to, n.text().trim());
            let (u, w, via_name, to_name, s) = (
                u.clone(),
                w.clone(),
                via_name.clone(),
                to_name.clone(),
                s.clone(),
            );
            glib::spawn_future_local(async move {
                match service::asked(req).await {
                    Ok(_) => {
                        u.setup
                            .more
                            .state
                            .borrow_mut()
                            .asked
                            .insert(to, via_name.clone());
                        u.setup
                            .more
                            .after_said
                            .set_text(&steps::asked_via(&via_name, &to_name));
                        w.close();
                        refresh(&u);
                    }
                    Err(e) => s.set_text(&e),
                }
            });
        });
        col.append(&b);
    }
    col.append(&note_entry);
    col.append(&said);
    let cancel = gtk::Button::with_label("Cancel");
    cancel.set_halign(gtk::Align::End);
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    col.append(&cancel);
    win.set_child(Some(&col));
    closes_on_escape(&win);
    win.present();
}

/// Someone the person does not know, recorded perhaps while a device of
/// theirs was in someone else's hands: refused, and off the list.
fn refuse_unreached(ui: &Rc<Ui>, id: &[u8; 8], name: &str) {
    let req = contact_setting(records::id(id), "refuse");
    let (u, name) = (ui.clone(), name.to_owned());
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => {
                u.setup
                    .more
                    .after_said
                    .set_text(&format!("{name} refused. They are not told."));
                refresh(&u);
            }
            Err(e) => u.setup.more.after_said.set_text(&e),
        }
    });
}

/// Step 5: the code a device pairing again shows, typed here.
fn pair_typed(ui: &Rc<Ui>) {
    let p = &ui.setup.more;
    let code = p.code.text().trim().to_owned();
    if code.is_empty() {
        return;
    }
    let at = p.at.text().to_string();
    p.after_said.set_text("Pairing…");
    p.pair.set_sensitive(false);
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let done = service::asked(pair_type(&code, &at, false)).await;
        let p = &u.setup.more;
        p.pair.set_sensitive(true);
        match done {
            Ok(v) => {
                p.code.set_text("");
                p.at.set_text("");
                p.after_said
                    .set_text(&format!("{} is paired again.", v.name));
                refresh(&u);
            }
            Err(e) => p.after_said.set_text(&e),
        }
    });
}

/// The sheet's way: the words, and the host's address and key. The key
/// goes as it was typed: the service reads it and says where it has a slip
/// (D312).
fn restore_typed(ui: &Rc<Ui>) {
    let p = &ui.setup.more;
    let words = p.sheet_words.text().trim().to_owned();
    let at = p.sheet_at.text().trim().to_owned();
    let key = p.sheet_key.text().trim().to_owned();
    if words.split_whitespace().count() != 24 || at.is_empty() || key.is_empty() {
        p.sheet_said
            .set_text("Type all 24 words, the address and the key, as the sheet has them.");
        return;
    }
    p.sheet_said.set_text("Reaching your always-on device…");
    p.restore.set_sensitive(false);
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let done = service::asked(restore_from_host(&words, &at, &key)).await;
        let p = &u.setup.more;
        p.restore.set_sensitive(true);
        match done {
            Ok(_) => {
                p.sheet_words.set_text("");
                p.sheet_said.set_text("");
                // Whose this device now is, for the notes.
                if let Ok(s) = service::asked(iface::StatusArgs::new()).await {
                    if let Some(i) = s.identity {
                        p.state.borrow_mut().me = Some(hex(&i));
                        note(&u, |n| n.sheet = true);
                    }
                }
                refresh(&u);
            }
            Err(e) => p.sheet_said.set_text(&e),
        }
    });
}

/// This device removed: it pairs again, keeping what it holds (D268); the
/// service starts again with no identity, and then shows a code.
fn pair_this_again(ui: &Rc<Ui>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let name = service::asked(iface::StatusArgs::new())
            .await
            .map(|s| s.name)
            .unwrap_or_default();
        u.setup.more.removed_said.set_text("Starting again…");
        say(&u, "Starting again…", None);
        match service::asked(iface::PairAgainArgs::new()).await {
            Ok(_) => {
                u.setup.more.state.borrow_mut().pairing_again = Some(name);
                // The service stops and starts again: looked at until it is
                // back, with no identity.
                for _ in 0..60 {
                    glib::timeout_future(std::time::Duration::from_millis(500)).await;
                    if let Ok(s) = service::asked(iface::StatusArgs::new()).await {
                        if s.identity.is_none() {
                            break;
                        }
                    }
                }
                refresh(&u);
            }
            Err(e) => u.setup.more.removed_said.set_text(&e),
        }
    });
}

/// Beside this device on Your devices.
pub(super) const PAIR_AGAIN: &str = "Pair again…";

/// On the person's word, where this device has not heard it was removed
/// (interface.md, `pair-again`): asked plainly first.
pub(super) fn ask_pair_again(ui: &Rc<Ui>) {
    let title = "Pair this device again";
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(440)
        .build();
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label("Pair this device again?", &["heading"]));
    col.append(&label(steps::PAIR_AGAIN_SAYS, &[]));
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let yes = gtk::Button::with_label("Pair it again");
    yes.add_css_class("destructive-action");
    buttons.append(&cancel);
    buttons.append(&yes);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w) = (ui.clone(), win.clone());
    yes.connect_clicked(move |_| {
        w.close();
        pair_this_again(&u);
    });
    closes_on_escape(&win);
    win.present();
    cancel.grab_focus();
}

/// What each of the pages' buttons does.
pub(super) fn connect(ui: &Rc<Ui>) {
    let p = &ui.setup.more;
    let u = ui.clone();
    ui.setup.lost.connect_clicked(move |_| {
        u.setup.steps.set_visible_child_name("lost");
    });
    let u = ui.clone();
    p.guardians.connect_clicked(move |_| {
        u.setup.recover_said.set_text("");
        u.setup.recover_step.set_text(&steps::step_of(1));
        u.setup.steps.set_visible_child_name("recover");
        // One already under way on this device goes on from where it was.
        refresh(&u);
    });
    let u = ui.clone();
    p.sheet.connect_clicked(move |_| {
        u.setup.more.sheet_said.set_text("");
        u.setup.steps.set_visible_child_name("sheet");
    });
    for b in [&p.lost_back, &p.sheet_back] {
        let u = ui.clone();
        let to = if b == &p.lost_back { "start" } else { "lost" };
        b.connect_clicked(move |_| u.setup.steps.set_visible_child_name(to));
    }
    let u = ui.clone();
    p.restore.connect_clicked(move |_| restore_typed(&u));
    let u = ui.clone();
    p.sheet_key.connect_activate(move |_| restore_typed(&u));
    let u = ui.clone();
    ui.setup.recovered.connect_clicked(move |_| ask_back(&u));
    let u = ui.clone();
    p.check.connect_clicked(move |_| check_words(&u));
    let u = ui.clone();
    p.second.connect_activate(move |_| check_words(&u));
    let u = ui.clone();
    p.again.connect_clicked(move |_| {
        let words = u
            .setup
            .more
            .state
            .borrow()
            .words
            .clone()
            .unwrap_or_default();
        show_words(&u, &words);
        u.setup.steps.set_visible_child_name("recovered");
    });
    let u = ui.clone();
    p.pair.connect_clicked(move |_| pair_typed(&u));
    let u = ui.clone();
    p.code.connect_activate(move |_| pair_typed(&u));
    let u = ui.clone();
    p.at.connect_activate(move |_| pair_typed(&u));
    let u = ui.clone();
    p.aside.connect_clicked(move |_| {
        // The step on show: set aside, or taken up again, as it stands.
        let n = shown_step(&u);
        let seen = u.setup.more.state.borrow().seen.clone().unwrap_or_default();
        let aside = steps::held(&notes(&u), &seen).aside.contains(&n);
        hold(&u, recover_step_aside(n, !aside), move |x| {
            x.aside.retain(|a| *a != n);
            if !aside {
                x.aside.push(n);
            }
        });
    });
    let u = ui.clone();
    p.away.connect_clicked(move |_| {
        note(&u, |x| x.away = true);
        u.setup.steps.set_visible_child_name("start");
        refresh(&u);
    });
    let u = ui.clone();
    ui.getting_back.connect_clicked(move |_| {
        note(&u, |x| x.away = false);
        u.setup.more.state.borrow_mut().drawn = None;
        refresh(&u);
    });
    let u = ui.clone();
    p.pair_again.connect_clicked(move |_| pair_this_again(&u));
    let u = ui.clone();
    p.not_now.connect_clicked(move |_| {
        u.setup.more.state.borrow_mut().not_now = true;
        u.setup.steps.set_visible_child_name("start");
        refresh(&u);
    });
}

/// The step of 5 to 7 on show, as its mark says.
fn shown_step(ui: &Ui) -> u8 {
    ui.setup
        .more
        .after_step
        .text()
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(5)
}
