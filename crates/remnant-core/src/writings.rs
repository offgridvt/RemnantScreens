//! Readings: passages from books (the Readings tab).
//!
//! The operator pastes a passage, and it is kept in the library's `writings/` folder as one
//! `.rsegw` file (JSON; see `docs/FILE-FORMATS.md`). Each paragraph keeps
//! its own book, page and paragraph number, so every slide can show where
//! it is from: "Acts of the Apostles, page 2, paragraph 3".
//!
//! Pasted text may end each paragraph with its reference code, such as `{AA 9.1}`: book code, page and paragraph. Those codes are
//! read and taken off, and the code is turned into the book's name. Text
//! without codes is numbered from the page and paragraph the operator gives.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::fit::{self, TextBox};
use crate::library::{read_json, safe_file_name, write_json, LibraryError};
use crate::output::{OutputContent, SlideLine};
use crate::schedule::unused_path;
use crate::slides::{Presentation, Slide, BIBLE_PREFERRED_SIZE};

pub const FOLDER: &str = "writings";
pub const EXTENSION: &str = "rsegw";
const FORMAT: &str = "remnantscreens-writing";
const FORMAT_VERSION: u32 = 1;
/// Longer pastes are refused; a whole chapter is far less.
const MAX_CHARS: usize = 200_000;

/// One passage: paragraphs, each with where it is from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Writing {
    #[serde(default = "format_name")]
    pub format: String,
    #[serde(default = "format_version")]
    pub format_version: u32,
    #[serde(default)]
    pub paragraphs: Vec<WritingParagraph>,
}

fn format_name() -> String {
    FORMAT.to_string()
}

fn format_version() -> u32 {
    FORMAT_VERSION
}

/// One paragraph and where it is in the book. A page or paragraph of 0 is
/// left out of the reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingParagraph {
    pub book: String,
    #[serde(default)]
    pub page: u32,
    #[serde(default)]
    pub paragraph: u32,
    pub text: String,
}

/// A passage in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingSummary {
    pub file: String,
    pub title: String,
    pub paragraphs: usize,
    /// The first words, to tell passages apart.
    pub start: String,
}

#[derive(Debug, thiserror::Error)]
pub enum WritingError {
    #[error("Paste the passage first.")]
    Empty,
    #[error("The passage is too long. Paste a chapter or less at a time.")]
    TooLong,
    #[error("Each paragraph needs the book it is from.")]
    NoBook,
    #[error("\"{0}\" is not a readings file.")]
    NotAWritingFile(String),
    #[error("The passage \"{0}\" is no longer in the library.")]
    Missing(String),
    #[error(transparent)]
    Library(#[from] LibraryError),
}

/// "Acts of the Apostles, page 2, paragraph 3".
pub fn reference(book: &str, page: u32, paragraph: u32) -> String {
    let mut r = book.trim().to_string();
    if page > 0 {
        r.push_str(&format!(", page {page}"));
        if paragraph > 0 {
            r.push_str(&format!(", paragraph {paragraph}"));
        }
    }
    r
}

impl WritingParagraph {
    pub fn reference(&self) -> String {
        reference(&self.book, self.page, self.paragraph)
    }
}

impl Writing {
    /// The passage's name: its first reference, widened to cover the rest
    /// when they are in the same book ("…, page 2, paragraphs 3–5" or
    /// "…, pages 2–4").
    pub fn title(&self) -> String {
        let (Some(first), Some(last)) = (self.paragraphs.first(), self.paragraphs.last()) else {
            return "Empty passage".to_string();
        };
        if self.paragraphs.len() == 1 || first.book != last.book || first.page == 0 {
            return first.reference();
        }
        let book = first.book.trim();
        if first.page == last.page {
            if first.paragraph > 0 && last.paragraph > first.paragraph {
                return format!(
                    "{book}, page {}, paragraphs {}–{}",
                    first.page, first.paragraph, last.paragraph
                );
            }
            return format!("{book}, page {}", first.page);
        }
        if last.page > first.page {
            return format!("{book}, pages {}–{}", first.page, last.page);
        }
        first.reference()
    }

    /// Checks a passage before it is saved, and tidies its words.
    pub fn cleaned(mut self) -> Result<Writing, WritingError> {
        self.format = format_name();
        self.format_version = FORMAT_VERSION;
        for p in &mut self.paragraphs {
            p.text = tidy(&p.text);
            p.book = p.book.trim().to_string();
        }
        self.paragraphs.retain(|p| !p.text.is_empty());
        if self.paragraphs.is_empty() {
            return Err(WritingError::Empty);
        }
        if self.paragraphs.iter().map(|p| p.text.len()).sum::<usize>() > MAX_CHARS {
            return Err(WritingError::TooLong);
        }
        if self.paragraphs.iter().any(|p| p.book.is_empty()) {
            return Err(WritingError::NoBook);
        }
        Ok(self)
    }

