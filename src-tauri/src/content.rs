//! Added songs and announcements: typed or brought in by the operator and
//! kept in the library, so both computers have them.

use std::path::PathBuf;

use remnant_core::announcement_list::{self, AnnouncementList};
use remnant_core::announcements;
use remnant_core::freeform::FreeformSet;
use remnant_core::hymnal::FileProblem;
use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::look::Look;
use remnant_core::output::OutputContent;
use remnant_core::sermon;
use remnant_core::song::{decode_text, parse_song};
use remnant_core::songbook::{read_song_text, save_song as save_song_file, SongSummary, Songbook};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::live::{default_slide_fill, load_announcement_list, load_announcements, refresh_studio};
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

/// The new-style announcements (see `announcement_list`). With none saved
/// yet, they start from the announcement pages' words and pictures.
#[tauri::command]
pub async fn get_announcement_list(state: State<'_, AppState>) -> Result<AnnouncementList, String> {
    load_announcement_list(&state.lock().library_src())
}

/// Saves the new-style announcements. What is live doesn't change until the
/// operator sends it again; the Next preview is updated.
#[tauri::command]
pub async fn save_announcement_list(
    app: AppHandle,
    state: State<'_, AppState>,
    list: AnnouncementList,
) -> Result<(), String> {
    let inner = state.lock();
    let library = library(&inner)?;
    // Pictures must be inside the library.
    if list
        .announcements
        .iter()
        .filter_map(|a| a.picture.as_deref())
        .any(|p| !p.is_empty() && library.resolve(p).is_none())
    {
        return Err("Pictures must be inside the library folder.".into());
    }
    announcement_list::save_list(&library.announcements_dir(), &list).map_err(|e| e.to_string())?;
    refresh_studio(&app, &inner);
    Ok(())
}

/// The freeform sermon template, or one to start from (the standard
/// template as it is now) when there is none yet.
#[tauri::command]
pub async fn get_sermon_template(state: State<'_, AppState>) -> Result<FreeformSet, String> {
    let inner = state.lock();
    let library = library(&inner)?;
    Ok(sermon::load_template(library.root())
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| sermon::starting_template(&inner.look)))
}

/// Saves the freeform sermon template.
#[tauri::command]
pub async fn save_sermon_template(
    app: AppHandle,
    state: State<'_, AppState>,
    set: FreeformSet,
) -> Result<(), String> {
    let inner = state.lock();
    sermon::save_template(library(&inner)?.root(), &set).map_err(|e| e.to_string())?;
    refresh_studio(&app, &inner);
    Ok(())
}

/// The first announcement slide as `look` would make it, for the preview in
/// Settings: from the library's typed announcements, or a made-up pair
/// while there are none.
#[tauri::command]
pub async fn announcement_preview(
    state: State<'_, AppState>,
    look: Look,
) -> Result<OutputContent, String> {
    use remnant_core::announcement_list::Announcement;
    use remnant_core::look::ContentKind;
    let inner = state.lock();
    let library = library(&inner)?;
    let src = crate::state::Src {
        look: &look,
        ..inner.library_src()
    };
    let mut list = load_announcement_list(&src).unwrap_or_default();
    if list.is_empty() {
        list.announcements = vec![
            Announcement {
                id: String::new(),
                title: String::new(),
                text: "**Potluck:** everyone is welcome to stay for lunch after the service. Bring a dish to share."
                    .into(),
                picture: None,
            },
            Announcement {
                id: String::new(),
                title: String::new(),
                text: "**Prayer meeting**\nWednesday at 7 PM in the fellowship hall.".into(),
                picture: None,
            },
        ];
    }
    let resolve = |relative: &str| {
        library
            .resolve(relative)
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().into_owned())
    };
    let p = announcement_list::list_slides(
        &list,
        &look.announcement_look,
        look.background_for(ContentKind::Announcements),
        &resolve,
    );
    p.slides
        .into_iter()
        .next()
        .map(|s| s.content)
        .ok_or_else(|| "No announcement slide.".to_string())
}

/// An offering or special music slide as `look` would make it, for the
/// preview in Settings while its format is being changed (0.8.0).
#[tauri::command]
pub async fn titled_preview(
    state: State<'_, AppState>,
    look: Look,
    item: ItemRef,
) -> Result<OutputContent, String> {
    let inner = state.lock();
    let library = library(&inner)?;
    let (heading, line) = item
        .titled_words()
        .ok_or("Only an offering or special music has this preview.")?;
    let format = item
        .titled_look(&look)
        .ok_or("Only an offering or special music has this preview.")?;
    let src = crate::state::Src {
        look: &look,
        ..inner.library_src()
    };
    let resolve = |relative: &str| {
        library
            .resolve(relative)
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().into_owned())
    };
    let p = sermon::titled_slides(
        &look,
        format,
        heading,
        line,
        None,
        &default_slide_fill(&src),
        &resolve,
    );
    p.slides
        .into_iter()
        .next()
        .map(|s| s.content)
        .ok_or_else(|| "No slide.".to_string())
}

/// The sermon slide as `look` would make it, for the preview in Settings
/// while the template is being changed (full paths, ready to draw).
#[tauri::command]
pub async fn sermon_preview(
    state: State<'_, AppState>,
    look: Look,
    title: String,
    speaker: String,
) -> Result<OutputContent, String> {
    let inner = state.lock();
    let library = library(&inner)?;
    let template = sermon::load_template(library.root()).map_err(|e| e.to_string())?;
    let src = crate::state::Src {
        look: &look,
        ..inner.library_src()
    };
    let resolve = |relative: &str| {
        library
            .resolve(relative)
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().into_owned())
    };
    let p = sermon::sermon_slides(
        &look,
        template.as_ref(),
        &title,
        &speaker,
        None,
        &default_slide_fill(&src),
        &resolve,
    );
    p.slides
        .into_iter()
        .next()
        .map(|s| s.content)
        .ok_or_else(|| "No sermon slide.".to_string())
}
