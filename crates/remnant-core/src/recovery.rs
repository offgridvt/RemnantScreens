//! Picking up after the app closed by surprise (0.10.0).
//!
//! While the app runs, a small file on this computer (`running.json`, beside
//! the computer settings, never in the library) says which schedule is open
//! and what is live. A normal quit deletes it. If the file is still there
//! when the app starts, the app closed without quitting (a crash, a force
//! quit or the power going off), so the app opens that schedule again and
//! picks the part and slide that were live, for the operator to send again.
//! The sanctuary screen starts on the default slide meanwhile, as always.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::items::ItemRef;
use crate::library::{is_plain_file_name, write_atomic};

/// What was open and live, as last written while the app ran.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Running {
    /// The schedule's file name in the library's `schedules/` folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    /// The pack file that was open instead, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack: Option<String>,
    /// What was live (never the default slide).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemRef>,
    /// The schedule entry it came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    /// Its slide, counted from 0.
    pub slide: usize,
}

impl Running {
    /// The file's text.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Whether there is anything worth opening again.
    pub fn is_empty(&self) -> bool {
        self.schedule.is_none() && self.pack.is_none() && self.item.is_none()
    }
}

/// Reads and deletes the file left by a run that didn't quit, so a problem
/// in what it names can't stop the app at every start. `None` when the last
/// run quit normally (or the file can't be read).
pub fn take(path: &Path) -> Option<Running> {
    let raw = fs::read_to_string(path).ok()?;
    let _ = fs::remove_file(path);
    let running: Running = serde_json::from_str(&raw).ok()?;
    // A schedule name is only a plain file name inside `schedules/`.
    let schedule = running.schedule.filter(|f| is_plain_file_name(f));
    Some(Running {
        schedule,
        ..running
    })
}

/// Writes the file. A failure is ignored: picking up after a crash is a
/// help, never something that may stop the service.
pub fn write(path: &Path, json: &str) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = write_atomic(path, json.as_bytes());
}

/// Deletes the file, when the app quits normally.
pub fn clear(path: &Path) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rs-recovery-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_left_file_is_read_once() {
        let dir = temp();
        let path = dir.join("running.json");
        assert_eq!(take(&path), None);
        let running = Running {
            schedule: Some("2026-12-26.rsched".into()),
            pack: None,
            item: Some(ItemRef::Hymn { number: 73 }),
            entry: Some("b8d4fa6bb882f517".into()),
            slide: 2,
        };
        write(&path, &running.to_json());
        assert_eq!(take(&path), Some(running));
        // Gone once read, so a second start doesn't open it again.
        assert_eq!(take(&path), None);
        write(&path, &Running::default().to_json());
        clear(&path);
        assert!(!path.exists());
    }

    #[test]
    fn a_schedule_name_with_a_path_is_dropped() {
        let dir = temp();
        let path = dir.join("running.json");
        write(&path, r#"{"schedule":"../x.rsched","slide":0}"#);
        assert_eq!(take(&path), Some(Running::default()));
        write(&path, r#"{"schedule":"C:x.rsched","slide":0}"#);
        assert_eq!(take(&path), Some(Running::default()));
        write(&path, "not json");
        assert_eq!(take(&path), None);
        assert!(Running::default().is_empty());
    }
}
