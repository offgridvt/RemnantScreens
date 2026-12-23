//! Bible versions from API.Bible (since 0.10.0).
//!
//! The KJV stays built in and needs nothing. For other versions each church
//! pastes its own API.Bible key in Settings → Bible; it is kept in the
//! library (`settings/bible.json`), so every computer of that church has it.
//! This module has no network code: the app crate asks API.Bible and hands
//! the answers here, so everything here can be tested anywhere.
//!
//! API.Bible's terms (care.api.bible, "Caching content") let an app keep
//! passages it fetched, as long as it fetches them again at least every 30
//! days. Fetched passages are kept in the library under `bible/`, one file
//! each, refreshed after [`REFRESH_AFTER_DAYS`] and never used past
//! [`EXPIRES_AFTER_DAYS`]: then the app shows the KJV instead and says so.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Passage, Span, Verse, BOOKS};
use crate::library::write_atomic;

/// API.Bible's address. The key goes in the `api-key` header.
pub const API_BASE: &str = "https://rest.api.bible/v1";
/// Where usage is reported (see [`fums_url`]).
pub const FUMS_BASE: &str = "https://fums.api.bible/f3";

/// A kept passage is fetched again once it is this old.
pub const REFRESH_AFTER_DAYS: u64 = 25;
/// A kept passage this old is never shown (API.Bible's 30 days).
pub const EXPIRES_AFTER_DAYS: u64 = 30;
const DAY: u64 = 24 * 60 * 60;

/// The book codes API.Bible uses (USFM), in the order of [`BOOKS`].
pub const USFM: [&str; 66] = [
    "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH",
    "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER", "LAM", "EZK",
    "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL",
    "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH",
    "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD",
    "REV",
];

/// One version the church's key may use, as API.Bible lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleVersion {
    /// API.Bible's id for it, e.g. `de4e12af7f28f599-02`.
    pub id: String,
    /// The short name shown on slides, e.g. "NKJV".
    pub abbreviation: String,
    /// The full name, e.g. "New King James Version".
    pub name: String,
    /// The language's name, e.g. "English".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
}

/// Settings → Bible, kept in the library as `settings/bible.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BibleSettings {
    /// The church's own API.Bible key. Never shipped with the app, never
    /// logged, and left out of packs.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub api_key: String,
    /// The versions the key allows, as of the last Test. A Starter key
    /// allows 250 or more (public domain and Creative Commons ones, and the
    /// church's few copyrighted picks), so the church ticks the ones to offer.
    pub versions: Vec<BibleVersion>,
    /// The ids of the versions the Bible tab offers beside the KJV.
    #[serde(default)]
    pub offered: Vec<String>,
    /// The version used when none is chosen: an id from `versions`. `None`
    /// is the built-in KJV.
    pub default_bible: Option<String>,
}

impl BibleSettings {
    pub fn path(library_root: &Path) -> PathBuf {
        library_root.join("settings").join("bible.json")
    }

    /// Reads the settings; none saved yet gives the defaults (KJV only).
    pub fn load(library_root: &Path) -> Result<BibleSettings, String> {
        match std::fs::read_to_string(Self::path(library_root)) {
            Ok(raw) => serde_json::from_str(&raw)
                .map_err(|e| format!("The Bible settings file couldn't be read ({e}).")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BibleSettings::default()),
            Err(e) => Err(format!("The Bible settings file couldn't be read ({e}).")),
        }
    }

    pub fn save(&self, library_root: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        write_file(&Self::path(library_root), format!("{json}\n").as_bytes())
    }

    pub fn has_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    /// The short name of a version, e.g. "NKJV"; "KJV" for the built-in one.
    pub fn abbreviation(&self, bible: Option<&str>) -> String {
        match bible {
            None => "KJV".to_string(),
            Some(id) => self
                .versions
                .iter()
                .find(|v| v.id == id)
                .map(|v| v.abbreviation.clone())
                .unwrap_or_else(|| "Bible".to_string()),
        }
    }

    /// The default version, if it is still one the key allows and is offered.
    pub fn default_version(&self) -> Option<&str> {
        let id = self.default_bible.as_deref()?;
        self.offered_versions().any(|v| v.id == id).then_some(id)
    }

