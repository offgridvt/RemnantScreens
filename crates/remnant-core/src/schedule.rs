//! Orders of service: weekly templates and each week's schedule.
//!
//! A template (`templates/Sabbath.rstemplate`) holds the usual order of
//! service. Each week's schedule (`schedules/2026-12-19 Sabbath.rsched`)
//! starts as a copy of a template and can then be changed freely without
//! changing the template. Both are plain JSON files in the library folder,
//! so they sync between the home and church computers. The format is in
//! `docs/FILE-FORMATS.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::items::ItemRef;
use crate::library::{is_plain_file_name, read_json, safe_file_name, write_json, LibraryError};
use crate::look::TextStyle;
use crate::output::Transition;

pub const SCHEDULE_EXTENSION: &str = "rsched";
pub const TEMPLATE_EXTENSION: &str = "rstemplate";
const FORMAT_NAME: &str = "remnantscreens-schedule";
/// The schedule format this version writes and understands.
pub const FORMAT_VERSION: u32 = 1;

/// Per-entry choices that override the defaults for its content type.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EntryOptions {
    /// A different transition for this item only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<Transition>,
    /// A different background for this item only (a path inside the library).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// Leave the CCLI credit line off this song.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hide_credit: bool,
    /// Its own font, color, alignment and size instead of the style for
    /// its kind of slide.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_style: Option<TextStyle>,
}

impl EntryOptions {
    pub fn is_default(&self) -> bool {
        *self == EntryOptions::default()
    }
}

/// One line of an order of service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEntry {
    /// Stays the same when entries are moved, so the studio window can
    /// follow an entry. A missing id is filled in when the file is read.
    #[serde(default)]
    pub id: String,
    /// What this part of the service is called, e.g. "Opening hymn". May be
    /// empty, in which case the item's own name is shown.
    #[serde(default)]
    pub label: String,
    /// What to show. `None` is a slot still to be filled (e.g. "Opening
    /// hymn" before the number is chosen) or a part with nothing to show
    /// (e.g. "Prayer"); Next skips it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemRef>,
    #[serde(default, skip_serializing_if = "EntryOptions::is_default")]
    pub options: EntryOptions,
}

impl ScheduleEntry {
    pub fn new(label: impl Into<String>, item: Option<ItemRef>) -> ScheduleEntry {
        ScheduleEntry {
            id: new_id(),
            label: label.into(),
            item,
            options: EntryOptions::default(),
        }
    }
}

/// A schedule or a template. Templates have no date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub format: String,
    pub format_version: u32,
    /// E.g. "Sabbath" or "Week of Prayer".
    pub title: String,
    /// The service date, `YYYY-MM-DD`. Empty for templates.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    /// The template this schedule was made from, for information only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub template: String,
    pub entries: Vec<ScheduleEntry>,
}

/// A schedule or template file found in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleSummary {
    /// File name, e.g. "2026-12-19 Sabbath.rsched".
    pub file: String,
    pub title: String,
    pub date: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ScheduleError {
    #[error(transparent)]
    Library(#[from] LibraryError),
    #[error("{0} is not a RemnantScreens schedule")]
    NotASchedule(String),
    #[error("this schedule was saved by a newer version of RemnantScreens; please update the app")]
    TooNew,
    #[error("there is no file called {0}")]
    Missing(String),
    #[error("Give the template a name.")]
    NoName,
    #[error("{0} is not a template file.")]
    NotATemplateFile(String),
    #[error("{0} is not a schedule file.")]
    NotAScheduleFile(String),
    #[error("Could not change {file}: {source}")]
    Io {
        file: String,
        #[source]
        source: std::io::Error,
    },
}

/// A date as people read it, MM/DD/YYYY. Dates are kept as YYYY-MM-DD in
/// files and file names; anything else is returned as it is.
pub fn show_date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [y, m, d]
            if y.len() == 4
                && m.len() == 2
                && d.len() == 2
                && iso.chars().all(|c| c.is_ascii_digit() || c == '-') =>
        {
            format!("{m}/{d}/{y}")
        }
        _ => iso.to_string(),
    }
}

