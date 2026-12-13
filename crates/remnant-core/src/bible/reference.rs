//! Parsing typed Bible references.
//!
//! Accepted forms (book names and abbreviations are flexible, see `books.rs`):
//!
//! | Typed            | Meaning                         |
//! |------------------|---------------------------------|
//! | `Ps 23`          | the whole chapter               |
//! | `Ps 23-24`       | chapters 23 to 24               |
//! | `John 3:16`      | one verse                       |
//! | `John 3:16-18`   | verses 16 to 18                 |
//! | `Gen 1:31-2:3`   | across a chapter break          |
//! | `Jude 3`         | a verse, in a one-chapter book  |
//!
//! A full stop may be used instead of the colon (`John 3.16`), and an en dash
//! instead of the hyphen.

use super::books::{find_book, BookMatch, BOOKS};

/// A parsed reference. Chapter and verse numbers are 1-based and not yet
/// checked against the text; [`super::Bible::passage`] does that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// Index into [`BOOKS`].
    pub book: usize,
    pub start_chapter: u32,
    /// `None` means from the start of the chapter.
    pub start_verse: Option<u32>,
    pub end_chapter: u32,
    /// `None` means to the end of the chapter.
    pub end_verse: Option<u32>,
}

/// Why a reference could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReferenceError {
    #[error("type a reference, for example John 3:16")]
    Empty,
    #[error("no chapter given; type something like {0} 1")]
    NoChapter(&'static str),
    #[error("\"{0}\" is not a book of the Bible")]
    UnknownBook(String),
    #[error("\"{typed}\" could be {options}; type more of the name")]
    AmbiguousBook { typed: String, options: String },
    #[error("could not read \"{0}\"; try a form like John 3:16-18 or Ps 23")]
    BadNumbers(String),
}

impl Reference {
    /// How the reference is written on slides: "John 3:16–18", "Psalm 23",
    /// "Genesis 1:31–2:3". `single_chapter_book` drops the chapter for books
    /// like Jude ("Jude 24–25").
    pub fn display(&self, single_chapter_book: bool) -> String {
        let info = &BOOKS[self.book];
        let whole_chapters = self.start_verse.is_none() && self.end_verse.is_none();
        let name = if info.id == "Ps" && !(whole_chapters && self.end_chapter != self.start_chapter)
        {
            "Psalm"
        } else {
            info.name
        };
        if single_chapter_book {
            return match (self.start_verse, self.end_verse) {
                (None, None) => name.to_string(),
                (Some(a), Some(b)) if a != b => format!("{name} {a}–{b}"),
                (Some(a), _) | (None, Some(a)) => format!("{name} {a}"),
            };
        }
        let (sc, ec) = (self.start_chapter, self.end_chapter);
        match (self.start_verse, self.end_verse) {
            (None, None) if sc == ec => format!("{name} {sc}"),
            (None, None) => format!("{name} {sc}–{ec}"),
            (Some(sv), Some(ev)) if sc == ec && sv == ev => format!("{name} {sc}:{sv}"),
            (Some(sv), Some(ev)) if sc == ec => format!("{name} {sc}:{sv}–{ev}"),
            (Some(sv), Some(ev)) => format!("{name} {sc}:{sv}–{ec}:{ev}"),
            (Some(sv), None) if sc == ec => format!("{name} {sc}:{sv}–end"),
            (Some(sv), None) => format!("{name} {sc}:{sv}–{ec}"),
            (None, Some(ev)) => format!("{name} {sc}–{ec}:{ev}"),
        }
    }
}

/// Splits "1 Cor 13:4-7" into ("1 Cor", "13:4-7").
fn split_book_and_numbers(input: &str) -> (&str, &str) {
    // The book may itself start with a number ("1 Cor", "2Kgs"), so skip a
    // leading number before looking for where the chapter starts.
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    match input[i..].find(|c: char| c.is_ascii_digit()) {
        Some(j) if i == 0 || input[i..j + i].chars().any(|c| c.is_alphabetic()) => {
            let at = i + j;
            (input[..at].trim(), input[at..].trim())
        }
        _ => (input.trim(), ""),
    }
}

fn parse_num(s: &str, whole: &str) -> Result<u32, ReferenceError> {
    s.trim()
        .parse::<u32>()
        .map_err(|_| ReferenceError::BadNumbers(whole.to_string()))
}

