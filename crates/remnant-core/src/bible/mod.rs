//! The built-in King James Version and lookup by reference.
//!
//! The text comes from `content/kjv/kjv.tsv` (see `content/kjv/SOURCE.md`)
//! and is compiled into the app, so it is always present.

pub mod api;
pub mod books;
pub mod reference;

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub use books::{BookInfo, BOOKS};
pub use reference::{parse_reference, Reference, ReferenceError};

const KJV_TSV: &str = include_str!("../../../../content/kjv/kjv.tsv");
/// Which words of each verse are the words of Jesus (made by
/// `tools/kjv/build-red-letters.mjs` from CrossWire's KJV source).
const KJV_RED_TSV: &str = include_str!("../../../../content/kjv/kjv-red.tsv");

/// A whole Bible: `books[book][chapter - 1][verse - 1]`.
pub struct Bible {
    /// Short name of the version, e.g. "KJV".
    pub abbreviation: &'static str,
    books: Vec<Vec<Vec<String>>>,
    /// For the red letters option: `(book, chapter, verse)` to the word
    /// ranges (first and last word, from 0, split at spaces) Jesus spoke.
    red: HashMap<(usize, u32, u32), Vec<(usize, usize)>>,
}

/// One verse, ready to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verse {
    pub chapter: u32,
    pub verse: u32,
    pub text: String,
}

/// The verses a reference points to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Passage {
    /// How the reference is written on slides, e.g. "John 3:16–18".
    pub reference: String,
    /// The version, e.g. "KJV".
    pub version: String,
    pub book: String,
    pub verses: Vec<Verse>,
    /// The book, as an index into [`BOOKS`], for [`Bible::mark_red_letters`].
    #[serde(skip)]
    pub book_index: usize,
}

/// One book for the Bible tab's browser: its name and how many verses each
/// chapter has (`verses[chapter - 1]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookOutline {
    pub name: &'static str,
    pub verses: Vec<u32>,
}

/// Where a passage lies: its book (an index into [`BOOKS`]) and its first
/// and last verse, so the Bible tab's browser can open at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub book: usize,
    pub start_chapter: u32,
    pub start_verse: u32,
    pub end_chapter: u32,
    pub end_verse: u32,
}

/// Reasons a passage could not be found.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LookupError {
    #[error(transparent)]
    Reference(#[from] ReferenceError),
    #[error("{book} has {chapters} chapters, so there is no chapter {chapter}")]
    NoSuchChapter {
        book: &'static str,
        chapters: usize,
        chapter: u32,
    },
    #[error("{book} {chapter} has {verses} verses, so there is no verse {verse}")]
    NoSuchVerse {
        book: &'static str,
        chapter: u32,
        verses: usize,
        verse: u32,
    },
    #[error("the end of the passage comes before its start")]
    Backwards,
}

