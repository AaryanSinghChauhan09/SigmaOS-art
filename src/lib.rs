//! SigmaOS-art — image asset identification and basic analysis.
//!
//! Magic-byte sniffing for PNG/JPEG/GIF/WebP/SVG/ICO/PPM/AVIF,
//! plus PPM pixel access for palette/statistics. Inspired by
//! `file` magic rules and netpbm conventions.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
    Webp,
    Svg,
    Ico,
    Ppm,
    Avif,
    Bmp,
    Tiff,
    Unknown,
}

impl Format {
    pub fn name(self) -> &'static str {
        match self {
            Format::Png => "PNG",
            Format::Jpeg => "JPEG",
            Format::Gif => "GIF",
            Format::Webp => "WebP",
            Format::Svg => "SVG",
            Format::Ico => "ICO",
            Format::Ppm => "PPM",
            Format::Avif => "AVIF",
            Format::Bmp => "BMP",
            Format::Tiff => "TIFF",
            Format::Unknown => "unknown",
        }
    }
    pub fn is_vector(self) -> bool {
        matches!(self, Format::Svg)
    }
}

/// Sniff format from magic bytes (first 16).
pub fn sniff(head: &[u8]) -> Format {
    if head.len() < 4 {
        return Format::Unknown;
    }
    match &head[..4.min(head.len())] {
        [0x89, b'P', b'N', b'G'] => Format::Png,
        [0xFF, 0xD8, 0xFF, _] => Format::Jpeg,
        [b'G', b'I', b'F', b'8'] => Format::Gif,
        [b'R', b'I', b'F', b'F'] if head.len() > 11 && &head[8..12] == b"WEBP" => Format::Webp,
        [b'%', b'P', b'P', b'M'] | [b'P', b'6', b' ', _] | [b'P', b'3', b' ', _] => Format::Ppm,
        [0x00, 0x00, 0x01, 0x00] => Format::Ico,
        [b'B', b'M', _, _] => Format::Bmp,
        [b'I', b'I', 0x2A, 0x00] | [b'M', b'M', 0x00, 0x2A] => Format::Tiff,
        [b'f', b't', b'y', b'p'] if head.len() > 11 => {
            // ISOBMFF: check brand at offset 8
            if &head[8..12] == b"avif" || &head[8..12] == b"avis" {
                Format::Avif
            } else {
                Format::Unknown
            }
        }
        _ => {
            // SVG: text starting with <svg or <?xml ... <svg
            if head.starts_with(b"<svg") || head.starts_with(b"<?xml") {
                Format::Svg
            } else {
                Format::Unknown
            }
        }
    }
}

/// Identify file by path.
pub fn identify(path: &Path) -> Format {
    let Ok(mut f) = std::fs::File::open(path) else {
        return Format::Unknown;
    };
    use std::io::Read;
    let mut buf = [0u8; 16];
    let n = f.read(&mut buf).unwrap_or(0);
    sniff(&buf[..n])
}

/// Minimal binary PPM (P6) parser → pixels.
pub struct Ppm {
    pub w: u32,
    pub h: u32,
    pub maxval: u32,
    pub data: Vec<u8>,
}

pub fn parse_ppm(bytes: &[u8]) -> Option<Ppm> {
    // tokenize header skipping comments
    let mut toks = Vec::new();
    let mut i = 0;
    while toks.len() < 4 && i < bytes.len() {
        let c = bytes[i];
        if c == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let s = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        toks.push(&bytes[s..i]);
    }
    if toks.len() < 4 || toks[0] != b"P6" {
        return None;
    }
    let w: u32 = std::str::from_utf8(toks[1]).ok()?.parse().ok()?;
    let h: u32 = std::str::from_utf8(toks[2]).ok()?.parse().ok()?;
    let maxval: u32 = std::str::from_utf8(toks[3]).ok()?.parse().ok()?;
    i += 1; // single whitespace after maxval
    let need = (w * h * 3) as usize;
    if maxval > 255 || bytes.len() - i < need {
        return None;
    }
    Some(Ppm {
        w,
        h,
        maxval,
        data: bytes[i..i + need].to_vec(),
    })
}

/// Dominant color estimate: average RGB.
pub fn avg_color(p: &Ppm) -> (u32, u32, u32) {
    let (mut r, mut g, mut b) = (0u64, 0u64, 0u64);
    let n = (p.w * p.h) as u64;
    for px in p.data.chunks(3) {
        r += px[0] as u64;
        g += px[1] as u64;
        b += px[2] as u64;
    }
    ((r / n) as u32, (g / n) as u32, (b / n) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs() {
        assert_eq!(sniff(&[0x89, b'P', b'N', b'G', 0, 0, 0, 0]), Format::Png);
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Format::Jpeg);
        assert_eq!(sniff(b"GIF89a"), Format::Gif);
        assert_eq!(sniff(b"BMxx"), Format::Bmp);
        assert_eq!(sniff(b"<svg x"), Format::Svg);
        assert_eq!(sniff(&[1, 2, 3, 4]), Format::Unknown);
    }

    #[test]
    fn ppm_parse() {
        let mut d = b"P6\n2 2\n255\n".to_vec();
        d.extend_from_slice(&[255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255]);
        let p = parse_ppm(&d).unwrap();
        assert_eq!((p.w, p.h), (2, 2));
        assert_eq!(avg_color(&p), (127, 127, 127));
    }
}
