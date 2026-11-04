//! An invitation as a QR code, for a phone to scan. The code holds the
//! invitation's text exactly (`contact.md#invitations`).

/// The light border around the code, in modules, that scanners need.
pub const QUIET: usize = 4;

/// The squares of a QR code, row by row: true is dark.
pub struct Qr {
    pub width: usize,
    pub dark: Vec<bool>,
}

impl Qr {
    pub fn of(text: &str) -> Option<Qr> {
        let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
        let width = code.width();
        let dark = code
            .into_colors()
            .into_iter()
            .map(|c| c == qrcode::Color::Dark)
            .collect();
        Some(Qr { width, dark })
    }

    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.width + x]
    }

    /// The side of the whole picture, border included, in modules.
    pub fn side(&self) -> usize {
        self.width + 2 * QUIET
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws the code as a picture at `scale` pixels a module, and reads it
    /// back the way a camera would.
    fn read(qr: &Qr, scale: usize) -> String {
        let side = qr.side() * scale;
        let mut img = rqrr::PreparedImage::prepare_from_greyscale(side, side, |x, y| {
            let (mx, my) = (x / scale, y / scale);
            let inside =
                (QUIET..QUIET + qr.width).contains(&mx) && (QUIET..QUIET + qr.width).contains(&my);
            if inside && qr.is_dark(mx - QUIET, my - QUIET) {
                0
            } else {
                255
            }
        });
        let grids = img.detect_grids();
        assert_eq!(grids.len(), 1);
        grids[0].decode().unwrap().1
    }

    #[test]
    fn an_invitation_reads_back_whole() {
        let code = format!("cardinal:{}", "abcdefghijklmnopqrstuvwxyz234567".repeat(7));
        let qr = Qr::of(&code).unwrap();
        assert_eq!(read(&qr, 3), code);
        assert_eq!(qr.dark.len(), qr.width * qr.width);
    }
}
