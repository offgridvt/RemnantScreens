//! The service log (0.10.0, off until turned on in Settings → Service log).
//!
//! Each Go live is noted with the time, and the operator can add a note to
//! the slide that is live (the Note button under Live and Next, or N). One
//! file a day, `service-log/YYYY-MM-DD.json` in the library, so the log
//! made at church can be read on another computer later in the week.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::library::write_atomic;

pub const FORMAT: &str = "remnantscreens-service-log";
pub const FORMAT_VERSION: u32 = 1;
/// The longest note kept, in characters.
pub const MAX_NOTE: usize = 2000;

/// What a line of the log says happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LogKind {
    /// Something went live.
    Live,
    /// The operator's note on the slide that was live.
    Note,
}

/// One line of the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub kind: LogKind,
    /// The local time, `HH:MM:SS` (24-hour).
    pub time: String,
    /// The part of the order of service, if it came from one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub part: String,
    /// What was live, e.g. "73 Holy, Holy, Holy".
    pub what: String,
    /// Which slide, e.g. "Verse 1".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub slide: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// One day's log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayLog {
    pub format: String,
    pub format_version: u32,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub entries: Vec<LogEntry>,
}

impl DayLog {
    pub fn new(date: &str) -> DayLog {
        DayLog {
            format: FORMAT.to_string(),
            format_version: FORMAT_VERSION,
            date: date.to_string(),
            entries: Vec::new(),
        }
    }

    /// The log as plain text, to save or print.
    pub fn to_text(&self, church: &str) -> String {
        let mut out = String::new();
        let shown = crate::schedule::show_date(&self.date);
        if church.trim().is_empty() {
            out.push_str(&format!("Service log, {shown}\n\n"));
        } else {
            out.push_str(&format!("Service log, {}, {shown}\n\n", church.trim()));
        }
        for e in &self.entries {
            let mut line = format!("{}  ", clock(&e.time));
            match e.kind {
                LogKind::Live => line.push_str("Live: "),
                LogKind::Note => line.push_str("Note: "),
            }
            let mut what = e.what.clone();
            if !e.part.is_empty() && e.part != e.what {
                what = format!("{} · {what}", e.part);
            }
            if !e.slide.is_empty() {
                what = format!("{what} ({})", e.slide);
            }
            if e.kind == LogKind::Note {
                line.push_str(&e.note);
                line.push_str(&format!("  [on {what}]"));
            } else {
                line.push_str(&what);
            }
            out.push_str(&line);
            out.push('\n');
        }
        if self.entries.is_empty() {
            out.push_str("Nothing was noted this day.\n");
        }
        out
    }
}

/// `HH:MM:SS` as a 12-hour time, e.g. "9:31:05 AM".
pub fn clock(time: &str) -> String {
    let mut parts = time.split(':');
    let (Some(h), Some(m)) = (
        parts.next().and_then(|h| h.parse::<u32>().ok()),
        parts.next(),
    ) else {
        return time.to_string();
    };
    let s = parts.next().map(|s| format!(":{s}")).unwrap_or_default();
    let (hour, half) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!("{hour}:{m}{s} {half}")
}

/// The folder of log files inside the library.
pub fn log_dir(library_root: &Path) -> PathBuf {
    library_root.join("service-log")
}

fn is_date(date: &str) -> bool {
    let b = date.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// The file for one day; `None` for something that isn't a date.
pub fn day_path(library_root: &Path, date: &str) -> Option<PathBuf> {
    is_date(date).then(|| log_dir(library_root).join(format!("{date}.json")))
}

/// One day's log; an empty one when nothing was noted that day.
pub fn load_day(library_root: &Path, date: &str) -> Result<DayLog, String> {
    let path = day_path(library_root, date).ok_or("That isn't a date.")?;
    match std::fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw)
            .map_err(|e| format!("The service log for {date} couldn't be read ({e}).")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(DayLog::new(date)),
        Err(e) => Err(format!(
            "The service log for {date} couldn't be read ({e})."
        )),
    }
}

/// Adds a line to the day's log and saves it.
pub fn append(library_root: &Path, date: &str, mut entry: LogEntry) -> Result<(), String> {
    let mut log = load_day(library_root, date)?;
    if entry.note.chars().count() > MAX_NOTE {
        entry.note = entry.note.chars().take(MAX_NOTE).collect();
    }
    entry.note = entry.note.trim().to_string();
    log.entries.push(entry);
    let dir = log_dir(library_root);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&log).map_err(|e| e.to_string())?;
    let path = day_path(library_root, date).ok_or("That isn't a date.")?;
    write_atomic(&path, format!("{json}\n").as_bytes()).map_err(|e| e.to_string())
}

/// The days that have a log, newest first.
pub fn days(library_root: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(log_dir(library_root))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let date = name.strip_suffix(".json")?.to_string();
            is_date(&date).then_some(date)
        })
        .collect();
    out.sort();
    out.reverse();
    out
}

/// How long a day's log is kept, in months (the maintainer's choice,
/// 2026-12-29). Older days are deleted when the app opens.
pub const KEEP_MONTHS: u32 = 6;

