//! The 66 books of the Protestant canon, in order, with the names and
//! abbreviations people type.

/// One book of the Bible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookInfo {
    /// OSIS id, as used in `content/kjv/kjv.tsv` (e.g. "1Cor").
    pub id: &'static str,
    /// Name shown on slides (e.g. "1 Corinthians").
    pub name: &'static str,
    /// Extra spellings and abbreviations, already normalized: lower case,
    /// no spaces or full stops, a leading book number written as a digit.
    pub aliases: &'static [&'static str],
}

macro_rules! book {
    ($id:literal, $name:literal, [$($alias:literal),* $(,)?]) => {
        BookInfo { id: $id, name: $name, aliases: &[$($alias),*] }
    };
}

pub const BOOKS: [BookInfo; 66] = [
    book!("Gen", "Genesis", ["gen", "ge", "gn"]),
    book!("Exod", "Exodus", ["exod", "exo", "ex"]),
    book!("Lev", "Leviticus", ["lev", "le", "lv"]),
    book!("Num", "Numbers", ["num", "nu", "nm", "nb"]),
    book!("Deut", "Deuteronomy", ["deut", "dt", "de"]),
    book!("Josh", "Joshua", ["josh", "jos", "jsh"]),
    book!("Judg", "Judges", ["judg", "jdg", "jg", "jdgs"]),
    book!("Ruth", "Ruth", ["ruth", "rth", "ru"]),
    book!("1Sam", "1 Samuel", ["1sam", "1sa", "1sm", "1s"]),
    book!("2Sam", "2 Samuel", ["2sam", "2sa", "2sm", "2s"]),
    book!("1Kgs", "1 Kings", ["1kgs", "1ki", "1kg", "1k", "1kin"]),
    book!("2Kgs", "2 Kings", ["2kgs", "2ki", "2kg", "2k", "2kin"]),
    book!("1Chr", "1 Chronicles", ["1chr", "1ch", "1chron"]),
    book!("2Chr", "2 Chronicles", ["2chr", "2ch", "2chron"]),
    book!("Ezra", "Ezra", ["ezra", "ezr"]),
    book!("Neh", "Nehemiah", ["neh", "ne"]),
    book!("Esth", "Esther", ["esth", "est", "es"]),
    book!("Job", "Job", ["job", "jb"]),
    book!("Ps", "Psalms", ["ps", "psa", "psalm", "pss", "psm", "pslm"]),
    book!("Prov", "Proverbs", ["prov", "pro", "prv", "pr"]),
    book!("Eccl", "Ecclesiastes", ["eccl", "ecc", "eccles", "qoh"]),
    book!(
        "Song",
        "Song of Solomon",
        ["song", "sos", "songofsongs", "canticles", "sng", "ss"]
    ),
    book!("Isa", "Isaiah", ["isa", "is"]),
    book!("Jer", "Jeremiah", ["jer", "je", "jr"]),
    book!("Lam", "Lamentations", ["lam", "la"]),
    book!("Ezek", "Ezekiel", ["ezek", "eze", "ezk"]),
    book!("Dan", "Daniel", ["dan", "da", "dn"]),
    book!("Hos", "Hosea", ["hos", "ho"]),
    book!("Joel", "Joel", ["joel", "jl"]),
    book!("Amos", "Amos", ["amos", "am"]),
    book!("Obad", "Obadiah", ["obad", "ob"]),
    book!("Jonah", "Jonah", ["jonah", "jon", "jnh"]),
    book!("Mic", "Micah", ["mic", "mc"]),
    book!("Nah", "Nahum", ["nah", "na"]),
    book!("Hab", "Habakkuk", ["hab", "hb"]),
    book!("Zeph", "Zephaniah", ["zeph", "zep", "zp"]),
    book!("Hag", "Haggai", ["hag", "hg"]),
    book!("Zech", "Zechariah", ["zech", "zec", "zc"]),
    book!("Mal", "Malachi", ["mal", "ml"]),
    book!("Matt", "Matthew", ["matt", "mat", "mt"]),
    book!("Mark", "Mark", ["mark", "mrk", "mar", "mk", "mr"]),
    book!("Luke", "Luke", ["luke", "luk", "lk"]),
    book!("John", "John", ["john", "joh", "jhn", "jn"]),
    book!("Acts", "Acts", ["acts", "act", "ac"]),
    book!("Rom", "Romans", ["rom", "ro", "rm"]),
    book!("1Cor", "1 Corinthians", ["1cor", "1co"]),
    book!("2Cor", "2 Corinthians", ["2cor", "2co"]),
    book!("Gal", "Galatians", ["gal", "ga"]),
    book!("Eph", "Ephesians", ["eph", "ephes"]),
    book!("Phil", "Philippians", ["phil", "php", "pp"]),
    book!("Col", "Colossians", ["col", "co"]),
    book!("1Thess", "1 Thessalonians", ["1thess", "1th", "1thes"]),
    book!("2Thess", "2 Thessalonians", ["2thess", "2th", "2thes"]),
    book!("1Tim", "1 Timothy", ["1tim", "1ti", "1tm"]),
    book!("2Tim", "2 Timothy", ["2tim", "2ti", "2tm"]),
    book!("Titus", "Titus", ["titus", "tit", "ti"]),
    book!("Phlm", "Philemon", ["phlm", "philem", "phm", "pm"]),
    book!("Heb", "Hebrews", ["heb"]),
    book!("Jas", "James", ["jas", "jm"]),
    book!("1Pet", "1 Peter", ["1pet", "1pe", "1pt", "1p"]),
    book!("2Pet", "2 Peter", ["2pet", "2pe", "2pt", "2p"]),
    book!("1John", "1 John", ["1john", "1jn", "1jhn", "1jo", "1j"]),
    book!("2John", "2 John", ["2john", "2jn", "2jhn", "2jo", "2j"]),
    book!("3John", "3 John", ["3john", "3jn", "3jhn", "3jo", "3j"]),
    book!("Jude", "Jude", ["jude", "jud", "jd"]),
    book!(
        "Rev",
        "Revelation",
        ["rev", "re", "revelations", "apocalypse"]
    ),
];

