//! The width and height of a picture file, read from its first bytes, so a
//! picture can be given a box of its own shape (for example beside an
//! announcement's words). Knows PNG, JPEG (turned as its EXIF says, as the
//! browser shows it), GIF and WebP. Anything else, or a file it can't read,
//! is `None`, and the caller picks a shape.

use std::io::Read;
use std::path::Path;

/// How much of the file is read: enough for the headers and the EXIF block
/// of a phone photo.
const READ_AT_MOST: u64 = 256 * 1024;

/// The picture's width and height in pixels, as it is shown.
pub fn picture_size(path: &Path) -> Option<(u32, u32)> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(READ_AT_MOST)
        .read_to_end(&mut bytes)
        .ok()?;
    size_of_bytes(&bytes)
}

/// [`picture_size`] for bytes already read.
pub fn size_of_bytes(b: &[u8]) -> Option<(u32, u32)> {
    let size = if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        png(b)
    } else if b.starts_with(&[0xff, 0xd8]) {
        jpeg(b)
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        Some((le16(b, 6)? as u32, le16(b, 8)? as u32))
    } else if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        webp(b)
    } else {
        None
    };
    size.filter(|(w, h)| *w > 0 && *h > 0)
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn le16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn le24(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at + 3)?;
    Some(s[0] as u32 | (s[1] as u32) << 8 | (s[2] as u32) << 16)
}

fn png(b: &[u8]) -> Option<(u32, u32)> {
    (b.get(12..16)? == b"IHDR").then_some(())?;
    Some((be32(b, 16)?, be32(b, 20)?))
}

fn webp(b: &[u8]) -> Option<(u32, u32)> {
    match b.get(12..16)? {
        b"VP8 " => Some((
            (le16(b, 26)? & 0x3fff) as u32,
            (le16(b, 28)? & 0x3fff) as u32,
        )),
        b"VP8L" => {
            let bits = u32::from_le_bytes(b.get(21..25)?.try_into().ok()?);
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8X" => Some((le24(b, 24)? + 1, le24(b, 27)? + 1)),
        _ => None,
    }
}

fn jpeg(b: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    let mut turned = false;
    while at + 4 <= b.len() {
        if b[at] != 0xff {
            return None;
        }
        let marker = b[at + 1];
        if marker == 0xff {
            at += 1;
            continue;
        }
        let len = be16(b, at + 2)? as usize;
        let body = b.get(at + 4..(at + 2 + len).min(b.len()))?;
        match marker {
            0xe1 if body.starts_with(b"Exif\0\0") => {
                turned = matches!(exif_orientation(&body[6..]), Some(5..=8));
            }
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                let (h, w) = (be16(body, 1)? as u32, be16(body, 3)? as u32);
                return Some(if turned { (h, w) } else { (w, h) });
            }
            0xd9 | 0xda => return None,
            _ => {}
        }
        at += 2 + len;
    }
    None
}

/// The orientation tag (1 to 8) in an EXIF block's first directory.
fn exif_orientation(t: &[u8]) -> Option<u16> {
    let little = match t.get(0..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let u16_at = |at: usize| -> Option<u16> {
        let s: [u8; 2] = t.get(at..at + 2)?.try_into().ok()?;
        Some(if little {
            u16::from_le_bytes(s)
        } else {
            u16::from_be_bytes(s)
        })
    };
    let u32_at = |at: usize| -> Option<u32> {
        let s: [u8; 4] = t.get(at..at + 4)?.try_into().ok()?;
        Some(if little {
            u32::from_le_bytes(s)
        } else {
            u32::from_be_bytes(s)
        })
    };
    let ifd = u32_at(4)? as usize;
    let count = u16_at(ifd)? as usize;
    (0..count.min(64)).find_map(|i| {
        let entry = ifd + 2 + i * 12;
        (u16_at(entry)? == 0x0112).then(|| u16_at(entry + 8))?
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_gif_and_webp_sizes() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&640u32.to_be_bytes());
        png.extend_from_slice(&480u32.to_be_bytes());
        assert_eq!(size_of_bytes(&png), Some((640, 480)));

        let mut gif = b"GIF89a".to_vec();
        gif.extend_from_slice(&300u16.to_le_bytes());
        gif.extend_from_slice(&200u16.to_le_bytes());
        assert_eq!(size_of_bytes(&gif), Some((300, 200)));

        let mut webp = b"RIFF\0\0\0\0WEBPVP8X".to_vec();
        webp.extend_from_slice(&[0; 8]);
        webp.extend_from_slice(&[0x7f, 0x07, 0]); // 1920 - 1
        webp.extend_from_slice(&[0x37, 0x04, 0]); // 1080 - 1
        assert_eq!(size_of_bytes(&webp), Some((1920, 1080)));

        assert_eq!(size_of_bytes(b"not a picture"), None);
    }

    fn jpeg_with(orientation: Option<u16>) -> Vec<u8> {
        let mut j = vec![0xff, 0xd8];
        if let Some(o) = orientation {
            // Exif, big-endian TIFF, one directory entry: orientation.
            let mut tiff = b"MM\0\x2a\0\0\0\x08\0\x01".to_vec();
            tiff.extend_from_slice(&[0x01, 0x12, 0, 3, 0, 0, 0, 1]);
            tiff.extend_from_slice(&o.to_be_bytes());
            tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
            let mut body = b"Exif\0\0".to_vec();
            body.extend_from_slice(&tiff);
            j.extend_from_slice(&[0xff, 0xe1]);
            j.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
            j.extend_from_slice(&body);
        }
        // SOF0: length 17, precision 8, height 3000, width 4000.
        j.extend_from_slice(&[0xff, 0xc0, 0, 17, 8]);
        j.extend_from_slice(&3000u16.to_be_bytes());
        j.extend_from_slice(&4000u16.to_be_bytes());
        j.extend_from_slice(&[0; 10]);
        j
    }

    #[test]
    fn a_jpeg_is_turned_as_its_exif_says() {
        assert_eq!(size_of_bytes(&jpeg_with(None)), Some((4000, 3000)));
        assert_eq!(size_of_bytes(&jpeg_with(Some(1))), Some((4000, 3000)));
        assert_eq!(size_of_bytes(&jpeg_with(Some(6))), Some((3000, 4000)));
    }

    #[test]
    fn a_missing_file_has_no_size() {
        assert_eq!(picture_size(Path::new("/no/such/picture.png")), None);
    }
}