    pub fn load(path: &Path) -> Result<Writing, WritingError> {
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        read_json(path)?.ok_or(WritingError::Missing(file))
    }
}

/// One space between words, and no spaces at the ends.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Book codes the app knows, with each book's name as shown on the
/// slides (a leading "The" left off, to keep references short).
const BOOKS: &[(&str, &str)] = &[
    ("AA", "Acts of the Apostles"),
    ("AG", "God's Amazing Grace"),
    ("AH", "Adventist Home"),
    ("CC", "Conflict and Courage"),
    ("CCh", "Counsels for the Church"),
    ("CD", "Counsels on Diet and Foods"),
    ("CE", "Christian Education"),
    ("CG", "Child Guidance"),
    ("CH", "Counsels on Health"),
    ("ChS", "Christian Service"),
    ("COL", "Christ's Object Lessons"),
    ("CS", "Counsels on Stewardship"),
    ("CT", "Counsels to Parents, Teachers, and Students"),
    ("CTr", "Christ Triumphant"),
    ("CW", "Counsels to Writers and Editors"),
    ("DA", "Desire of Ages"),
    ("DG", "Daughters of God"),
    ("Ed", "Education"),
    ("Ev", "Evangelism"),
    ("EW", "Early Writings"),
    ("FE", "Fundamentals of Christian Education"),
    ("FLB", "Faith I Live By"),
    ("GC", "Great Controversy"),
    ("GW", "Gospel Workers"),
    ("HP", "In Heavenly Places"),
    ("LDE", "Last Day Events"),
    ("LHU", "Lift Him Up"),
    ("LS", "Life Sketches of Ellen G. White"),
    ("Mar", "Maranatha"),
    ("MB", "Thoughts From the Mount of Blessing"),
    ("MH", "Ministry of Healing"),
    ("ML", "My Life Today"),
    ("MM", "Medical Ministry"),
    ("MYP", "Messages to Young People"),
    ("OHC", "Our High Calling"),
    ("PK", "Prophets and Kings"),
    ("PP", "Patriarchs and Prophets"),
    ("RC", "Reflecting Christ"),
    ("SC", "Steps to Christ"),
    ("SD", "Sons and Daughters of God"),
    ("SL", "Sanctified Life"),
    ("SR", "Story of Redemption"),
    ("TDG", "This Day With God"),
    ("Te", "Temperance"),
    ("TM", "Testimonies to Ministers and Gospel Workers"),
    ("TMK", "That I May Know Him"),
    ("UL", "Upward Look"),
    ("WM", "Welfare Ministry"),
    ("1SM", "Selected Messages, book 1"),
    ("2SM", "Selected Messages, book 2"),
    ("3SM", "Selected Messages, book 3"),
    ("1T", "Testimonies for the Church, volume 1"),
    ("2T", "Testimonies for the Church, volume 2"),
    ("3T", "Testimonies for the Church, volume 3"),
    ("4T", "Testimonies for the Church, volume 4"),
    ("5T", "Testimonies for the Church, volume 5"),
    ("6T", "Testimonies for the Church, volume 6"),
    ("7T", "Testimonies for the Church, volume 7"),
    ("8T", "Testimonies for the Church, volume 8"),
    ("9T", "Testimonies for the Church, volume 9"),
];

/// The books the app knows, by name, for the book list in the studio.
pub fn book_names() -> Vec<&'static str> {
    let mut names: Vec<&str> = BOOKS.iter().map(|(_, n)| *n).collect();
    names.sort_unstable();
    names
}

/// The book's name for a known book code ("AA"), or the code itself.
pub fn book_for_code(code: &str) -> String {
    BOOKS
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| code.to_string())
}

/// The reference code at the end of a paragraph, `{AA 9.1}`: the words
/// without it, and the book, page and paragraph.
fn split_code(paragraph: &str) -> Option<(&str, String, u32, u32)> {
    let trimmed = paragraph.trim_end();
    let body = trimmed.strip_suffix('}')?;
    let open = body.rfind('{')?;
    let inside = body[open + 1..].trim();
    let (code, place) = inside.rsplit_once(char::is_whitespace)?;
    let (page, para) = place.split_once('.')?;
    let page: u32 = page.trim().parse().ok()?;
    let para: u32 = para.trim().parse().ok()?;
    let code = code.trim();
    // A code, or a book's whole name as `to_text` writes it.
    if code.is_empty() || code.chars().count() > 80 || code.contains(['{', '}']) {
        return None;
    }
    Some((&body[..open], book_for_code(code), page, para))
}

