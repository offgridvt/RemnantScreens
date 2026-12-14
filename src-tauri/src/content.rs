//! Added songs and announcements: typed or brought in by the operator and
//! kept in the library, so both computers have them.

use std::path::PathBuf;

use remnant_core::announcements;
use remnant_core::freeform::FreeformSet;
use remnant_core::hymnal::FileProblem;
use remnant_core::library::Library;
use remnant_core::song::{decode_text, parse_song};
use remnant_core::songbook::{read_song_text, save_song as save_song_file, SongSummary, Songbook};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::live::{load_announcements, refresh_studio};
use crate::state::{AppState, Inner};

fn library(inner: &Inner) -> Result<&Library, String> {
    inner
        .library
        .as_ref()
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

/// Reads the `songs/` folder again (a song may have come in from the other
/// computer) and returns the songs that match `query`.
/// Searches the added songs. With `reload` (when the Songs tab opens) the
/// songs folder is read again first, to see songs added on the other
/// computer; typing in the search box searches the songs already loaded,
/// without reading every song file again for each letter.
#[tauri::command]
pub async fn search_songs(
    state: State<'_, AppState>,
    query: String,
    reload: Option<bool>,
) -> Result<Vec<SongSummary>, String> {
    let mut inner = state.lock();
    let dir = library(&inner)?.songs_dir();
    if reload.unwrap_or(false) {
        inner.songbook = Songbook::load(&dir).map_err(|e| e.to_string())?;
    }
    Ok(inner.songbook.search(&query, 200))
}

/// The text of an added song, for the song editor.
#[tauri::command]
pub async fn get_song_text(state: State<'_, AppState>, file: String) -> Result<String, String> {
    let inner = state.lock();
    read_song_text(&library(&inner)?.songs_dir(), &file)
}

/// Saves a song typed in the app. `file` is the song being edited, or none
/// for a new song. Returns the file name.
#[tauri::command]
pub async fn save_song(
    app: AppHandle,
    state: State<'_, AppState>,
    file: Option<String>,
    text: String,
) -> Result<String, String> {
    let mut inner = state.lock();
    let dir = library(&inner)?.songs_dir();
    let name = save_song_file(&dir, file.as_deref(), &text)?;
    // Only the saved file is read again, not the whole songs folder.
    inner.songbook.reload_file(&dir, &name);
    refresh_studio(&app, &inner);
    Ok(name)
}

/// What happened to song files the operator picked.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongImport {
    pub added: Vec<String>,
    pub failed: Vec<FileProblem>,
}

/// Copies song files picked on this computer into the library's `songs/`
/// folder. A file that can't be read as a song is not copied.
#[tauri::command]
pub async fn add_song_files(
    state: State<'_, AppState>,
    paths: Vec<PathBuf>,
) -> Result<SongImport, String> {
    let mut inner = state.lock();
    let lib = library(&inner)?.clone();
    let mut report = SongImport {
        added: Vec::new(),
        failed: Vec::new(),
    };
    for path in paths {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let is_txt = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("txt"));
        let checked = if !is_txt {
            Err("only .txt song files can be added".to_string())
        } else {
            std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|b| parse_song(&decode_text(&b), None).map_err(|e| e.to_string()))
                .map(|_| ())
        };
        // A file already in the library is not copied; it only counts as a
        // song when it is directly in the songs folder.
        let brought = checked
            .and_then(|()| lib.bring_in(&path, "songs").map_err(|e| e.to_string()))
            .and_then(|relative| match relative.strip_prefix("songs/") {
                Some(rest) if !rest.contains('/') => Ok(relative),
                _ => Err(format!(
                    "it is already in the library at {relative}, outside the songs folder"
                )),
            });
        match brought {
            Ok(relative) => report.added.push(relative),
            Err(problem) => report.failed.push(FileProblem {
                file: name,
                problem,
            }),
        }
    }
    inner.songbook = Songbook::load(&lib.songs_dir()).map_err(|e| e.to_string())?;
    Ok(report)
}

/// The announcement pages (a freeform set).
#[tauri::command]
pub async fn get_announcements(state: State<'_, AppState>) -> Result<FreeformSet, String> {
    load_announcements(&state.lock().library_src())
}

/// Saves the announcement pages. What is live doesn't change until the
/// operator sends it again; the Next preview is updated.
#[tauri::command]
pub async fn save_announcements(
    app: AppHandle,
    state: State<'_, AppState>,
    pages: FreeformSet,
) -> Result<(), String> {
    let inner = state.lock();
    let dir = library(&inner)?.announcements_dir();
    announcements::save_pages(&dir, &pages).map_err(|e| e.to_string())?;
    refresh_studio(&app, &inner);
    Ok(())
}
