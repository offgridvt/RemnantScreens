//! Freeform slides: the operator's own pages with layers, kept in the
//! library's `freeform/` folder (see `remnant_core::freeform`).

use remnant_core::freeform::{self, FreeformSet, FreeformSummary};
use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::schedule;
use tauri::{AppHandle, State};

use crate::live::refresh_studio;
use crate::state::{AppState, Inner};

fn library(inner: &Inner) -> Result<&Library, String> {
    inner
        .library
        .as_ref()
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

/// The freeform sets in the library, by title.
#[tauri::command]
pub async fn list_freeform(state: State<'_, AppState>) -> Result<Vec<FreeformSummary>, String> {
    let inner = state.lock();
    Ok(freeform::list(&library(&inner)?.freeform_dir()))
}

/// One set, to edit.
#[tauri::command]
pub async fn get_freeform(state: State<'_, AppState>, file: String) -> Result<FreeformSet, String> {
    let inner = state.lock();
    let path =
        freeform::set_path(&library(&inner)?.freeform_dir(), &file).map_err(|e| e.to_string())?;
    FreeformSet::load(&path).map_err(|e| e.to_string())
}

/// Saves a set after an edit. The file must already exist, so a stale
/// editor can't bring back a deleted set.
#[tauri::command]
pub async fn save_freeform(
    state: State<'_, AppState>,
    file: String,
    set: FreeformSet,
) -> Result<(), String> {
    let inner = state.lock();
    let path =
        freeform::set_path(&library(&inner)?.freeform_dir(), &file).map_err(|e| e.to_string())?;
    if !path.exists() {
        return Err(freeform::FreeformError::Missing(file).to_string());
    }
    set.save(&path).map_err(|e| e.to_string())
}

/// Makes a new set with one black page.
#[tauri::command]
pub async fn create_freeform(
    state: State<'_, AppState>,
    title: String,
) -> Result<FreeformSummary, String> {
    let inner = state.lock();
    freeform::create(&library(&inner)?.freeform_dir(), &title).map_err(|e| e.to_string())
}

/// Copies a set under a new title.
#[tauri::command]
pub async fn duplicate_freeform(
    state: State<'_, AppState>,
    file: String,
    title: String,
) -> Result<FreeformSummary, String> {
    let inner = state.lock();
    freeform::duplicate(&library(&inner)?.freeform_dir(), &file, &title).map_err(|e| e.to_string())
}

/// Gives a set a new title (its file keeps its name).
#[tauri::command]
pub async fn rename_freeform(
    state: State<'_, AppState>,
    file: String,
    title: String,
) -> Result<FreeformSummary, String> {
    let inner = state.lock();
    freeform::rename(&library(&inner)?.freeform_dir(), &file, &title).map_err(|e| e.to_string())
}

/// Deletes a set (the studio asks "Are you sure?" first, naming the
/// schedules that use it) and takes it out of every schedule and template,
/// so no part of an order of service points at slides that are gone.
#[tauri::command]
pub async fn delete_freeform(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
) -> Result<(), String> {
    let mut inner = state.lock();
    let library = library(&inner)?.clone();
    freeform::delete(&library.freeform_dir(), &file).map_err(|e| e.to_string())?;
    let item = ItemRef::Freeform { file };
    schedule::clear_item_everywhere(&library.schedules_dir(), &library.templates_dir(), &item)
        .map_err(|e| e.to_string())?;
    if let Some(open) = inner.schedule.as_mut() {
        schedule::clear_item(&mut open.schedule, &item);
    }
    refresh_studio(&app, &inner);
    Ok(())
}