/// Splits pasted text into paragraphs: at blank lines if there are any
/// (lines between them are joined), else at each line.
fn split_paragraphs(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let has_blank = text.lines().any(|l| l.trim().is_empty())
        && text.lines().filter(|l| !l.trim().is_empty()).count() > 1;
    let pieces: Vec<String> = if has_blank {
        text.split("\n\n")
            .flat_map(|chunk| {
                // Several blank lines in a row leave empty chunks.
                std::iter::once(chunk.lines().map(str::trim).collect::<Vec<_>>().join(" "))
            })
            .collect()
    } else {
        text.lines().map(str::to_string).collect()
    };
    // A reference code alone on its line belongs to the paragraph before.
    let mut out: Vec<String> = Vec::new();
    let pieces = pieces.iter().flat_map(|p| split_after_codes(p));
    for p in pieces.map(|p| tidy(&p)).filter(|p| !p.is_empty()) {
        let only_code =
            p.starts_with('{') && split_code(&p).is_some_and(|(rest, ..)| rest.trim().is_empty());
        match out.last_mut() {
            Some(last) if only_code => {
                last.push(' ');
                last.push_str(&p);
            }
            _ => out.push(p),
        }
    }
    out
}

/// A passage as text to change: paragraphs apart, each ending with its
/// place as `{Book name page.paragraph}`, which `from_pasted` reads back.
pub fn to_text(writing: &Writing) -> String {
    writing
        .paragraphs
        .iter()
        .map(|p| format!("{} {{{} {}.{}}}", p.text, p.book, p.page, p.paragraph))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Splits text after each reference code inside it, for paragraphs that
/// came without line breaks between them ("…men. {AA 9.1}From the…").
fn split_after_codes(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    for (close, _) in text.match_indices('}') {
        let Some(open) = text[start..close].rfind('{').map(|i| start + i) else {
            continue;
        };
        if split_code(&text[open..=close]).is_some() && !text[close + 1..].trim().is_empty() {
            out.push(text[start..=close].to_string());
            start = close + 1;
        }
    }
    out.push(text[start..].to_string());
    out
}

/// A passage from pasted text. Paragraphs with a reference code take their
/// place from it; the others follow on from `book`, `page` and `paragraph`
/// (the place of the first one).
pub fn from_pasted(
    text: &str,
    book: &str,
    page: u32,
    paragraph: u32,
) -> Result<Writing, WritingError> {
    if text.len() > MAX_CHARS * 2 {
        return Err(WritingError::TooLong);
    }
    let mut paragraphs = Vec::new();
    let (mut book, mut page, mut next) = (book.trim().to_string(), page, paragraph);
    for p in split_paragraphs(text) {
        if let Some((words, code_book, code_page, code_para)) = split_code(&p) {
            book = code_book;
            page = code_page;
            next = code_para + 1;
            paragraphs.push(WritingParagraph {
                book: book.clone(),
                page,
                paragraph: code_para,
                text: words.to_string(),
            });
        } else {
            paragraphs.push(WritingParagraph {
                book: book.clone(),
                page,
                paragraph: next,
                text: p,
            });
            if next > 0 {
                next += 1;
            }
        }
    }
    Writing {
        format: format_name(),
        format_version: FORMAT_VERSION,
        paragraphs,
    }
    .cleaned()
}

/// Slides for a passage: each paragraph on its own slide or slides, all at
/// one size, with the paragraph's reference at the bottom.
pub fn writing_slides(writing: &Writing, area: &TextBox) -> Presentation {
    let mut groups: Vec<(usize, Vec<SlideLine>)> = Vec::new();
    for (i, p) in writing.paragraphs.iter().enumerate() {
        let line = SlideLine {
            verse: None,
            text: p.text.clone(),
        };
        for page in fit::group_verses(&[line], BIBLE_PREFERRED_SIZE, area) {
            groups.push((i, page));
        }
    }
    let pages: Vec<Vec<SlideLine>> = groups.iter().map(|(_, g)| g.clone()).collect();
    let size = fit::common_size(&pages, area);
    let mut slides = Vec::new();
    let mut last = None;
    for (i, lines) in groups {
        let p = &writing.paragraphs[i];
        let mut label = if p.paragraph > 0 && p.page > 0 {
            format!("Page {}, paragraph {}", p.page, p.paragraph)
        } else if p.page > 0 {
            format!("Page {}", p.page)
        } else {
            format!("Paragraph {}", i + 1)
        };
        if last == Some(i) {
            label.push_str(" (continued)");
        }
        last = Some(i);
        slides.push(Slide {
            label,
            section: None,
            verse_number: None,
            content: OutputContent::Text {
                lines,
                size,
                corner: None,
                footer: Some(p.reference()),
                credit: None,
                heading: None,
                style: Default::default(),
                text_look: Default::default(),
            },
        });
    }
    Presentation {
        title: writing.title(),
        slides,
    }
}

// ---------- the files ----------

/// The path of passage `file` in `dir`; only a plain `.rsegw` name.
pub fn writing_path(dir: &Path, file: &str) -> Result<PathBuf, WritingError> {
    let bad = file.contains('/')
        || file.contains('\\')
        || file.starts_with('.')
        || !file.ends_with(&format!(".{EXTENSION}"));
    if bad {
        return Err(WritingError::NotAWritingFile(file.to_string()));
    }
    Ok(dir.join(file))
}

fn summary(file: String, w: &Writing) -> WritingSummary {
    let words = w.paragraphs.first().map(|p| p.text.as_str()).unwrap_or("");
    let start: String = words
        .split_whitespace()
        .take(8)
        .collect::<Vec<_>>()
        .join(" ");
    WritingSummary {
        file,
        title: w.title(),
        paragraphs: w.paragraphs.len(),
        start,
    }
}

/// The passages in `dir`, by name.
pub fn list(dir: &Path) -> Vec<WritingSummary> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<WritingSummary> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            if !file.ends_with(&format!(".{EXTENSION}")) || file.starts_with('.') {
                return None;
            }
            let w = Writing::load(&e.path()).ok()?;
            Some(summary(file, &w))
        })
        .collect();
    out.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then(a.file.cmp(&b.file))
    });
    out
}

