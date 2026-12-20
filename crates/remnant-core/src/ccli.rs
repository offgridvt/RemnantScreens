//! Song credits and CCLI usage reporting (plan, "Song credits and CCLI
//! license" and "CCLI usage reporting").
//!
//! - [`credit_line`] builds the small credit line shown on a song's first or
//!   last slide.
//! - [`UsageLog`] records which songs with a CCLI song number went live, once
//!   per song per day, in the library (`settings/ccli-usage.json`), so the
//!   church can fill in CCLI's online report. CCLI offers no way for
//!   software like this to send the report itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::library::{read_json, write_json, LibraryError};
use crate::schedule::show_date;
use crate::song::SongCredits;

const FORMAT_NAME: &str = "remnantscreens-ccli-usage";
const FORMAT_VERSION: u32 = 1;

fn clean(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

/// The credit line for a song, e.g. "Words: Reginald Heber · Music: John
/// B. Dykes" or "Words and music: … · © 1990 … · CCLI Song # 123 · CCLI
/// License # 456". Empty fields are left out. The church's license number
/// is shown only for songs that have a CCLI song number. `None` when there
/// is nothing to show.
pub fn credit_line(credits: &SongCredits, license: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    match (clean(&credits.author), clean(&credits.music)) {
        (Some(a), Some(m)) if a.eq_ignore_ascii_case(m) => {
            parts.push(format!("Words and music: {a}"))
        }
        (a, m) => {
            if let Some(a) = a {
                parts.push(format!("Words: {a}"));
            }
            if let Some(m) = m {
                parts.push(format!("Music: {m}"));
            }
        }
    }
    if let Some(c) = clean(&credits.copyright) {
        let lower = c.to_lowercase();
        let says_so = c.starts_with('©')
            || lower.starts_with("copyright")
            || lower.starts_with("(c)")
            || lower.starts_with("public domain");
        if says_so {
            parts.push(c.to_string());
        } else {
            parts.push(format!("© {c}"));
        }
    }
    if let Some(n) = clean(&credits.ccli_song_number) {
        parts.push(format!("CCLI Song # {n}"));
        let license = license.trim();
        if !license.is_empty() {
            parts.push(format!("CCLI License # {license}"));
        }
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// One song used on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageEntry {
    /// The day it went live, `YYYY-MM-DD` on the computer that showed it.
    pub date: String,
    pub ccli_song_number: String,
    pub title: String,
    /// The hymn number, for hymns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hymn_number: Option<u32>,
}

/// `settings/ccli-usage.json` in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageLog {
    pub format: String,
    pub format_version: u32,
    pub entries: Vec<UsageEntry>,
}

impl Default for UsageLog {
    fn default() -> Self {
        UsageLog {
            format: FORMAT_NAME.to_string(),
            format_version: FORMAT_VERSION,
            entries: Vec::new(),
        }
    }
}

/// One line of the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRow {
    pub title: String,
    pub ccli_song_number: String,
    pub hymn_number: Option<u32>,
    /// Number of days it was used in the range (once per service).
    pub times_used: u32,
    pub dates: Vec<String>,
}

impl UsageLog {
    /// Reads the log; a missing file is an empty log.
    pub fn load(path: &Path) -> Result<UsageLog, LibraryError> {
        Ok(read_json(path)?.unwrap_or_default())
    }

    pub fn save(&self, path: &Path) -> Result<(), LibraryError> {
        write_json(path, self)
    }

    /// Records that a song went live on `date`. Songs without a CCLI song
    /// number (public-domain hymns) are not recorded, and a song counts
    /// once per day however many of its slides are shown. Returns true if
    /// the log changed.
    pub fn record(
        &mut self,
        date: &str,
        title: &str,
        hymn_number: Option<u32>,
        credits: &SongCredits,
    ) -> bool {
        let Some(number) = clean(&credits.ccli_song_number) else {
            return false;
        };
        if self
            .entries
            .iter()
            .any(|e| e.date == date && e.ccli_song_number == number)
        {
            return false;
        }
        self.entries.push(UsageEntry {
            date: date.to_string(),
            ccli_song_number: number.to_string(),
            title: title.to_string(),
            hymn_number,
        });
        true
    }