/// A new entry id, unique enough for one library.
pub fn new_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!(
        "{:x}",
        nanos.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ n.rotate_left(32) ^ std::process::id() as u64
    )
}

impl Schedule {
    pub fn new(title: impl Into<String>, date: impl Into<String>) -> Schedule {
        Schedule {
            format: FORMAT_NAME.to_string(),
            format_version: FORMAT_VERSION,
            title: title.into(),
            date: date.into(),
            template: String::new(),
            entries: Vec::new(),
        }
    }

    /// A new week's schedule copied from a template. Entries get new ids, so
    /// the schedule and the template never share anything.
    pub fn from_template(template: &Schedule, template_file: &str, date: &str) -> Schedule {
        let mut s = template.clone();
        s.date = date.to_string();
        s.template = template_file
            .strip_suffix(&format!(".{TEMPLATE_EXTENSION}"))
            .unwrap_or(template_file)
            .to_string();
        for e in &mut s.entries {
            e.id = new_id();
        }
        s
    }

    /// This schedule as a template: the same entries, no date.
    pub fn as_template(&self, title: &str) -> Schedule {
        let mut t = self.clone();
        t.title = title.to_string();
        t.date = String::new();
        t.template = String::new();
        t
    }

    /// The suggested file name: "2026-12-19 Sabbath.rsched" for a schedule,
    /// "Sabbath.rstemplate" for a template.
    pub fn file_name(&self, template: bool) -> String {
        if template {
            format!("{}.{TEMPLATE_EXTENSION}", safe_file_name(&self.title))
        } else if self.date.is_empty() {
            format!("{}.{SCHEDULE_EXTENSION}", safe_file_name(&self.title))
        } else {
            format!(
                "{}.{SCHEDULE_EXTENSION}",
                safe_file_name(&format!("{} {}", self.date, self.title))
            )
        }
    }

    /// The schedule entries' items in order, for Next and Previous.
    pub fn items(&self) -> Vec<Option<ItemRef>> {
        self.entries.iter().map(|e| e.item.clone()).collect()
    }

    pub fn load(path: &Path) -> Result<Schedule, ScheduleError> {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut schedule: Schedule =
            read_json(path)?.ok_or(ScheduleError::Missing(name.clone()))?;
        if schedule.format != FORMAT_NAME {
            return Err(ScheduleError::NotASchedule(name));
        }
        if schedule.format_version > FORMAT_VERSION {
            return Err(ScheduleError::TooNew);
        }
        // Ids must be unique for Next and Previous to follow the right entry.
        let mut seen = std::collections::HashSet::new();
        for e in &mut schedule.entries {
            if e.id.is_empty() || !seen.insert(e.id.clone()) {
                e.id = new_id();
                seen.insert(e.id.clone());
            }
        }
        Ok(schedule)
    }

    pub fn save(&self, path: &Path) -> Result<(), ScheduleError> {
        Ok(write_json(path, self)?)
    }
}

/// The starter template made in a new library, from the plan's typical
/// Sabbath order. The first church's real order of service replaces it.
pub fn starter_template() -> Schedule {
    let mut t = Schedule::new("Sabbath", "");
    for (label, item) in [
        ("Welcome", Some(ItemRef::DefaultSlide)),
        ("Announcements", Some(ItemRef::Announcements)),
        ("Opening hymn", None),
        ("Scripture reading", None),
        ("Prayer", None),
        ("Hymn", None),
        ("Children's story", None),
        ("Sermon", None),
        ("Closing hymn", None),
        ("Closing", Some(ItemRef::DefaultSlide)),
    ] {
        t.entries.push(ScheduleEntry::new(label, item));
    }
    t
}

/// Lists the schedule (`.rsched`) or template (`.rstemplate`) files in a
/// folder. Schedules are newest date first; templates by title. Files that
/// can't be read are left out.
pub fn list(dir: &Path, templates: bool) -> Vec<ScheduleSummary> {
    let ext = if templates {
        TEMPLATE_EXTENSION
    } else {
        SCHEDULE_EXTENSION
    };
    let mut out: Vec<ScheduleSummary> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            if file.starts_with('.') || Path::new(&file).extension()? != ext {
                return None;
            }
            let s = Schedule::load(&e.path()).ok()?;
            Some(ScheduleSummary {
                file,
                title: s.title,
                date: s.date,
            })
        })
        .collect();
    if templates {
        out.sort_by_key(|s| s.title.to_lowercase());
    } else {
        out.sort_by(|a, b| b.date.cmp(&a.date).then(a.title.cmp(&b.title)));
    }
    out
}

