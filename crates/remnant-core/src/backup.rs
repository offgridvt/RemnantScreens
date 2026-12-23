//! Backing up the library: the whole library folder as one `.zip` file.
//!
//! Settings → Library → Back up library… saves it wherever the church
//! chooses, named with the day's date. The zip holds one folder,
//! `RemnantScreens Library`, with everything in the library inside it, so
//! unzipping it gives a library folder that the app can open again.
//!
//! Left out: hidden files and folders (names starting with a dot, such as
//! `.DS_Store`, iCloud's placeholders and a PDF import still under way) and
//! the markers that say a schedule is open on a computer (`*.open`), which
//! belong to that moment and that computer. A file that can't be read (for
//! example one still in the cloud) is left out and named in the report.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// The folder inside the zip that holds the library.
pub const BACKUP_FOLDER: &str = "RemnantScreens Library";

/// What a backup holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupReport {
    /// Files in the zip.
    pub files: usize,
    /// Their size before compressing, in bytes.
    pub bytes: u64,
    /// Library files that could not be read, relative to the library.
    pub skipped: Vec<String>,
}

/// Files that are already compressed are stored as they are, which is as
/// small and much faster.
const STORED: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "heic", "mp4", "m4v", "mov", "webm", "mkv", "avi", "mp3",
    "m4a", "aac", "ogg", "zip", "pdf", "woff", "woff2",
];

/// Saves the library at `root` as a zip at `dest`. The zip is written next
/// to `dest` first and renamed into place when it is complete, so a backup
/// that fails part way never leaves a broken file under the chosen name.
pub fn backup_library(root: &Path, dest: &Path) -> Result<BackupReport, String> {
    if !root.is_dir() {
        return Err("The library folder can't be found.".into());
    }
    let is_zip = dest
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if !is_zip {
        return Err("The backup can only be saved as a .zip file.".into());
    }
    let dest_dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let inside = match (fs::canonicalize(root), fs::canonicalize(dest_dir)) {
        (Ok(r), Ok(d)) => d.starts_with(r),
        _ => false,
    };
    if inside {
        return Err(
            "Save the backup outside the library folder, so it isn't copied into itself and synced along with it."
                .into(),
        );
    }

    let mut files = Vec::new();
    collect(root, Path::new(""), &mut files)
        .map_err(|e| format!("Couldn't read the library folder: {e}"))?;
    files.sort();

    let part = dest.with_extension("zip.part");
    let result = write_zip(root, &files, &part);
    match result {
        Ok(report) => {
            fs::rename(&part, dest).map_err(|e| {
                let _ = fs::remove_file(&part);
                format!("Couldn't save the backup: {e}")
            })?;
            Ok(report)
        }
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(format!("Couldn't save the backup: {e}"))
        }
    }
}

/// The start of every automatic backup's file name.
pub const AUTO_PREFIX: &str = "RemnantScreens Library before ";

/// Pictures, videos, sounds, PDFs and fonts: an update never changes them,
/// so the automatic backup before an update leaves them out and stays small
/// and quick.
const MEDIA: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "heic", "bmp", "tif", "tiff", "mp4", "m4v", "mov", "webm",
    "mkv", "avi", "mp3", "m4a", "aac", "wav", "ogg", "pdf", "ttf", "otf", "woff", "woff2", "zip",
];

/// Whether `current` is a later app version than `last` (`0.10.0` after
/// `0.10.0-rc.1` after `0.9.0`). A version that can't be read counts as
/// later, so a backup is made rather than missed.
pub fn is_later_version(current: &str, last: &str) -> bool {
    fn parse(v: &str) -> Option<(u64, u64, u64, Option<String>)> {
        let (main, pre) = match v.trim().split_once('-') {
            Some((m, p)) => (m, Some(p.to_string())),
            None => (v.trim(), None),
        };
        let mut parts = main.split('.').map(|n| n.parse::<u64>());
        let version = (
            parts.next()?.ok()?,
            parts.next()?.ok()?,
            parts.next()?.ok()?,
        );
        parts
            .next()
            .is_none()
            .then_some((version.0, version.1, version.2, pre))
    }
    let (Some(c), Some(l)) = (parse(current), parse(last)) else {
        return current.trim() != last.trim();
    };
    match (c.0, c.1, c.2).cmp(&(l.0, l.1, l.2)) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        // The same number: a release is later than its test builds, and a
        // later test build (rc.2) than an earlier one (rc.1).
        std::cmp::Ordering::Equal => match (&c.3, &l.3) {
            (None, Some(_)) => true,
            (Some(cp), Some(lp)) => {
                pre_number(cp) > pre_number(lp) || (pre_number(cp) == pre_number(lp) && cp > lp)
            }
            _ => false,
        },
    }
}