/// Parses a typed reference. `chapter_count` gives the number of chapters in
/// a book (by index), so that one-chapter books like Jude can be read as
/// "Jude <verse>".
pub fn parse_reference(
    input: &str,
    chapter_count: impl Fn(usize) -> usize,
) -> Result<Reference, ReferenceError> {
    let cleaned = input
        .trim()
        .replace(['–', '—', '−'], "-")
        .replace(" - ", "-");
    if cleaned.is_empty() {
        return Err(ReferenceError::Empty);
    }
    let (book_text, numbers) = split_book_and_numbers(&cleaned);
    let book = match find_book(book_text) {
        BookMatch::Found(i) => i,
        BookMatch::Unknown => return Err(ReferenceError::UnknownBook(book_text.to_string())),
        BookMatch::Ambiguous(options) => {
            return Err(ReferenceError::AmbiguousBook {
                typed: book_text.to_string(),
                options: join_or(&options),
            })
        }
    };
    let numbers: String = numbers.chars().filter(|c| !c.is_whitespace()).collect();
    let numbers = numbers.replace('.', ":");
    if numbers.is_empty() {
        if chapter_count(book) == 1 {
            return Ok(Reference {
                book,
                start_chapter: 1,
                start_verse: None,
                end_chapter: 1,
                end_verse: None,
            });
        }
        return Err(ReferenceError::NoChapter(BOOKS[book].name));
    }

    let (start, end) = match numbers.split_once('-') {
        Some((a, b)) => (a, Some(b)),
        None => (numbers.as_str(), None),
    };
    let one_chapter = chapter_count(book) == 1;

    // Start: "C" or "C:V" (or "V" in a one-chapter book).
    let (start_chapter, start_verse) = match start.split_once(':') {
        Some((c, v)) => (parse_num(c, input)?, Some(parse_num(v, input)?)),
        None if one_chapter => (1, Some(parse_num(start, input)?)),
        None => (parse_num(start, input)?, None),
    };

    // End: "V" (same chapter), "C:V", or "C" (chapter range).
    let (end_chapter, end_verse) = match end {
        None => (start_chapter, start_verse),
        Some(e) => match e.split_once(':') {
            Some((c, v)) => (parse_num(c, input)?, Some(parse_num(v, input)?)),
            None if start_verse.is_some() => (start_chapter, Some(parse_num(e, input)?)),
            None => (parse_num(e, input)?, None),
        },
    };

    Ok(Reference {
        book,
        start_chapter,
        start_verse,
        end_chapter,
        end_verse,
    })
}

fn join_or(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Reference {
        // Jude (index 64) has one chapter; pretend everything else has 50.
        parse_reference(s, |b| if BOOKS[b].id == "Jude" { 1 } else { 50 }).unwrap()
    }

    fn book_id(r: &Reference) -> &'static str {
        BOOKS[r.book].id
    }

    #[test]
    fn splits_book_from_numbers() {
        assert_eq!(split_book_and_numbers("John 3:16"), ("John", "3:16"));
        assert_eq!(split_book_and_numbers("1 Cor 13:4-7"), ("1 Cor", "13:4-7"));
        assert_eq!(split_book_and_numbers("1Cor13"), ("1Cor", "13"));
        assert_eq!(split_book_and_numbers("Ps23"), ("Ps", "23"));
        assert_eq!(
            split_book_and_numbers("Song of Solomon 2:1"),
            ("Song of Solomon", "2:1")
        );
        assert_eq!(split_book_and_numbers("Genesis"), ("Genesis", ""));
    }

    #[test]
    fn forms() {
        let r = parse("John 3:16-18");
        assert_eq!(book_id(&r), "John");
        assert_eq!(
            (r.start_chapter, r.start_verse, r.end_chapter, r.end_verse),
            (3, Some(16), 3, Some(18))
        );

        let r = parse("Ps 23");
        assert_eq!(
            (r.start_chapter, r.start_verse, r.end_chapter, r.end_verse),
            (23, None, 23, None)
        );

        let r = parse("Gen 1:31-2:3");
        assert_eq!(
            (r.start_chapter, r.start_verse, r.end_chapter, r.end_verse),
            (1, Some(31), 2, Some(3))
        );

        let r = parse("Ps 23-24");
        assert_eq!(
            (r.start_chapter, r.start_verse, r.end_chapter, r.end_verse),
            (23, None, 24, None)
        );

        let r = parse("John 3.16");
        assert_eq!((r.start_chapter, r.start_verse), (3, Some(16)));

        let r = parse("John 3:16 – 18");
        assert_eq!(r.end_verse, Some(18));

        let r = parse("Jude 3");
        assert_eq!((r.start_chapter, r.start_verse), (1, Some(3)));
    }

    #[test]
    fn errors() {
        let p = |s: &str| parse_reference(s, |_| 50);
        assert_eq!(p("  "), Err(ReferenceError::Empty));
        assert_eq!(p("John"), Err(ReferenceError::NoChapter("John")));
        assert!(matches!(
            p("Jo 3:16"),
            Err(ReferenceError::AmbiguousBook { .. })
        ));
        assert!(matches!(p("Zz 3:16"), Err(ReferenceError::UnknownBook(_))));
        assert!(matches!(p("John 3:x"), Err(ReferenceError::BadNumbers(_))));
        assert!(matches!(
            p("John 3:16,18"),
            Err(ReferenceError::BadNumbers(_))
        ));
    }

    #[test]
    fn display() {
        assert_eq!(parse("Ps 23").display(false), "Psalm 23");
        assert_eq!(parse("Ps 23:1").display(false), "Psalm 23:1");
        assert_eq!(parse("Ps 23-24").display(false), "Psalms 23–24");
        assert_eq!(parse("John 3:16").display(false), "John 3:16");
        assert_eq!(parse("John 3:16-18").display(false), "John 3:16–18");
        assert_eq!(parse("Gen 1:31-2:3").display(false), "Genesis 1:31–2:3");
        assert_eq!(parse("Jude 3").display(true), "Jude 3");
    }
}
