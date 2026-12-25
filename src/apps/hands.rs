//! The hands: tapping, dragging and typing on what a look draws. There is one
//! of each gesture for the whole screen, and the box under it is asked what it
//! stands for.

use super::boxes::{is_band, links, Bx, Held};
use super::Apps;
use gtk::prelude::*;
use gtk::{gdk, gio, glib, graphene};
use look::{Is, Lay};
use std::cell::RefCell;
use std::rc::Rc;

/// A tick is tapped from this far around it.
const NEAR: f32 = 14.0;

/// The box at a place on the screen that a tap there is for.
fn at(w: &Apps, x: f64, y: f64) -> Option<Bx> {
    let found = w.scroll.pick(x, y, gtk::PickFlags::DEFAULT)?;
    let b = found
        .downcast_ref::<Bx>()
        .cloned()
        .or_else(|| found.ancestor(Bx::static_type()).and_downcast())?;
    if let Some(all) = b.up(|n| n.tap.is_some()).filter(|b| is_band(&b.node())) {
        return Some(all);
    }
    // a tick is small, and a thumb is not
    let point = graphene::Point::new(x as f32, y as f32);
    if let Some(line) = b.up(|n| n.thing.is_some()) {
        for t in line.down(&|n| matches!(n.is, Is::Tick { .. }) && n.tap.is_some()) {
            if t.compute_bounds(&w.scroll)
                .is_some_and(|r| r.inset_r(-NEAR, -NEAR).contains_point(&point))
            {
                return Some(t);
            }
        }
    }
    Some(b)
}

/// What can be moved about at a box: the thing it is of, or else the group it
/// heads.
pub fn line_of(b: &Bx) -> Option<Bx> {
    b.up(|n| n.thing.is_some() || n.group.is_some())
}

/// What the session knows that by.
pub fn id_of(line: &Bx) -> look::Id {
    let n = line.node();
    n.group.clone().or(n.thing.clone()).unwrap_or_default()
}

/// What the keyboard is on goes so many places on, by Alt and an arrow. Says
/// whether it is on anything that could.
pub fn step(w: &Rc<Apps>, by: i32) -> bool {
    let line = w.focused().and_then(|b| line_of(&b));
    if let Some(id) = line.as_ref().map(id_of) {
        w.act(|s| s.step(&id, by));
    }
    line.is_some()
}

/// The link at a place on the screen, in the box there.
fn link(w: &Apps, b: &Bx, x: f64, y: f64) -> Option<String> {
    let p = graphene::Point::new(x as f32, y as f32);
    let p = w.scroll.compute_point(b, &p)?;
    b.link(p.x() as f64, p.y() as f64)
}

pub fn tap(w: &Rc<Apps>, b: &Bx) {
    if let Some(b) = b.up(|n| n.tap.is_some() || !links(n).is_empty()) {
        let (tap, to) = (b.node().tap.clone(), links(&b.node()).to_vec());
        match (tap, &to[..]) {
            (Some(t), _) => w.do_tap(&b, t),
            (None, [one]) => w.open_link(&one.opens),
            _ => {
                more(w, &b, None);
            }
        }
    }
}

