//! The fonts, which come with this program, and the look's colours for what
//! the window draws of its own over it: the button, and the sheet.

use gtk::gdk;
use gtk::prelude::*;
use look::{Colour, Font, Screen};
use std::ffi::{c_char, c_int, CString};

#[link(name = "fontconfig")]
extern "C" {
    fn FcConfigAppFontAddDir(config: *mut std::ffi::c_void, dir: *const c_char) -> c_int;
}

#[link(name = "pangoft2-1.0")]
extern "C" {
    fn pango_fc_font_map_config_changed(map: *mut std::ffi::c_void);
}

/// Makes the fonts, which are in this program, known to it and to no other.
/// They are read from files, so they are laid in the person's own folder for
/// what lasts no longer than they are logged in. `at` is any widget: the
/// window has looked through the fonts there are, and is told to look again.
pub fn fonts(at: &impl IsA<gtk::Widget>) {
    let dir = opens::room().join("cardinal-look-fonts");
    let lay = |(name, bytes): &(&str, &[u8])| -> std::io::Result<()> {
        let to = dir.join(name);
        if to.metadata().is_ok_and(|m| m.len() == bytes.len() as u64) {
            return Ok(());
        }
        // whole or not at all: another window may be reading them
        let part = dir.join(format!("{name}.{}", std::process::id()));
        std::fs::write(&part, bytes)?;
        std::fs::rename(part, to)
    };
    if let Err(why) =
        std::fs::create_dir_all(&dir).and_then(|_| look::fonts::ALL.iter().try_for_each(lay))
    {
        eprintln!("cardinal2-gtk: the looks' fonts cannot be used, and it is drawn with this computer's: {why}");
        return;
    }
    if let Ok(dir) = CString::new(dir.to_string_lossy().as_bytes()) {
        // SAFETY: a path that outlives the call, added to the current configuration, as null names it.
        unsafe { FcConfigAppFontAddDir(std::ptr::null_mut(), dir.as_ptr()) };
        if let Some(map) = at.pango_context().font_map() {
            // SAFETY: the map is alive, and is one of fontconfig's, as every one of GTK's is on Linux.
            unsafe { pango_fc_font_map_config_changed(map.as_ptr().cast()) };
        }
    }
}

pub fn colour(c: Colour) -> String {
    format!(
        "rgba({},{},{},{:.3})",
        c >> 16 & 255,
        c >> 8 & 255,
        c & 255,
        (c >> 24) as f32 / 255.0
    )
}

/// A font as CSS says it.
pub fn font(f: &Font) -> String {
    format!(
        "font-family:\"{}\";font-size:{}px;font-weight:{};line-height:{}px;letter-spacing:{}px;font-style:{};",
        f.family,
        f.size,
        f.weight,
        f.line,
        f.space,
        if f.italic { "italic" } else { "normal" }
    )
}

pub fn css(s: &Screen) -> String {
    let t = &s.theme;
    let (ink, soft, hair, accent, tint, paper) = (
        colour(t.ink),
        colour(t.soft),
        colour(t.hair),
        colour(t.accent),
        colour(t.tint),
        colour(s.paper),
    );
    let (title, body, small) = (font(&t.title), font(&t.body), font(&t.small));
    let (strong, on_strong) = (colour(t.strong), colour(t.on_strong));
    let (add, add_ink, add_corner) = s
        .add
        .as_ref()
        .map_or((strong.clone(), on_strong.clone(), 18.0), |a| {
            (colour(a.fill), colour(a.ink), a.corner)
        });
    let corner = t.corner.min(14.0);
    format!(
        ".look-paper {{background:{paper};color:{ink};}}
lookbox {{outline:none;}}
.look-add {{background:{add};color:{add_ink};border-radius:{add_corner}px;min-width:56px;min-height:56px;padding:0;
 box-shadow:0 0 0 1px alpha({paper},.35),0 6px 18px -4px rgba(0,0,0,.42);-gtk-icon-size:22px;transition:transform 120ms;}}
.look-add:hover {{background:mix({add},{add_ink},.1);}} .look-add.up {{transform:translateY(-58px);}} .look-add:active {{transform:scale(.95);}}
.look-add:focus-visible {{outline:2px solid {accent};outline-offset:3px;}}
.look-sheet {{background:{paper};color:{ink};{body}}}
.look-sheet .title {{{title}}} .look-sheet .soft, .look-sheet .hint {{color:{soft};}}
.look-sheet .small {{{small}}} .look-sheet .field {{border-top:1px solid {hair};padding:9px 0;}}
.look-sheet textview, .look-sheet textview text {{background:none;color:inherit;caret-color:{accent};}}
.look-sheet menubutton.chip {{padding:0;background:none;border-radius:99px;}} .look-sheet .quiet {{border:none;box-shadow:none;}}
.look-sheet .chip:not(menubutton), .look-sheet menubutton.chip > button {{{small}font-weight:600;background:{tint};color:{accent};border-radius:99px;padding:5px 12px;min-height:22px;border:none;box-shadow:none;}}
.look-sheet .chip:checked {{background:{strong};color:{on_strong};}}
.look-sheet .chip:focus-visible, .look-sheet .go:focus-visible, .look-sheet .quiet:focus-visible {{outline:2px solid {accent};outline-offset:2px;}}
.look-sheet .go {{{body}font-weight:650;background:{strong};color:{on_strong};border-radius:{corner}px;padding:9px 22px;}}
.look-sheet .go:hover {{background:mix({strong},{on_strong},.12);}} .look-sheet .go:disabled {{opacity:.45;}}
.look-sheet .quiet {{{small}font-weight:600;color:{soft};background:none;padding:6px 10px;}} .look-sheet .quiet:hover {{background:{tint};}}
.look-sheet popover {{color:@popover_fg_color;font-weight:400;}} .look-sheet switch:checked {{background:{strong};}} .look-sheet .look-clock spinbutton {{min-width:44px;}}
.look-sheet .again {{{body}background:none;color:{ink};padding:8px 10px;margin:0 -10px;border-radius:{corner}px;font-weight:400;}} .look-sheet .again:hover {{background:{tint};}}
"
    )
}

/// Style that is replaced whole, for all of the display.
pub struct Sheet(gtk::CssProvider, std::cell::RefCell<String>);

impl Sheet {
    pub fn new() -> Sheet {
        let p = gtk::CssProvider::new();
        if let Some(d) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &d,
                &p,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
            );
        }
        Sheet(p, Default::default())
    }

    pub fn set(&self, css: String) {
        if *self.1.borrow() != css {
            self.0.load_from_string(&css);
            self.1.replace(css);
        }
    }
}
