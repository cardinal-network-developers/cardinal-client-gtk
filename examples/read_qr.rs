//! Reads the QR codes in a picture, as a phone's camera would, for the
//! scripts that check the window: `convert shot.png pgm:- | read_qr`.
//! Prints what each code holds, one to a line.

use std::io::Read;

fn main() {
    let mut pgm = Vec::new();
    std::io::stdin().read_to_end(&mut pgm).unwrap();
    let (w, h, pixels) = grey(&pgm).expect("a binary PGM picture");
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| pixels[y * w + x]);
    for grid in img.detect_grids() {
        if let Ok((_, text)) = grid.decode() {
            println!("{text}");
        }
    }
}

/// The width, height and pixels of an 8-bit binary PGM.
fn grey(pgm: &[u8]) -> Option<(usize, usize, &[u8])> {
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while pgm.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        if pgm[at] == b'#' {
            while pgm.get(at)? != &b'\n' {
                at += 1;
            }
            continue;
        }
        let start = at;
        while !pgm.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        fields.push(std::str::from_utf8(&pgm[start..at]).ok()?);
    }
    if fields[0] != "P5" || fields[3] != "255" {
        return None;
    }
    let (w, h) = (fields[1].parse().ok()?, fields[2].parse().ok()?);
    let pixels = pgm.get(at + 1..at + 1 + w * h)?;
    Some((w, h, pixels))
}
