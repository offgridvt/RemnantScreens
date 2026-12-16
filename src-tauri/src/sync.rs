//! Safety checks for a library that syncs between computers (core:
//! `remnant_core::sync`). When a schedule is open this computer leaves a
//! marker next to it, and the studio window is told about files that are
//! missing or still in the cloud, and about the schedule being open on
//! another computer.

use std::path::{Path, PathBuf};

use remnant_core::items::ItemRef;
use remnant_core::schedule::new_id;
use remnant_core::sync::{
    check_files, icloud_placeholder, needed_files_with, other_marker, remove_marker, write_marker,
    FileCheck, FileState, OpenMarker,
};
use serde::Serialize;
use tauri::State;

use crate::state::{AppState, Inner};

/// What the studio window shows above the open schedule.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncCheck {
    /// Another computer that has this schedule open (or had it open and
    /// did not close it).
    pub also_open: Option<OpenMarker>,
    /// Files the schedule needs that are missing or not downloaded.
    pub files: Vec<FileCheck>,
}

/// This computer's id, made once and kept in computer-settings.json.
/// Returns true when a new id was made, so the caller saves the settings.
pub fn ensure_computer_id(inner: &mut Inner) -> bool {
    if inner.computer.computer_id.is_some() {
        return false;
    }
    inner.computer.computer_id = Some(new_id());
    true
}

fn computer_id(inner: &Inner) -> String {
    inner.computer.computer_id.clone().unwrap_or_default()
}

/// The name people know this computer by, e.g. "Church Mac mini". Asked
/// once, since on a Mac it runs a small program, and kept for the run.
pub fn computer_name() -> String {
    static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    NAME.get_or_init(ask_computer_name).clone()
}

fn ask_computer_name() -> String {
    let name = {
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("scutil")
                .args(["--get", "ComputerName"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        }
        #[cfg(windows)]
        {
            std::env::var("COMPUTERNAME").ok()
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        {
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|s| s.trim().to_string())
        }
    };
    name.filter(|n| !n.is_empty())
        .unwrap_or_else(|| "another computer".to_string())
}

/// Another computer's marker next to the schedule at `path`.
pub fn other_computer(inner: &Inner, path: &Path) -> Option<OpenMarker> {
    other_marker(path, &computer_id(inner))
}

/// The full path of the open schedule, if one is open.
fn open_path(inner: &Inner) -> Option<PathBuf> {
    // A pack's schedule is this computer's own copy, so it gets no marker.
    if inner.pack.is_some() {
        return None;
    }
    let library = inner.library.as_ref()?;
    let open = inner.schedule.as_ref()?;
    Some(open.path(library))
}

/// Leaves this computer's marker next to the open schedule.
pub fn mark_open(inner: &Inner) {
    let Some(path) = open_path(inner) else { return };
    let marker = OpenMarker {
        computer_id: computer_id(inner),
        computer_name: computer_name(),
        opened_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };
    if let Err(e) = write_marker(&path, &marker) {
        crate::log::warn(&format!("could not mark the schedule as open: {e}"));
    }
}

/// Takes this computer's marker away from the open schedule. Called before
/// another schedule opens, when it closes, and when the app quits.
pub fn release(inner: &Inner) {
    if let Some(path) = open_path(inner) {
        remove_marker(&path, &computer_id(inner));
    }
}

/// The checks for the open schedule.
pub fn check(inner: &Inner) -> SyncCheck {
    let (Some(library), Some(open)) = (inner.schedule_library(), inner.schedule.as_ref()) else {
        return SyncCheck::default();
    };
    let also_open = if inner.pack.is_some() {
        None
    } else {
        let path = open.path(library);
        let now_open = other_marker(&path, &computer_id(inner));
        // Our marker went away (the other computer closed it and removed its
        // own over ours); put ours back so a computer opening it later is warned.
        if now_open.is_none() && !remnant_core::sync::marker_path(&path).exists() {
            mark_open(inner);
        }
        now_open.or_else(|| open.also_open.clone())
    };
    let freeform_dir = library.freeform_dir();
    let announcements = library.announcements_dir();
    let look = inner.schedule_src().look;
    let needed = needed_files_with(&open.schedule, look, &|item| {
        let path = match item {
            ItemRef::Freeform { file } => remnant_core::freeform::set_path(&freeform_dir, file),
            ItemRef::Announcements => {
                return remnant_core::announcement_list::needed_files(&announcements, look)
            }
            ItemRef::Sermon { .. } => {
                let template = remnant_core::sermon::load_template(library.root())
                    .ok()
                    .flatten();
                return remnant_core::sermon::needed_files(look, template.as_ref());
            }
            _ => return Vec::new(),
        };
        path.and_then(|p| remnant_core::freeform::FreeformSet::load(&p))
            .map(|set| set.needed_files(look))
            .unwrap_or_default()
    });
    SyncCheck {
        also_open,
        files: check_files(library.root(), &needed),
    }
}

/// Asks the system to download one file that is still in the cloud.
fn request_download(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        // iCloud Drive downloads an item on request; brctl takes either the
        // real name or the placeholder depending on the macOS version.
        let placeholder = icloud_placeholder(path);
        for target in std::iter::once(path.to_path_buf()).chain(placeholder) {
            let ok = std::process::Command::new("brctl")
                .arg("download")
                .arg(&target)
                .status()
                .is_ok_and(|s| s.success());
            if ok {
                return;
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = icloud_placeholder;
    // Reading a cloud-only file makes OneDrive (and macOS) fetch it.
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        let _ = std::fs::read(path);
    });
}

/// Asks the system to download the open schedule's files that are still in
/// the cloud. Returns how many were asked for. The studio checks again a
/// little later.
///
/// The files are listed while the app state is locked, then asked for after
/// it is let go, so Next and the rest of the app never wait on the system's
/// download requests (one `brctl` run per file on a Mac).
#[tauri::command]
pub async fn download_files(state: State<'_, AppState>) -> Result<usize, String> {
    let waiting: Vec<PathBuf> = {
        let inner = state.lock();
        let library = inner
            .schedule_library()
            .ok_or("Choose a library folder first.")?;
        check(&inner)
            .files
            .iter()
            .filter(|f| f.state == FileState::NotDownloaded)
            .map(|f| library.root().join(&f.path))
            .collect()
    };
    let count = waiting.len();
    tauri::async_runtime::spawn_blocking(move || {
        for path in &waiting {
            request_download(path);
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(count)
}
