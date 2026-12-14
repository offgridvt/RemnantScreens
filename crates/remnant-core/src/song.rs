//! Hymn and song text files.
//!
//! One file holds one hymn or song. The format is described in
//! `docs/FILE-FORMATS.md`. In short:
//!
//! ```text
//! Amazing Grace            <- title (first non-blank line)
//! Author: John Newton      <- optional credit lines, right after the title
//! Copyright: Public domain
//! CCLI: 22025
//!
//! Verse 1                  <- section heading
//! Amazing grace! how sweet the sound
//! ...
//!
//! Refrain                  <- another section, and so on
//! ...
//! ```
//!
//! Hymn files are named `NNN - Title.txt`, where `NNN` is the hymn number.
//! Each section becomes its own slide, in the order the file
//! lists them. Repeated refrains are written out in the file, so the file is
//! already in sung order.

use serde::{Deserialize, Serialize};

/// What kind of section a heading names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionKind {
    Verse,
    Refrain,
    Chorus,
    PreChorus,
    Bridge,
    Tag,
    Intro,
    Ending,
    Descant,
    Coda,
}

impl SectionKind {
    /// The word used for this kind in a file heading and on screen.
    pub fn label(self) -> &'static str {
        match self {
            SectionKind::Verse => "Verse",
            SectionKind::Refrain => "Refrain",
            SectionKind::Chorus => "Chorus",
            SectionKind::PreChorus => "Pre-Chorus",
            SectionKind::Bridge => "Bridge",
            SectionKind::Tag => "Tag",
            SectionKind::Intro => "Intro",
            SectionKind::Ending => "Ending",
            SectionKind::Descant => "Descant",
            SectionKind::Coda => "Coda",
        }
    }

    fn from_word(word: &str) -> Option<SectionKind> {
        let w = word.to_ascii_lowercase().replace([' ', '-'], "");
        Some(match w.as_str() {
            "verse" | "stanza" => SectionKind::Verse,
            "refrain" => SectionKind::Refrain,
            "chorus" => SectionKind::Chorus,
            "prechorus" => SectionKind::PreChorus,
            "bridge" => SectionKind::Bridge,
            "tag" => SectionKind::Tag,
            "intro" => SectionKind::Intro,
            "ending" => SectionKind::Ending,
            "descant" => SectionKind::Descant,
            "coda" => SectionKind::Coda,
            _ => return None,
        })
    }
}

/// One verse, refrain, chorus and so on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub kind: SectionKind,
    /// The number after the heading word, e.g. 2 for "Verse 2".
    pub number: Option<u32>,
    /// The heading as shown to the operator, e.g. "Verse 2" or "Refrain".
    pub label: String,
    /// The text lines, without trailing blank lines.
    pub lines: Vec<String>,
}

/// Optional credit details for the CCLI credit line.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongCredits {
    /// Words by. Read from an `Author:` or `Words:` line.
    pub author: Option<String>,
    /// Music by. Read from a `Music:` line.
    pub music: Option<String>,
    /// Read from a `Copyright:` line, e.g. "© 1990 Some Publisher".
    pub copyright: Option<String>,
    /// The CCLI song number. Read from a `CCLI:` (or `CCLI Song #:`) line.
    pub ccli_song_number: Option<String>,
}

impl SongCredits {
    pub fn is_empty(&self) -> bool {
        self.author.is_none()
            && self.music.is_none()
            && self.copyright.is_none()
            && self.ccli_song_number.is_none()
    }
}

/// A parsed hymn or song.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    /// The hymn number from the file name, if the file name has one.
    pub number: Option<u32>,
    /// The title from the first line of the file.
    pub title: String,
    pub credits: SongCredits,
    /// Sections in the order the file lists them (sung order).
    pub sections: Vec<Section>,
    /// Things that looked odd but did not stop the file loading.
    pub warnings: Vec<String>,
}

/// Why a song file could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SongError {
    #[error("the file is empty")]
    Empty,
    #[error("the file has a title but no verses")]
    NoSections,
    #[error("section \"{0}\" has a heading but no words")]
    EmptySection(String),
}

