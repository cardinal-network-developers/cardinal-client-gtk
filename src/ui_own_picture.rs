//! The person's own picture (D371): its row in Preferences › General ›
//! Profile, and the window that cuts a square of the picture they chose.
//! The words, the cut and the size are `own_picture.rs`'s.

use super::asking_ui::{head, held_while_open, Form};
use super::*;
use crate::own_picture::{self, Cut};
use gtk::gdk_pixbuf::{InterpType, Pixbuf};

pub(super) struct Line {
    row: adw::PreferencesRow,
    face: gtk::Box,
    choose: gtk::Button,
    remove: gtk::Button,
    beneath: gtk::Label,
    drawn: RefCell<Option<Option<String>>>,
}

pub(super) fn build(profile: &adw::PreferencesGroup) -> Line {
    let row = adw::PreferencesRow::builder()
        .title(own_picture::TITLE)
        .activatable(false)
        .focusable(false)
        .visible(false)
        .build();
    let line = row_of(&row);
    let face = column(0);
    face.set_valign(gtk::Align::Center);
    line.append(&face);
    let title = label(own_picture::TITLE, &[]);
    let choose = flat(own_picture::CHOOSE);
    let remove = flat(own_picture::REMOVE);
    remove.set_visible(false);
    remove.update_property(&[Property::Label("Remove your picture")]);
    note_words(&remove, "Remove your picture");
    line.append(&over_buttons(
        &title,
        gtk::Orientation::Horizontal,
        &[&choose, &remove],
    ));
    profile.add(&row);
    let beneath = label(own_picture::WHO_SEES, &["dim-label", "caption"]);
    beneath.set_margin_top(8);
    profile.add(&beneath);
    Line {
        row,
        face,
        choose,
        remove,
        beneath,
        drawn: RefCell::default(),
    }
}

/// A row's own line, with a row's margins.
pub(super) fn row_of(row: &adw::PreferencesRow) -> gtk::Box {
    let line = super::row(12);
    margins(&line, 8, 12);
    row.set_child(Some(&line));
    line
}

/// A title with its buttons beneath it, beside each other or, where they
/// have not the width, one under the other.
pub(super) fn over_buttons(
    title: &gtk::Label,
    how: gtk::Orientation,
    buttons: &[&gtk::Button],
) -> gtk::Box {
    let col = column(2);
    col.set_hexpand(true);
    col.set_valign(gtk::Align::Center);
    col.append(title);
    let all = gtk::Box::new(how, 4);
    all.set_halign(gtk::Align::Start);
    // Their words begin under the title's.
    all.set_margin_start(-16);
    for b in buttons {
        b.set_halign(gtk::Align::Start);
        all.append(*b);
    }
    col.append(&all);
    col
}

pub(super) fn flat(words: &str) -> gtk::Button {
    let b = gtk::Button::with_label(words);
    b.add_css_class("flat");
    b
}

/// The person's own picture, as the service has it now; a service from
/// before it knows of none, and nothing is said of one.
pub(super) async fn load(ui: &Rc<Ui>) {
    let mine = service::asked(iface::MyPictureArgs::new()).await;
    ui.devices.picture.row.set_visible(mine.is_ok());
    ui.devices.picture.beneath.set_visible(mine.is_ok());
    let now = mine.ok().and_then(|m| m.picture);
    let mut st = ui.state.borrow_mut();
    if st.my_picture == now {
        return;
    }
    st.my_picture = now;
    // Who is in a group is drawn again only where that changes, and this is
    // no part of what the service says of it.
    *ui.chat.members_drawn.borrow_mut() = None;
    if let Some(open) = st.app_members_open.as_mut() {
        open.drawn = None;
    }
}

pub(super) fn draw(ui: &Rc<Ui>, name: &str) {
    let line = &ui.devices.picture;
    let now = ui.state.borrow().my_picture.clone();
    let key = Some(now.clone().or_else(|| Some(initial_of(name))));
    if *line.drawn.borrow() == key {
        return;
    }
    *line.drawn.borrow_mut() = key;
    show_face(&line.face, &initial_of(name), now.as_deref(), 56);
    let (words, says) = match now {
        Some(_) => (own_picture::CHANGE, "Change your picture"),
        None => (own_picture::CHOOSE, own_picture::CHOOSE),
    };
    line.choose.set_label(words);
    line.choose.update_property(&[Property::Label(says)]);
    note_words(&line.choose, says);
    line.remove.set_visible(now.is_some());
}

