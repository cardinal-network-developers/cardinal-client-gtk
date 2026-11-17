//! Small pictures of files: pictures through gdk-pixbuf, and the first page
//! of a PDF through poppler-glib where this computer has it (every Ubuntu
//! desktop does, for its document viewer). Poppler is loaded when first
//! wanted rather than linked, so where it is missing a PDF keeps its icon.
//!
//! Everything here runs off the window's thread.

use std::ffi::{c_char, c_int, c_void, CString};
use std::path::Path;
use std::sync::OnceLock;

use gtk::gdk_pixbuf::{Colorspace, Pixbuf};
use gtk::{cairo, glib};

/// Whether a file's name says it is a picture gdk-pixbuf can read.
pub fn is_picture(name: &str) -> bool {
    let ext = extension(name);
    matches!(
        ext.as_str(),
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "ico" | "svg"
    )
}

/// Whether a file's name says it is a PDF.
pub fn is_pdf(name: &str) -> bool {
    extension(name) == "pdf"
}

fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

/// Makes a picture of `src` no larger than `size` on either side, as a PNG
/// at `dst`.
pub fn make(src: &Path, name: &str, dst: &Path, size: i32) -> Result<(), String> {
    let small = if is_pdf(name) {
        pdf_page(src, size)?
    } else {
        let p = Pixbuf::from_file_at_scale(src, size, size, true).map_err(|e| e.to_string())?;
        p.apply_embedded_orientation().unwrap_or(p)
    };
    if let Some(dir) = dst.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    // Written beside, then moved, so a picture half written is never shown.
    let part = dst.with_extension("part");
    small.savev(&part, "png", &[]).map_err(|e| e.to_string())?;
    std::fs::rename(&part, dst).map_err(|e| e.to_string())
}

type Ptr = *mut c_void;

struct Poppler {
    _lib: libloading::Library,
    open: unsafe extern "C" fn(*const c_char, *const c_char, *mut Ptr) -> Ptr,
    page: unsafe extern "C" fn(Ptr, c_int) -> Ptr,
    size: unsafe extern "C" fn(Ptr, *mut f64, *mut f64),
    render: unsafe extern "C" fn(Ptr, *mut cairo::ffi::cairo_t),
}

// The library handle and plain function pointers are safe to share.
unsafe impl Send for Poppler {}
unsafe impl Sync for Poppler {}

fn poppler() -> Option<&'static Poppler> {
    static POPPLER: OnceLock<Option<Poppler>> = OnceLock::new();
    POPPLER
        .get_or_init(|| {
            // SAFETY: the library is poppler-glib's, and each symbol is given
            // the type poppler-glib declares for it.
            unsafe {
                let lib = libloading::Library::new("libpoppler-glib.so.8").ok()?;
                Some(Poppler {
                    open: *lib.get(b"poppler_document_new_from_file\0").ok()?,
                    page: *lib.get(b"poppler_document_get_page\0").ok()?,
                    size: *lib.get(b"poppler_page_get_size\0").ok()?,
                    render: *lib.get(b"poppler_page_render\0").ok()?,
                    _lib: lib,
                })
            }
        })
        .as_ref()
}

