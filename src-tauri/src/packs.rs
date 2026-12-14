//! Packs (core: `remnant_core::pack`): Pack… saves the open schedule and
//! every file it uses as one `.rspack` file; Open a pack… runs a service
//! straight from one.
//!
//! An open pack is unpacked into a folder of the app's own, never into the
//! library. While it is open, the order of service is the pack's and its
//! parts come from the pack, while the tabs still show the library. A part
//! added from a tab comes in as the library has it, copied into the pack's
//! folder; the library itself is never changed. Save and Save as write the
//! pack folder back to a pack file. Closing the pack, or quitting, with
//! changes not saved asks first (the studio window shows the question).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::pack::{self, PackReport};
use remnant_core::schedule::Schedule;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::APP_VERSION;
use crate::live::refresh_studio;
use crate::output_window::STUDIO;
use crate::schedules::{OpenSchedule, ScheduleView};
use crate::state::{AppState, Inner, OpenPack};

/// Sent to the studio window when the app is asked to quit while the open
/// pack has changes that are not saved.
pub const PACK_QUIT_ASKED: &str = "pack-quit-asked";

/// Set once the operator has answered the question about the pack's
/// changes, so the next quit goes ahead.
static QUIT_OK: AtomicBool = AtomicBool::new(false);

/// What the studio window shows about the open pack.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackView {
    /// The pack file's name, e.g. "2026-12-19 Sabbath.rspack".
    pub name: String,
    /// Where the pack file is, to show in a tooltip.
    pub file: String,
    /// It has changes that are not saved in the pack file yet.
    pub dirty: bool,
}

pub fn view(inner: &Inner) -> Option<PackView> {
    let pack = inner.pack.as_ref()?;
    Some(PackView {
        name: pack
            .file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        file: pack.file.display().to_string(),
        dirty: pack.dirty(),
    })
}

/// True when quitting now would lose changes to the open pack.
pub fn quit_needs_asking(app: &AppHandle) -> bool {
    if QUIT_OK.load(Ordering::SeqCst) {
        return false;
    }
    app.try_state::<AppState>()
        .is_some_and(|s| s.lock().pack.as_ref().is_some_and(|p| p.dirty()))
}

/// Asks the studio window to show the question about the pack's changes.
pub fn ask_before_quit(app: &AppHandle) {
    if let Some(studio) = app.get_webview_window(STUDIO) {
        let _ = studio.show();
        let _ = studio.set_focus();
    }
    let _ = app.emit_to(STUDIO, PACK_QUIT_ASKED, ());
}

/// The folder that open packs are unpacked into, in the app's own data
/// folder (never the library).
fn packs_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|d| d.join("open-packs"))
        .map_err(|e| e.to_string())
}

/// Removes the folders of packs opened before, except `keep`. A file still
/// in use (a video on the screen) may not go; it goes next time.
fn clear_old_packs(dir: &Path, keep: Option<&Path>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read.filter_map(|e| e.ok()) {
        let path = entry.path();
        if Some(path.as_path()) != keep {
            let _ = std::fs::remove_dir_all(&path);
        }
    }
}

/// Called when the app starts: nothing is open yet, so every old pack
/// folder can go.
pub fn clear_at_start(app: &AppHandle) {
    if let Ok(dir) = packs_dir(app) {
        clear_old_packs(&dir, None);
    }
}

/// After the open pack's schedule was saved: each part that is new since
/// `before` is brought in from the library as the library has it now, and
/// any other file the schedule now needs that the pack lacks (such as a
/// background picked from the library for one part) is copied in too.
pub fn schedule_changed(inner: &mut Inner, before: &Schedule, file: &str) {
    let library_root = inner.library.as_ref().map(|l| l.root().to_path_buf());
    let Some(new) = inner.schedule.as_ref().map(|o| o.schedule.clone()) else {
        return;
    };
    let Some(open) = inner.pack.as_mut() else {
        return;
    };
    let work = open.work.root().to_path_buf();
    if let Some(library) = library_root {
        let old: Vec<ItemRef> = before.items().into_iter().flatten().collect();
        let mut added: Vec<ItemRef> = Vec::new();
        for item in new.items().into_iter().flatten() {
            if !old.contains(&item) && !added.contains(&item) {
                added.push(item);
            }
        }
        for item in &added {
            if let Err(e) = pack::bring_item_in(&library, &work, item) {
                crate::log::warn(&format!("could not bring a part into the pack: {e}"));
            }
        }
        if let Ok(files) = pack::pack_files(&work, file) {
            for rel in files {
                if !work.join(&rel).exists() {
                    if let Err(e) = pack::copy_in(&library, &work, &rel) {
                        crate::log::warn(&format!("could not copy a file into the pack: {e}"));
                    }
                }
            }
        }
    }
    open.reload();
    open.edits += 1;
}