/// The number at the end of a pre-release name (`rc.2` is 2).
fn pre_number(pre: &str) -> u64 {
    pre.rsplit(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Saves the library at `root` as a zip in `dir` before a newer version of
/// the app first uses it, named `RemnantScreens Library before <version>
/// (<date>).zip`. It holds the library's settings, schedules, songs, slides
/// and other files an update might change, and leaves out pictures, videos,
/// sounds, PDFs and fonts, and files still in the cloud. Only the newest
/// `keep` automatic backups in `dir` are kept. Returns the zip's path.
pub fn auto_backup(root: &Path, dir: &Path, version: &str, keep: usize) -> Result<PathBuf, String> {
    if !root.is_dir() {
        return Err("The library folder can't be found.".into());
    }
    fs::create_dir_all(dir).map_err(|e| format!("Couldn't make the backups folder: {e}"))?;
    let mut files = Vec::new();
    collect(root, Path::new(""), &mut files)
        .map_err(|e| format!("Couldn't read the library folder: {e}"))?;
    files.retain(|rel| {
        let media = rel
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| MEDIA.iter().any(|m| m.eq_ignore_ascii_case(e)));
        !media && crate::sync::file_state(&root.join(rel)) == crate::sync::FileState::Present
    });
    files.sort();
    let version: String = version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
        .collect();
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0) as i64;
    let (y, m, d) = civil_from_days(days);
    let dest = dir.join(format!("{AUTO_PREFIX}{version} ({y:04}-{m:02}-{d:02}).zip"));
    let part = dest.with_extension("zip.part");
    match write_zip(root, &files, &part) {
        Ok(_) => fs::rename(&part, &dest).map_err(|e| {
            let _ = fs::remove_file(&part);
            format!("Couldn't save the backup: {e}")
        })?,
        Err(e) => {
            let _ = fs::remove_file(&part);
            return Err(format!("Couldn't save the backup: {e}"));
        }
    }
    prune(dir, keep, &dest);
    Ok(dest)
}

/// Deletes automatic backups in `dir` beyond the newest `keep` (never the
/// one just made).
fn prune(dir: &Path, keep: usize, newest: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut backups: Vec<(SystemTime, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(AUTO_PREFIX) && n.ends_with(".zip"))
        })
        .map(|p| {
            let time = fs::metadata(&p)
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            (time, p)
        })
        .collect();
    backups.sort_by_key(|b| std::cmp::Reverse(b.0));
    for (_, path) in backups.into_iter().skip(keep.max(1)) {
        if path != newest {
            let _ = fs::remove_file(path);
        }
    }
}

/// Every file under `dir` to back up, relative to the library.
fn collect(dir: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_text = name.to_string_lossy();
        if name_text.starts_with('.') || name_text.ends_with(".open") {
            continue;
        }
        // Links are not followed, so a link can't pull in files from
        // outside the library or loop forever.
        let kind = entry.file_type()?;
        let path = rel.join(&name);
        if kind.is_dir() {
            collect(&entry.path(), &path, out)?;
        } else if kind.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn write_zip(root: &Path, files: &[PathBuf], part: &Path) -> io::Result<BackupReport> {
    let mut zip = ZipWriter::new(BufWriter::new(File::create(part)?));
    let mut report = BackupReport {
        files: 0,
        bytes: 0,
        skipped: Vec::new(),
    };
    zip.add_directory(format!("{BACKUP_FOLDER}/"), SimpleFileOptions::default())?;
    for rel in files {
        let name = zip_name(rel);
        let full = root.join(rel);
        let mut file = match File::open(&full) {
            Ok(f) => f,
            Err(_) => {
                report.skipped.push(name);
                continue;
            }
        };
        let meta = file.metadata()?;
        let stored = rel
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| STORED.iter().any(|s| s.eq_ignore_ascii_case(e)));
        let mut options = SimpleFileOptions::default()
            .compression_method(if stored {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            })
            .large_file(meta.len() >= u32::MAX as u64);
        if let Some(time) = meta.modified().ok().and_then(zip_time) {
            options = options.last_modified_time(time);
        }
        zip.start_file(format!("{BACKUP_FOLDER}/{name}"), options)?;
        match io::copy(&mut file, &mut zip) {
            Ok(n) => {
                report.files += 1;
                report.bytes += n;
            }
            // A file that stops part way (a cloud file that failed to
            // download) can't be taken back out of the zip, so the backup
            // fails rather than holding half a file.
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!("{name} could not be read ({e})"),
                ))
            }
        }
    }
    zip.finish()?.flush()?;
    Ok(report)
}

