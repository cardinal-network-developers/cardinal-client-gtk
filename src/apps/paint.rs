//! What a box looks like: its fill, its line, its shadow, and what is in it.

use super::boxes::Bx;
use gtk::prelude::*;
use gtk::{gdk, graphene, gsk, pango};
use look::{Colour, Face, Is, Line, Side};

pub fn rgba(c: Colour) -> gdk::RGBA {
    let f = |s: u32| ((c >> s) & 0xff) as f32 / 255.0;
    gdk::RGBA::new(f(16), f(8), f(0), f(24))
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> graphene::Rect {
    graphene::Rect::new(x, y, w, h)
}

fn round(r: graphene::Rect, corner: f32) -> gsk::RoundedRect {
    gsk::RoundedRect::from_rect(r, corner.min(r.width() / 2.0).min(r.height() / 2.0))
}

pub fn bx(b: &Bx, s: &gtk::Snapshot) {
    let n = b.node().clone();
    let stage = b.stage();
    let (w, h) = (b.width() as f32, b.height() as f32);
    let above = if n.top { stage.bar.get() as f32 } else { 0.0 };
    let all = rect(0.0, -above, w, h + above);
    let shape = round(all, n.corner);

    if n.lift {
        s.append_outset_shadow(
            &shape,
            &gdk::RGBA::new(0.0, 0.0, 0.0, 0.09),
            0.0,
            1.0,
            0.0,
            2.0,
        );
        s.append_outset_shadow(
            &shape,
            &gdk::RGBA::new(0.0, 0.0, 0.0, 0.2),
            0.0,
            9.0,
            -8.0,
            24.0,
        );
    }
    if n.fade < 1.0 {
        s.push_opacity(n.fade as f64);
    }
    let clip = n.corner > 0.0;
    if clip {
        s.push_rounded_clip(&shape);
    }
    if let (Some(f), false) = (n.fill, matches!(n.is, Is::Picture { .. })) {
        s.append_color(&rgba(f), &all);
    }
    let kids = b.kids();
    match &n.is {
        Is::Box(boxes) => {
            if let Some(p) = &boxes.behind {
                picture(b, s, &p.file, all, n.fill);
                let black = p
                    .stops
                    .map(|(y, a)| gsk::ColorStop::new(y, gdk::RGBA::new(0.0, 0.0, 0.0, a)));
                s.append_linear_gradient(
                    &rect(0.0, 0.0, w, h),
                    &graphene::Point::new(0.0, 0.0),
                    &graphene::Point::new(0.0, h),
                    &black,
                );
            }
        }
        Is::Picture {
            file,
            round: circle,
            ..
        } => {
            if *circle {
                s.push_rounded_clip(&round(all, w.min(h) / 2.0));
            }
            picture(b, s, file, all, n.fill);
            if !*circle {
                away(b, s, file, all, &n);
            }
            if *circle {
                s.pop();
            }
        }
        Is::Words(t) => {
            let inner = (w - n.pad[1] - n.pad[3]) as i32;
            if let Some(l) = b.laid() {
                s.save();
                // a layout narrower than its box stands in the middle where its words do
                let off = if t.centre {
                    (inner - l.width() / gtk::pango::SCALE).max(0) as f32 / 2.0
                } else {
                    0.0
                };
                s.translate(&graphene::Point::new(n.pad[3] + off, n.pad[0]));
                s.append_layout(&l, &rgba(t.colour));
                s.restore();
            }
        }
        Is::Faces {
            faces: all,
            size,
            step,
            ring,
        } => {
            s.save();
            s.translate(&graphene::Point::new(n.pad[3], n.pad[0]));
            faces(b, s, all, (*size, *step), *ring);
            s.restore();
        }
        Is::Tick {
            on,
            size,
            corner,
            edge,
            fill,
            mark,
        } => {
            let r = rect(n.pad[3], n.pad[0], *size, *size);
            let shape = round(r, *corner);
            if *on {
                s.push_rounded_clip(&shape);
                s.append_color(&rgba(*fill), &r);
                s.pop();
                stroke(
                    s,
                    r,
                    &[(5.0, 12.5), (9.5, 17.0), (19.0, 7.5)],
                    3.2,
                    *mark,
                    0.68,
                );
            } else {
                let c = rgba(*edge);
                s.append_border(&shape, &[2.0; 4], &[c, c, c, c]);
            }
        }
        Is::Bar {
            part, fill, back, ..
        } => {
            let r = rect(
                n.pad[3],
                n.pad[0],
                w - n.pad[1] - n.pad[3],
                h - n.pad[0] - n.pad[2],
            );
            s.push_rounded_clip(&round(r, 99.0));
            s.append_color(&rgba(*back), &r);
            s.push_rounded_clip(&round(
                rect(r.x(), r.y(), r.width() * part, r.height()),
                99.0,
            ));
            s.append_color(&rgba(*fill), &r);
            s.pop();
            s.pop();
        }
        Is::Ring {
            part,
            size,
            fill,
            back,
        } => {
            let c = s.append_cairo(&rect(0.0, 0.0, w, h));
            let (x, y) = (
                (n.pad[3] + size / 2.0) as f64,
                (n.pad[0] + size / 2.0) as f64,
            );
            c.set_line_width(*size as f64 * 0.13);
            c.set_line_cap(gtk::cairo::LineCap::Round);
            let up = -std::f64::consts::FRAC_PI_2;
            for (colour, part) in [(back, 1.0), (fill, *part as f64)] {
                let v = rgba(*colour);
                c.set_source_rgba(
                    v.red() as f64,
                    v.green() as f64,
                    v.blue() as f64,
                    v.alpha() as f64,
                );
                c.arc(
                    x,
                    y,
                    *size as f64 * 0.42,
                    up,
                    up + std::f64::consts::TAU * part,
                );
                if part > 0.0 {
                    let _ = c.stroke();
                }
                c.new_path();
            }
        }
        Is::Arrow { open, size, colour } => {
            let points = if *open {
                [(5.0, 9.0), (12.0, 16.0), (19.0, 9.0)]
            } else {
                [(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]
            };
            stroke(
                s,
                rect(n.pad[3], n.pad[0], *size, *size),
                &points,
                2.6,
                *colour,
                1.0,
            );
        }
    }

    let going = 1.0 - b.part();
    for (g, r) in b.ghosts().iter() {
        s.save();
        s.push_opacity(1.0 - going);
        s.translate(&graphene::Point::new(r.x as f32, r.y as f32));
        g.snapshot(s, r.w as f64, r.h as f64);
        s.pop();
        s.restore();
    }
    // the one held is over the others
    let lifted = b.held().filter(|h| h.lifted).map(|h| h.which);
    for k in kids.iter().filter(|k| Some(*k) != lifted.as_ref()) {
        b.snapshot_child(k, s);
    }
    if let Some(k) = &lifted {
        held(b, k, s);
    }
    if let Some(l) = &n.line {
        line(s, l, all, n.corner);
    }
    if clip {
        s.pop();
    }
    if n.fade < 1.0 {
        s.pop();
    }
    if b.has_visible_focus() {
        ring(b, s, &n, w, h);
    }
}

/// Where the keyboard is: in the look's colour, with a line of its paper, so
/// that it is seen on any of its fills.
fn ring(b: &Bx, s: &gtk::Snapshot, n: &look::Node, w: f32, h: f32) {
    let (out, corner) = match &n.is {
        Is::Tick { corner, .. } => (4.0, corner + 4.0),
        Is::Words(_) => (4.0, 6.0),
        _ if n.group.is_some() => (8.0, 10.0),
        _ => (0.0, n.corner.max(4.0)),
    };
    let r = rect(-out, -out, w + 2.0 * out, h + 2.0 * out);
    let (f, p) = (rgba(b.stage().focus.get()), rgba(b.stage().paper.get()));
    s.append_border(&round(r, corner), &[2.0; 4], &[f, f, f, f]);
    let r = rect(r.x() + 2.0, r.y() + 2.0, r.width() - 4.0, r.height() - 4.0);
    s.append_border(&round(r, corner - 2.0), &[1.0; 4], &[p, p, p, p]);
}

fn held(b: &Bx, k: &Bx, s: &gtk::Snapshot) {
    if let Some(r) = k.compute_bounds(b) {
        let r = rect(r.x() - 8.0, r.y(), r.width() + 16.0, r.height());
        let shape = round(r, 10.0);
        s.append_outset_shadow(
            &shape,
            &gdk::RGBA::new(0.0, 0.0, 0.0, 0.28),
            0.0,
            6.0,
            0.0,
            18.0,
        );
        s.push_rounded_clip(&shape);
        // it stands on what its list stands on
        let on = b
            .up(|n| n.fill.is_some())
            .and_then(|b| b.node().fill)
            .unwrap_or(b.stage().paper.get());
        s.append_color(&rgba(on), &r);
        s.pop();
    }
    b.snapshot_child(k, s);
}

fn line(s: &gtk::Snapshot, l: &Line, r: graphene::Rect, corner: f32) {
    let c = rgba(l.colour);
    let (x, y, w, h) = (r.x(), r.y(), r.width(), r.height());
    match l.side {
        Side::Below => s.append_color(&c, &rect(x, y + h - l.width, w, l.width)),
        Side::Above => s.append_color(&c, &rect(x, y, w, l.width)),
        Side::Left => s.append_color(&c, &rect(x, y, l.width, h)),
        Side::Around => s.append_border(&round(r, corner), &[l.width; 4], &[c, c, c, c]),
    }
}

/// A line through points of a square of 24, drawn `part` of `r` large.
fn stroke(
    s: &gtk::Snapshot,
    r: graphene::Rect,
    points: &[(f32, f32)],
    width: f32,
    colour: Colour,
    part: f32,
) {
    let size = r.width() * part;
    let (x, y) = (
        r.x() + (r.width() - size) / 2.0,
        r.y() + (r.height() - size) / 2.0,
    );
    let path = gsk::PathBuilder::new();
    for (i, (px, py)) in points.iter().enumerate() {
        let (px, py) = (x + px * size / 24.0, y + py * size / 24.0);
        if i == 0 {
            path.move_to(px, py)
        } else {
            path.line_to(px, py)
        }
    }
    let how = gsk::Stroke::new(width * size / 24.0);
    how.set_line_cap(gsk::LineCap::Round);
    how.set_line_join(gsk::LineJoin::Round);
    s.append_stroke(&path.to_path(), &how, &rgba(colour));
}

fn faces(b: &Bx, s: &gtk::Snapshot, all: &[Face], (size, step): (f32, f32), ring: Colour) {
    for (i, f) in all.iter().enumerate() {
        let r = rect(i as f32 * step, 0.0, size, size);
        if i > 0 {
            let edge = rect(r.x() - 2.0, -2.0, size + 4.0, size + 4.0);
            s.push_rounded_clip(&round(edge, 99.0));
            s.append_color(&rgba(ring), &edge);
            s.pop();
        }
        s.push_rounded_clip(&round(r, 99.0));
        s.append_color(&rgba(f.fill), &r);
        s.pop();
        let l = b.create_pango_layout(Some(&f.letter));
        let mut d = gtk::pango::FontDescription::from_string("Inter");
        d.set_weight(gtk::pango::Weight::Bold);
        d.set_absolute_size((size * 0.42 * gtk::pango::SCALE as f32) as f64);
        l.set_font_description(Some(&d));
        let (ink, _) = l.pixel_extents();
        s.save();
        s.translate(&graphene::Point::new(
            r.x() + (size - ink.width() as f32) / 2.0 - ink.x() as f32,
            (size - ink.height() as f32) / 2.0 - ink.y() as f32,
        ));
        s.append_layout(&l, &rgba(f.ink));
        s.restore();
    }
}

/// A picture over all of `r`, its middle where it is larger; its place
/// coloured while it is on its way.
fn picture(b: &Bx, s: &gtk::Snapshot, file: &str, r: graphene::Rect, wait: Option<Colour>) {
    let stage = b.stage();
    let found = stage.pictures.borrow().get(file).cloned();
    let Some(t) = found else {
        if let Some(c) = wait {
            s.append_color(&rgba(c), &r);
        }
        if let Some(f) = stage.fetch.borrow().as_ref() {
            f(file);
        }
        return;
    };
    let (tw, th) = (t.width() as f32, t.height() as f32);
    let scale = (r.width() / tw).max(r.height() / th);
    let (w, h) = (tw * scale, th * scale);
    s.push_clip(&r);
    s.append_scaled_texture(
        &t,
        gsk::ScalingFilter::Trilinear,
        &rect(
            r.x() + (r.width() - w) / 2.0,
            r.y() + (r.height() - h) / 2.0,
            w,
            h,
        ),
    );
    s.pop();
}

/// Said in the place of a picture that could not be had, beside why.
pub const AGAIN: &str = "Try again";
pub const LOOKING: &str = "Looking for it…";
/// All that is said where the picture is small.
const SHORT: &str = "Not here now";

/// In the place of a picture that could not be had: that, and that a click
/// looks once more; in short where there is little room, and not at all where
/// there is none.
fn away(b: &Bx, s: &gtk::Snapshot, file: &str, r: graphene::Rect, n: &look::Node) {
    let stage = b.stage();
    let away = stage.away.borrow();
    let Some(why) = away.get(file) else { return };
    if stage.pictures.borrow().contains_key(file) || r.width() < 100.0 {
        return;
    }
    let small = r.width() < 240.0;
    let wide = (r.width() - if small { 16.0 } else { 40.0 }).min(420.0);
    let laid = |words: &str| {
        let (mut words, all) = (String::from(words), pango::AttrList::new());
        if small {
            all.insert(pango::AttrFloat::new_scale(0.85));
        }
        if !why.is_empty() && matches!(n.tap, Some(look::Tap::Change { .. })) {
            let mut bold = pango::AttrInt::new_weight(pango::Weight::Bold);
            bold.set_start_index(words.len() as u32);
            all.insert(bold);
            words += "\n\n";
            words += AGAIN;
        }
        let l = b.create_pango_layout(Some(&words));
        l.set_width(wide as i32 * pango::SCALE);
        l.set_alignment(pango::Alignment::Center);
        l.set_attributes(Some(&all));
        let high = l.pixel_size().1 as f32;
        (high <= r.height() - 12.0).then_some((l, high))
    };
    let had = match why.is_empty() {
        true => laid(LOOKING),
        false => laid(why).or_else(|| laid(SHORT)),
    };
    let Some((l, high)) = had else { return };
    let paper = rgba(n.fill.unwrap_or(stage.paper.get()));
    let light = 0.3 * paper.red() + 0.6 * paper.green() + 0.1 * paper.blue();
    let ink = if light > 0.6 { 0.0 } else { 1.0 };
    s.save();
    // a page is taller than the window: not in its middle, but where it is seen
    s.translate(&graphene::Point::new(
        r.x() + (r.width() - wide) / 2.0,
        r.y() + ((r.height() - high) / 2.0).min(120.0),
    ));
    s.append_layout(&l, &gdk::RGBA::new(ink, ink, ink, 0.8));
    s.restore();
}

/// The longer side of a picture on a screen.
pub const SCREEN: i32 = 1600;

/// A picture turned as the camera said, its longer side no longer than this.
pub fn texture(bytes: &[u8], most: i32) -> Option<gdk::Texture> {
    pixbuf(bytes, most).map(|p| gdk::Texture::for_pixbuf(&p))
}

pub fn pixbuf(bytes: &[u8], most: i32) -> Option<gtk::gdk_pixbuf::Pixbuf> {
    use gtk::gdk_pixbuf::{prelude::*, PixbufLoader};
    let l = PixbufLoader::new();
    l.connect_size_prepared(move |l, w, h| {
        let part = most as f32 / w.max(h) as f32;
        if part < 1.0 {
            l.set_size((w as f32 * part) as i32, (h as f32 * part) as i32);
        }
    });
    l.write(bytes).ok()?;
    l.close().ok()?;
    let p = l.pixbuf()?;
    let Some(up) = p.apply_embedded_orientation() else {
        return Some(p);
    };
    // turned, it no longer says what its colours are
    if let Some(colours) = p.option("icc-profile") {
        up.set_option("icc-profile", &colours);
    }
    Some(up)
}