impl Bible {
    /// The built-in King James Version. Parsed once, on first use.
    pub fn kjv() -> &'static Bible {
        static KJV: OnceLock<Bible> = OnceLock::new();
        KJV.get_or_init(|| {
            let mut kjv = Bible::from_tsv("KJV", KJV_TSV).expect("built-in KJV data is valid");
            kjv.read_red_letters(KJV_RED_TSV)
                .expect("built-in red letter data is valid");
            kjv
        })
    }

    /// Reads which words are the words of Jesus, in the
    /// `book\tchapter\tverse\tranges` format of `content/kjv/kjv-red.tsv`,
    /// where ranges are like `0-9,12`.
    pub fn read_red_letters(&mut self, tsv: &str) -> Result<(), String> {
        for (n, line) in tsv.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            let bad = || format!("red letters line {}: {line}", n + 1);
            let mut parts = line.splitn(4, '\t');
            let (Some(id), Some(ch), Some(v), Some(ranges)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return Err(bad());
            };
            let book = BOOKS.iter().position(|b| b.id == id).ok_or_else(bad)?;
            let ch: u32 = ch.parse().map_err(|_| bad())?;
            let v: u32 = v.parse().map_err(|_| bad())?;
            let words = self
                .books
                .get(book)
                .and_then(|b| b.get((ch as usize).wrapping_sub(1)))
                .and_then(|c| c.get((v as usize).wrapping_sub(1)))
                .ok_or_else(bad)?
                .split(' ')
                .count();
            let mut list = Vec::new();
            for range in ranges.split(',') {
                let (first, last) = range.split_once('-').unwrap_or((range, range));
                let first: usize = first.parse().map_err(|_| bad())?;
                let last: usize = last.parse().map_err(|_| bad())?;
                if first > last || last >= words {
                    return Err(bad());
                }
                list.push((first, last));
            }
            self.red.insert((book, ch, v), list);
        }
        Ok(())
    }

    /// Puts [`RED_MARK`](crate::output::RED_MARK) in front of each word of
    /// the passage that Jesus spoke.
    pub fn mark_red_letters(&self, passage: &mut Passage) {
        for verse in &mut passage.verses {
            let Some(ranges) = self
                .red
                .get(&(passage.book_index, verse.chapter, verse.verse))
            else {
                continue;
            };
            verse.text = verse
                .text
                .split(' ')
                .enumerate()
                .map(|(i, word)| {
                    if ranges.iter().any(|&(a, b)| (a..=b).contains(&i)) {
                        format!("{}{word}", crate::output::RED_MARK)
                    } else {
                        word.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
        }
    }

    /// Reads the `book\tchapter\tverse\ttext` format used in `content/kjv/kjv.tsv`.
    pub fn from_tsv(abbreviation: &'static str, tsv: &str) -> Result<Bible, String> {
        let mut books: Vec<Vec<Vec<String>>> = vec![Vec::new(); BOOKS.len()];
        for (n, line) in tsv.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            let mut parts = line.splitn(4, '\t');
            let (Some(id), Some(ch), Some(v), Some(text)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return Err(format!("line {}: expected 4 tab-separated fields", n + 1));
            };
            let book = BOOKS
                .iter()
                .position(|b| b.id == id)
                .ok_or_else(|| format!("line {}: unknown book id {id}", n + 1))?;
            let ch: usize = ch
                .parse()
                .map_err(|_| format!("line {}: bad chapter", n + 1))?;
            let v: usize = v
                .parse()
                .map_err(|_| format!("line {}: bad verse", n + 1))?;
            let chapters = &mut books[book];
            if ch == chapters.len() + 1 {
                chapters.push(Vec::new());
            }
            if ch != chapters.len() || v != chapters[ch - 1].len() + 1 {
                return Err(format!(
                    "line {}: verses out of order at {id} {ch}:{v}",
                    n + 1
                ));
            }
            chapters[ch - 1].push(text.to_string());
        }
        if let Some(i) = books.iter().position(|b| b.is_empty()) {
            return Err(format!("book {} is missing", BOOKS[i].id));
        }
        Ok(Bible {
            abbreviation,
            books,
            red: HashMap::new(),
        })
    }

    /// Number of chapters in a book (by index into [`BOOKS`]).
    pub fn chapter_count(&self, book: usize) -> usize {
        self.books[book].len()
    }

    /// Number of verses in a chapter (1-based chapter).
    pub fn verse_count(&self, book: usize, chapter: u32) -> usize {
        self.books[book]
            .get(chapter as usize - 1)
            .map_or(0, |c| c.len())
    }

    /// Total number of verses (31,102 for the KJV; for the tests).
    #[cfg(test)]
    pub fn total_verses(&self) -> usize {
        self.books.iter().flatten().map(|c| c.len()).sum()
    }

    /// The books in Bible order (Genesis to Revelation) with the number of
    /// verses in each chapter, for the Bible tab's browser.
    pub fn outline(&self) -> Vec<BookOutline> {
        BOOKS
            .iter()
            .zip(&self.books)
            .map(|(info, chapters)| BookOutline {
                name: info.name,
                verses: chapters.iter().map(|c| c.len() as u32).collect(),
            })
            .collect()
    }

    /// Where a typed reference lies, checked the same way as [`Bible::lookup`].
    pub fn locate(&self, input: &str) -> Result<Span, LookupError> {
        let passage = self.lookup(input)?;
        let first = passage.verses.first().expect("a passage has a verse");
        let last = passage.verses.last().expect("a passage has a verse");
        Ok(Span {
            book: passage.book_index,
            start_chapter: first.chapter,
            start_verse: first.verse,
            end_chapter: last.chapter,
            end_verse: last.verse,
        })
    }

    /// Looks up a typed reference such as "John 3:16-18", "Ps 23" or "1 Cor 13:4-7".
    pub fn lookup(&self, input: &str) -> Result<Passage, LookupError> {
        let r = parse_reference(input, |book| self.chapter_count(book))?;
        self.passage(&r)
    }

    /// Fetches the verses for a parsed reference.
    pub fn passage(&self, r: &Reference) -> Result<Passage, LookupError> {
        let info = &BOOKS[r.book];
        let chapters = self.chapter_count(r.book);
        let check_chapter = |chapter: u32| {
            if chapter == 0 || chapter as usize > chapters {
                Err(LookupError::NoSuchChapter {
                    book: info.name,
                    chapters,
                    chapter,
                })
            } else {
                Ok(())
            }
        };
        let check_verse = |chapter: u32, verse: u32| {
            let verses = self.verse_count(r.book, chapter);
            if verse == 0 || verse as usize > verses {
                Err(LookupError::NoSuchVerse {
                    book: info.name,
                    chapter,
                    verses,
                    verse,
                })
            } else {
                Ok(())
            }
        };

        check_chapter(r.start_chapter)?;
        check_chapter(r.end_chapter)?;
        let start_verse = r.start_verse.unwrap_or(1);
        let end_verse = r
            .end_verse
            .unwrap_or(self.verse_count(r.book, r.end_chapter) as u32);
        check_verse(r.start_chapter, start_verse)?;
        check_verse(r.end_chapter, end_verse)?;
        if (r.end_chapter, end_verse) < (r.start_chapter, start_verse) {
            return Err(LookupError::Backwards);
        }

        let mut verses = Vec::new();
        for chapter in r.start_chapter..=r.end_chapter {
            let first = if chapter == r.start_chapter {
                start_verse
            } else {
                1
            };
            let last = if chapter == r.end_chapter {
                end_verse
            } else {
                self.verse_count(r.book, chapter) as u32
            };
            for verse in first..=last {
                verses.push(Verse {
                    chapter,
                    verse,
                    text: self.books[r.book][chapter as usize - 1][verse as usize - 1].clone(),
                });
            }
        }

        Ok(Passage {
            reference: r.display(chapters == 1),
            version: self.abbreviation.to_string(),
            book: info.name.to_string(),
            verses,
            book_index: r.book,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_is_in_bible_order_with_verse_counts() {
        let outline = Bible::kjv().outline();
        assert_eq!(outline.len(), 66);
        assert_eq!(outline[0].name, "Genesis");
        assert_eq!(outline[0].verses.len(), 50);
        assert_eq!(outline[18].name, "Psalms");
        assert_eq!(outline[18].verses.len(), 150);
        assert_eq!(outline[18].verses[118], 176);
        assert_eq!(outline[42].name, "John");
        assert_eq!(outline[42].verses[2], 36);
        assert_eq!(outline[65].name, "Revelation");
        let total: u32 = outline.iter().flat_map(|b| &b.verses).sum();
        assert_eq!(total as usize, Bible::kjv().total_verses());
    }

    #[test]
    fn locate_gives_book_and_first_and_last_verse() {
        let kjv = Bible::kjv();
        let span = |r: &str| kjv.locate(r).unwrap();
        assert_eq!(
            span("John 3:16-18"),
            Span {
                book: 42,
                start_chapter: 3,
                start_verse: 16,
                end_chapter: 3,
                end_verse: 18
            }
        );
        assert_eq!(
            span("Ps 23"),
            Span {
                book: 18,
                start_chapter: 23,
                start_verse: 1,
                end_chapter: 23,
                end_verse: 6
            }
        );
        assert_eq!(
            span("Gen 1:31-2:3"),
            Span {
                book: 0,
                start_chapter: 1,
                start_verse: 31,
                end_chapter: 2,
                end_verse: 3
            }
        );
        assert_eq!(
            span("Jude 3"),
            Span {
                book: 64,
                start_chapter: 1,
                start_verse: 3,
                end_chapter: 1,
                end_verse: 3
            }
        );
        assert!(kjv.locate("John 30").is_err());
        assert!(kjv.locate("love").is_err());
    }

    fn kjv() -> &'static Bible {
        Bible::kjv()
    }

    fn refs(p: &Passage) -> Vec<(u32, u32)> {
        p.verses.iter().map(|v| (v.chapter, v.verse)).collect()
    }

    #[test]
    fn the_words_of_jesus_are_marked_red() {
        use crate::output::RED_MARK;
        let red = |w: &str| w.starts_with(RED_MARK);
        // Matthew 4:4: "But he answered and said, It is written, ..."
        let mut p = kjv().lookup("Matt 4:4").unwrap();
        kjv().mark_red_letters(&mut p);
        let words: Vec<&str> = p.verses[0].text.split(' ').collect();
        assert!(!red(words[0]) && !red(words[4]), "{words:?}");
        assert_eq!(words[5], format!("{RED_MARK}It"));
        assert!(words[5..].iter().all(|w| red(w)));
        // John 11:35 is about Jesus, not his words.
        let mut p = kjv().lookup("John 11:35").unwrap();
        kjv().mark_red_letters(&mut p);
        assert_eq!(p.verses[0].text, "Jesus wept.");
        // Marking leaves the words themselves alone.
        let mut p = kjv().lookup("John 3:16").unwrap();
        kjv().mark_red_letters(&mut p);
        let plain: String = p.verses[0]
            .text
            .chars()
            .filter(|&c| c != RED_MARK)
            .collect();
        assert_eq!(plain, kjv().lookup("John 3:16").unwrap().verses[0].text);
    }

    #[test]
    fn bad_red_letter_lines_are_refused() {
        // Genesis 1:1 has ten words.
        let mut bible = Bible::from_tsv("T", KJV_TSV).unwrap();
        assert!(bible.read_red_letters("Gen\t1\t1\t0-2,9\n").is_ok());
        assert!(bible.read_red_letters("Gen\t1\t1\t0-10\n").is_err());
        assert!(bible.read_red_letters("Gen\t1\t1\t3-2\n").is_err());
        assert!(bible.read_red_letters("GEN\t1\t2\t0\n").is_err());
        assert!(bible.read_red_letters("Xxx\t1\t1\t0\n").is_err());
    }

    #[test]
    fn kjv_is_complete() {
        assert_eq!(kjv().total_verses(), 31_102);
        assert_eq!(kjv().chapter_count(0), 50); // Genesis
        assert_eq!(kjv().chapter_count(18), 150); // Psalms
        assert_eq!(kjv().chapter_count(65), 22); // Revelation
    }

    #[test]
    fn john_3_16_to_18() {
        let p = kjv().lookup("John 3:16-18").unwrap();
        assert_eq!(p.reference, "John 3:16–18");
        assert_eq!(refs(&p), [(3, 16), (3, 17), (3, 18)]);
        assert!(p.verses[0].text.starts_with("For God so loved the world"));
        assert_eq!(p.version, "KJV");
    }

    #[test]
    fn psalm_23_whole_chapter() {
        let p = kjv().lookup("Ps 23").unwrap();
        assert_eq!(p.reference, "Psalm 23");
        assert_eq!(p.verses.len(), 6);
        assert_eq!(
            p.verses[0].text,
            "The LORD is my shepherd; I shall not want."
        );
    }

    #[test]
    fn first_corinthians_13() {
        let p = kjv().lookup("1 Cor 13:4-7").unwrap();
        assert_eq!(p.reference, "1 Corinthians 13:4–7");
        assert_eq!(p.verses.len(), 4);
        assert!(p.verses[0].text.starts_with("Charity suffereth long"));
    }

    #[test]
    fn range_across_chapters() {
        let p = kjv().lookup("Gen 1:31-2:3").unwrap();
        assert_eq!(refs(&p), [(1, 31), (2, 1), (2, 2), (2, 3)]);
        assert_eq!(p.reference, "Genesis 1:31–2:3");
        let p = kjv().lookup("Ps 23-24").unwrap();
        assert_eq!(p.reference, "Psalms 23–24");
        assert_eq!(p.verses.len(), 6 + 10);
    }

    #[test]
    fn one_chapter_books_take_a_verse_number() {
        let p = kjv().lookup("Jude 24-25").unwrap();
        assert_eq!(refs(&p), [(1, 24), (1, 25)]);
        assert_eq!(p.reference, "Jude 24–25");
        let p = kjv().lookup("Jude 1:3").unwrap();
        assert_eq!(refs(&p), [(1, 3)]);
    }

    #[test]
    fn divine_name_in_capitals() {
        let p = kjv().lookup("Gen 15:2").unwrap();
        assert!(p.verses[0].text.contains("Lord GOD"));
        let p = kjv().lookup("Exod 6:3").unwrap();
        assert!(p.verses[0].text.contains("JEHOVAH"));
    }

    #[test]
    fn helpful_errors() {
        let e = kjv().lookup("John 30").unwrap_err();
        assert_eq!(
            e.to_string(),
            "John has 21 chapters, so there is no chapter 30"
        );
        let e = kjv().lookup("Ps 23:7").unwrap_err();
        assert_eq!(
            e.to_string(),
            "Psalms 23 has 6 verses, so there is no verse 7"
        );
        assert_eq!(
            kjv().lookup("John 3:18-16").unwrap_err(),
            LookupError::Backwards
        );
        assert!(kjv().lookup("Hezekiah 1:1").is_err());
    }

    #[test]
    fn bad_tsv_is_rejected() {
        assert!(Bible::from_tsv("X", "Gen\t1\t2\tskipped verse 1\n").is_err());
        assert!(Bible::from_tsv("X", "Nope\t1\t1\tx\n").is_err());
    }
}