/// Saves the open schedule, with every file it uses, as a pack at `dest`.
#[tauri::command]
pub async fn pack_schedule(
    state: State<'_, AppState>,
    dest: PathBuf,
) -> Result<PackReport, String> {
    let (root, file) = {
        let inner = state.lock();
        if inner.pack.is_some() {
            return Err("This is a pack already. Use Save as to make a copy.".into());
        }
        let library = inner
            .library
            .as_ref()
            .ok_or("Choose a library folder first.")?;
        let open = inner
            .schedule
            .as_ref()
            .filter(|o| !o.template)
            .ok_or("Open a schedule to pack first.")?;
        (library.root().to_path_buf(), open.file.clone())
    };
    // Packing big videos takes a while, so the app is not held up meanwhile.
    tauri::async_runtime::spawn_blocking(move || pack::write_pack(&root, &file, &dest, APP_VERSION))
        .await
        .map_err(|e| e.to_string())?
}

/// Opens the pack at `path` and shows its schedule. The library is not
/// touched; its tabs stay as they are.
#[tauri::command]
pub async fn open_pack(
    app: AppHandle,
    state: State<'_, AppState>,
    path: PathBuf,
) -> Result<ScheduleView, String> {
    if state.lock().pack.as_ref().is_some_and(|p| p.dirty()) {
        return Err("Save or close the open pack first.".into());
    }
    let dir = packs_dir(&app)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    let work = dir.join(stamp.to_string());
    let unpack_to = work.clone();
    let source = path.clone();
    let info = tauri::async_runtime::spawn_blocking(move || pack::open_pack(&source, &unpack_to))
        .await
        .map_err(|e| e.to_string())??;
    let library = Library::open(&work).map_err(|e| e.to_string())?;
    let schedule =
        Schedule::load(&library.schedules_dir().join(&info.schedule)).map_err(|e| e.to_string())?;
    crate::appearance::allow_library_files(&app, library.root());
    let mut inner = state.lock();
    crate::sync::release(&inner);
    inner.pack = Some(OpenPack::new(path, library));
    inner.schedule = Some(OpenSchedule {
        file: info.schedule,
        template: false,
        schedule,
        also_open: None,
    });
    refresh_studio(&app, &inner);
    clear_old_packs(&dir, Some(&work));
    crate::schedules::view(&inner).ok_or_else(|| "The pack did not open.".into())
}

/// Saves the open pack: back to its own file, or to `dest` (Save as), which
/// then becomes the pack's file.
#[tauri::command]
pub async fn save_pack(
    app: AppHandle,
    state: State<'_, AppState>,
    dest: Option<PathBuf>,
) -> Result<PackView, String> {
    let (root, file, target, edits) = {
        let inner = state.lock();
        let pack = inner.pack.as_ref().ok_or("No pack is open.")?;
        let open = inner.schedule.as_ref().ok_or("No pack is open.")?;
        (
            pack.work.root().to_path_buf(),
            open.file.clone(),
            dest.unwrap_or_else(|| pack.file.clone()),
            pack.edits,
        )
    };
    let saved_to = target.clone();
    tauri::async_runtime::spawn_blocking(move || {
        pack::write_pack(&root, &file, &target, APP_VERSION)
    })
    .await
    .map_err(|e| e.to_string())??;
    let inner = &mut *state.lock();
    let pack = inner.pack.as_mut().ok_or("No pack is open.")?;
    pack.file = saved_to;
    // A change made while it was being written is still not saved.
    pack.saved_edits = edits;
    refresh_studio(&app, inner);
    view(inner).ok_or_else(|| "No pack is open.".into())
}

/// Closes the open pack (after the studio window has asked about unsaved
/// changes) and goes back to the library's schedules.
#[tauri::command]
pub async fn close_pack(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let mut inner = state.lock();
    if inner.pack.take().is_some() {
        inner.schedule = None;
    }
    refresh_studio(&app, &inner);
    Ok(())
}

/// Quits after the operator answered the question about the pack's
/// changes (Save, Save as or Don't save).
#[tauri::command]
pub async fn quit_app(app: AppHandle) -> Result<(), String> {
    QUIT_OK.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}