/// The schedules and templates (by title, templates marked as such) that
/// use `item`, for the "it's still in a schedule" warning before it is
/// deleted. Files that can't be read are left out.
pub fn uses_of(schedules_dir: &Path, templates_dir: &Path, item: &ItemRef) -> Vec<String> {
    let mut out = Vec::new();
    for (dir, templates) in [(schedules_dir, false), (templates_dir, true)] {
        for summary in list(dir, templates) {
            let Ok(s) = Schedule::load(&dir.join(&summary.file)) else {
                continue;
            };
            if s.entries.iter().any(|e| e.item.as_ref() == Some(item)) {
                out.push(if templates {
                    format!("the {} template", s.title)
                } else if s.date.is_empty() {
                    s.title
                } else {
                    format!("{} {}", show_date(&s.date), s.title)
                });
            }
        }
    }
    out
}

/// Takes `item` out of every schedule and template: each part that showed
/// it is left in place with nothing in it (named after the item if it had
/// no name of its own). Returns how many files changed.
pub fn clear_item_everywhere(
    schedules_dir: &Path,
    templates_dir: &Path,
    item: &ItemRef,
) -> Result<usize, ScheduleError> {
    let mut changed = 0;
    for (dir, templates) in [(schedules_dir, false), (templates_dir, true)] {
        for summary in list(dir, templates) {
            let path = dir.join(&summary.file);
            let Ok(mut s) = Schedule::load(&path) else {
                continue;
            };
            if clear_item(&mut s, item) {
                s.save(&path)?;
                changed += 1;
            }
        }
    }
    Ok(changed)
}

/// Takes `item` out of one schedule; true when anything changed.
pub fn clear_item(schedule: &mut Schedule, item: &ItemRef) -> bool {
    let mut any = false;
    for e in &mut schedule.entries {
        if e.item.as_ref() == Some(item) {
            if e.label.trim().is_empty() {
                e.label = item.describe();
            }
            e.item = None;
            any = true;
        }
    }
    any
}

/// Checks that `file` is a plain template file name (no folders or drive,
/// not hidden) and returns its full path inside `dir`. Use it before joining a
/// name that came from the web UI onto the templates folder.
pub fn template_path(dir: &Path, file: &str) -> Result<PathBuf, ScheduleError> {
    let plain = is_plain_file_name(file)
        && Path::new(file)
            .extension()
            .is_some_and(|e| e == TEMPLATE_EXTENSION);
    if !plain {
        return Err(ScheduleError::NotATemplateFile(file.to_string()));
    }
    let path = dir.join(file);
    if !path.exists() {
        return Err(ScheduleError::Missing(file.to_string()));
    }
    Ok(path)
}

fn summary(path: &Path, schedule: &Schedule) -> ScheduleSummary {
    ScheduleSummary {
        file: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        title: schedule.title.clone(),
        date: schedule.date.clone(),
    }
}

fn clean_title(title: &str) -> Result<&str, ScheduleError> {
    let title = title.trim();
    if title.is_empty() {
        Err(ScheduleError::NoName)
    } else {
        Ok(title)
    }
}

/// Copies template `file` in `dir` to a new template called `title`. The
/// copy's entries get new ids, so the two never share anything.
pub fn duplicate_template(
    dir: &Path,
    file: &str,
    title: &str,
) -> Result<ScheduleSummary, ScheduleError> {
    let title = clean_title(title)?;
    let mut copy = Schedule::load(&template_path(dir, file)?)?;
    copy.title = title.to_string();
    for e in &mut copy.entries {
        e.id = new_id();
    }
    let path = unused_path(dir, &copy.file_name(true));
    copy.save(&path)?;
    Ok(summary(&path, &copy))
}

