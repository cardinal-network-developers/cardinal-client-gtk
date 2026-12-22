//! An invitation as a QR code, for a phone to scan, and one read off this
//! computer's camera. The code holds the invitation's text exactly
//! (`contact.md#invitations`).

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

/// The text of a QR code in a picture, RGB, its rows `stride` bytes apart;
/// nothing where there is none, or it cannot be made out.
pub fn read(data: &[u8], width: usize, height: usize, stride: usize) -> Option<String> {
    let light = |x: usize, y: usize| {
        let at = y * stride + 3 * x;
        let sum: u32 = data
            .get(at..at + 3)
            .map_or(0, |p| p.iter().map(|b| u32::from(*b)).sum());
        (sum / 3) as u8
    };
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(width, height, light);
    img.detect_grids()
        .into_iter()
        .find_map(|g| g.decode().ok())
        .map(|(_, text)| text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A code in a camera's picture, larger than it and with rows longer
    /// than they are wide; and a picture with none.
    #[test]
    fn a_code_is_read_off_a_cameras_picture() {
        let code = format!("cardinal:{}", "abcdefghijklmnopqrstuvwxyz234567".repeat(5));
        let qr = Qr::of(&code).unwrap();
        let (scale, side) = (4, qr.side() * 4);
        let (w, h, stride) = (side + 60, side + 40, (side + 60) * 3 + 8);
        let mut data = vec![200u8; stride * h];
        for y in 0..side {
            for x in 0..side {
                let (mx, my) = (x / scale, y / scale);
                let inside = (QUIET..QUIET + qr.width).contains(&mx)
                    && (QUIET..QUIET + qr.width).contains(&my);
                let dark = inside && qr.is_dark(mx - QUIET, my - QUIET);
                let at = (y + 20) * stride + 3 * (x + 30);
                data[at..at + 3].fill(if dark { 20 } else { 235 });
            }
        }
        assert_eq!(super::read(&data, w, h, stride).as_deref(), Some(&*code));
        assert_eq!(super::read(&vec![128; stride * h], w, h, stride), None);
    }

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