    /// The versions the Bible tab offers beside the KJV, in list order.
    pub fn offered_versions(&self) -> impl Iterator<Item = &BibleVersion> {
        self.versions
            .iter()
            .filter(|v| self.offered.iter().any(|o| o == &v.id))
    }
}

/// The version list from API.Bible's `GET /bibles` answer, sorted by short
/// name. Each version's short name is its local one (e.g. "KJV" rather
/// than "engKJV") when there is one.
pub fn read_versions(json: &str) -> Result<Vec<BibleVersion>, String> {
    #[derive(Deserialize, Default)]
    #[serde(rename_all = "camelCase")]
    struct Language {
        #[serde(default)]
        name: String,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Raw {
        #[serde(default)]
        language: Option<Language>,
        id: String,
        #[serde(default)]
        abbreviation: String,
        #[serde(default)]
        abbreviation_local: String,
        #[serde(default)]
        name: String,
        #[serde(default)]
        name_local: String,
    }
    #[derive(Deserialize)]
    struct Answer {
        data: Vec<Raw>,
    }
    let answer: Answer = serde_json::from_str(json)
        .map_err(|_| "API.Bible's list of versions couldn't be read.".to_string())?;
    let mut versions: Vec<BibleVersion> = answer
        .data
        .into_iter()
        .filter(|r| !r.id.trim().is_empty())
        .map(|r| {
            let abbreviation = [r.abbreviation_local, r.abbreviation]
                .into_iter()
                .map(|a| a.trim().to_string())
                .find(|a| !a.is_empty())
                .unwrap_or_else(|| "Bible".to_string());
            let name = [r.name, r.name_local]
                .into_iter()
                .map(|n| n.trim().to_string())
                .find(|n| !n.is_empty())
                .unwrap_or_else(|| abbreviation.clone());
            BibleVersion {
                id: r.id.trim().to_string(),
                abbreviation,
                name,
                language: r
                    .language
                    .map(|l| l.name.trim().to_string())
                    .unwrap_or_default(),
            }
        })
        .collect();
    versions.sort_by(|a, b| {
        a.abbreviation
            .to_lowercase()
            .cmp(&b.abbreviation.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(versions)
}

/// API.Bible's id for the verses of a span, e.g. `JHN.3.16-JHN.3.18`.
pub fn passage_id(span: &Span) -> String {
    let book = USFM[span.book];
    let start = format!("{book}.{}.{}", span.start_chapter, span.start_verse);
    let end = format!("{book}.{}.{}", span.end_chapter, span.end_verse);
    if start == end {
        start
    } else {
        format!("{start}-{end}")
    }
}

/// The address for fetching a passage as plain text with verse numbers.
pub fn passage_url(bible: &str, span: &Span) -> String {
    format!(
        "{API_BASE}/bibles/{}/passages/{}?content-type=text&include-notes=false&include-titles=false&include-chapter-numbers=false&include-verse-numbers=true&include-verse-spans=false",
        url_part(bible),
        passage_id(span)
    )
}

/// The address that lists the versions a key may use.
pub fn versions_url() -> String {
    format!("{API_BASE}/bibles")
}

/// The address that reports that passages were shown: one `t` for each
/// passage's usage token, with this computer's and this run's random ids.
pub fn fums_url(tokens: &[String], device: &str, session: &str) -> String {
    let mut url = format!(
        "{FUMS_BASE}?dId={}&sId={}",
        url_part(device),
        url_part(session)
    );
    for t in tokens {
        url.push_str("&t=");
        url.push_str(&url_part(t));
    }
    url
}

/// Percent-encodes everything but letters, digits and `-_.~`.
fn url_part(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A passage fetched from API.Bible, as kept in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedPassage {
    pub bible: String,
    /// The short name of the version, e.g. "NKJV".
    pub abbreviation: String,
    /// API.Bible's passage id, e.g. `JHN.3.16-JHN.3.18`.
    pub passage_id: String,
    pub verses: Vec<Verse>,
    /// The version's copyright notice, for the credit line.
    #[serde(default)]
    pub copyright: String,
    /// The usage token to report when the passage is shown.
    #[serde(default)]
    pub fums_token: String,
    /// When it was fetched, in seconds since 1970 (UTC).
    pub fetched_at: u64,
}

/// How a kept passage stands, by its age.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// Fine to show.
    Fresh,
    /// Fine to show, but time to fetch it again.
    Refresh,
    /// Too old to show (past 30 days).
    Expired,
}

impl CachedPassage {
    pub fn freshness(&self, now: u64) -> Freshness {
        let age = now.saturating_sub(self.fetched_at);
        if age >= EXPIRES_AFTER_DAYS * DAY {
            Freshness::Expired
        } else if age >= REFRESH_AFTER_DAYS * DAY {
            Freshness::Refresh
        } else {
            Freshness::Fresh
        }
    }

    /// The passage, ready for slides, with the reference written as the
    /// app writes it (from the KJV's books and numbering).
    pub fn passage(&self, reference: &str, book_index: usize) -> Passage {
        Passage {
            reference: reference.to_string(),
            version: self.abbreviation.clone(),
            book: BOOKS[book_index].name.to_string(),
            verses: self.verses.clone(),
            book_index,
        }
    }
}

/// The folder kept passages go in, inside the library.
pub fn cache_dir(library_root: &Path) -> PathBuf {
    library_root.join("bible")
}

/// Where one kept passage goes. `None` for an id that isn't a safe file name.
pub fn cache_path(library_root: &Path, bible: &str, passage_id: &str) -> Option<PathBuf> {
    let safe = |s: &str| {
        !s.is_empty()
            && s.len() < 120
            && !s.starts_with('.')
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (safe(bible) && safe(passage_id)).then(|| {
        cache_dir(library_root)
            .join(bible)
            .join(format!("{passage_id}.json"))
    })
}

/// Reads a kept passage, if there is one.
pub fn load_cached(library_root: &Path, bible: &str, passage_id: &str) -> Option<CachedPassage> {
    let path = cache_path(library_root, bible, passage_id)?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Keeps a fetched passage in the library.
pub fn save_cached(library_root: &Path, passage: &CachedPassage) -> Result<(), String> {
    let path = cache_path(library_root, &passage.bible, &passage.passage_id)
        .ok_or("That passage can't be kept: its version or verses have an odd name.")?;
    let json = serde_json::to_string(passage).map_err(|e| e.to_string())?;
    write_file(&path, json.as_bytes())
}

/// Writes a library file atomically, making its folder first.
fn write_file(path: &Path, contents: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    write_atomic(path, contents).map_err(|e| e.to_string())
}

/// Every kept passage, for refreshing them and taking out the ones that
/// have gone past 30 days.
pub fn all_cached(library_root: &Path) -> Vec<(PathBuf, CachedPassage)> {
    let mut out = Vec::new();
    let Ok(versions) = std::fs::read_dir(cache_dir(library_root)) else {
        return out;
    };
    for version in versions.flatten() {
        let Ok(files) = std::fs::read_dir(version.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Some(p) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<CachedPassage>(&raw).ok())
            {
                out.push((path, p));
            }
        }
    }
    out
}

/// Reads API.Bible's answer for a passage fetched with [`passage_url`]:
/// its verses (numbered from the span's first chapter; a number lower than
/// the one before starts the next chapter), copyright and usage token.
pub fn read_passage(
    json: &str,
    bible: &str,
    abbreviation: &str,
    span: &Span,
    now: u64,
) -> Result<CachedPassage, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Data {
        #[serde(default)]
        content: String,
        #[serde(default)]
        copyright: String,
    }
    #[derive(Deserialize, Default)]
    #[serde(rename_all = "camelCase")]
    struct Meta {
        #[serde(default)]
        fums_token: String,
    }
    #[derive(Deserialize)]
    struct Answer {
        data: Data,
        #[serde(default)]
        meta: Option<Meta>,
    }
    let answer: Answer = serde_json::from_str(json)
        .map_err(|_| "API.Bible's answer for that passage couldn't be read.".to_string())?;
    let verses = read_verses(&answer.data.content, span.start_chapter);
    if verses.is_empty() {
        return Err("API.Bible sent that passage back with no verses.".into());
    }
    Ok(CachedPassage {
        bible: bible.to_string(),
        abbreviation: abbreviation.to_string(),
        passage_id: passage_id(span),
        verses,
        copyright: one_line(&answer.data.copyright),
        fums_token: answer.meta.unwrap_or_default().fums_token,
        fetched_at: now,
    })
}

/// Splits plain text with `[16]` verse marks into verses. Text before the
/// first mark (a heading, say) is left out.
pub fn read_verses(content: &str, first_chapter: u32) -> Vec<Verse> {
    let mut verses: Vec<Verse> = Vec::new();
    let mut chapter = first_chapter;
    let mut rest = content;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            break;
        };
        let number = &after[..close];
        let Ok(n) = number.trim().parse::<u32>() else {
            // A bracket that isn't a verse mark belongs to the verse text.
            if let Some(last) = verses.last_mut() {
                last.text.push_str(&rest[..open + 1]);
            }
            rest = after;
            continue;
        };
        if let Some(last) = verses.last_mut() {
            last.text.push_str(&rest[..open]);
        }
        if let Some(last) = verses.last() {
            if n <= last.verse {
                chapter += 1;
            }
        }
        verses.push(Verse {
            chapter,
            verse: n,
            text: String::new(),
        });
        rest = &after[close + 1..];
    }
    if let Some(last) = verses.last_mut() {
        last.text.push_str(rest);
    }
    for v in &mut verses {
        v.text = one_line(&v.text);
    }
    verses.retain(|v| !v.text.is_empty());
    verses
}

/// Text with every run of spaces and line breaks made one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Seconds since 1970, for [`CachedPassage::fetched_at`].
pub fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::Bible;

    fn span(r: &str) -> Span {
        Bible::kjv().locate(r).unwrap()
    }

    #[test]
    fn book_codes_line_up_with_the_books() {
        assert_eq!(USFM.len(), BOOKS.len());
        assert_eq!(USFM[0], "GEN");
        assert_eq!(USFM[18], "PSA");
        assert_eq!(USFM[42], "JHN");
        assert_eq!(USFM[45], "1CO");
        assert_eq!(USFM[64], "JUD");
        assert_eq!(USFM[65], "REV");
    }

    #[test]
    fn passage_ids_name_the_first_and_last_verse() {
        assert_eq!(passage_id(&span("John 3:16-18")), "JHN.3.16-JHN.3.18");
        assert_eq!(passage_id(&span("John 3:16")), "JHN.3.16");
        assert_eq!(passage_id(&span("Ps 23")), "PSA.23.1-PSA.23.6");
        assert_eq!(passage_id(&span("Gen 1:31-2:3")), "GEN.1.31-GEN.2.3");
        assert_eq!(passage_id(&span("Jude 24-25")), "JUD.1.24-JUD.1.25");
        let url = passage_url("abc-01", &span("John 3:16"));
        assert!(url.starts_with("https://rest.api.bible/v1/bibles/abc-01/passages/JHN.3.16?"));
        assert!(url.contains("content-type=text"));
        assert!(url.contains("include-verse-numbers=true"));
        assert!(url.contains("include-titles=false"));
    }

    #[test]
    fn verses_are_read_from_the_marks() {
        let v = read_verses(
            "     [16] For God so loved\n the world.  [17] For God sent [18] He that believeth.\n",
            3,
        );
        let got: Vec<(u32, u32, &str)> = v
            .iter()
            .map(|v| (v.chapter, v.verse, v.text.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                (3, 16, "For God so loved the world."),
                (3, 17, "For God sent"),
                (3, 18, "He that believeth.")
            ]
        );
        // A lower number starts the next chapter.
        let v = read_verses(
            "[31] And God saw. [1] Thus the heavens. [2] And on the seventh",
            1,
        );
        assert_eq!(
            v.iter().map(|v| (v.chapter, v.verse)).collect::<Vec<_>>(),
            [(1, 31), (2, 1), (2, 2)]
        );
        // A heading before the first verse is left out; other brackets stay.
        let v = read_verses("A Psalm of David [1] The LORD [is] my shepherd", 23);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].text, "The LORD [is] my shepherd");
    }

    #[test]
    fn a_passage_answer_is_read_and_kept() {
        let json = r#"{"data":{"id":"JHN.3.16","content":"[16] For God so loved the world","reference":"John 3:16","copyright":"Copyright  ©\n Sample Society."},"meta":{"fumsToken":"tok123"}}"#;
        let p = read_passage(json, "v1", "SMP", &span("John 3:16"), 1_000).unwrap();
        assert_eq!(p.passage_id, "JHN.3.16");
        assert_eq!(p.verses.len(), 1);
        assert_eq!(p.copyright, "Copyright © Sample Society.");
        assert_eq!(p.fums_token, "tok123");
        let shown = p.passage("John 3:16", 42);
        assert_eq!(shown.version, "SMP");
        assert_eq!(shown.book, "John");
        assert!(read_passage(
            r#"{"data":{"content":""}}"#,
            "v1",
            "SMP",
            &span("John 3:16"),
            0
        )
        .is_err());
        assert!(read_passage("not json", "v1", "SMP", &span("John 3:16"), 0).is_err());

        let tmp = tempfile::tempdir().unwrap();
        save_cached(tmp.path(), &p).unwrap();
        assert_eq!(load_cached(tmp.path(), "v1", "JHN.3.16"), Some(p.clone()));
        assert_eq!(all_cached(tmp.path()).len(), 1);
        assert!(cache_path(tmp.path(), "../x", "JHN.3.16").is_none());
        assert!(cache_path(tmp.path(), "v1", "a/b").is_none());
    }

    #[test]
    fn kept_passages_age() {
        let p = CachedPassage {
            bible: "v1".into(),
            abbreviation: "SMP".into(),
            passage_id: "JHN.3.16".into(),
            verses: Vec::new(),
            copyright: String::new(),
            fums_token: String::new(),
            fetched_at: 0,
        };
        assert_eq!(p.freshness(DAY), Freshness::Fresh);
        assert_eq!(p.freshness(25 * DAY), Freshness::Refresh);
        assert_eq!(p.freshness(29 * DAY), Freshness::Refresh);
        assert_eq!(p.freshness(30 * DAY), Freshness::Expired);
    }

    #[test]
    fn versions_are_read_and_sorted() {
        let json = r#"{"data":[
            {"id":"b2","abbreviation":"engWEB","abbreviationLocal":"WEB","name":"World English Bible","nameLocal":"World English Bible","language":{"id":"eng","name":"English"}},
            {"id":"a1","abbreviation":"engKJV","abbreviationLocal":"","name":"King James Version"},
            {"id":"","abbreviation":"X"}
        ]}"#;
        let v = read_versions(json).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].abbreviation, "engKJV");
        assert_eq!(v[1].abbreviation, "WEB");
        assert_eq!(v[1].name, "World English Bible");
        assert_eq!(v[1].language, "English");
        assert!(read_versions("[]").is_err());
    }

    #[test]
    fn settings_name_versions_and_keep_the_key_out_when_empty() {
        let mut s = BibleSettings::default();
        assert_eq!(s.abbreviation(None), "KJV");
        assert!(!s.has_key());
        s.versions.push(BibleVersion {
            id: "a1".into(),
            abbreviation: "SMP".into(),
            name: "Sample".into(),
            language: String::new(),
        });
        s.default_bible = Some("a1".into());
        assert_eq!(s.abbreviation(Some("a1")), "SMP");
        // Only an offered version can be the default.
        assert_eq!(s.default_version(), None);
        s.offered.push("a1".into());
        assert_eq!(s.default_version(), Some("a1"));
        assert_eq!(s.offered_versions().count(), 1);
        s.default_bible = Some("gone".into());
        assert_eq!(s.default_version(), None);
        let json = serde_json::to_string(&BibleSettings::default()).unwrap();
        assert!(!json.contains("apiKey"));
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            BibleSettings::load(tmp.path()).unwrap(),
            BibleSettings::default()
        );
        s.api_key = "k".into();
        s.save(tmp.path()).unwrap();
        assert_eq!(BibleSettings::load(tmp.path()).unwrap(), s);
    }

    #[test]
    fn usage_reports_carry_every_token() {
        let url = fums_url(&["a b".into(), "c".into()], "dev1", "s/1");
        assert_eq!(
            url,
            "https://fums.api.bible/f3?dId=dev1&sId=s%2F1&t=a%20b&t=c"
        );
    }
}
