//! The one widget everything of a look is drawn with. The library answers a
//! tree of boxes, each in its place; each becomes a [`Bx`], which puts those in
//! it there, paints itself, and tells a screen reader what it is.
//! A changed tree is laid over the one that stands: a box that is still there
//! keeps its widget, and so the focus and the place on the screen, and moves
//! to where it is now.

use super::paint;
use gtk::accessible::{Property, State};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk, pango};
use look::{Font, Id, Is, Node, Rect, Size, Tap, Words};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How long what moves is on its way.
const MOVE: f64 = 0.2;
/// More than this many coming or going at once do so without a fade.
const FADES: usize = 14;

type Fetch = Box<dyn Fn(&str)>;

/// What all the boxes of a window share.
#[derive(Default)]
pub struct Stage {
    /// How high the window's own bar is, over the top of the screen.
    pub bar: Cell<i32>,
    pub focus: Cell<look::Colour>,
    pub paper: Cell<look::Colour>,
    pub pictures: RefCell<HashMap<String, gdk::Texture>>,
    /// Those that could not be had, with what is said in their place: nothing
    /// while they are looked for once more.
    pub away: RefCell<HashMap<String, String>>,
    /// Asks for a picture that is not here yet.
    pub fetch: RefCell<Option<Fetch>>,
    moving: Cell<Option<Instant>>,
}

impl Stage {
    /// What changes from now to the next drawing moves to its place.
    pub fn move_next(&self) {
        self.moving
            .set(Some(Instant::now() + Duration::from_millis(150)));
    }

    fn moves(&self) -> bool {
        self.moving.get().is_some_and(|t| Instant::now() < t)
    }
}

/// One of a list that is in the hand: lifted out of it to be put elsewhere, or
/// drawn aside to be deleted; and where in the list it is held.
#[derive(Clone)]
pub struct Held {
    pub which: Bx,
    pub x: i32,
    pub y: i32,
    pub lifted: bool,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Bx {
        pub node: RefCell<Node>,
        pub stage: RefCell<Rc<Stage>>,
        pub kids: RefCell<Vec<super::Bx>>,
        pub layout: RefCell<Option<pango::Layout>>,
        /// Where each of the kids stood last.
        pub stood: RefCell<HashMap<super::Bx, Rect>>,
        /// Those not yet where they belong: how far off each began.
        pub off: RefCell<HashMap<super::Bx, (i32, i32)>>,
        pub fresh: RefCell<Vec<super::Bx>>,
        pub ghosts: RefCell<Vec<(gdk::Paintable, Rect)>>,
        pub since: Cell<Option<i64>>,
        pub held: RefCell<Option<Held>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Bx {
        const NAME: &'static str = "LookBox";
        type Type = super::Bx;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("lookbox");
            // what a screen reader does to it, as a tap would
            klass.install_action("look.tap", None, |b, _, _| {
                let _ = b.activate_action("apps.tap-focus", None);
            });
        }
    }

    impl ObjectImpl for Bx {
        fn dispose(&self) {
            for k in self.kids.take() {
                k.unparent();
            }
        }
    }

    impl WidgetImpl for Bx {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, way: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let at = self.node.borrow().at;
            if way == gtk::Orientation::Horizontal {
                (0, at.w, -1, -1)
            } else {
                (at.h, at.h, -1, -1)
            }
        }

        fn size_allocate(&self, _: i32, _: i32, _: i32) {
            self.obj().put();
        }

        fn snapshot(&self, s: &gtk::Snapshot) {
            paint::bx(&self.obj(), s);
        }

        fn focus(&self, way: gtk::DirectionType) -> bool {
            // one that can be tapped is reached before those in it
            let b = self.obj();
            if b.is_focusable()
                && !b.has_focus()
                && b.focus_child().is_none()
                && way != gtk::DirectionType::TabBackward
            {
                return b.grab_focus();
            }
            self.parent_focus(way)
                || (b.is_focusable()
                    && !b.has_focus()
                    && way == gtk::DirectionType::TabBackward
                    && b.grab_focus())
        }
    }
}

