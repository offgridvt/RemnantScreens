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
/// as `{Book name page.paragraph}` (`page.1,2,3` for a block that covers
/// several).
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
/// otherwise the paragraphs take `book`, `page` and the numbers in
/// `paragraphs`: one number, a range ("1-5") or a list ("1, 3, 5").
#[tauri::command]
pub async fn save_writing(
    app: AppHandle,
    state: State<'_, AppState>,
    file: Option<String>,
    text: String,
    book: String,
    page: u32,
    paragraphs: String,
) -> Result<WritingSummary, String> {
    let numbers = writings::parse_paragraphs(&paragraphs).map_err(|e| e.to_string())?;
    let inner = state.lock();
    let dir = library(&inner)?.writings_dir();
    let writing = writings::from_pasted(&text, &book, page, &numbers).map_err(|e| e.to_string())?;
    let saved = writings::save(&dir, file.as_deref(), writing).map_err(|e| e.to_string())?;
    if file.is_some() {
        refresh_studio(&app, &inner);
    }
    Ok(saved)
}

/// Opens the church's look-up page (Settings > Readings) in the web
/// browser, to find a passage to copy.
#[tauri::command]
pub async fn open_readings_lookup(state: State<'_, AppState>) -> Result<(), String> {
    let address = {
        let inner = state.lock();
        library(&inner)?
            .church_settings()
            .map_err(|e| e.to_string())?
            .readings_lookup_url
    };
    if address.trim().is_empty() {
        return Err("Set the look-up address in Settings, under Readings, first.".into());
    }
    let address = remnant_core::library::check_web_address(&address)?;
    crate::reports::open_in_browser(&address)
        .map_err(|e| format!("The web browser did not open ({e})."))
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