/// A library path as a zip entry name, with forward slashes.
fn zip_name(rel: &Path) -> String {
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// A file's time for the zip (in UTC; zip times have no time zone).
fn zip_time(time: SystemTime) -> Option<DateTime> {
    let secs = time.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    DateTime::from_date_and_time(
        u16::try_from(y).ok()?,
        m,
        d,
        (rest / 3600) as u8,
        (rest % 3600 / 60) as u8,
        (rest % 60) as u8,
    )
    .ok()
}

/// The calendar date of a day counted from 1970-01-01 (Howard Hinnant's
/// method for the proleptic Gregorian calendar).
fn civil_from_days(days: i64) -> (i64, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn library() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("lib");
        fs::create_dir_all(root.join("schedules")).unwrap();
        fs::create_dir_all(root.join("media/Talk")).unwrap();
        fs::create_dir_all(root.join("media/.import-123")).unwrap();
        fs::write(root.join("library.json"), b"{\"format\":\"x\"}").unwrap();
        fs::write(root.join("schedules/2026-12-19 Sabbath.rsched"), b"{}").unwrap();
        fs::write(
            root.join("schedules/2026-12-19 Sabbath.rsched.open"),
            b"marker",
        )
        .unwrap();
        fs::write(root.join("media/Talk/page-001.png"), b"png bytes").unwrap();
        fs::write(root.join("media/.import-123/page-001.png"), b"half").unwrap();
        fs::write(root.join(".DS_Store"), b"mac").unwrap();
        tmp
    }

    #[test]
    fn later_versions() {
        assert!(is_later_version("0.10.0", "0.9.0"));
        assert!(is_later_version("0.10.0-rc.1", "0.9.0"));
        assert!(is_later_version("0.10.0", "0.10.0-rc.1"));
        assert!(is_later_version("0.10.0-rc.10", "0.10.0-rc.2"));
        assert!(is_later_version("1.0.0", "0.99.9"));
        assert!(!is_later_version("0.9.0", "0.10.0"));
        assert!(!is_later_version("0.10.0", "0.10.0"));
        assert!(!is_later_version("0.10.0-rc.1", "0.10.0"));
        assert!(is_later_version("0.10.0", "something else"));
    }

    #[test]
    fn the_automatic_backup_leaves_out_pictures_and_keeps_the_newest() {
        let tmp = library();
        let root = tmp.path().join("lib");
        let dir = tmp.path().join("backups");
        let made = auto_backup(&root, &dir, "0.10.0-rc.1", 2).unwrap();
        let name = made.file_name().unwrap().to_string_lossy().to_string();
        assert!(
            name.starts_with("RemnantScreens Library before 0.10.0-rc.1 ("),
            "{name}"
        );
        let zip = zip::ZipArchive::new(File::open(&made).unwrap()).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().to_string()).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "RemnantScreens Library/",
                "RemnantScreens Library/library.json",
                "RemnantScreens Library/schedules/2026-12-19 Sabbath.rsched",
            ]
        );
        // Older automatic backups beyond the newest two are deleted; other
        // files in the folder are left alone.
        fs::write(
            dir.join(format!("{AUTO_PREFIX}0.8.0 (2026-01-01).zip")),
            b"old",
        )
        .unwrap();
        fs::write(dir.join("notes.txt"), b"mine").unwrap();
        let old = fs::File::options()
            .write(true)
            .open(dir.join(format!("{AUTO_PREFIX}0.8.0 (2026-01-01).zip")))
            .unwrap();
        old.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1_000_000))
            .unwrap();
        drop(old);
        auto_backup(&root, &dir, "0.10.0", 2).unwrap();
        let mut left: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        left.sort();
        assert_eq!(left.len(), 3, "{left:?}");
        assert!(left.iter().any(|n| n == "notes.txt"));
        assert!(!left.iter().any(|n| n.contains("0.8.0")));
    }

    #[test]
    fn the_whole_library_goes_into_one_folder_in_the_zip() {
        let tmp = library();
        let root = tmp.path().join("lib");
        let dest = tmp.path().join("backup.zip");
        let report = backup_library(&root, &dest).unwrap();
        assert_eq!(report.files, 3);
        assert!(report.skipped.is_empty());
        assert!(!tmp.path().join("backup.zip.part").exists());

        let mut zip = zip::ZipArchive::new(File::open(&dest).unwrap()).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().to_string()).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "RemnantScreens Library/",
                "RemnantScreens Library/library.json",
                "RemnantScreens Library/media/Talk/page-001.png",
                "RemnantScreens Library/schedules/2026-12-19 Sabbath.rsched",
            ]
        );
        let mut text = String::new();
        zip.by_name("RemnantScreens Library/library.json")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "{\"format\":\"x\"}");
    }

    #[test]
    fn a_backup_is_a_zip_saved_outside_the_library() {
        let tmp = library();
        let root = tmp.path().join("lib");
        assert!(backup_library(&root, &tmp.path().join("backup.txt"))
            .unwrap_err()
            .contains(".zip"));
        let err = backup_library(&root, &root.join("media/backup.zip")).unwrap_err();
        assert!(err.contains("outside the library"));
        assert!(!root.join("media/backup.zip").exists());
    }

    #[test]
    fn days_become_calendar_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_806), (2026, 12, 19));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}
