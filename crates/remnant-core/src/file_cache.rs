//! Keeps small library files in memory once read, and reads one again only
//! when it has changed on disk (or been replaced, as an edit from the other
//! computer or an atomic save does).
//!
//! Next, Previous and Go live read a few small files while the rest of the
//! app waits: the church settings, the announcements, the sermon template,
//! freeform sets and readings. On a local disk that is quick; in a cloud
//! library a file that is busy syncing can take a moment to read. With this
//! cache a press of Next only looks at each file's size and time (which
//! never downloads it) unless the file has changed.
//!
//! Only files read whole and successfully are kept; a missing or unreadable
//! file is tried again each time, so its error is reported as before.

use std::any::Any;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// What tells a file's versions apart: its size, its last change, and on
/// Unix-like systems which file it is (an atomic save makes a new one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    file: u64,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    #[cfg(unix)]
    let file = std::os::unix::fs::MetadataExt::ino(&meta);
    #[cfg(not(unix))]
    let file = 0;
    Some(Stamp {
        len: meta.len(),
        modified: meta.modified().ok(),
        file,
    })
}

type Entry = (Stamp, Arc<dyn Any + Send + Sync>);

fn entries() -> &'static Mutex<HashMap<(PathBuf, &'static str), Entry>> {
    static ENTRIES: std::sync::OnceLock<Mutex<HashMap<(PathBuf, &'static str), Entry>>> =
        std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The value read from `path` by `load`, from memory if the file is the same
/// as when it was last read. `kind` names what is read (one file can be
/// read as different things), and the value is cloned out, so the caller
/// may change it freely.
pub fn read<T, E>(
    path: &Path,
    kind: &'static str,
    load: impl FnOnce() -> Result<T, E>,
) -> Result<T, E>
where
    T: Clone + Send + Sync + 'static,
{
    let Some(before) = stamp(path) else {
        return load();
    };
    let key = (path.to_path_buf(), kind);
    {
        let map = entries().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((kept, value)) = map.get(&key) {
            if *kept == before {
                if let Some(value) = value.downcast_ref::<T>() {
                    return Ok(value.clone());
                }
            }
        }
    }
    let value = load()?;
    // Kept only if the file didn't change while it was being read.
    if stamp(path) == Some(before) {
        let mut map = entries().lock().unwrap_or_else(|e| e.into_inner());
        map.insert(key, (before, Arc::new(value.clone())));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn read_counting(path: &Path, reads: &Cell<u32>) -> Result<String, std::io::Error> {
        read(path, "test", || {
            reads.set(reads.get() + 1);
            fs::read_to_string(path)
        })
    }

    #[test]
    fn a_file_is_read_again_only_when_it_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a.json");
        fs::write(&path, "one").unwrap();
        let reads = Cell::new(0);
        assert_eq!(read_counting(&path, &reads).unwrap(), "one");
        assert_eq!(read_counting(&path, &reads).unwrap(), "one");
        assert_eq!(reads.get(), 1, "the second read comes from memory");

        // Replaced the way the app saves (a new file renamed over it), with
        // the same length: still seen.
        let temp = tmp.path().join("a.json.tmp");
        fs::write(&temp, "two").unwrap();
        fs::rename(&temp, &path).unwrap();
        assert_eq!(read_counting(&path, &reads).unwrap(), "two");
        assert_eq!(reads.get(), 2);

        // Written in place with a new length: seen too.
        fs::write(&path, "three!").unwrap();
        assert_eq!(read_counting(&path, &reads).unwrap(), "three!");
        assert_eq!(reads.get(), 3);
    }

    #[test]
    fn a_missing_file_is_tried_every_time() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("missing.json");
        let reads = Cell::new(0);
        assert!(read_counting(&path, &reads).is_err());
        assert!(read_counting(&path, &reads).is_err());
        assert_eq!(reads.get(), 2);
        fs::write(&path, "here now").unwrap();
        assert_eq!(read_counting(&path, &reads).unwrap(), "here now");
    }

    #[test]
    fn a_failed_read_is_not_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("bad.json");
        fs::write(&path, "x").unwrap();
        let first: Result<String, &str> = read(&path, "fails", || Err("unreadable"));
        assert!(first.is_err());
        let second: Result<String, &str> = read(&path, "fails", || Ok("read".into()));
        assert_eq!(second.unwrap(), "read");
    }

    #[test]
    fn one_file_read_as_two_kinds_keeps_both() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("b.json");
        fs::write(&path, "42").unwrap();
        let text: Result<String, ()> = read(&path, "text", || Ok("42".into()));
        let number: Result<u32, ()> = read(&path, "number", || Ok(42));
        assert_eq!(text.unwrap(), "42");
        assert_eq!(number.unwrap(), 42);
    }
}