/// The first page of a PDF, on white.
fn pdf_page(src: &Path, size: i32) -> Result<Pixbuf, String> {
    let p = poppler().ok_or("no poppler")?;
    let uri = glib::filename_to_uri(src, None).map_err(|e| e.to_string())?;
    let uri = CString::new(uri.as_str()).map_err(|e| e.to_string())?;
    // SAFETY: as poppler-glib declares; the document and page are released
    // before returning, and the cairo context outlives the render.
    unsafe {
        let mut err: Ptr = std::ptr::null_mut();
        let doc = (p.open)(uri.as_ptr(), std::ptr::null(), &mut err);
        if doc.is_null() {
            if !err.is_null() {
                glib::ffi::g_error_free(err as *mut glib::ffi::GError);
            }
            return Err("not a PDF poppler can read".into());
        }
        let page = (p.page)(doc, 0);
        if page.is_null() {
            glib::gobject_ffi::g_object_unref(doc as *mut _);
            return Err("no first page".into());
        }
        let (mut w, mut h) = (0.0, 0.0);
        (p.size)(page, &mut w, &mut h);
        let scale = if w > 0.0 && h > 0.0 {
            f64::from(size) / w.max(h)
        } else {
            1.0
        };
        let (pw, ph) = (
            ((w * scale).round() as i32).max(1),
            ((h * scale).round() as i32).max(1),
        );
        let drawn = (|| -> Result<Pixbuf, String> {
            let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, pw, ph)
                .map_err(|e| e.to_string())?;
            {
                let cr = cairo::Context::new(&surface).map_err(|e| e.to_string())?;
                cr.set_source_rgb(1.0, 1.0, 1.0);
                cr.paint().map_err(|e| e.to_string())?;
                cr.scale(scale, scale);
                (p.render)(page, cr.to_raw_none());
            }
            surface.flush();
            let stride = surface.stride() as usize;
            let data = surface.data().map_err(|e| e.to_string())?;
            // Cairo's ARGB32 is native-endian and premultiplied; on white
            // it is opaque, so it is plain BGRA here.
            let mut rgb = Vec::with_capacity((pw * ph * 3) as usize);
            for y in 0..ph as usize {
                let line = &data[y * stride..y * stride + pw as usize * 4];
                for px in line.chunks_exact(4) {
                    rgb.extend_from_slice(&[px[2], px[1], px[0]]);
                }
            }
            Ok(Pixbuf::from_bytes(
                &glib::Bytes::from_owned(rgb),
                Colorspace::Rgb,
                false,
                8,
                pw,
                ph,
                pw * 3,
            ))
        })();
        glib::gobject_ffi::g_object_unref(page as *mut _);
        glib::gobject_ffi::g_object_unref(doc as *mut _);
        drawn
    }
}

/// A frame from the camera, as a JPEG at `to`.
pub fn save_jpeg(
    data: Vec<u8>,
    width: i32,
    height: i32,
    stride: usize,
    to: &Path,
) -> Result<(), String> {
    let p = Pixbuf::from_bytes(
        &glib::Bytes::from_owned(data),
        Colorspace::Rgb,
        false,
        8,
        width,
        height,
        stride as i32,
    );
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    p.savev(to, "jpeg", &[("quality", "90")])
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_say_what_has_a_picture() {
        assert!(is_picture("Beach.JPG"));
        assert!(is_picture("a.b.png"));
        assert!(!is_picture("notes.txt"));
        assert!(!is_picture("png"));
        assert!(is_pdf("plan.PDF"));
        assert!(!is_pdf("plan.pdf.txt"));
    }

    #[test]
    fn a_picture_and_a_pdf_come_out_small() {
        let dir = std::env::temp_dir().join(format!("cg-thumbs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let big = Pixbuf::new(Colorspace::Rgb, false, 8, 800, 400).unwrap();
        big.fill(0x2a6fdbff);
        let src = dir.join("wide.png");
        big.savev(&src, "png", &[]).unwrap();
        let dst = dir.join("out/wide.png");
        make(&src, "wide.png", &dst, 96).unwrap();
        let small = Pixbuf::from_file(&dst).unwrap();
        assert_eq!((small.width(), small.height()), (96, 48));

        // A one-page PDF, written by hand; poppler mends the offsets.
        let pdf = "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
                   2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
                   3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 400]>>endobj\n\
                   trailer<</Root 1 0 R>>\n%%EOF\n";
        let src = dir.join("page.pdf");
        std::fs::write(&src, pdf).unwrap();
        let dst = dir.join("out/page.png");
        if poppler().is_some() {
            make(&src, "page.pdf", &dst, 96).unwrap();
            let small = Pixbuf::from_file(&dst).unwrap();
            assert_eq!((small.width(), small.height()), (48, 96));
        } else {
            assert!(make(&src, "page.pdf", &dst, 96).is_err());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