pub(super) fn connect(ui: &Rc<Ui>) {
    let u = ui.clone();
    ui.devices.picture.choose.connect_clicked(move |_| {
        pick_image(&u, own_picture::TITLE, cut_window);
    });
    let u = ui.clone();
    ui.devices.picture.remove.connect_clicked(move |b| {
        b.set_sensitive(false);
        let (u, b) = (u.clone(), b.clone());
        glib::spawn_future_local(async move {
            let req = iface::MyPictureArgs {
                picture: Some(String::new()),
            };
            match service::asked(req).await {
                Ok(_) => say(&u, own_picture::SOON, None),
                Err(e) => say(&u, &e, None),
            }
            b.set_sensitive(true);
            refresh(&u);
        });
    });
}

/// How large a picture is held while it is cut: its square is at most 512
/// points, and a tenth of the picture may be all that is wanted.
const HELD: i32 = 3072;

/// The picture in `file` as it is to be seen: upright, on white where it
/// is see-through, and no larger than it needs to be. Says why not.
fn opened(file: &std::path::Path) -> Result<Pixbuf, &'static str> {
    let no = own_picture::CANNOT_OPEN;
    let (kind, w, h) = Pixbuf::file_info(file).ok_or(no)?;
    let bytes = std::fs::metadata(file).map_err(|_| no)?.len();
    if !own_picture::may_open(bytes, kind.name().as_deref() == Some("jpeg"), w, h) {
        return Err(own_picture::TOO_LARGE);
    }
    let p = if w.max(h) > HELD {
        Pixbuf::from_file_at_scale(file, HELD, HELD, true)
    } else {
        Pixbuf::from_file(file)
    }
    .map_err(|_| no)?;
    let p = p.apply_embedded_orientation().unwrap_or(p);
    if !p.has_alpha() {
        return Ok(p);
    }
    let (w, h) = (p.width(), p.height());
    let white = Pixbuf::new(p.colorspace(), false, 8, w, h).ok_or(no)?;
    white.fill(0xffff_ffff);
    p.composite(
        &white,
        0,
        0,
        w,
        h,
        0.0,
        0.0,
        1.0,
        1.0,
        InterpType::Nearest,
        255,
    );
    Ok(white)
}

/// The square as the service takes it.
fn made(p: &Pixbuf, cut: &Cut) -> Option<Vec<u8>> {
    let (x, y, side) = cut.square();
    let square = p.new_subpixbuf(x, y, side, side);
    let scaled: RefCell<Option<(u32, Pixbuf)>> = RefCell::default();
    own_picture::smallest(side as u32, |s, q| {
        if scaled.borrow().as_ref().map(|(at, _)| *at) != Some(s) {
            let small = square.scale_simple(s as i32, s as i32, InterpType::Bilinear)?;
            *scaled.borrow_mut() = Some((s, small));
        }
        let at = scaled.borrow();
        let (_, small) = at.as_ref()?;
        small
            .save_to_bufferv("jpeg", &[("quality", &q.to_string())])
            .ok()
    })
}

/// What the window that cuts it holds.
struct Cutting {
    picture: RefCell<Pixbuf>,
    cut: Cell<Cut>,
    area: gtk::DrawingArea,
    size: gtk::Scale,
}

impl Cutting {
    fn now(&self, cut: Cut) {
        self.cut.set(cut);
        if (self.size.value() - cut.nearer()).abs() > 1e-6 {
            self.size.set_value(cut.nearer());
        }
        self.area.queue_draw();
    }

    fn turn(&self) {
        let turned = self
            .picture
            .borrow()
            .rotate_simple(gtk::gdk_pixbuf::PixbufRotation::Clockwise);
        if let Some(p) = turned {
            *self.picture.borrow_mut() = p;
            self.now(self.cut.get().turned());
        }
    }