    /// Notes in the log at `path` that a song went live on `date`, as
    /// [`UsageLog::record`] does, saving the log if it changed. Writes to
    /// the log take turns, so two songs noted at once are both kept, and a
    /// song already noted today isn't read for again. Meant to run off the
    /// app's main path (the app calls it on a thread of its own after a
    /// song goes live), so the log's reading and writing never hold up Next.
    pub fn note(
        path: &Path,
        date: &str,
        title: &str,
        hymn_number: Option<u32>,
        credits: &SongCredits,
    ) -> Result<(), LibraryError> {
        let Some(number) = clean(&credits.ccli_song_number) else {
            return Ok(());
        };
        static NOTED: std::sync::Mutex<
            Option<std::collections::HashSet<(PathBuf, String, String)>>,
        > = std::sync::Mutex::new(None);
        let mut noted = NOTED.lock().unwrap_or_else(|e| e.into_inner());
        let key = (path.to_path_buf(), date.to_string(), number.to_string());
        if noted.as_ref().is_some_and(|n| n.contains(&key)) {
            return Ok(());
        }
        let mut log = UsageLog::load(path)?;
        if log.record(date, title, hymn_number, credits) {
            log.save(path)?;
        }
        noted.get_or_insert_with(Default::default).insert(key);
        Ok(())
    }