/// Saves a passage: as a new file when `file` is None, else over `file`,
/// which must still be there.
pub fn save(
    dir: &Path,
    file: Option<&str>,
    writing: Writing,
) -> Result<WritingSummary, WritingError> {
    let writing = writing.cleaned()?;
    let path = match file {
        Some(f) => {
            let p = writing_path(dir, f)?;
            if !p.exists() {
                return Err(WritingError::Missing(f.to_string()));
            }
            p
        }
        None => {
            fs::create_dir_all(dir).map_err(|e| LibraryError::Io {
                path: dir.to_path_buf(),
                source: e,
            })?;
            unused_path(
                dir,
                &format!("{}.{EXTENSION}", safe_file_name(&writing.title())),
            )
        }
    };
    write_json(&path, &writing)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(summary(name, &writing))
}

/// Deletes passage `file`.
pub fn delete(dir: &Path, file: &str) -> Result<(), WritingError> {
    let path = writing_path(dir, file)?;
    fs::remove_file(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            WritingError::Missing(file.to_string())
        } else {
            WritingError::Library(LibraryError::Io { path, source: e })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::TextStyle;

    const COPIED: &str = "The church is God's appointed agency for the salvation of men. {AA 9.1}\n\nFrom the beginning it has been God's plan that through His church shall be reflected to the world His fulness and His sufficiency. {AA 9.2}";

    #[test]
    fn copied_codes_give_each_paragraph_its_place() {
        let w = from_pasted(COPIED, "", 0, 0).unwrap();
        assert_eq!(w.paragraphs.len(), 2);
        assert_eq!(
            w.paragraphs[0].reference(),
            "Acts of the Apostles, page 9, paragraph 1"
        );
        assert_eq!(w.paragraphs[1].paragraph, 2);
        assert!(w.paragraphs[0].text.ends_with("salvation of men."));
        assert_eq!(w.title(), "Acts of the Apostles, page 9, paragraphs 1–2");
    }

    #[test]
    fn plain_text_is_numbered_from_the_place_given() {
        let w = from_pasted("First paragraph.\nSecond one.", " Steps to Christ ", 12, 3).unwrap();
        assert_eq!(
            w.paragraphs[0].reference(),
            "Steps to Christ, page 12, paragraph 3"
        );
        assert_eq!(
            w.paragraphs[1].reference(),
            "Steps to Christ, page 12, paragraph 4"
        );
        // Wrapped lines between blank lines are one paragraph.
        let w = from_pasted("One line\nwrapped here.\n\n\nNext.", "Education", 5, 0).unwrap();
        assert_eq!(w.paragraphs.len(), 2);
        assert_eq!(w.paragraphs[0].text, "One line wrapped here.");
        assert_eq!(w.paragraphs[0].reference(), "Education, page 5");
        assert_eq!(w.title(), "Education, page 5");
        // A code on its own line belongs to the words above it.
        let w = from_pasted("Words of the paragraph.\n{1SM 121.2}", "", 0, 0).unwrap();
        assert_eq!(w.paragraphs.len(), 1);
        assert_eq!(
            w.paragraphs[0].reference(),
            "Selected Messages, book 1, page 121, paragraph 2"
        );
        // Paragraphs run together still split at each code.
        let w = from_pasted("First. {AA 9.1}Second. {AA 9.2} Third.", "", 0, 0).unwrap();
        let texts: Vec<_> = w.paragraphs.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(texts, ["First.", "Second.", "Third."]);
        assert_eq!(
            w.paragraphs[2].reference(),
            "Acts of the Apostles, page 9, paragraph 3"
        );
        // An unknown code stays as it is, for the operator to change.
        assert_eq!(book_for_code("XYZ"), "XYZ");
    }

    #[test]
    fn a_passage_comes_back_from_its_text() {
        let mut w = from_pasted(COPIED, "", 0, 0).unwrap();
        w.paragraphs.push(WritingParagraph {
            book: "Education".into(),
            page: 0,
            paragraph: 0,
            text: "No place given.".into(),
        });
        let text = to_text(&w);
        assert!(text.contains("salvation of men. {Acts of the Apostles 9.1}"));
        assert_eq!(from_pasted(&text, "", 0, 0).unwrap(), w);
        assert_eq!(w.paragraphs[2].reference(), "Education");
    }

    #[test]
    fn a_passage_needs_words_and_a_book() {
        assert!(matches!(
            from_pasted("  \n ", "Education", 1, 1),
            Err(WritingError::Empty)
        ));
        assert!(matches!(
            from_pasted("Words.", "", 1, 1),
            Err(WritingError::NoBook)
        ));
        assert!(matches!(
            from_pasted(&"word ".repeat(50_000), "Education", 1, 1),
            Err(WritingError::TooLong)
        ));
    }

    #[test]
    fn each_paragraph_has_its_reference_on_its_slides() {
        let mut w = from_pasted(COPIED, "", 0, 0).unwrap();
        w.paragraphs[1].text = "word ".repeat(300);
        let area = TextStyle::default().text_box(TextBox::SLIDE);
        let p = writing_slides(&w, &area);
        assert!(
            p.slides.len() >= 3,
            "the long paragraph needs more than one slide"
        );
        let footers: Vec<_> = p
            .slides
            .iter()
            .map(|s| match &s.content {
                OutputContent::Text { footer, size, .. } => (footer.clone().unwrap(), *size),
                _ => panic!("text slides"),
            })
            .collect();
        assert_eq!(footers[0].0, "Acts of the Apostles, page 9, paragraph 1");
        assert!(footers[1..]
            .iter()
            .all(|(f, _)| f == "Acts of the Apostles, page 9, paragraph 2"));
        assert!(
            footers.iter().all(|(_, s)| *s == footers[0].1),
            "one size for all"
        );
        assert_eq!(p.slides[2].label, "Page 9, paragraph 2 (continued)");
    }

    #[test]
    fn passages_are_saved_listed_and_deleted() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(FOLDER);
        let w = from_pasted(COPIED, "", 0, 0).unwrap();
        let made = save(&dir, None, w.clone()).unwrap();
        assert_eq!(
            made.file,
            "Acts of the Apostles, page 9, paragraphs 1–2.rsegw"
        );
        let again = save(&dir, None, w.clone()).unwrap();
        assert_ne!(again.file, made.file);
        assert_eq!(list(&dir).len(), 2);
        let mut changed = w;
        changed.paragraphs.pop();
        let saved = save(&dir, Some(&made.file), changed).unwrap();
        assert_eq!(saved.paragraphs, 1);
        assert_eq!(
            Writing::load(&dir.join(&made.file))
                .unwrap()
                .paragraphs
                .len(),
            1
        );
        assert!(save(
            &dir,
            Some("../x.rsegw"),
            from_pasted(COPIED, "", 0, 0).unwrap()
        )
        .is_err());
        delete(&dir, &made.file).unwrap();
        assert!(matches!(
            delete(&dir, &made.file),
            Err(WritingError::Missing(_))
        ));
        assert_eq!(list(&dir).len(), 1);
    }
}