    /// The square, and lightly shaded what the round face leaves out.
    fn draw(&self, cr: &gtk::cairo::Context, w: i32, h: i32) {
        let (x, y, side) = self.cut.get().square();
        let across = f64::from(w.min(h));
        let by = across / f64::from(side);
        cr.translate((f64::from(w) - across) / 2.0, (f64::from(h) - across) / 2.0);
        cr.rectangle(0.0, 0.0, across, across);
        cr.clip();
        let _ = cr.save();
        cr.scale(by, by);
        cr.set_source_pixbuf(&self.picture.borrow(), -f64::from(x), -f64::from(y));
        let _ = cr.paint();
        let _ = cr.restore();
        cr.set_fill_rule(gtk::cairo::FillRule::EvenOdd);
        cr.rectangle(0.0, 0.0, across, across);
        let half = across / 2.0;
        cr.arc(half, half, half - 1.0, 0.0, std::f64::consts::TAU);
        cr.set_source_rgba(0.0, 0.0, 0.0, 0.5);
        let _ = cr.fill();
        cr.arc(half, half, half - 1.0, 0.0, std::f64::consts::TAU);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.9);
        cr.set_line_width(2.0);
        let _ = cr.stroke();
    }
}

/// How large the square is on the window.
const ACROSS: i32 = 288;
/// How far an arrow key moves it, and how much nearer a key or a turn of
/// the wheel brings it.
const STEP: f64 = 0.05;
const NEARER: f64 = 1.1;