/// Renames template `file` in `dir` to `title`. The file is renamed to
/// match ("Week of Prayer.rstemplate"); schedules made from it are not
/// changed. Returns the new file name and title.
pub fn rename_template(
    dir: &Path,
    file: &str,
    title: &str,
) -> Result<ScheduleSummary, ScheduleError> {
    let title = clean_title(title)?;
    let old = template_path(dir, file)?;
    let mut template = Schedule::load(&old)?;
    template.title = title.to_string();
    let wanted = template.file_name(true);
    // Keep the same file when the name doesn't change it (or only its
    // capitals change, which some file systems treat as the same name).
    let path = if wanted.eq_ignore_ascii_case(file) {
        old.clone()
    } else {
        unused_path(dir, &wanted)
    };
    template.save(&path)?;
    if path != old {
        fs::remove_file(&old).map_err(|source| ScheduleError::Io {
            file: file.to_string(),
            source,
        })?;
    }
    Ok(summary(&path, &template))
}

/// Gives schedule `file` in `dir` (the schedules folder) a new name, and a
/// file name to match. Its date, parts and looks stay as they are. The
/// caller deals with an open marker (see the app's `rename_schedule`).
pub fn rename_schedule(
    dir: &Path,
    file: &str,
    title: &str,
) -> Result<ScheduleSummary, ScheduleError> {
    let title = clean_title(title)?;
    let old = schedule_path(dir, file)?;
    let mut schedule = Schedule::load(&old)?;
    schedule.title = title.to_string();
    let wanted = schedule.file_name(false);
    // Keep the same file when the name doesn't change it (or only its
    // capitals change, which some file systems treat as the same name).
    let path = if wanted.eq_ignore_ascii_case(file) {
        old.clone()
    } else {
        unused_path(dir, &wanted)
    };
    schedule.save(&path)?;
    if path != old {
        fs::remove_file(&old).map_err(|source| ScheduleError::Io {
            file: file.to_string(),
            source,
        })?;
    }
    Ok(summary(&path, &schedule))
}

/// Checks that `file` is a plain schedule file name (no folders or drive,
/// not hidden) and returns its full path inside `dir`.
pub fn schedule_path(dir: &Path, file: &str) -> Result<PathBuf, ScheduleError> {
    let plain = is_plain_file_name(file)
        && Path::new(file)
            .extension()
            .is_some_and(|e| e == SCHEDULE_EXTENSION);
    if !plain {
        return Err(ScheduleError::NotAScheduleFile(file.to_string()));
    }
    let path = dir.join(file);
    if !path.exists() {
        return Err(ScheduleError::Missing(file.to_string()));
    }
    Ok(path)
}

/// Deletes template `file` from `dir`. Schedules made from it are kept.
pub fn delete_template(dir: &Path, file: &str) -> Result<(), ScheduleError> {
    let path = template_path(dir, file)?;
    fs::remove_file(&path).map_err(|source| ScheduleError::Io {
        file: file.to_string(),
        source,
    })
}

/// Deletes the schedule `file` in `dir` (the schedules folder) and the
/// open marker beside it, if any.
pub fn delete_schedule(dir: &Path, file: &str) -> Result<(), ScheduleError> {
    let path = schedule_path(dir, file)?;
    fs::remove_file(&path).map_err(|source| ScheduleError::Io {
        file: file.to_string(),
        source,
    })?;
    let _ = fs::remove_file(crate::sync::marker_path(&path));
    Ok(())
}