pub fn on(w: &Rc<Apps>) {
    let click = gtk::GestureClick::new();
    let on = Rc::new(RefCell::new(None));
    let (me, put) = (Rc::downgrade(w), on.clone());
    click.connect_pressed(move |_, _, x, y| {
        put.replace(me.upgrade().and_then(|me| at(&me, x, y)));
    });
    let me = Rc::downgrade(w);
    click.connect_released(move |g, _, x, y| {
        let Some(me) = me.upgrade() else { return };
        let line = |b: &Bx| {
            let thing = b.up(|n| n.thing.is_some());
            thing.or_else(|| b.up(|n| n.tap.is_some()))
        };
        let put = on.take();
        // drawn from one to another is no tap on that, also where nothing can be moved
        let same = |b: &Bx| put.is_some_and(|p: Bx| line(&p) == line(b));
        if let Some(b) = at(&me, x, y).filter(same) {
            g.set_state(gtk::EventSequenceState::Claimed);
            if let Some(to) = link(&me, &b, x, y) {
                return me.open_link(&to);
            }
            // where the mouse was is where the keyboard goes on from
            if let Some(b) = b.up(|n| n.tap.is_some()) {
                b.grab_focus();
                gtk::prelude::GtkWindowExt::set_focus_visible(&me.win, false);
            }
            // beside a link is not on it
            if b.up(|n| n.tap.is_some()).is_some() {
                tap(&me, &b);
            }
        }
    });
    w.scroll.add_controller(click);

    let pointer = gtk::EventControllerMotion::new();
    let me = Rc::downgrade(w);
    pointer.connect_motion(move |_, x, y| {
        let Some(me) = me.upgrade() else { return };
        me.scroll.set_cursor_from_name(
            at(&me, x, y)
                .filter(|b| b.up(|n| n.tap.is_some()).is_some() || link(&me, b, x, y).is_some())
                .map(|_| "pointer"),
        );
    });
    w.scroll.add_controller(pointer);

    // more about one line: the other button, or a finger held on it
    let other = gtk::GestureClick::builder().button(3).build();
    let me = Rc::downgrade(w);
    other.connect_pressed(move |_, _, x, y| {
        if let Some(me) = me.upgrade() {
            if let Some(b) = at(&me, x, y) {
                more(&me, &b, Some((x, y)));
            }
        }
    });
    w.scroll.add_controller(other);
    let rests = gtk::GestureLongPress::builder().touch_only(true).build();
    let me = Rc::downgrade(w);
    rests.connect_pressed(move |g, x, y| {
        let Some(me) = me.upgrade() else { return };
        if at(&me, x, y).is_some_and(|b| more(&me, &b, Some((x, y)))) {
            g.set_state(gtk::EventSequenceState::Claimed);
        }
    });
    w.scroll.add_controller(rests);

    drag(w);

    // wherever on it the keyboard is
    let escape = gtk::EventControllerKey::new();
    let me = Rc::downgrade(w);
    escape.connect_key_pressed(move |_, key, _, _| match me.upgrade() {
        Some(me) if key == gdk::Key::Escape => {
            me.up();
            glib::Propagation::Stop
        }
        _ => glib::Propagation::Proceed,
    });
    w.space.add_controller(escape);

    let keys = gtk::EventControllerKey::new();
    let me = Rc::downgrade(w);
    keys.connect_key_pressed(move |_, key, _, held| {
        let Some(me) = me.upgrade() else {
            return glib::Propagation::Proceed;
        };
        let Some(b) = me.focused() else {
            return glib::Propagation::Proceed;
        };
        let line = b.up(|n| n.thing.is_some());
        let tick = matches!(b.node().is, Is::Tick { .. });
        match (key, line) {
            // the space bar ticks, and Enter shows more of it there too
            (gdk::Key::Return | gdk::Key::KP_Enter, Some(l)) if tick => tap(&me, &l),
            (gdk::Key::space | gdk::Key::Return | gdk::Key::KP_Enter, _) => tap(&me, &b),
            (gdk::Key::Delete, Some(l)) if me.can_change() => {
                let id = l.node().thing.clone();
                me.delete(&id.unwrap_or_default());
            }
            (gdk::Key::Menu, _) => {
                more(&me, &b, None);
            }
            (gdk::Key::F10, _) if held.contains(gdk::ModifierType::SHIFT_MASK) => {
                more(&me, &b, None);
            }
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    w.scroll.add_controller(keys);
}

/// Gives a menu's items their names for a screen reader, which GTK has them
/// take from labels it marks as not to be read.
pub fn name_items(w: &gtk::Widget) {
    let mut at = w.first_child();
    while let Some(k) = at {
        at = k.next_sibling();
        match k.downcast_ref::<gtk::Label>() {
            Some(l)
                if matches!(
                    w.accessible_role(),
                    gtk::AccessibleRole::MenuItem | gtk::AccessibleRole::MenuItemRadio
                ) =>
            {
                w.reset_relation(gtk::AccessibleRelation::LabelledBy);
                w.update_property(&[gtk::accessible::Property::Label(&l.text())]);
            }
            _ => name_items(&k),
        }
    }
}

/// What else can be done with what is there: the links in it opened, and the
/// thing it is of, or the group, moved, and a thing changed or deleted. Says
/// whether there is anything.
fn more(w: &Rc<Apps>, line: &Bx, place: Option<(f64, f64)>) -> bool {
    let menu = gio::Menu::new();
    let add = |words: &str, action: &str, of: &str| {
        let i = gio::MenuItem::new(Some(&words.replace('_', "__")), None);
        i.set_action_and_target_value(Some(action), Some(&of.to_variant()));
        menu.append_item(&i);
    };
    if let look::Is::Words(w) = &line.node().is {
        for l in &w.links {
            let words = w.text.get(l.from..l.to).unwrap_or(&l.opens);
            add(&format!("Open {words}"), "apps.open-link", &l.opens);
        }
    }
    let of = line_of(line);
    if let Some(id) = of.as_ref().map(id_of) {
        for (words, action, by) in [
            ("Move up", "apps.move-up", -1),
            ("Move down", "apps.move-down", 1),
        ] {
            if w.with(|s| s.steps(&id, by)).flatten().is_some() {
                add(words, action, &id);
            }
        }
    }
    let thing = of.and_then(|b| b.node().thing.clone());
    if let Some(id) = thing.filter(|_| w.can_change()) {
        add("Change…", "apps.change-one", &id);
        add("Delete", "apps.delete-one", &id);
    }
    if menu.n_items() == 0 {
        return false;
    }
    let p = gtk::PopoverMenu::from_model(Some(&menu));
    p.set_parent(&w.holder);
    name_items(p.upcast_ref());
    let r = match place {
        Some((x, y)) => w
            .scroll
            .compute_point(&w.holder, &graphene::Point::new(x as f32, y as f32))
            .map(|p| gdk::Rectangle::new(p.x() as i32, p.y() as i32, 1, 1)),
        None => line
            .compute_bounds(&w.holder)
            .map(|b| gdk::Rectangle::new(b.x() as i32 + 20, b.y() as i32, 40, b.height() as i32)),
    };
    p.set_pointing_to(r.as_ref());
    // taken down once what was chosen in it has been done
    p.connect_closed(|p| {
        let p = p.clone();
        glib::idle_add_local_once(move || p.unparent());
    });
    p.popup();
    true
}

// ---- Moving and swiping ----

struct Drag {
    line: Bx,
    list: Bx,
    /// Where on it it was taken hold of.
    grip: (f32, f32),
    /// Up and down, or aside; not yet known at first.
    lifts: Option<bool>,
}

fn drag(w: &Rc<Apps>) {
    let g = gtk::GestureDrag::new();
    let now: Rc<RefCell<Option<Drag>>> = Default::default();
    let (me, d) = (Rc::downgrade(w), now.clone());
    g.connect_drag_begin(move |_, x, y| {
        let Some(me) = me.upgrade() else { return };
        d.replace(None);
        let line = at(&me, x, y).and_then(|b| line_of(&b));
        // an order of one's own is moved about in also where one may only read
        let Some(line) = line.filter(|l| me.can_change() || l.node().moves) else {
            return;
        };
        // a hand resting where a row is ticked is to do nothing else
        if !line.down(&is_band).is_empty() || line.up(is_band).is_some() {
            return;
        }
        let Some(list) = line.parent().and_downcast::<Bx>() else {
            return;
        };
        let Some(p) = me
            .scroll
            .compute_point(&line, &graphene::Point::new(x as f32, y as f32))
        else {
            return;
        };
        d.replace(Some(Drag {
            line,
            list,
            grip: (p.x(), p.y()),
            lifts: None,
        }));
    });
    let (me, d) = (Rc::downgrade(w), now.clone());
    g.connect_drag_update(move |g, dx, dy| {
        let (Some(me), Some((x, y))) = (me.upgrade(), g.start_point()) else {
            return;
        };
        let mut slot = d.borrow_mut();
        let Some(drag) = slot.as_mut() else { return };
        let (line, list) = (drag.line.clone(), drag.list.clone());
        if line.parent().as_ref() != Some(list.upcast_ref()) {
            // somebody else took it away from under the hand
            list.hold(None);
            me.with(|s| s.view.held = None);
            *slot = None;
            return;
        }
        let stood = line.node().at;
        let grid = matches!(&list.node().is, Is::Box(b) if matches!(b.lay, Lay::Grid(_)));
        if drag.lifts.is_none() {
            if dx.abs().max(dy.abs()) < 9.0 {
                return;
            }
            let down = dy.abs() >= dx.abs();
            // beside others, a thing is moved whichever way it goes, and not put aside
            let up = down || grid;
            let aside = me.can_change() && line.node().thing.is_some();
            if !up && (!aside || me.with(|s| s.at_work()) == Some(true)) {
                *slot = None;
                return;
            }
            // a finger that goes up and down turns the page
            let finger = g
                .device()
                .is_some_and(|d| d.source() == gdk::InputSource::Touchscreen);
            if up && (finger && down || !line.node().moves) {
                *slot = None;
                return;
            }
            drag.lifts = Some(up);
            g.set_state(gtk::EventSequenceState::Claimed);
            if up {
                let id = id_of(&line);
                me.with(|s| s.lift(&id));
                // the page turns under one held at its edge
                let (list, g) = (list.clone(), g.clone());
                me.scroll.add_tick_callback(move |s, _| {
                    let (true, Some((_, y))) = (list.held().is_some(), g.point(None)) else {
                        return glib::ControlFlow::Break;
                    };
                    let high = s.height() as f64;
                    let by = if y < 70.0 {
                        (y - 70.0) / 6.0
                    } else if y > high - 50.0 {
                        (y - high + 50.0) / 5.0
                    } else {
                        0.0
                    };
                    s.vadjustment().set_value(s.vadjustment().value() + by);
                    glib::ControlFlow::Continue
                });
            }
        }
        if drag.lifts == Some(false) {
            list.hold(Some(Held {
                which: line,
                x: stood.x + dx as i32,
                y: stood.y,
                lifted: false,
            }));
            return;
        }
        let grip = drag.grip;
        drop(slot);
        let Some(p) = me.scroll.compute_point(
            &list,
            &graphene::Point::new((x + dx) as f32, (y + dy) as f32),
        ) else {
            return;
        };
        let (x, y) = (
            if grid {
                (p.x() - grip.0) as i32
            } else {
                stood.x
            },
            (p.y() - grip.1) as i32,
        );
        list.hold(Some(Held {
            which: line,
            x,
            y,
            lifted: true,
        }));
        if me.with(|s| s.over(x + stood.w / 2, y + stood.h / 2)) == Some(true) {
            me.draw(true);
        }
    });
    let (me, d) = (Rc::downgrade(w), now);
    g.connect_drag_end(move |_, dx, _| {
        let (Some(me), Some(drag)) = (me.upgrade(), d.borrow_mut().take()) else {
            return;
        };
        let Some(held) = drag.list.held() else { return };
        me.stage.move_next();
        drag.list.hold(None);
        if held.lifted {
            // what is changed is what is seen already, so it only settles
            me.act(|s| s.drop());
        } else if dx.abs() > drag.line.width() as f64 * 0.35 {
            let id = drag.line.node().thing.clone();
            me.delete(&id.unwrap_or_default());
        }
    });
    w.scroll.add_controller(g);
}