/// Lower-cases, drops spaces and full stops, and turns a leading
/// "I", "II", "III", "First", "Second", "Third", "1st"... into a digit.
pub fn normalize_book_name(input: &str) -> String {
    let lower = input.trim().to_lowercase().replace('.', " ");
    let mut words: Vec<&str> = lower.split_whitespace().collect();
    let mut prefix = String::new();
    if let Some(first) = words.first() {
        let digit = match *first {
            "1" | "i" | "first" | "1st" => Some("1"),
            "2" | "ii" | "second" | "2nd" => Some("2"),
            "3" | "iii" | "third" | "3rd" => Some("3"),
            _ => None,
        };
        // "I" alone could also be a word, but no book name starts with the word "I".
        if let Some(d) = digit {
            if words.len() > 1 {
                prefix.push_str(d);
                words.remove(0);
            }
        }
    }
    let rest: String = words.concat();
    format!("{prefix}{rest}")
}

/// Why a book name could not be matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookMatch {
    Found(usize),
    Unknown,
    /// Several books start with these letters.
    Ambiguous(Vec<&'static str>),
}

/// Finds a book by name or abbreviation. Returns its index in [`BOOKS`].
pub fn find_book(input: &str) -> BookMatch {
    let key = normalize_book_name(input);
    if key.is_empty() {
        return BookMatch::Unknown;
    }
    // 1. Exact full name or listed alias.
    for (i, book) in BOOKS.iter().enumerate() {
        if normalize_book_name(book.name) == key || book.aliases.contains(&key.as_str()) {
            return BookMatch::Found(i);
        }
    }
    // 2. A unique start of a full name ("Gene" -> Genesis, "Phili" -> Philippians).
    let matches: Vec<usize> = BOOKS
        .iter()
        .enumerate()
        .filter(|(_, b)| normalize_book_name(b.name).starts_with(&key))
        .map(|(i, _)| i)
        .collect();
    match matches.len() {
        0 => BookMatch::Unknown,
        1 => BookMatch::Found(matches[0]),
        _ => BookMatch::Ambiguous(matches.iter().map(|&i| BOOKS[i].name).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(input: &str) -> &'static str {
        match find_book(input) {
            BookMatch::Found(i) => BOOKS[i].id,
            other => panic!("{input:?}: {other:?}"),
        }
    }

    #[test]
    fn ids_are_unique_and_aliases_do_not_clash() {
        let mut seen = std::collections::HashMap::new();
        for (i, b) in BOOKS.iter().enumerate() {
            for key in b
                .aliases
                .iter()
                .map(|a| a.to_string())
                .chain([normalize_book_name(b.name)])
            {
                if let Some(other) = seen.insert(key.clone(), i) {
                    assert_eq!(other, i, "alias {key} used by two books");
                }
            }
        }
    }

    #[test]
    fn common_names_and_abbreviations() {
        assert_eq!(id("Genesis"), "Gen");
        assert_eq!(id("Gen"), "Gen");
        assert_eq!(id("Ps"), "Ps");
        assert_eq!(id("Psalm"), "Ps");
        assert_eq!(id("Psalms"), "Ps");
        assert_eq!(id("1 Cor"), "1Cor");
        assert_eq!(id("1Cor"), "1Cor");
        assert_eq!(id("I Corinthians"), "1Cor");
        assert_eq!(id("First Corinthians"), "1Cor");
        assert_eq!(id("1st Cor."), "1Cor");
        assert_eq!(id("Song of Solomon"), "Song");
        assert_eq!(id("Song of Songs"), "Song");
        assert_eq!(id("Phil"), "Phil");
        assert_eq!(id("Philem"), "Phlm");
        assert_eq!(id("Jn"), "John");
        assert_eq!(id("1 Jn"), "1John");
        assert_eq!(id("Rev"), "Rev");
        assert_eq!(id("Revelations"), "Rev");
        assert_eq!(id("Eccles"), "Eccl");
        assert_eq!(id("Deu"), "Deut");
        assert_eq!(id("III John"), "3John");
    }

    #[test]
    fn ambiguous_and_unknown() {
        assert!(
            matches!(find_book("Jo"), BookMatch::Ambiguous(v) if v.contains(&"John") && v.contains(&"Job"))
        );
        assert!(
            matches!(find_book("Ju"), BookMatch::Ambiguous(v) if v.contains(&"Jude") && v.contains(&"Judges"))
        );
        assert_eq!(find_book("Hezekiah"), BookMatch::Unknown);
        assert_eq!(find_book(""), BookMatch::Unknown);
    }
}
