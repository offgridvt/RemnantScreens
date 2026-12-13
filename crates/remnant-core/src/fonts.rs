//! The church's own fonts: font files kept in the library's
//! `settings/fonts` folder. Only these (and the standard and serif fonts)
//! show in the app's font lists, so both computers offer the same fonts and
//! a slide never asks for a font one of them doesn't have.

use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::look::is_font;

/// Where the library keeps its fonts, relative to the library.
pub const FONTS_FOLDER: &str = "settings/fonts";

/// One font in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFont {
    /// Relative to the library, e.g. `settings/fonts/Lora-Bold.ttf`.
    pub path: String,
    /// The name to show: the font's own full name (e.g. "Lora Bold"), or
    /// the file name without its extension when the file doesn't say.
    pub name: String,
}

/// The fonts in the library, sorted by name. A missing folder has none.
pub fn list_fonts(library_root: &Path) -> Vec<LibraryFont> {
    let Ok(entries) = fs::read_dir(library_root.join(FONTS_FOLDER)) else {
        return Vec::new();
    };
    let mut fonts: Vec<LibraryFont> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_font(p))
        .map(|p| {
            let file = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let name = fs::read(&p)
                .ok()
                .and_then(|bytes| font_name(&bytes))
                .unwrap_or_else(|| name_from_file(&file));
            LibraryFont {
                path: format!("{FONTS_FOLDER}/{file}"),
                name,
            }
        })
        .collect();
    fonts.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.path.cmp(&b.path))
    });
    fonts
}

/// "OpenSans-SemiBold.ttf" → "OpenSans SemiBold".
fn name_from_file(file: &str) -> String {
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    stem.replace(['-', '_'], " ").trim().to_string()
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_be_bytes([*b.get(at)?, *b.get(at + 1)?]) as usize)
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_be_bytes([
        *b.get(at)?,
        *b.get(at + 1)?,
        *b.get(at + 2)?,
        *b.get(at + 3)?,
    ]) as usize)
}

/// The full name (or else the family name) from a TrueType or OpenType
/// font's `name` table. `None` for anything else (WOFF files are packed, so
/// they fall back to the file name).
pub fn font_name(bytes: &[u8]) -> Option<String> {
    let version = u32_at(bytes, 0)?;
    // 0x00010000 TrueType, "OTTO" OpenType with CFF, "true" old Apple fonts.
    if !matches!(version, 0x0001_0000 | 0x4F54_544F | 0x7472_7565) {
        return None;
    }
    let tables = u16_at(bytes, 4)?;
    let name_table = (0..tables).find_map(|i| {
        let record = 12 + i * 16;
        (bytes.get(record..record + 4)? == b"name").then(|| u32_at(bytes, record + 8))?
    })?;
    let count = u16_at(bytes, name_table + 2)?;
    let strings = name_table + u16_at(bytes, name_table + 4)?;
    // Best first: Windows English full name, any Windows full name, Mac full
    // name, then the same for the family name.
    let mut best: Option<(u32, String)> = None;
    for i in 0..count {
        let r = name_table + 6 + i * 12;
        let (platform, language, id) = (
            u16_at(bytes, r)?,
            u16_at(bytes, r + 4)?,
            u16_at(bytes, r + 6)?,
        );
        let (length, offset) = (u16_at(bytes, r + 8)?, u16_at(bytes, r + 10)?);
        let rank_id = match id {
            4 => 0,
            1 => 3,
            _ => continue,
        };
        let rank_platform = match (platform, language) {
            (3, 0x409) => 0,
            (3, _) => 1,
            (1, 0) => 2,
            _ => continue,
        };
        let rank = rank_id + rank_platform;
        if best.as_ref().is_some_and(|(r, _)| *r <= rank) {
            continue;
        }
        let Some(raw) = bytes.get(strings + offset..strings + offset + length) else {
            continue;
        };
        let text = if platform == 3 {
            let units: Vec<u16> = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes(*c))
                .collect();
            String::from_utf16_lossy(&units)
        } else {
            raw.iter()
                .map(|&c| if c.is_ascii() { c as char } else { '?' })
                .collect()
        };
        let text = text.trim().to_string();
        if !text.is_empty() && !text.chars().any(char::is_control) {
            best = Some((rank, text));
        }
    }
    best.map(|(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal TrueType file with only a `name` table.
    fn fake_font(names: &[(u16, u16, u16, &str)]) -> Vec<u8> {
        let mut strings = Vec::new();
        let mut records = Vec::new();
        for &(platform, language, id, text) in names {
            let raw: Vec<u8> = if platform == 3 {
                text.encode_utf16().flat_map(|u| u.to_be_bytes()).collect()
            } else {
                text.bytes().collect()
            };
            for v in [
                platform,
                if platform == 3 { 1 } else { 0 },
                language,
                id,
                raw.len() as u16,
                strings.len() as u16,
            ] {
                records.extend(v.to_be_bytes());
            }
            strings.extend(raw);
        }
        let mut name = Vec::new();
        for v in [0u16, names.len() as u16, (6 + records.len()) as u16] {
            name.extend(v.to_be_bytes());
        }
        name.extend(records);
        name.extend(strings);
        let mut font = Vec::new();
        font.extend(0x0001_0000u32.to_be_bytes());
        font.extend([0, 1, 0, 16, 0, 0, 0, 0]);
        font.extend(b"name");
        font.extend(0u32.to_be_bytes());
        font.extend(28u32.to_be_bytes());
        font.extend((name.len() as u32).to_be_bytes());
        font.extend(name);
        font
    }

    #[test]
    fn the_font_says_its_own_name() {
        let font = fake_font(&[
            (1, 0, 1, "Lora"),
            (3, 0x409, 1, "Lora"),
            (3, 0x409, 4, "Lora Bold"),
        ]);
        assert_eq!(font_name(&font).as_deref(), Some("Lora Bold"));
        let font = fake_font(&[(1, 0, 1, "Mac Family")]);
        assert_eq!(font_name(&font).as_deref(), Some("Mac Family"));
        assert_eq!(font_name(b"wOFF\0\0\0\0"), None);
        assert_eq!(font_name(b""), None);
        // Cut short: no panic, no name.
        let font = fake_font(&[(3, 0x409, 4, "Lora Bold")]);
        assert_eq!(font_name(&font[..font.len() - 4]), None);
    }

    #[test]
    fn fonts_are_listed_from_the_library_by_name() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(list_fonts(tmp.path()).is_empty());
        let dir = tmp.path().join(FONTS_FOLDER);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("zz.ttf"),
            fake_font(&[(3, 0x409, 4, "Alpha Serif")]),
        )
        .unwrap();
        fs::write(dir.join("Open_Sans-Bold.woff2"), b"wOF2").unwrap();
        fs::write(dir.join("notes.txt"), b"not a font").unwrap();
        let fonts = list_fonts(tmp.path());
        assert_eq!(
            fonts,
            [
                LibraryFont {
                    path: "settings/fonts/zz.ttf".into(),
                    name: "Alpha Serif".into()
                },
                LibraryFont {
                    path: "settings/fonts/Open_Sans-Bold.woff2".into(),
                    name: "Open Sans Bold".into()
                },
            ]
        );
    }
}