/// Cuts a square of the picture chosen, and makes it the person's own.
fn cut_window(ui: &Rc<Ui>, path: &std::path::Path) {
    let picture = match opened(path) {
        Ok(p) => p,
        Err(why) => return say(ui, why, None),
    };
    let form = Form::new(ui, true, own_picture::TITLE, own_picture::USE);
    head(&form, own_picture::TITLE, &[own_picture::HOW]);
    let cut = Cut::new(picture.width(), picture.height());
    let area = gtk::DrawingArea::builder()
        .content_width(ACROSS)
        .content_height(ACROSS)
        .halign(gtk::Align::Center)
        .focusable(true)
        .accessible_role(gtk::AccessibleRole::Img)
        .build();
    area.add_css_class("cutting");
    area.update_property(&[
        Property::Label(own_picture::TITLE),
        Property::Description("The arrow keys move it; plus and minus size it."),
    ]);
    note_words(&area, "Your picture, cut");
    area.set_cursor_from_name(Some("grab"));
    form.body.append(&area);
    let size = gtk::Scale::with_range(
        gtk::Orientation::Horizontal,
        1.0,
        cut.nearest().max(1.01),
        0.1,
    );
    size.set_hexpand(true);
    size.set_draw_value(false);
    size.set_sensitive(cut.nearest() > 1.0);
    size.update_property(&[Property::Label(own_picture::SIZE)]);
    note_words(&size, own_picture::SIZE);
    let turn = gtk::Button::with_label(own_picture::TURN);
    turn.add_css_class("flat");
    let under = row(8);
    under.append(&label(own_picture::SIZE, &[]));
    under.append(&size);
    under.append(&turn);
    form.body.append(&under);
    let it = Rc::new(Cutting {
        picture: RefCell::new(picture),
        cut: Cell::new(cut),
        area: area.clone(),
        size: size.clone(),
    });
    // The window's parts hold no `Rc` of what holds them.
    let weak = Rc::downgrade(&it);
    let w = weak.clone();
    area.set_draw_func(move |_, cr, width, height| {
        if let Some(it) = w.upgrade() {
            it.draw(cr, width, height);
        }
    });
    let w = weak.clone();
    size.connect_value_changed(move |s| {
        let Some(it) = w.upgrade() else { return };
        if (it.cut.get().nearer() - s.value()).abs() > 1e-6 {
            it.now(it.cut.get().at(s.value()));
        }
    });
    let w = weak.clone();
    turn.connect_clicked(move |_| {
        if let Some(it) = w.upgrade() {
            it.turn();
        }
    });
    let drag = gtk::GestureDrag::new();
    let from = Rc::new(Cell::new(cut));
    let (w, f) = (weak.clone(), from.clone());
    drag.connect_drag_begin(move |_, _, _| {
        if let Some(it) = w.upgrade() {
            it.area.grab_focus();
            f.set(it.cut.get());
        }
    });
    let (w, f) = (weak.clone(), from);
    drag.connect_drag_update(move |_, x, y| {
        let Some(it) = w.upgrade() else { return };
        let across = f64::from(it.area.width().min(it.area.height()).max(1));
        it.now(f.get().moved(x / across, y / across));
    });
    area.add_controller(drag);
    let nearer = {
        let w = weak.clone();
        move |by: f64| {
            if let Some(it) = w.upgrade() {
                it.now(it.cut.get().at(it.cut.get().nearer() * by));
            }
        }
    };
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    let n = nearer.clone();
    wheel.connect_scroll(move |_, _, dy| {
        n(NEARER.powf(-dy));
        glib::Propagation::Stop
    });
    area.add_controller(wheel);
    let pinch = gtk::GestureZoom::new();
    let was = Rc::new(Cell::new(1.0));
    let s = was.clone();
    pinch.connect_begin(move |_, _| s.set(1.0));
    let n = nearer.clone();
    pinch.connect_scale_changed(move |_, scale| n(scale / was.replace(scale)));
    area.add_controller(pinch);
    let keys = gtk::EventControllerKey::new();
    let w = weak.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        let Some(it) = w.upgrade() else {
            return glib::Propagation::Proceed;
        };
        let by = |x, y| it.now(it.cut.get().moved(x, y));
        match key {
            gdk::Key::Left => by(-STEP, 0.0),
            gdk::Key::Right => by(STEP, 0.0),
            gdk::Key::Up => by(0.0, -STEP),
            gdk::Key::Down => by(0.0, STEP),
            gdk::Key::plus | gdk::Key::equal | gdk::Key::KP_Add => nearer(NEARER),
            gdk::Key::minus | gdk::Key::KP_Subtract => nearer(1.0 / NEARER),
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    area.add_controller(keys);
    let win = form.win.clone();
    form.no.connect_clicked(move |_| win.close());
    let (u, f) = (ui.clone(), Rc::downgrade(&form));
    form.yes.connect_clicked(move |_| {
        if let Some(f) = f.upgrade() {
            uses(&u, &f, &it);
        }
    });
    form.ready(true);
    held_while_open(&form);
    area.grab_focus();
}

/// Gives the square to the service, which keeps what draws it and nothing
/// else; the window's own file of it is gone when that is done.
fn uses(ui: &Rc<Ui>, form: &Rc<Form>, it: &Cutting) {
    let Some(bytes) = made(&it.picture.borrow(), &it.cut.get()) else {
        return form.ends(Some(own_picture::CANNOT_OPEN));
    };
    let first = ui.state.borrow().my_picture.is_none();
    form.begins("Setting it…");
    let file = cache(&format!("own-{}.jpg", std::process::id()));
    make_parent(&file);
    let kept = std::fs::write(&file, bytes);
    let (u, f) = (ui.clone(), form.clone());
    glib::spawn_future_local(async move {
        let req = iface::MyPictureArgs {
            picture: Some(file.display().to_string()),
        };
        let r = match kept {
            Ok(()) => service::asked(req).await.map(|_| ()),
            Err(e) => Err(e.to_string()),
        };
        let _ = std::fs::remove_file(&file);
        match r {
            Ok(()) => {
                f.ends(None);
                f.win.close();
                let says = if first {
                    own_picture::SOON_SEEN
                } else {
                    own_picture::SOON
                };
                say(&u, says, None);
            }
            Err(e) => f.ends(Some(&e)),
        }
        refresh(&u);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Red on the left, blue on the right, as a camera held on its side
    /// has it.
    fn halves(w: i32, h: i32, alpha: bool) -> Pixbuf {
        let p = Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, alpha, 8, w, h).unwrap();
        p.fill(0xd020_20ff);
        p.new_subpixbuf(w / 2, 0, w - w / 2, h).fill(0x2020_d0ff);
        p
    }

    fn at(p: &Pixbuf, x: i32, y: i32) -> (u8, u8) {
        let i = (y * p.rowstride() + x * p.n_channels()) as usize;
        let b = p.read_pixel_bytes();
        (b[i], b[i + 2])
    }

    /// A folder of the test's own, gone after it.
    struct Dir(std::path::PathBuf);

    impl Dir {
        fn new(name: &str) -> Dir {
            let at = std::env::temp_dir().join(format!("cg-own-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&at).unwrap();
            Dir(at)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_picture_is_opened_upright_and_on_white() {
        let dir = Dir::new("upright");
        // Held on its side: a camera notes to turn it a quarter right.
        let f = dir.0.join("side.jpg");
        let jpeg = halves(400, 200, false)
            .save_to_bufferv("jpeg", &[])
            .unwrap();
        let exif = [
            &b"\xff\xe1\x00\x22Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0"[..],
            &[0; 4],
        ]
        .concat();
        std::fs::write(&f, [&jpeg[..2], &exif, &jpeg[2..]].concat()).unwrap();
        let p = opened(&f).unwrap();
        assert_eq!((p.width(), p.height()), (200, 400));
        let (r, b) = at(&p, 100, 40);
        assert!(r > 150 && b < 90, "{r} {b}");
        // The same of one read smaller than it is.
        let large = halves(4000, 2000, false)
            .save_to_bufferv("jpeg", &[])
            .unwrap();
        std::fs::write(&f, [&large[..2], &exif, &large[2..]].concat()).unwrap();
        let p = opened(&f).unwrap();
        assert_eq!((p.width(), p.height()), (HELD / 2, HELD));
        // See-through is white, not black.
        let f = dir.0.join("clear.png");
        let p = halves(100, 100, true);
        p.new_subpixbuf(0, 0, 50, 100).fill(0);
        std::fs::write(&f, p.save_to_bufferv("png", &[]).unwrap()).unwrap();
        let p = opened(&f).unwrap();
        assert!(!p.has_alpha());
        assert_eq!(at(&p, 10, 10), (255, 255));
    }

    #[test]
    fn what_cannot_be_opened_is_said() {
        let dir = Dir::new("broken");
        let f = dir.0.join("a.jpg");
        std::fs::write(&f, b"no picture").unwrap();
        assert_eq!(opened(&f).unwrap_err(), own_picture::CANNOT_OPEN);
        // Whole at its start, and nothing after.
        let jpeg = halves(300, 300, false)
            .save_to_bufferv("jpeg", &[])
            .unwrap();
        let (ihdr, crc) = ((100_000u32).to_be_bytes(), 0u32.to_be_bytes());
        let png = [
            &b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"[..],
            &ihdr,
            &ihdr,
            &[8, 6, 0, 0, 0],
            &crc,
        ]
        .concat();
        let f = dir.0.join("b.png");
        std::fs::write(&f, png).unwrap();
        assert!(opened(&f).is_err());
        assert!(square_of(&f, 40).is_none());
        let f = dir.0.join("c.jpg");
        std::fs::write(&f, &jpeg[..200]).unwrap();
        assert!(opened(&f).is_err());
        assert!(square_of(&f, 40).is_none());
    }

    #[test]
    fn what_is_made_is_what_the_service_takes() {
        let p = halves(1600, 1200, false);
        let b = made(&p, &Cut::new(1600, 1200)).unwrap();
        assert!(b.len() <= own_picture::MOST_BYTES && b.starts_with(b"\xff\xd8"));
        let dir = Dir::new("made");
        let f = dir.0.join("m.jpg");
        std::fs::write(&f, b).unwrap();
        let (_, w, h) = Pixbuf::file_info(&f).unwrap();
        assert_eq!((w, h), (512, 512));
        // The part that was cut: only its right half.
        let right = Cut::new(1600, 1200).at(4.0).moved(-9.0, 0.0);
        std::fs::write(&f, made(&p, &right).unwrap()).unwrap();
        let m = Pixbuf::from_file(&f).unwrap();
        assert_eq!(m.width(), 300);
        let (r, b) = at(&m, 5, 5);
        assert!(r < 90 && b > 150, "{r} {b}");
    }
}
