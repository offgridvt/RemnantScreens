//! The Readings tab: passages pasted from books, kept in the
//! library's `writings/` folder (see `remnant_core::writings`).

use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::schedule;
use remnant_core::writings::{self, Writing, WritingSummary};
use tauri::{AppHandle, State};

use crate::live::refresh_studio;
use crate::state::{AppState, Inner};

fn library(inner: &Inner) -> Result<&Library, String> {
    inner
        .library
        .as_ref()
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

/// The saved passages, by name.
#[tauri::command]
pub async fn list_writings(state: State<'_, AppState>) -> Result<Vec<WritingSummary>, String> {
    let inner = state.lock();
    Ok(writings::list(&library(&inner)?.writings_dir()))
}

/// The book names the app knows, for the book box.
#[tauri::command]
pub fn writing_books() -> Vec<&'static str> {
    writings::book_names()
}

/// One passage as text to change, each paragraph ending with its place
/// as `{Book name page.paragraph}`.
#[tauri::command]
pub async fn get_writing_text(state: State<'_, AppState>, file: String) -> Result<String, String> {
    let inner = state.lock();
    let path = writings::writing_path(&library(&inner)?.writings_dir(), &file)
        .map_err(|e| e.to_string())?;
    Ok(writings::to_text(
        &Writing::load(&path).map_err(|e| e.to_string())?,
    ))
}

/// Saves pasted or changed text as a passage: a new file when `file` is
/// None, else over `file`, which must still be there. Reference codes at the
/// end of each paragraph, like `{AA 9.1}`, give each paragraph its place;
/// otherwise the paragraphs are numbered from `book`, `page` and `paragraph`.
#[tauri::command]
pub async fn save_writing(
    app: AppHandle,
    state: State<'_, AppState>,
    file: Option<String>,
    text: String,
    book: String,
    page: u32,
    paragraph: u32,
) -> Result<WritingSummary, String> {
    let inner = state.lock();
    let dir = library(&inner)?.writings_dir();
    let writing =
        writings::from_pasted(&text, &book, page, paragraph).map_err(|e| e.to_string())?;
    let saved = writings::save(&dir, file.as_deref(), writing).map_err(|e| e.to_string())?;
    if file.is_some() {
        refresh_studio(&app, &inner);
    }
    Ok(saved)
}

/// Deletes a passage and takes it out of every schedule and template.
#[tauri::command]
pub async fn delete_writing(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
) -> Result<(), String> {
    let mut inner = state.lock();
    let library = library(&inner)?.clone();
    writings::delete(&library.writings_dir(), &file).map_err(|e| e.to_string())?;
    let item = ItemRef::Writing { file };
    schedule::clear_item_everywhere(&library.schedules_dir(), &library.templates_dir(), &item)
        .map_err(|e| e.to_string())?;
    if let Some(open) = inner.schedule.as_mut() {
        schedule::clear_item(&mut open.schedule, &item);
    }
    refresh_studio(&app, &inner);
    Ok(())
}