    /// The songs used from `from` to `to` (inclusive, `YYYY-MM-DD`), most
    /// used first, then by title.
    pub fn report(&self, from: &str, to: &str) -> Vec<ReportRow> {
        let mut rows: BTreeMap<&str, ReportRow> = BTreeMap::new();
        for e in &self.entries {
            if e.date.as_str() < from || e.date.as_str() > to {
                continue;
            }
            let row = rows
                .entry(e.ccli_song_number.as_str())
                .or_insert_with(|| ReportRow {
                    title: e.title.clone(),
                    ccli_song_number: e.ccli_song_number.clone(),
                    hymn_number: e.hymn_number,
                    times_used: 0,
                    dates: Vec::new(),
                });
            if !row.dates.contains(&e.date) {
                row.dates.push(e.date.clone());
                row.times_used += 1;
            }
        }
        let mut rows: Vec<ReportRow> = rows.into_values().collect();
        for r in &mut rows {
            r.dates.sort();
        }
        rows.sort_by(|a, b| {
            b.times_used
                .cmp(&a.times_used)
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        rows
    }
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// The report as CSV, ready to open in a spreadsheet next to CCLI's
/// online reporting form.
pub fn report_csv(rows: &[ReportRow]) -> String {
    let mut out = String::from("Title,CCLI Song Number,Hymn Number,Times Used,Dates\r\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{},{},{}\r\n",
            csv_field(&r.title),
            csv_field(&r.ccli_song_number),
            r.hymn_number.map(|n| n.to_string()).unwrap_or_default(),
            r.times_used,
            csv_field(
                &r.dates
                    .iter()
                    .map(|d| show_date(d))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noting_usage_saves_once_a_day_and_keeps_songs_noted_at_once() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("ccli-usage.json");
        let a = credits(None, None, None, Some("1111111"));
        let b = credits(None, None, None, Some("2222222"));
        let pd = credits(None, None, None, None);
        std::thread::scope(|s| {
            s.spawn(|| UsageLog::note(&path, "2026-12-26", "Song A", None, &a).unwrap());
            s.spawn(|| UsageLog::note(&path, "2026-12-26", "Song B", Some(5), &b).unwrap());
        });
        UsageLog::note(&path, "2026-12-26", "Song A", None, &a).unwrap();
        UsageLog::note(&path, "2026-12-26", "Old hymn", Some(1), &pd).unwrap();
        let log = UsageLog::load(&path).unwrap();
        assert_eq!(
            log.entries.len(),
            2,
            "both songs, once each, and no public-domain hymn"
        );
        UsageLog::note(&path, "2027-01-02", "Song A", None, &a).unwrap();
        assert_eq!(
            UsageLog::load(&path).unwrap().entries.len(),
            3,
            "a new day counts again"
        );
    }

    fn credits(
        author: Option<&str>,
        music: Option<&str>,
        copyright: Option<&str>,
        ccli: Option<&str>,
    ) -> SongCredits {
        SongCredits {
            author: author.map(Into::into),
            music: music.map(Into::into),
            copyright: copyright.map(Into::into),
            ccli_song_number: ccli.map(Into::into),
        }
    }

    #[test]
    fn credit_lines_leave_out_empty_fields() {
        assert_eq!(credit_line(&SongCredits::default(), "1234567"), None);
        assert_eq!(
            credit_line(
                &credits(Some("Reginald Heber"), Some("John B. Dykes"), None, None),
                "1234567"
            )
            .as_deref(),
            Some("Words: Reginald Heber · Music: John B. Dykes")
        );
        assert_eq!(
            credit_line(
                &credits(
                    Some("A. Writer"),
                    Some("a. writer"),
                    Some("1990 Some Publisher"),
                    Some("123456")
                ),
                " 1234567 "
            )
            .as_deref(),
            Some(
                "Words and music: A. Writer · © 1990 Some Publisher · CCLI Song # 123456 · CCLI License # 1234567"
            )
        );
        // A copyright that already says so isn't given a second ©.
        assert_eq!(
            credit_line(&credits(None, None, Some("© 2001 X"), None), "").as_deref(),
            Some("© 2001 X")
        );
        assert_eq!(
            credit_line(
                &credits(Some("John Newton"), None, Some("Public domain"), None),
                "1"
            )
            .as_deref(),
            Some("Words: John Newton · Public domain")
        );
        // No license number set: the song number still shows.
        assert_eq!(
            credit_line(&credits(None, None, None, Some("9")), "").as_deref(),
            Some("CCLI Song # 9")
        );
    }

    #[test]
    fn usage_counts_once_per_song_per_day_and_skips_public_domain() {
        let mut log = UsageLog::default();
        let licensed = credits(None, None, None, Some("123"));
        assert!(log.record("2026-12-19", "A Song", None, &licensed));
        assert!(!log.record("2026-12-19", "A Song", None, &licensed));
        assert!(log.record("2026-12-26", "A Song", None, &licensed));
        assert!(!log.record(
            "2026-12-19",
            "Holy, Holy, Holy",
            Some(73),
            &SongCredits::default()
        ));
        assert!(log.record(
            "2026-12-19",
            "Another",
            Some(500),
            &credits(None, None, None, Some("456"))
        ));
        assert_eq!(log.entries.len(), 3);

        let rows = log.report("2026-12-01", "2026-12-31");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].title, "A Song");
        assert_eq!(rows[0].times_used, 2);
        assert_eq!(rows[0].dates, ["2026-12-19", "2026-12-26"]);
        assert_eq!(rows[1].hymn_number, Some(500));
        assert_eq!(log.report("2026-12-20", "2026-12-31").len(), 1);

        let csv = report_csv(&rows);
        assert!(csv.starts_with("Title,CCLI Song Number,Hymn Number,Times Used,Dates\r\n"));
        assert!(
            csv.contains("A Song,123,,2,12/19/2026 12/26/2026\r\n"),
            "{csv}"
        );
    }

    #[test]
    fn csv_quotes_commas() {
        let rows = vec![ReportRow {
            title: "Holy, Holy, Holy".into(),
            ccli_song_number: "1".into(),
            hymn_number: Some(73),
            times_used: 1,
            dates: vec!["2026-12-19".into()],
        }];
        assert!(report_csv(&rows).contains("\"Holy, Holy, Holy\",1,73,1,12/19/2026"));
    }

    #[test]
    fn log_round_trips() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("settings/ccli-usage.json");
        assert_eq!(UsageLog::load(&path).unwrap(), UsageLog::default());
        let mut log = UsageLog::default();
        log.record(
            "2026-12-19",
            "A Song",
            None,
            &credits(None, None, None, Some("1")),
        );
        log.save(&path).unwrap();
        assert_eq!(UsageLog::load(&path).unwrap(), log);
    }
}