/// The hymn number and title taken from a file name like `024 - Every Star.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileName {
    pub number: Option<u32>,
    pub title: String,
}

/// Reads `NNN - Title.txt`. The number is optional so that "other songs"
/// (which have no hymn number) can use the same format.
pub fn parse_file_name(file_name: &str) -> FileName {
    let stem = file_name
        .strip_suffix(".txt")
        .or_else(|| file_name.strip_suffix(".TXT"))
        .unwrap_or(file_name)
        .trim();
    let digits: String = stem.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() {
        let rest = stem[digits.len()..].trim_start();
        if let Some(title) = rest.strip_prefix('-').or_else(|| rest.strip_prefix('–')) {
            if let Ok(number) = digits.parse::<u32>() {
                return FileName {
                    number: Some(number),
                    title: title.trim().to_string(),
                };
            }
        }
    }
    FileName {
        number: None,
        title: stem.to_string(),
    }
}

/// Turns raw file bytes into text. Files are usually UTF-8, but files saved
/// by older Windows tools are often Windows-1252, and some have a byte order
/// mark. All of these are accepted.
pub fn decode_text(bytes: &[u8]) -> String {
    let text = if let Some((encoding, _)) = encoding_rs::Encoding::for_bom(bytes) {
        encoding.decode_with_bom_removal(bytes).0.into_owned()
    } else if let Ok(s) = std::str::from_utf8(bytes) {
        s.to_string()
    } else {
        encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned()
    };
    // Most files have no carriage returns; those are kept as they are.
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text
    }
}

/// If `line` is a section heading like "Verse 2", "Refrain" or "Chorus:",
/// returns its kind and number.
pub fn parse_heading(line: &str) -> Option<(SectionKind, Option<u32>)> {
    let line = line.trim().trim_end_matches(':').trim();
    if line.is_empty() || line.len() > 20 {
        return None;
    }
    let (word, number) = match line.rfind(|c: char| !c.is_ascii_digit()) {
        Some(i) if i + 1 < line.len() => {
            let (w, n) = line.split_at(i + 1);
            (w.trim(), Some(n.parse::<u32>().ok()?))
        }
        _ => (line, None),
    };
    SectionKind::from_word(word).map(|kind| (kind, number))
}

/// Recognized credit lines right after the title. Returns the field name and value.
fn parse_credit_line(line: &str) -> Option<(&'static str, String)> {
    let (key, value) = line.split_once(':')?;
    let key = key.trim().to_ascii_lowercase().replace(['#', '.'], "");
    let key = key.split_whitespace().collect::<Vec<_>>().join(" ");
    let field = match key.as_str() {
        "author" | "authors" | "words" | "words by" | "text" | "lyrics" => "author",
        "music" | "music by" | "tune" | "composer" => "music",
        "copyright" | "©" => "copyright",
        "ccli" | "ccli song" | "ccli song number" | "ccli number" | "ccli no" => "ccli",
        _ => return None,
    };
    let mut value = value.trim().to_string();
    if field == "ccli" {
        value = value.trim_start_matches('#').trim().to_string();
    }
    Some((field, value))
}