glib::wrapper! {
    pub struct Bx(ObjectSubclass<imp::Bx>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// What a screen reader calls a box. It cannot change once a widget is made.
fn role(n: &Node) -> gtk::AccessibleRole {
    use gtk::AccessibleRole as R;
    match (&n.is, &n.tap) {
        (Is::Tick { .. }, _) => R::Checkbox,
        // all of it ticks, for whoever has their hands full
        (Is::Box(_), Some(Tap::Tick { .. })) => R::Checkbox,
        // one of a list, whose sheet a tap shows
        (_, Some(Tap::Change { .. })) if n.thing.is_some() => R::ListItem,
        (_, Some(_)) => R::Button,
        (Is::Box(b), _) if b.list => R::List,
        _ if !links(n).is_empty() => R::Link,
        _ if n.thing.is_some() => R::ListItem,
        // one that can be moved whole
        _ if n.group.is_some() => R::Group,
        (Is::Words(_), _) => R::Label,
        (Is::Picture { .. } | Is::Faces { .. } | Is::Bar { .. } | Is::Ring { .. }, _) => R::Img,
        (Is::Arrow { .. }, _) => R::Presentation,
        _ => R::Generic,
    }
}

/// The addresses and numbers in its words that can be opened.
pub fn links(n: &Node) -> &[look::Link] {
    match &n.is {
        Is::Words(w) => &w.links,
        _ => &[],
    }
}

/// Whether all of a box ticks, and not a tick in it: one large target.
pub fn is_band(n: &Node) -> bool {
    matches!(
        (&n.is, &n.tap),
        (Is::Box(_), Some(Tap::Tick { .. } | Tap::Do { .. }))
    )
}

/// What a tap is about, where it ticks.
fn ticks(t: &Tap) -> Option<(&Id, u64)> {
    match t {
        Tap::Tick { thing, field, .. } | Tap::Do { thing, field, .. } => Some((thing, *field)),
        _ => None,
    }
}

/// A tick in a band that is tapped for the same is a mark, and no more: one
/// tap in it does what the band does, wherever it lands.
fn mark(n: &mut Node, of: &Tap) {
    let same = || n.tap.as_ref().and_then(ticks) == ticks(of);
    if matches!(n.is, Is::Tick { .. }) && n.tap.is_some() && same() {
        n.tap = None;
        n.says.clear();
    }
    if let Is::Box(b) = &mut n.is {
        b.boxes.iter_mut().for_each(|b| mark(b, of));
    }
}

fn tristate(on: bool) -> gtk::AccessibleTristate {
    if on {
        gtk::AccessibleTristate::True
    } else {
        gtk::AccessibleTristate::False
    }
}

fn described(f: &Font) -> pango::FontDescription {
    let mut d = pango::FontDescription::new();
    d.set_family(&f.family);
    d.set_absolute_size(f.size as f64 * pango::SCALE as f64);
    d.set_weight(pango::Weight::__Unknown(f.weight as i32));
    d.set_style(if f.italic {
        pango::Style::Italic
    } else {
        pango::Style::Normal
    });
    // the shapes drawn for this size, as a browser picks them
    let (low, high) = match f.family.as_str() {
        "Inter" => (14.0, 32.0),
        "Fraunces" => (9.0, 144.0),
        "Bricolage Grotesque" => (12.0, 96.0),
        "Source Serif 4" => (8.0, 60.0),
        _ => return d,
    };
    d.set_variations(Some(&format!("opsz={}", (f.size).clamp(low, high))));
    d
}

impl Bx {
    pub fn new(node: Node, stage: &Rc<Stage>) -> Bx {
        let b: Bx = glib::Object::builder()
            .property("accessible-role", role(&node))
            .build();
        b.imp().stage.replace(stage.clone());
        b.set_overflow(gtk::Overflow::Visible);
        b.connect_has_focus_notify(|b| b.queue_draw());
        b.show_node(node, true);
        b
    }

    pub fn node(&self) -> std::cell::Ref<'_, Node> {
        self.imp().node.borrow()
    }

    pub fn stage(&self) -> Rc<Stage> {
        self.imp().stage.borrow().clone()
    }

    pub fn kids(&self) -> Vec<Bx> {
        self.imp().kids.borrow().clone()
    }

    /// This box, or the nearest it stands in, for which `f` is so.
    pub fn up(&self, f: impl Fn(&Node) -> bool) -> Option<Bx> {
        let mut at = Some(self.clone());
        while let Some(b) = at {
            if f(&b.node()) {
                return Some(b);
            }
            at = b.parent().and_downcast::<Bx>();
        }
        None
    }

    /// Every box in this one for which `f` is so, in order.
    pub fn down(&self, f: &dyn Fn(&Node) -> bool) -> Vec<Bx> {
        let mut out = Vec::new();
        if f(&self.node()) {
            out.push(self.clone());
        }
        for k in self.imp().kids.borrow().iter() {
            out.extend(k.down(f));
        }
        out
    }

    // ---- Showing another tree ----

    /// Becomes `new`, keeping every box that is in both.
    pub fn show(&self, new: Node) {
        self.show_node(new, false);
    }

    fn show_node(&self, mut new: Node, first: bool) {
        let i = self.imp();
        let arrow = new.boxes().iter().find_map(|b| {
            if let Is::Arrow { open, .. } = b.is {
                Some(open)
            } else {
                None
            }
        });
        if let (Some(open), Some(Tap::Fold { .. } | Tap::Choose { .. })) = (arrow, &new.tap) {
            self.update_state(&[State::Expanded(Some(open))]);
        }
        let mut boxes = match &mut new.is {
            Is::Box(b) => std::mem::take(&mut b.boxes),
            _ => Vec::new(),
        };
        if let (Is::Box(_), Some(tap)) = (&new.is, &new.tap) {
            boxes.iter_mut().for_each(|b| mark(b, tap));
        }
        if first || *i.node.borrow() != new {
            self.say(&new);
            // a group that can be moved is stopped at too, so that the keyboard can move it
            let stops = new.tap.is_some() || new.group.is_some() || !links(&new).is_empty();
            self.set_focusable(stops);
            let was = i.node.replace(new);
            let now = i.node.borrow();
            if was.is != now.is || was.at.w != now.at.w {
                i.layout.replace(None);
            }
            self.queue_resize();
        }
        if boxes.is_empty() && i.kids.borrow().is_empty() {
            return;
        }
        let moves = self.stage().moves() && self.is_mapped();
        let had = i.kids.take();
        let mut old: HashMap<String, Bx> = had
            .iter()
            .map(|k| (k.node().key.clone(), k.clone()))
            .collect();
        let mut now = Vec::with_capacity(boxes.len());
        let mut fresh = Vec::new();
        for n in boxes {
            match old.remove(&n.key) {
                Some(k) if role(&k.node()) == role(&n) => {
                    k.show(n);
                    now.push(k);
                }
                other => {
                    // kept to be taken down with the rest
                    if let Some(k) = other {
                        old.insert(format!("{} ", n.key), k);
                    }
                    let k = Bx::new(n, &self.stage());
                    fresh.push(k.clone());
                    now.push(k);
                }
            }
        }
        if moves && old.len() <= FADES {
            let stood = i.stood.borrow();
            let ghosts: Vec<_> = old
                .values()
                .filter_map(|k| {
                    Some((
                        gtk::WidgetPaintable::new(Some(k)).current_image(),
                        *stood.get(k)?,
                    ))
                })
                .collect();
            i.ghosts.borrow_mut().extend(ghosts);
        }
        let changed = !old.is_empty() || !fresh.is_empty() || had != now;
        for k in old.into_values() {
            k.unparent();
        }
        let mut before: Option<gtk::Widget> = None;
        for k in &now {
            if k.parent().is_none() || k.prev_sibling() != before {
                k.insert_after(self, before.as_ref());
            }
            before = Some(k.clone().upcast());
        }
        if moves && fresh.len() <= FADES {
            fresh.iter().for_each(|k| k.set_opacity(0.0));
            i.fresh.borrow_mut().extend(fresh);
        }
        i.kids.replace(now);
        if changed {
            self.queue_resize();
        }
        if !i.fresh.borrow().is_empty() || !i.ghosts.borrow().is_empty() {
            self.run();
        }
    }

    fn say(&self, n: &Node) {
        let words = match &n.is {
            Is::Words(w) => w.text.as_str(),
            _ => "",
        };
        // of a line in a list its own words are read; naming it too would say them twice
        let name = match (&n.is, &n.tap) {
            (Is::Tick { .. }, _) | (_, Some(_)) => {
                if n.says.is_empty() {
                    words
                } else {
                    &n.says
                }
            }
            (Is::Box(_), None) if n.thing.is_none() && n.group.is_none() => "",
            _ => {
                if words.is_empty() {
                    &n.says
                } else {
                    words
                }
            }
        };
        let away = match &n.is {
            Is::Picture { file, .. } => self.stage().away.borrow().get(file).cloned(),
            _ => None,
        };
        let missing = away.is_some();
        let said = away.map(|a| {
            let a = if a.is_empty() { paint::LOOKING } else { &a };
            format!("{name} {a}").trim().to_owned()
        });
        let name = said.as_deref().unwrap_or(name);
        if !name.is_empty() {
            self.update_property(&[Property::Label(name)]);
        }
        match &n.tap {
            Some(Tap::Change { .. }) if missing => {
                self.update_property(&[Property::Description(paint::AGAIN)])
            }
            Some(Tap::Change { .. }) => {
                self.update_property(&[Property::Description(if links(n).is_empty() {
                    "Change"
                } else {
                    "Change. Its links are in its menu"
                })])
            }
            Some(Tap::Narrow { to: None, .. }) => {
                self.update_property(&[Property::Description("Show all")])
            }
            Some(Tap::Pick { group: Some(_), .. } | Tap::Narrow { .. }) => {
                self.update_property(&[Property::Description("Show only these")])
            }
            _ => {}
        }
        match (&n.is, &n.tap) {
            (Is::Tick { on, .. }, _) => {
                self.update_state(&[
                    State::Checked(tristate(*on)),
                    State::Hidden(n.says.is_empty()),
                ]);
            }
            (Is::Box(_), Some(Tap::Tick { on, .. })) => {
                self.update_state(&[State::Checked(tristate(!*on))]);
            }
            _ => {}
        }
    }

    /// A picture came, or could not be had.
    pub fn pictured(&self) {
        self.say(&self.node());
        self.queue_draw();
    }

    /// Shows a tick at once, before the list it is in has been drawn again.
    pub fn ticked(&self, set: bool) {
        if let Is::Tick { on, .. } = &mut self.imp().node.borrow_mut().is {
            *on = set;
        }
        self.update_state(&[State::Checked(tristate(set))]);
        self.queue_draw();
        // the mark in a band is what is seen of it
        for m in self.down(&|n| matches!(n.is, Is::Tick { .. }) && n.tap.is_none()) {
            if m != *self {
                m.ticked(set);
            }
        }
    }

    /// The words laid out as they are drawn, a title's with its lines of about
    /// a length: the narrowest that needs no more of them.
    pub fn laid(&self) -> Option<pango::Layout> {
        let n = self.node();
        let Is::Words(words) = &n.is else { return None };
        let mut slot = self.imp().layout.borrow_mut();
        if slot.is_none() {
            let w = (n.at.w - (n.pad[1] + n.pad[3]) as i32).max(1);
            let l = lay_words(&self.pango_context(), words);
            l.set_width(w * pango::SCALE);
            let lines = l.line_count();
            if words.even && (2..=6).contains(&lines) && !l.is_ellipsized() {
                // broken between words only; the library has seen to it that each fits
                let (mut low, mut high) = ((w / 3).max(longest(&l)).min(w), w);
                while high - low > 4 {
                    let mid = (low + high) / 2;
                    l.set_width(mid * pango::SCALE);
                    if l.line_count() > lines || l.pixel_size().0 > mid {
                        low = mid
                    } else {
                        high = mid
                    }
                }
                l.set_width(high * pango::SCALE);
            }
            slot.replace(l);
        }
        slot.clone()
    }

    /// What opens at a place in it, where a link is there.
    pub fn link(&self, x: f64, y: f64) -> Option<String> {
        let l = self.laid()?;
        let n = self.node();
        let Is::Words(words) = &n.is else { return None };
        // as it is painted: one narrower than its box stands in the middle
        let inner = (n.at.w - (n.pad[1] + n.pad[3]) as i32).max(1);
        let off = match words.centre {
            true => (inner - l.width() / pango::SCALE).max(0) / 2,
            false => 0,
        };
        let on = |v: f64| (v * pango::SCALE as f64) as i32;
        let (x, y) = (x - n.pad[3] as f64 - off as f64, y - n.pad[0] as f64);
        let (inside, at, _) = l.xy_to_index(on(x), on(y));
        let at = at as usize;
        let mut all = words.links.iter();
        let hit = all.find(|l| inside && l.from <= at && at < l.to);
        hit.map(|l| l.opens.clone())
    }

    fn put(&self) {
        let i = self.imp();
        let kids = i.kids.borrow().clone();
        let rects: Vec<Rect> = kids.iter().map(|k| k.node().at).collect();
        let held = i.held.borrow().clone();
        // what stood elsewhere before is on its way from there
        if self.stage().moves() {
            let part = self.part();
            let (stood, mut off) = (i.stood.borrow(), i.off.borrow_mut());
            let moved = kids
                .iter()
                .zip(&rects)
                .any(|(k, r)| stood.get(k).is_some_and(|w| (w.x, w.y) != (r.x, r.y)));
            if moved {
                let far = |(k, r): (&Bx, &Rect)| {
                    let was = stood.get(k)?;
                    let (x, y) = off.get(k).copied().unwrap_or_default();
                    Some((
                        k.clone(),
                        (
                            was.x - r.x + (x as f64 * part) as i32,
                            was.y - r.y + (y as f64 * part) as i32,
                        ),
                    ))
                };
                let new: HashMap<_, _> = kids
                    .iter()
                    .zip(&rects)
                    .filter_map(far)
                    .filter(|(_, d)| *d != (0, 0))
                    .collect();
                *off = new;
                i.since.set(
                    self.frame_clock()
                        .map(|c| c.frame_time())
                        .filter(|_| i.since.get().is_some()),
                );
                self.run();
            }
        }
        let part = self.part();
        let mut stood = HashMap::with_capacity(kids.len());
        for (k, mut r) in kids.into_iter().zip(rects) {
            let (mut dx, mut dy) = i
                .off
                .borrow()
                .get(&k)
                .map_or((0.0, 0.0), |(x, y)| (*x as f64 * part, *y as f64 * part));
            if let Some(h) = held.as_ref().filter(|h| h.which == k) {
                (r.x, r.y, dx, dy) = (h.x, h.y, 0.0, 0.0);
            }
            let to = graphene::Point::new(r.x as f32 + dx as f32, r.y as f32 + dy as f32);
            k.allocate(r.w, r.h, -1, Some(gsk::Transform::new().translate(&to)));
            stood.insert(k, r);
        }
        i.stood.replace(stood);
    }

    // ---- Moving ----

    /// How much of the way what moves has yet to go, from 1 to 0.
    pub fn part(&self) -> f64 {
        let (Some(since), Some(clock)) = (self.imp().since.get(), self.frame_clock()) else {
            return if self.imp().since.get().is_none() {
                1.0
            } else {
                0.0
            };
        };
        let t = ((clock.frame_time() - since) as f64 / 1e6 / MOVE).clamp(0.0, 1.0);
        (1.0 - t).powi(3)
    }

    fn run(&self) {
        let i = self.imp();
        if i.since.get().is_some() {
            return;
        }
        i.since
            .set(Some(self.frame_clock().map_or(0, |c| c.frame_time())));
        self.add_tick_callback(|b, _| {
            let i = b.imp();
            let part = b.part();
            for k in i.fresh.borrow().iter() {
                k.set_opacity(1.0 - part);
            }
            b.queue_allocate();
            b.queue_draw();
            if part > 0.0 {
                return glib::ControlFlow::Continue;
            }
            i.fresh.borrow_mut().clear();
            i.ghosts.borrow_mut().clear();
            i.off.borrow_mut().clear();
            i.since.set(None);
            glib::ControlFlow::Break
        });
    }

    /// Shows one of those in it in the hand, or puts it back.
    pub fn hold(&self, held: Option<Held>) {
        self.imp().held.replace(held);
        self.queue_allocate();
        self.queue_draw();
    }

    pub fn held(&self) -> Option<Held> {
        self.imp().held.borrow().clone()
    }

    pub fn ghosts(&self) -> std::cell::Ref<'_, Vec<(gdk::Paintable, Rect)>> {
        self.imp().ghosts.borrow()
    }
}

