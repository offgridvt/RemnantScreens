//! A small log file for problem reports. It holds the app's own warnings
//! and crashes, never the church's content (no song words, schedules or
//! names). Kept in the app's log folder as `remnantscreens.log`; when it
//! passes about 1 MB it becomes `remnantscreens.old.log` and a new one
//! starts, so at most about 2 MB is kept.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::OnceLock;

const LIMIT: u64 = 1024 * 1024;

static LOG: OnceLock<Mutex<PathBuf>> = OnceLock::new();

pub fn log_path(dir: &Path) -> PathBuf {
    dir.join("remnantscreens.log")
}

fn old_path(dir: &Path) -> PathBuf {
    dir.join("remnantscreens.old.log")
}

/// Starts the log in `dir` and records crashes (panics) in it.
pub fn init(dir: &Path) {
    let _ = fs::create_dir_all(dir);
    let _ = LOG.set(Mutex::new(log_path(dir)));
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        write("crash", &format!("{message}{place}"));
        default_hook(info);
    }));
    write(
        "start",
        &format!(
            "RemnantScreens {} on {} {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
}

fn write(level: &str, message: &str) {
    let line = format!(
        "{} {level}: {message}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    );
    eprint!("{line}");
    let Some(lock) = LOG.get() else { return };
    let path = lock.lock().unwrap_or_else(|e| e.into_inner());
    if fs::metadata(&*path).is_ok_and(|m| m.len() > LIMIT) {
        if let Some(dir) = path.parent() {
            let _ = fs::rename(&*path, old_path(dir));
        }
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&*path) {
        let _ = file.write_all(line.as_bytes());
    }
}

pub fn warn(message: &str) {
    write("warning", message);
}

/// Only used on macOS for now (where the sanctuary window is placed).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn info(message: &str) {
    write("info", message);
}

/// The log as text, older part first, for a problem report.
pub fn read_all(dir: &Path) -> String {
    let mut text = String::new();
    for path in [old_path(dir), log_path(dir)] {
        if let Ok(part) = fs::read_to_string(path) {
            text.push_str(&part);
        }
    }
    text
}
