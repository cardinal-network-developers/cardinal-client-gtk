//! A file chosen on this computer, on its way into a space: of a picture the
//! picture alone, without its name, where it was taken, when, and on what.

use super::paint;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::gio;
use std::io::Read;
use std::path::Path;

/// The longer side of one that has to be drawn again.
const LONG: i32 = 4096;

/// Makes `to` of the file at `from`, and says what it is called where it is no
/// picture. One that says it is a picture and cannot be opened as one is not
/// taken as a file: nobody would know what else it says.
pub fn take(from: &Path, to: &Path) -> Result<Option<opens::Called>, String> {
    let cannot = |e: std::io::Error| format!("That file cannot be read: {e}.");
    if !std::fs::metadata(from).map_err(cannot)?.is_file() {
        return Err("That is not a file.".into());
    }
    let mut head = Vec::new();
    let mut file = std::fs::File::open(from).map_err(cannot)?;
    file.by_ref()
        .take(4096)
        .read_to_end(&mut head)
        .map_err(cannot)?;
    let (kind, _) = gio::content_type_guess(Some(from), &head[..]);
    let media = gio::content_type_get_mime_type(&kind).map(String::from);
    if media.as_ref().is_some_and(|m| m.starts_with("image/")) {
        return match ready(from, to) {
            Some(()) => Ok(None),
            None => Err("That picture cannot be opened on this computer.".into()),
        };
    }
    let name = from.file_name().and_then(|n| n.to_str());
    let name = name.ok_or("The name of that file cannot be written.")?;
    std::fs::copy(from, to).map_err(cannot)?;
    Ok(Some(opens::Called {
        name: name.to_owned(),
        media: media.filter(|_| !gio::content_type_is_unknown(&kind)),
    }))
}

/// Makes `to` of the picture at `from`. One that can be taken as it is, is not
/// drawn again; of any other this computer can open, such as a HEIC, a JPEG is
/// made, or where something shows through it, a PNG.
pub fn ready(from: &Path, to: &Path) -> Option<()> {
    let file = std::fs::read(from).ok()?;
    match opens::photo::bare(&file) {
        Ok(bare) => std::fs::write(to, bare).ok(),
        Err(_) => again(&paint::pixbuf(&file, LONG)?, to),
    }
}

fn again(p: &Pixbuf, to: &Path) -> Option<()> {
    let colours = p.option("icc-profile");
    let mut say: Vec<(&str, &str)> = Vec::new();
    if let Some(c) = &colours {
        say.push(("icc-profile", c));
    }
    if p.has_alpha() {
        return p.savev(to, "png", &say).ok();
    }
    say.push(("quality", "92"));
    p.savev(to, "jpeg", &say).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(p: &Pixbuf, x: i32, y: i32) -> [u8; 3] {
        let (b, n) = (p.read_pixel_bytes(), p.n_channels());
        let i = (y * p.rowstride() + x * n) as usize;
        [b[i], b[i + 1], b[i + 2]]
    }

    fn near(a: [u8; 3], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 12)
    }

    fn told(b: &[u8]) -> bool {
        let says = |t: &[u8]| b.windows(t.len()).any(|w| w == t);
        says(b"home") || says(b"Made-up") || says(b"2026")
    }

    /// The photos are the node's (`crates/photo`), and say where they were
    /// taken: red and green over blue and white.
    #[test]
    fn a_chosen_photo_is_the_picture_alone_and_the_right_way_up() {
        let photos = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node/crates/photo/tests/files");
        let dir = std::env::temp_dir().join(format!("cg-chosen-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let to = dir.join("to");
        let gone = |name: &str| {
            let was = std::fs::read(photos.join(name)).unwrap();
            assert!(told(&was), "{name}");
            ready(&photos.join(name), &to)?;
            let b = std::fs::read(&to).unwrap();
            assert!(!told(&b), "{name}");
            // and the service's side takes it as it is
            assert_eq!(opens::photo::bare(&b).as_deref(), Ok(&b[..]), "{name}");
            Some((was, b))
        };
        let upright = |b: &[u8]| {
            let p = paint::pixbuf(b, LONG).unwrap();
            assert_eq!((p.width(), p.height()), (96, 64));
            assert!(near(at(&p, 10, 10), [220, 30, 30]));
            assert!(near(at(&p, 85, 10), [30, 160, 60]));
            assert!(near(at(&p, 10, 54), [30, 60, 220]));
        };
        let (was, b) = gone("photo.jpg").unwrap();
        upright(&b);
        // not drawn again: each dot is as it was, and so are its colours
        let (p, q) = (
            paint::pixbuf(&was, LONG).unwrap(),
            paint::pixbuf(&b, LONG).unwrap(),
        );
        assert_eq!(p.read_pixel_bytes(), q.read_pixel_bytes());
        assert!(q.option("icc-profile").is_some());
        assert_eq!(p.option("icc-profile"), q.option("icc-profile"));
        gone("photo.png").unwrap();
        // where this computer opens no WebP or HEIC, it need not
        gone("photo.webp").unwrap();
        gone("moves.gif").unwrap();
        let heic = std::fs::read(photos.join("photo.heic")).unwrap();
        match paint::pixbuf(&heic, LONG) {
            Some(_) => {
                let (_, b) = gone("photo.heic").unwrap();
                assert!(b.starts_with(&[0xff, 0xd8, 0xff]));
                upright(&b);
            }
            None => eprintln!("this computer opens no HEIC: not tried"),
        }
        // something that shows through still does
        let clear = Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, true, 8, 8, 8).unwrap();
        clear.fill(0xff00_0080);
        clear.savev(dir.join("clear.tiff"), "tiff", &[]).unwrap();
        ready(&dir.join("clear.tiff"), &to).unwrap();
        let b = std::fs::read(&to).unwrap();
        assert!(b.starts_with(b"\x89PNG"));
        assert!(paint::pixbuf(&b, LONG).unwrap().has_alpha());
        // and what is no picture is none
        std::fs::write(dir.join("not.jpg"), "home").unwrap();
        assert_eq!(ready(&dir.join("not.jpg"), &to), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
