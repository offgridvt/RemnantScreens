//! Picking up after the app closed by surprise, and the automatic library
//! backup before an update (0.10.0).
//!
//! While the app runs, `running.json` in the app's settings folder says
//! which schedule is open and what is live (`remnant_core::recovery`). It is
//! written on a thread of its own after each change, so Next never waits
//! for it, and deleted when the app quits normally. When it is still there
//! at the next start, the app opens that schedule again and the studio
//! picks what was live, for the operator to send again with Go live. The
//! sanctuary screen starts on the default slide meanwhile, as always.
//!
//! The first time a newer version of the app opens the library on this
//! computer, a backup of it is saved first, in `library-backups` in the
//! app's data folder (`remnant_core::backup::auto_backup`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

use remnant_core::items::ItemRef;
use remnant_core::recovery::{self, Running};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::state::Inner;

/// How many automatic backups are kept.
const KEEP_BACKUPS: usize = 3;

/// Where `running.json` is, once the app has started.
static FILE: OnceLock<PathBuf> = OnceLock::new();
/// The writer thread's inbox.
static WRITER: Mutex<Option<Sender<String>>> = Mutex::new(None);
/// The text last sent to the writer, so the same state isn't written twice.
static LAST: Mutex<String> = Mutex::new(String::new());
/// Set as the app quits, so nothing writes the file again after it is deleted.
static QUITTING: AtomicBool = AtomicBool::new(false);
/// What the studio picks after a surprise close, until it asks once.
static PICK_UP: Mutex<Option<PickUp>> = Mutex::new(None);

/// What the studio shows after the app closed by surprise.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickUp {
    /// What was live, to pick (not to send) again.
    pub item: Option<ItemRef>,
    pub entry: Option<String>,
    pub slide: usize,
    /// One or two sentences for the status bar.
    pub message: String,
}

/// The file's path in the app's settings folder.
pub fn file_in(config_dir: &Path) -> PathBuf {
    config_dir.join("running.json")
}

/// Called as the app starts, with the library already loaded: reads what a
/// run that didn't quit left, opens its schedule again, and starts the
/// thread that keeps the file current.
pub fn start(inner: &mut Inner, file: PathBuf) {
    if let Some(left) = recovery::take(&file) {
        crate::log::warn("RemnantScreens didn't quit normally last time; picking up where it was");
        pick_up(inner, left);
    }
    let _ = FILE.set(file.clone());
    let (send, receive) = channel::<String>();
    *WRITER.lock().unwrap_or_else(|e| e.into_inner()) = Some(send);
    let _ = std::thread::Builder::new()
        .name("running-file".into())
        .spawn(move || {
            while let Ok(mut json) = receive.recv() {
                // Only the newest state matters.
                while let Ok(newer) = receive.try_recv() {
                    json = newer;
                }
                if QUITTING.load(Ordering::SeqCst) {
                    break;
                }
                recovery::write(&file, &json);
            }
        });
}

fn pick_up(inner: &mut Inner, left: Running) {
    if left.is_empty() {
        return;
    }
    let closed = "RemnantScreens closed unexpectedly.";
    if let Some(pack) = &left.pack {
        let name = Path::new(pack)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "the pack".into());
        set_pick_up(PickUp {
            item: None,
            entry: None,
            slide: 0,
            message: format!(
                "{closed} The pack {name} was open: open it again with Open a pack…, and pick the part that was on the screen."
            ),
        });
        return;
    }
    let reopened = match &left.schedule {
        Some(file) => crate::schedules::reopen(inner, file),
        None => false,
    };
    let message = match (&left.schedule, reopened, &left.item) {
        (Some(_), true, Some(_)) => format!(
            "{closed} The schedule is open again, with what was on the screen picked: press Enter or click Go live to show it again."
        ),
        (Some(_), true, None) => format!("{closed} The schedule is open again."),
        (Some(file), false, _) => format!(
            "{closed} The schedule {} couldn't be opened again; open it from the order of service.",
            file.trim_end_matches(".rsched")
        ),
        (None, _, Some(_)) => format!(
            "{closed} What was on the screen is picked: press Enter or click Go live to show it again."
        ),
        (None, _, None) => return,
    };
    // A part of a schedule that didn't open again can't be picked.
    let usable = reopened || left.entry.is_none();
    set_pick_up(PickUp {
        item: if usable { left.item } else { None },
        entry: if usable { left.entry } else { None },
        slide: left.slide,
        message,
    });
}