fn normalize_for_compare(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Parses the text of one hymn or song file.
///
/// `file_name` is used for the hymn number and to check the title; pass
/// `None` when there is no file (e.g. text typed into the app).
pub fn parse_song(text: &str, file_name: Option<&str>) -> Result<Song, SongError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.lines().map(|l| l.trim_end()).peekable();
    let mut warnings = Vec::new();

    // Title: first non-blank line.
    let title = loop {
        match lines.next() {
            None => return Err(SongError::Empty),
            Some(l) if l.trim().is_empty() => continue,
            Some(l) => break l.trim().to_string(),
        }
    };

    // Optional credit lines directly after the title (blank lines allowed).
    let mut credits = SongCredits::default();
    while let Some(line) = lines.peek() {
        if line.trim().is_empty() {
            lines.next();
            continue;
        }
        match parse_credit_line(line) {
            Some((field, value)) => {
                let value = (!value.is_empty()).then_some(value);
                match field {
                    "author" => credits.author = value,
                    "music" => credits.music = value,
                    "copyright" => credits.copyright = value,
                    _ => credits.ccli_song_number = value,
                }
                lines.next();
            }
            None => break,
        }
    }

    // Sections.
    let mut sections: Vec<Section> = Vec::new();
    let mut current: Option<Section> = None;
    for line in lines {
        if let Some((kind, number)) = parse_heading(line) {
            if let Some(done) = current.take() {
                sections.push(done);
            }
            let label = match number {
                Some(n) => format!("{} {}", kind.label(), n),
                None => kind.label().to_string(),
            };
            current = Some(Section {
                kind,
                number,
                label,
                lines: Vec::new(),
            });
            continue;
        }
        match current.as_mut() {
            Some(section) => {
                if !(line.trim().is_empty() && section.lines.is_empty()) {
                    section.lines.push(line.trim().to_string());
                }
            }
            None if line.trim().is_empty() => {}
            None => {
                // Words before the first heading: treat them as verse 1 so
                // nothing is lost, and say so.
                warnings.push(
                    "words appear before the first heading; they were read as Verse 1".to_string(),
                );
                current = Some(Section {
                    kind: SectionKind::Verse,
                    number: Some(1),
                    label: "Verse 1".to_string(),
                    lines: vec![line.trim().to_string()],
                });
            }
        }
    }
    if let Some(done) = current.take() {
        sections.push(done);
    }

    for section in &mut sections {
        while section.lines.last().is_some_and(|l| l.is_empty()) {
            section.lines.pop();
        }
        if section.lines.is_empty() {
            return Err(SongError::EmptySection(section.label.clone()));
        }
    }
    if sections.is_empty() {
        return Err(SongError::NoSections);
    }

    let mut number = None;
    if let Some(name) = file_name {
        let parsed = parse_file_name(name);
        number = parsed.number;
        if !parsed.title.is_empty()
            && normalize_for_compare(&parsed.title) != normalize_for_compare(&title)
        {
            warnings.push(format!(
                "the title in the file (\"{title}\") is different from the file name (\"{}\")",
                parsed.title
            ));
        }
    }

    Ok(Song {
        number,
        title,
        credits,
        sections,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // A made-up hymn, written for these tests.
    const SAMPLE: &str = "Morning Light Is Breaking\n\nVerse 1\nMorning light is breaking,\nAll the hills awaking.\n\nRefrain\nSing, O sing!\nPraise the King!\n\nVerse 2\nEvening shadows falling,\nStill His voice is calling.\n\nRefrain\nSing, O sing!\nPraise the King!\n";

    #[test]
    fn reads_title_sections_and_order() {
        let song = parse_song(SAMPLE, Some("901 - Morning Light Is Breaking.txt")).unwrap();
        assert_eq!(song.number, Some(901));
        assert_eq!(song.title, "Morning Light Is Breaking");
        let labels: Vec<_> = song.sections.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["Verse 1", "Refrain", "Verse 2", "Refrain"]);
        assert_eq!(
            song.sections[1].lines,
            ["Sing, O sing!", "Praise the King!"]
        );
        assert!(song.credits.is_empty());
        assert!(song.warnings.is_empty(), "{:?}", song.warnings);
    }

    #[test]
    fn reads_hymn_without_refrain() {
        let text = "Quiet Hymn\n\nVerse 1\nLine one\n\nVerse 2\nLine two\n";
        let song = parse_song(text, Some("12 - Quiet Hymn.txt")).unwrap();
        assert_eq!(song.sections.len(), 2);
        assert!(song.sections.iter().all(|s| s.kind == SectionKind::Verse));
    }

    #[test]
    fn reads_optional_credit_lines() {
        let text = "A New Song\nAuthor: Jane Example\nMusic: John Example\nCopyright: © 2001 Example Music\nCCLI Song #: 1234567\n\nVerse 1\nWords\n";
        let song = parse_song(text, None).unwrap();
        assert_eq!(song.credits.author.as_deref(), Some("Jane Example"));
        assert_eq!(song.credits.music.as_deref(), Some("John Example"));
        assert_eq!(
            song.credits.copyright.as_deref(),
            Some("© 2001 Example Music")
        );
        assert_eq!(song.credits.ccli_song_number.as_deref(), Some("1234567"));
    }

    #[test]
    fn credit_line_keys_are_flexible() {
        let text = "T\nwords: A\nCCLI: #42\n\nVerse 1\nx\n";
        let song = parse_song(text, None).unwrap();
        assert_eq!(song.credits.author.as_deref(), Some("A"));
        assert_eq!(song.credits.ccli_song_number.as_deref(), Some("42"));
    }

    #[test]
    fn headings_are_recognized_loosely() {
        assert_eq!(
            parse_heading("Verse 3"),
            Some((SectionKind::Verse, Some(3)))
        );
        assert_eq!(
            parse_heading("verse 3:"),
            Some((SectionKind::Verse, Some(3)))
        );
        assert_eq!(parse_heading("REFRAIN"), Some((SectionKind::Refrain, None)));
        assert_eq!(
            parse_heading("Chorus 2"),
            Some((SectionKind::Chorus, Some(2)))
        );
        assert_eq!(
            parse_heading("Pre-Chorus"),
            Some((SectionKind::PreChorus, None))
        );
        assert_eq!(parse_heading("Bridge"), Some((SectionKind::Bridge, None)));
        assert_eq!(
            parse_heading("Stanza 2"),
            Some((SectionKind::Verse, Some(2)))
        );
        assert_eq!(parse_heading("Verse one of the hymn"), None);
        assert_eq!(parse_heading("Sing, O sing!"), None);
        assert_eq!(parse_heading(""), None);
    }

    #[test]
    fn words_before_first_heading_become_verse_1() {
        let song = parse_song("T\n\nfirst words\n\nRefrain\nmore\n", None).unwrap();
        assert_eq!(song.sections[0].label, "Verse 1");
        assert_eq!(song.warnings.len(), 1);
    }

    #[test]
    fn handles_windows_line_endings_and_bom() {
        let text = "\u{feff}T\r\n\r\nVerse 1\r\nA\r\n";
        let song = parse_song(&decode_text(text.as_bytes()), None).unwrap();
        assert_eq!(song.title, "T");
        assert_eq!(song.sections[0].lines, ["A"]);
    }

    #[test]
    fn decodes_windows_1252() {
        // "Café" with é as Windows-1252 byte 0xE9, and a curly apostrophe 0x92.
        let bytes = b"Caf\xe9 Hymn\n\nVerse 1\nIt\x92s here\n";
        let text = decode_text(bytes);
        assert!(text.starts_with("Café Hymn"));
        assert!(text.contains("It’s here"));
    }

    #[test]
    fn warns_when_title_differs_from_file_name() {
        let song = parse_song("Other Title\n\nVerse 1\nx\n", Some("5 - Some Title.txt")).unwrap();
        assert_eq!(song.warnings.len(), 1);
        // Case and punctuation differences are fine.
        let song = parse_song(
            "Holy, Holy, Holy!\n\nVerse 1\nx\n",
            Some("73 - Holy Holy Holy.txt"),
        )
        .unwrap();
        assert!(song.warnings.is_empty());
    }

    #[test]
    fn rejects_bad_files() {
        assert_eq!(parse_song("", None), Err(SongError::Empty));
        assert_eq!(parse_song("\n\n  \n", None), Err(SongError::Empty));
        assert_eq!(parse_song("Title only\n", None), Err(SongError::NoSections));
        assert_eq!(
            parse_song("T\n\nVerse 1\n\nVerse 2\nx\n", None),
            Err(SongError::EmptySection("Verse 1".into()))
        );
    }

    #[test]
    fn file_names() {
        assert_eq!(
            parse_file_name("024 - Every Star.txt"),
            FileName {
                number: Some(24),
                title: "Every Star".into()
            }
        );
        assert_eq!(
            parse_file_name("7-Short.txt"),
            FileName {
                number: Some(7),
                title: "Short".into()
            }
        );
        assert_eq!(
            parse_file_name("Special Music.txt"),
            FileName {
                number: None,
                title: "Special Music".into()
            }
        );
        assert_eq!(
            parse_file_name("2024 Anniversary Song.txt"),
            FileName {
                number: None,
                title: "2024 Anniversary Song".into()
            }
        );
    }
}
