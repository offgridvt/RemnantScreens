//! Freeform slides: the operator's own pages with layers, kept in the
//! library's `freeform/` folder (see `remnant_core::freeform`).

use std::path::PathBuf;

use remnant_core::freeform::{self, FreeformSet, FreeformSummary};
use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::pptx;
use remnant_core::schedule;
use serde::Serialize;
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

/// A PowerPoint file brought in as freeform slides.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PptxImport {
    pub file: String,
    pub title: String,
    pub pages: usize,
    /// What couldn't come in, in words ("1 table, chart or diagram"), or empty.
    pub left_out: String,
}

/// The biggest PowerPoint file the app reads.
const MAX_PPTX: u64 = 500 * 1024 * 1024;

/// Brings in a PowerPoint (.pptx) file as a new freeform set that can be
/// changed. Its pictures go into the freeform pictures folder.
#[tauri::command]
pub async fn import_pptx(state: State<'_, AppState>, path: String) -> Result<PptxImport, String> {
    let source = PathBuf::from(&path);
    let ext = source
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if ext == "ppt" || ext == "key" {
        return Err("That's an older PowerPoint or a Keynote file. Open it in PowerPoint or Keynote and save it as .pptx first.".into());
    }
    if !matches!(ext.as_str(), "pptx" | "ppsx" | "potx") {
        return Err("Choose a PowerPoint file (.pptx).".into());
    }
    let size = std::fs::metadata(&source)
        .map_err(|e| format!("Couldn't open the file: {e}"))?
        .len();
    if size > MAX_PPTX {
        return Err("That PowerPoint file is too big to bring in (over 500 MB).".into());
    }
    let bytes = std::fs::read(&source).map_err(|e| format!("Couldn't open the file: {e}"))?;
    let title = source
        .file_stem()
        .map(|s| s.to_string_lossy().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "PowerPoint slides".to_string());
    let inner = state.lock();
    let lib = library(&inner)?;
    let mut keep = |name: &str, data: &[u8]| {
        lib.keep_bytes(&format!("{title} {name}"), data, "freeform/pictures")
            .map_err(|e| e.to_string())
    };
    let deck = pptx::read_pptx(&bytes, &title, &mut keep).map_err(|e| e.to_string())?;
    let made = freeform::add(&lib.freeform_dir(), &deck.set).map_err(|e| e.to_string())?;
    Ok(PptxImport {
        file: made.file,
        title: made.title,
        pages: made.pages,
        left_out: deck.left_out.describe(),
    })
}