fn set_pick_up(p: PickUp) {
    *PICK_UP.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
}

/// Notes what is open and live, after each change. Cheap: the file is
/// written on its own thread, and only when something changed.
pub fn note(inner: &Inner) {
    if QUITTING.load(Ordering::SeqCst) || FILE.get().is_none() {
        return;
    }
    let pack = inner.pack.as_ref().map(|p| p.file.display().to_string());
    let schedule = inner
        .schedule
        .as_ref()
        .filter(|s| !s.template && pack.is_none())
        .map(|s| s.file.clone());
    // During rehearsal nothing is on the sanctuary screen to pick up.
    let live = inner
        .live
        .item
        .as_ref()
        .filter(|l| !inner.rehearsal && l.item != ItemRef::DefaultSlide);
    let running = Running {
        schedule,
        pack,
        item: live.map(|l| l.item.clone()),
        entry: live.and_then(|l| l.schedule_entry.clone()),
        slide: live.map_or(0, |l| l.slide),
    };
    let json = running.to_json();
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if *last == json {
            return;
        }
        *last = json.clone();
    }
    if let Some(send) = WRITER.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = send.send(json);
    }
}

/// Called as the app quits normally: the next start is a fresh one.
pub fn finish() {
    QUITTING.store(true, Ordering::SeqCst);
    if let Some(file) = FILE.get() {
        recovery::clear(file);
    }
}

/// What the studio picks after a surprise close; given once.
#[tauri::command]
pub async fn take_pick_up() -> Result<Option<PickUp>, String> {
    Ok(PICK_UP.lock().unwrap_or_else(|e| e.into_inner()).take())
}

// ---------- the automatic backup before an update ----------

/// Saves a backup of the library when this version of the app is newer
/// than the one that last opened it on this computer. Called as the app
/// starts, before anything in the library is read or written. A failure is
/// logged and never stops the app.
pub fn backup_if_updated(inner: &mut Inner, root: &Path, dir: &Path) {
    let current = crate::commands::APP_VERSION;
    let updated = inner
        .computer
        .last_version
        .as_deref()
        .is_none_or(|last| remnant_core::backup::is_later_version(current, last));
    if updated {
        match remnant_core::backup::auto_backup(root, dir, current, KEEP_BACKUPS) {
            Ok(path) => crate::log::info(&format!(
                "saved a backup of the library before {current}: {}",
                path.file_name()
                    .map(|n| n.to_string_lossy())
                    .unwrap_or_default()
            )),
            Err(e) => crate::log::warn(&format!(
                "couldn't back up the library before {current}: {e}"
            )),
        }
    }
    note_version(inner);
}

/// Remembers that this version has used the library on this computer (also
/// when the operator picks a library, which is not an update).
pub fn note_version(inner: &mut Inner) {
    let current = crate::commands::APP_VERSION;
    let newer = inner
        .computer
        .last_version
        .as_deref()
        .is_none_or(|last| remnant_core::backup::is_later_version(current, last));
    if newer {
        inner.computer.last_version = Some(current.to_string());
    }
}

/// The folder of automatic backups.
pub fn backups_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|d| d.join("library-backups"))
}

/// Settings → Library: where the automatic backups are, and which there are.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoBackups {
    pub folder: String,
    pub backups: Vec<String>,
}

#[tauri::command]
pub async fn get_auto_backups(app: AppHandle) -> Result<AutoBackups, String> {
    let dir = backups_dir(&app).ok_or("The app's data folder can't be found.")?;
    let mut backups: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(remnant_core::backup::AUTO_PREFIX) && n.ends_with(".zip"))
                .collect()
        })
        .unwrap_or_default();
    backups.sort();
    backups.reverse();
    Ok(AutoBackups {
        folder: dir.display().to_string(),
        backups,
    })
}

/// Opens the folder of automatic backups in Finder or File Explorer.
#[tauri::command]
pub async fn show_auto_backups(app: AppHandle) -> Result<(), String> {
    let dir = backups_dir(&app).ok_or("The app's data folder can't be found.")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't make the backups folder: {e}"))?;
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(&dir).status();
    #[cfg(windows)]
    let result = std::process::Command::new("explorer").arg(&dir).status();
    #[cfg(not(any(target_os = "macos", windows)))]
    let result = std::process::Command::new("xdg-open").arg(&dir).status();
    result
        .map(|_| ())
        .map_err(|e| format!("Couldn't open the backups folder: {e}"))
}