/// How large words are in this window, for the library to place them.
pub fn sizes(c: &pango::Context, words: &[(&Words, Option<i32>)]) -> Vec<Size> {
    let size = |(w, wide): &(&Words, Option<i32>)| {
        let l = lay_words(c, w);
        let word = if wide.is_none() { longest(&l) } else { 0 };
        l.set_width(wide.map_or(-1, |w| w * pango::SCALE));
        let (width, height) = l.pixel_size();
        Size {
            width: width + 1,
            word,
            height,
            base: l.baseline() / pango::SCALE,
        }
    };
    words.iter().map(size).collect()
}

fn longest(l: &pango::Layout) -> i32 {
    l.set_wrap(pango::WrapMode::Word);
    l.set_width(0);
    let word = l.pixel_size().0 + 1;
    l.set_wrap(pango::WrapMode::WordChar);
    word
}

fn lay_words(c: &pango::Context, w: &Words) -> pango::Layout {
    let l = pango::Layout::new(c);
    l.set_text(&w.text);
    l.set_font_description(Some(&described(&w.font)));
    let all = pango::AttrList::new();
    if w.font.space != 0.0 {
        all.insert(pango::AttrInt::new_letter_spacing(
            (w.font.space * pango::SCALE as f32) as i32,
        ));
    }
    all.insert(pango::AttrInt::new_line_height_absolute(
        (w.font.line * pango::SCALE as f32) as i32,
    ));
    all.insert(pango::AttrInt::new_insert_hyphens(false));
    if w.strike {
        all.insert(pango::AttrInt::new_strikethrough(true));
    }
    for link in &w.links {
        let mut line = pango::AttrInt::new_underline(pango::Underline::Single);
        line.set_start_index(link.from as u32);
        line.set_end_index(link.to as u32);
        all.insert(line);
    }
    l.set_attributes(Some(&all));
    l.set_wrap(pango::WrapMode::WordChar);
    if w.centre {
        l.set_alignment(pango::Alignment::Center);
    }
    if w.lines > 0 {
        l.set_height(-(w.lines as i32));
        l.set_ellipsize(pango::EllipsizeMode::End);
    }
    l
}