/// A file name in `dir` based on `wanted` that is not taken yet:
/// "2026-12-19 Sabbath.rsched", then "2026-12-19 Sabbath 2.rsched"…
pub fn unused_path(dir: &Path, wanted: &str) -> PathBuf {
    let path = dir.join(wanted);
    if !path.exists() {
        return path;
    }
    let (stem, ext) = match wanted.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (wanted.to_string(), String::new()),
    };
    (2..)
        .map(|n| dir.join(format!("{stem} {n}{ext}")))
        .find(|p| !p.exists())
        .expect("some number is free")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Schedule {
        let mut s = Schedule::new("Sabbath", "2026-12-19");
        s.entries.push(ScheduleEntry::new(
            "Opening hymn",
            Some(ItemRef::Hymn { number: 73 }),
        ));
        s.entries.push(ScheduleEntry::new("Prayer", None));
        s.entries.push(ScheduleEntry::new(
            "Scripture reading",
            Some(ItemRef::Passage {
                reference: "Ps 23".into(),
                bible: None,
            }),
        ));
        s
    }

    #[test]
    fn dates_show_as_month_day_year() {
        assert_eq!(show_date("2026-12-19"), "12/19/2026");
        assert_eq!(show_date(""), "");
        assert_eq!(show_date("Christmas"), "Christmas");
        assert_eq!(show_date("2026-1-9"), "2026-1-9");
    }

    #[test]
    fn saves_and_opens_identically() {
        let tmp = tempfile::tempdir().unwrap();
        let s = sample();
        let path = tmp.path().join(s.file_name(false));
        assert!(path.ends_with("2026-12-19 Sabbath.rsched"));
        s.save(&path).unwrap();
        // Another computer opening the same file sees the same schedule.
        assert_eq!(Schedule::load(&path).unwrap(), s);
        let raw = fs::read_to_string(&path).unwrap();
        assert!(raw.contains("\"formatVersion\": 1"), "{raw}");
        assert!(raw.contains("\"kind\": \"hymn\""), "{raw}");
        // Options left at their defaults are not written.
        assert!(!raw.contains("options"), "{raw}");
    }

    #[test]
    fn missing_or_repeated_ids_are_filled_in() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("hand-made.rsched");
        fs::write(
            &path,
            r#"{"format":"remnantscreens-schedule","formatVersion":1,"title":"T","date":"","template":"",
                "entries":[{"label":"A"},{"id":"x","label":"B"},{"id":"x","label":"C"}]}"#,
        )
        .unwrap();
        let s = Schedule::load(&path).unwrap();
        let ids: std::collections::HashSet<_> = s.entries.iter().map(|e| e.id.clone()).collect();
        assert_eq!(ids.len(), 3);
        assert!(s.entries.iter().all(|e| !e.id.is_empty()));
        assert_eq!(s.entries[1].id, "x");
    }

    #[test]
    fn templates_copy_into_independent_schedules() {
        let template = sample().as_template("Sabbath");
        assert_eq!(template.date, "");
        assert_eq!(template.file_name(true), "Sabbath.rstemplate");
        let mut week = Schedule::from_template(&template, "Sabbath.rstemplate", "2026-12-26");
        assert_eq!(week.date, "2026-12-26");
        assert_eq!(week.template, "Sabbath");
        assert_eq!(week.entries.len(), 3);
        for (a, b) in week.entries.iter().zip(&template.entries) {
            assert_ne!(a.id, b.id);
            assert_eq!(a.label, b.label);
            assert_eq!(a.item, b.item);
        }
        // Changing the week does not change the template.
        week.entries.remove(0);
        assert_eq!(template.entries.len(), 3);
    }

    #[test]
    fn ids_are_unique() {
        let ids: std::collections::HashSet<String> = (0..1000).map(|_| new_id()).collect();
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn items_for_next_and_previous() {
        let items = sample().items();
        assert_eq!(items.len(), 3);
        assert!(items[1].is_none());
    }

    #[test]
    fn lists_schedules_newest_first_and_skips_others() {
        let tmp = tempfile::tempdir().unwrap();
        for date in ["2026-12-12", "2026-12-26", "2026-12-19"] {
            let mut s = sample();
            s.date = date.into();
            s.save(&tmp.path().join(s.file_name(false))).unwrap();
        }
        fs::write(tmp.path().join("notes.txt"), "x").unwrap();
        fs::write(tmp.path().join("broken.rsched"), "{").unwrap();
        fs::write(tmp.path().join(".hidden.rsched"), "{").unwrap();
        let dates: Vec<String> = list(tmp.path(), false)
            .into_iter()
            .map(|s| s.date)
            .collect();
        assert_eq!(dates, ["2026-12-26", "2026-12-19", "2026-12-12"]);
        assert!(list(tmp.path(), true).is_empty());
    }

    #[test]
    fn refuses_newer_or_foreign_files() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = sample();
        s.format_version = FORMAT_VERSION + 1;
        let p = tmp.path().join("new.rsched");
        s.save(&p).unwrap();
        assert!(matches!(Schedule::load(&p), Err(ScheduleError::TooNew)));
        fs::write(
            tmp.path().join("other.rsched"),
            r#"{"format":"x","formatVersion":1,"title":"t","entries":[]}"#,
        )
        .unwrap();
        assert!(matches!(
            Schedule::load(&tmp.path().join("other.rsched")),
            Err(ScheduleError::NotASchedule(_))
        ));
    }

    #[test]
    fn unused_paths_count_up() {
        let tmp = tempfile::tempdir().unwrap();
        let first = unused_path(tmp.path(), "A.rsched");
        assert!(first.ends_with("A.rsched"));
        fs::write(&first, "").unwrap();
        assert!(unused_path(tmp.path(), "A.rsched").ends_with("A 2.rsched"));
    }

    fn template_dir() -> (tempfile::TempDir, String) {
        let tmp = tempfile::tempdir().unwrap();
        let t = sample().as_template("Sabbath");
        t.save(&tmp.path().join(t.file_name(true))).unwrap();
        (tmp, "Sabbath.rstemplate".to_string())
    }

    #[test]
    fn duplicating_a_template_makes_an_independent_copy() {
        let (tmp, file) = template_dir();
        let copy = duplicate_template(tmp.path(), &file, "  Week of Prayer ").unwrap();
        assert_eq!(copy.file, "Week of Prayer.rstemplate");
        assert_eq!(copy.title, "Week of Prayer");
        let a = Schedule::load(&tmp.path().join(&file)).unwrap();
        let b = Schedule::load(&tmp.path().join(&copy.file)).unwrap();
        assert_eq!(a.title, "Sabbath");
        assert_eq!(a.entries.len(), b.entries.len());
        for (x, y) in a.entries.iter().zip(&b.entries) {
            assert_ne!(x.id, y.id);
            assert_eq!((&x.label, &x.item), (&y.label, &y.item));
        }
        // Copying again with the same name doesn't overwrite the first copy.
        let again = duplicate_template(tmp.path(), &file, "Week of Prayer").unwrap();
        assert_eq!(again.file, "Week of Prayer 2.rstemplate");
        assert_eq!(list(tmp.path(), true).len(), 3);
    }

    #[test]
    fn renaming_a_template_renames_its_file() {
        let (tmp, file) = template_dir();
        let renamed = rename_template(tmp.path(), &file, "Communion Sabbath").unwrap();
        assert_eq!(renamed.file, "Communion Sabbath.rstemplate");
        assert!(!tmp.path().join(&file).exists());
        let t = Schedule::load(&tmp.path().join(&renamed.file)).unwrap();
        assert_eq!(t.title, "Communion Sabbath");
        assert_eq!(t.entries.len(), 3);

        // Changing only the capitals keeps the same file.
        let same = rename_template(tmp.path(), &renamed.file, "communion sabbath").unwrap();
        assert_eq!(same.file, "Communion Sabbath.rstemplate");
        assert_eq!(same.title, "communion sabbath");
        assert_eq!(list(tmp.path(), true).len(), 1);

        // A name another template already uses gets a number.
        duplicate_template(tmp.path(), &same.file, "Sabbath").unwrap();
        let clash = rename_template(tmp.path(), &same.file, "Sabbath").unwrap();
        assert_eq!(clash.file, "Sabbath 2.rstemplate");
        assert_eq!(list(tmp.path(), true).len(), 2);
    }

    #[test]
    fn renaming_a_schedule_keeps_its_date_and_parts() {
        let tmp = tempfile::tempdir().unwrap();
        let s = sample();
        let file = s.file_name(false);
        assert_eq!(file, "2026-12-19 Sabbath.rsched");
        s.save(&tmp.path().join(&file)).unwrap();

        let renamed = rename_schedule(tmp.path(), &file, "  Communion Sabbath ").unwrap();
        assert_eq!(renamed.file, "2026-12-19 Communion Sabbath.rsched");
        assert_eq!(renamed.title, "Communion Sabbath");
        assert_eq!(renamed.date, "2026-12-19");
        assert!(!tmp.path().join(&file).exists());
        let after = Schedule::load(&tmp.path().join(&renamed.file)).unwrap();
        assert_eq!(after.title, "Communion Sabbath");
        assert_eq!(after.date, s.date);
        assert_eq!(after.entries, s.entries);

        // Changing only the capitals keeps the same file.
        let same = rename_schedule(tmp.path(), &renamed.file, "communion sabbath").unwrap();
        assert_eq!(same.file, renamed.file);
        assert_eq!(same.title, "communion sabbath");

        // A name another schedule that day already uses gets a number.
        sample().save(&tmp.path().join(&file)).unwrap();
        let clash = rename_schedule(tmp.path(), &same.file, "Sabbath").unwrap();
        assert_eq!(clash.file, "2026-12-19 Sabbath 2.rsched");
        assert!(tmp.path().join(&file).exists());

        // No empty names, no folders, nothing that isn't a schedule.
        assert!(matches!(
            rename_schedule(tmp.path(), &clash.file, "   "),
            Err(ScheduleError::NoName)
        ));
        for bad in ["../x.rsched", ".hidden.rsched", "Sabbath.rstemplate"] {
            assert!(matches!(
                rename_schedule(tmp.path(), bad, "New"),
                Err(ScheduleError::NotAScheduleFile(_))
            ));
        }
        assert!(matches!(
            rename_schedule(tmp.path(), "Gone.rsched", "New"),
            Err(ScheduleError::Missing(_))
        ));
    }

    #[test]
    fn deleting_a_template_removes_only_that_file() {
        let (tmp, file) = template_dir();
        let copy = duplicate_template(tmp.path(), &file, "Copy").unwrap();
        delete_template(tmp.path(), &file).unwrap();
        let left: Vec<String> = list(tmp.path(), true).into_iter().map(|t| t.file).collect();
        assert_eq!(left, [copy.file]);
        assert!(matches!(
            delete_template(tmp.path(), &file),
            Err(ScheduleError::Missing(_))
        ));
    }

    #[test]
    fn an_item_is_found_and_taken_out_of_schedules_and_templates() {
        let tmp = tempfile::tempdir().unwrap();
        let schedules = tmp.path().join("schedules");
        let templates = tmp.path().join("templates");
        fs::create_dir_all(&schedules).unwrap();
        fs::create_dir_all(&templates).unwrap();
        let slides = ItemRef::Freeform {
            file: "Baptism.rsfree".into(),
        };
        let mut sabbath = Schedule::new("Sabbath", "2026-12-19");
        sabbath.entries = vec![
            ScheduleEntry::new("Baptism", Some(slides.clone())),
            ScheduleEntry::new("", Some(slides.clone())),
            ScheduleEntry::new("Opening hymn", Some(ItemRef::Hymn { number: 73 })),
        ];
        sabbath
            .save(&schedules.join("2026-12-19 Sabbath.rsched"))
            .unwrap();
        let mut other = Schedule::new("Vespers", "2026-12-18");
        other.entries = vec![ScheduleEntry::new(
            "Hymn",
            Some(ItemRef::Hymn { number: 1 }),
        )];
        other
            .save(&schedules.join("2026-12-18 Vespers.rsched"))
            .unwrap();
        let mut template = Schedule::new("Baptism service", "");
        template.entries = vec![ScheduleEntry::new("Slides", Some(slides.clone()))];
        template
            .save(&templates.join("Baptism service.rstemplate"))
            .unwrap();

        assert_eq!(
            uses_of(&schedules, &templates, &slides),
            ["12/19/2026 Sabbath", "the Baptism service template"]
        );
        assert_eq!(
            clear_item_everywhere(&schedules, &templates, &slides).unwrap(),
            2
        );
        assert!(uses_of(&schedules, &templates, &slides).is_empty());

        let after = Schedule::load(&schedules.join("2026-12-19 Sabbath.rsched")).unwrap();
        let parts: Vec<_> = after
            .entries
            .iter()
            .map(|e| (e.label.as_str(), e.item.is_some()))
            .collect();
        assert_eq!(
            parts,
            [
                ("Baptism", false),
                ("Baptism", false),
                ("Opening hymn", true)
            ]
        );
        assert_eq!(
            clear_item_everywhere(&schedules, &templates, &slides).unwrap(),
            0
        );
    }

    #[test]
    fn deleting_a_schedule_removes_it_and_its_marker_only() {
        let tmp = tempfile::tempdir().unwrap();
        let keep = tmp.path().join("2026-12-12 Sabbath.rsched");
        let gone = tmp.path().join("2026-12-19 Sabbath.rsched");
        for p in [&keep, &gone] {
            fs::write(p, "{}").unwrap();
        }
        let marker = crate::sync::marker_path(&gone);
        fs::write(&marker, "{}").unwrap();
        delete_schedule(tmp.path(), "2026-12-19 Sabbath.rsched").unwrap();
        assert!(!gone.exists() && !marker.exists() && keep.exists());
        assert!(matches!(
            delete_schedule(tmp.path(), "2026-12-19 Sabbath.rsched"),
            Err(ScheduleError::Missing(_))
        ));
        for bad in [
            "../x.rsched",
            ".x.rsched",
            "Sabbath.rstemplate",
            "notes.txt",
        ] {
            assert!(
                matches!(
                    delete_schedule(tmp.path(), bad),
                    Err(ScheduleError::NotAScheduleFile(_))
                ),
                "{bad}"
            );
        }
    }

    #[test]
    fn plain_name_checks_refuse_paths_outside_the_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let inner = tmp.path().join("Templates");
        fs::create_dir(&inner).unwrap();
        // Files that do exist one folder up must still be refused.
        fs::write(tmp.path().join("x"), "{}").unwrap();
        fs::write(tmp.path().join("x.rstemplate"), "{}").unwrap();
        fs::write(tmp.path().join("x.rsched"), "{}").unwrap();
        for bad in [
            "../x",
            "../x.rstemplate",
            "..\\x.rstemplate",
            "/etc/x.rstemplate",
            ".x.rstemplate",
            "x.rsched",
            // A drive-relative name, which on Windows points outside the
            // folder it is joined onto.
            "C:x.rstemplate",
        ] {
            assert!(
                matches!(
                    template_path(&inner, bad),
                    Err(ScheduleError::NotATemplateFile(_))
                ),
                "{bad}"
            );
        }
        for bad in [
            "../x",
            "../x.rsched",
            "..\\x.rsched",
            "x.rstemplate",
            "C:x.rsched",
        ] {
            assert!(
                matches!(
                    schedule_path(&inner, bad),
                    Err(ScheduleError::NotAScheduleFile(_))
                ),
                "{bad}"
            );
        }
        fs::write(inner.join("Sabbath.rstemplate"), "{}").unwrap();
        assert_eq!(
            template_path(&inner, "Sabbath.rstemplate").unwrap(),
            inner.join("Sabbath.rstemplate")
        );
    }

    #[test]
    fn template_changes_refuse_bad_names() {
        let (tmp, file) = template_dir();
        for bad in [
            "../Sabbath.rstemplate",
            ".hidden.rstemplate",
            "notes.txt",
            "a/b.rstemplate",
        ] {
            assert!(matches!(
                delete_template(tmp.path(), bad),
                Err(ScheduleError::NotATemplateFile(_))
            ));
        }
        assert!(matches!(
            rename_template(tmp.path(), &file, "   "),
            Err(ScheduleError::NoName)
        ));
        assert!(matches!(
            duplicate_template(tmp.path(), &file, ""),
            Err(ScheduleError::NoName)
        ));
        assert!(tmp.path().join(&file).exists());
    }

    #[test]
    fn starter_template_has_the_typical_order() {
        let t = starter_template();
        assert_eq!(t.entries.first().unwrap().label, "Welcome");
        assert!(t.entries.iter().any(|e| e.label == "Sermon"));
        assert_eq!(t.entries.last().unwrap().item, Some(ItemRef::DefaultSlide));
    }
}
