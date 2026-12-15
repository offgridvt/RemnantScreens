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

/// The default slide as a page built on it shows it, with full paths on
/// this computer, for the editor's preview: the page's background is the
/// default slide's (faded as Settings says) and its base holds the logo and
/// words.
#[tauri::command]
pub async fn default_slide_page(
    state: State<'_, AppState>,
) -> Result<freeform::FreeformPage, String> {
    let inner = state.lock();
    let src = inner.library_src();
    let library = library(&inner)?;
    let mut set = FreeformSet::new("Default slide");
    set.pages[0].background = freeform::PageBackground::DefaultSlide;
    set.pages[0].base = Some(freeform::SlideBase::default());
    set.use_default_slide(&crate::live::default_slide_fill(&src));
    let resolve = |relative: &str| {
        library
            .resolve(relative)
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().into_owned())
    };
    Ok(set.pages[0].for_screen(&resolve))
}

/// The freeform sets, and the announcements, with a page that uses the
/// library file `path`, such as a picture from the Media tab, by name.
#[tauri::command]
pub async fn freeform_uses(
    state: State<'_, AppState>,
    path: String,
) -> Result<Vec<String>, String> {
    let inner = state.lock();
    let library = library(&inner)?;
    let mut uses = freeform::sets_using(&library.freeform_dir(), &path);
    let pages = library
        .announcements_dir()
        .join(remnant_core::announcements::PAGES_FILE);
    let list = library
        .announcements_dir()
        .join(remnant_core::announcement_list::LIST_FILE);
    let in_list = remnant_core::announcement_list::AnnouncementList::load(&list)
        .ok()
        .flatten()
        .is_some_and(|l| l.files().iter().any(|f| f == &path));
    if in_list || FreeformSet::load(&pages).is_ok_and(|set| set.files().iter().any(|f| f == &path))
    {
        uses.push("Announcements".to_string());
    }
    let sermon = library.root().join(remnant_core::sermon::TEMPLATE_FILE);
    if FreeformSet::load(&sermon).is_ok_and(|set| set.files().iter().any(|f| f == &path)) {
        uses.push("The sermon template".to_string());
    }
    Ok(uses)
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