/// The oldest day still kept on `today` (`YYYY-MM-DD`): the same day
/// [`KEEP_MONTHS`] months earlier. `None` when `today` isn't a date. On a
/// day the earlier month lacks (August 31 gives February 31) the dates
/// still compare as text, so February's last day goes and March 1 stays.
pub fn oldest_kept(today: &str) -> Option<String> {
    if !is_date(today) {
        return None;
    }
    let year: u32 = today[..4].parse().ok()?;
    let month: u32 = today[5..7].parse().ok()?;
    if !(1..=12).contains(&month) || year == 0 {
        return None;
    }
    let (year, month) = if month > KEEP_MONTHS {
        (year, month - KEEP_MONTHS)
    } else {
        (year - 1, month + 12 - KEEP_MONTHS)
    };
    Some(format!("{year:04}-{month:02}-{}", &today[8..]))
}

/// Deletes the days older than [`KEEP_MONTHS`] months before `today`.
/// Only files named as a day's log (`YYYY-MM-DD.json`) are touched;
/// anything else in the folder stays. A file that can't be deleted is
/// skipped. Returns how many were deleted.
pub fn remove_old_days(library_root: &Path, today: &str) -> usize {
    let Some(oldest) = oldest_kept(today) else {
        return 0;
    };
    let mut removed = 0;
    for date in days(library_root) {
        if date.as_str() >= oldest.as_str() {
            continue;
        }
        let Some(path) = day_path(library_root, &date) else {
            continue;
        };
        if path.is_file() && std::fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(time: &str, what: &str) -> LogEntry {
        LogEntry {
            kind: LogKind::Live,
            time: time.into(),
            part: "Opening hymn".into(),
            what: what.into(),
            slide: "Verse 1".into(),
            note: String::new(),
        }
    }

    #[test]
    fn days_are_kept_one_file_each() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert!(days(root).is_empty());
        assert!(load_day(root, "2026-12-26").unwrap().entries.is_empty());
        append(root, "2026-12-26", live("09:31:05", "73 Holy, Holy, Holy")).unwrap();
        let mut note = live("09:40:00", "73 Holy, Holy, Holy");
        note.kind = LogKind::Note;
        note.note = "  Verse 3 words were late  ".into();
        append(root, "2026-12-26", note).unwrap();
        append(root, "2027-01-02", live("14:05:00", "John 3:16 (KJV)")).unwrap();
        assert_eq!(days(root), ["2027-01-02", "2026-12-26"]);
        let log = load_day(root, "2026-12-26").unwrap();
        assert_eq!(log.entries.len(), 2);
        assert_eq!(log.entries[1].note, "Verse 3 words were late");
        assert!(day_path(root, "../x").is_none());
        assert!(append(root, "nope", live("1", "x")).is_err());
    }

    #[test]
    fn days_older_than_six_months_are_deleted() {
        assert_eq!(oldest_kept("2027-06-30").unwrap(), "2026-12-30");
        assert_eq!(oldest_kept("2027-03-15").unwrap(), "2026-09-15");
        assert_eq!(oldest_kept("2026-07-01").unwrap(), "2026-01-01");
        assert!(oldest_kept("not a date").is_none());
        assert!(oldest_kept("2027-13-01").is_none());

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for date in ["2026-06-01", "2026-12-29", "2026-12-30", "2027-06-29"] {
            append(root, date, live("09:00:00", "73 Holy, Holy, Holy")).unwrap();
        }
        let dir = log_dir(root);
        // Other files in the folder are never touched.
        std::fs::write(dir.join("notes.txt"), "keep").unwrap();
        std::fs::write(dir.join("2020-01-01.txt"), "keep").unwrap();
        std::fs::create_dir(dir.join("2020-01-02.json")).unwrap();

        assert_eq!(remove_old_days(root, "2027-06-30"), 2);
        assert_eq!(days(root), ["2027-06-29", "2026-12-30", "2020-01-02"]);
        assert!(dir.join("notes.txt").is_file());
        assert!(dir.join("2020-01-01.txt").is_file());
        assert!(dir.join("2020-01-02.json").is_dir());
        assert_eq!(remove_old_days(root, "2027-06-30"), 0);
        assert_eq!(remove_old_days(root, "nonsense"), 0);
        // A library with no log folder is fine.
        assert_eq!(remove_old_days(&root.join("none"), "2027-06-30"), 0);
    }

    #[test]
    fn the_log_reads_as_text() {
        let mut log = DayLog::new("2026-12-26");
        log.entries.push(live("09:31:05", "73 Holy, Holy, Holy"));
        log.entries.push(LogEntry {
            kind: LogKind::Note,
            note: "Words late".into(),
            ..live("13:02:00", "73 Holy, Holy, Holy")
        });
        let text = log.to_text("Sample Church");
        assert!(
            text.starts_with("Service log, Sample Church, 12/26/2026"),
            "{text}"
        );
        assert!(text.contains("9:31:05 AM  Live: Opening hymn · 73 Holy, Holy, Holy (Verse 1)"));
        assert!(text.contains(
            "1:02:00 PM  Note: Words late  [on Opening hymn · 73 Holy, Holy, Holy (Verse 1)]"
        ));
        assert!(DayLog::new("2026-12-26")
            .to_text("")
            .contains("Nothing was noted"));
        assert_eq!(clock("00:05"), "12:05 AM");
        assert_eq!(clock("12:00:01"), "12:00:01 PM");
    }
}
