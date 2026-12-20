//! How the slides look: backgrounds, the default slide and transitions
//! (`remnant_core::look`), and letting the windows load the library's
//! pictures, videos and fonts.

use std::path::{Path, PathBuf};

use remnant_core::look::{is_font, is_picture, is_video, FontChoice, Look};
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};

use crate::live::refresh_studio;
use crate::state::AppState;

/// Lets the windows load files from the library folder (and nowhere else)
/// through Tauri's asset protocol. Called whenever a library is opened.
pub fn allow_library_files(app: &AppHandle, root: &Path) {
    if let Err(e) = app.asset_protocol_scope().allow_directory(root, true) {
        crate::log::warn(&format!("could not allow the library files: {e}"));
    }
}

#[tauri::command]
pub async fn get_look(state: State<'_, AppState>) -> Result<Look, String> {
    Ok(state.lock().look.clone())
}

/// Saves the look for every computer that uses the library. Nothing on the
/// sanctuary screen changes until the operator sends something again.
#[tauri::command]
pub async fn save_look(
    app: AppHandle,
    state: State<'_, AppState>,
    look: Look,
) -> Result<Look, String> {
    let mut inner = state.lock();
    let library = inner
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?;
    // Paths must stay inside the library.
    let paths = [
        &look.default_slide.background,
        &look.default_slide.logo,
        &look.default_slide.font,
        &look.backgrounds.songs,
        &look.backgrounds.bible,
        &look.backgrounds.announcements,
        &look.sermon_look.background,
        &look.offering_look.background,
        &look.special_music_look.background,
    ];
    let fonts = [
        Some(&look.text_styles.songs.font),
        Some(&look.text_styles.bible.font),
        Some(&look.text_styles.announcements.font),
        Some(&look.announcement_look.font),
        look.sermon_look.font.as_ref(),
        look.offering_look.font.as_ref(),
        look.special_music_look.font.as_ref(),
    ]
    .map(|f| match f {
        Some(FontChoice::File { path }) => Some(path.clone()),
        _ => None,
    });
    if paths
        .iter()
        .copied()
        .chain(fonts.iter())
        .any(|p| p.as_deref().is_some_and(|p| library.resolve(p).is_none()))
    {
        return Err("Pictures, videos and fonts must be inside the library folder.".into());
    }
    look.save(&library.look_path()).map_err(|e| e.to_string())?;
    inner.look = look;
    refresh_studio(&app, &inner);
    Ok(inner.look.clone())
}

/// What a picked file is for.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilePurpose {
    /// A picture or video behind slides.
    Background,
    /// The church's logo for the default slide.
    Logo,
    /// The church's font for the default slide.
    Font,
    /// A picture on a freeform slide.
    Picture,
}

/// Copies a picked file into the library (unless it is already there) and
/// returns its path relative to the library.
#[tauri::command]
pub async fn bring_in_file(
    state: State<'_, AppState>,
    path: String,
    purpose: FilePurpose,
) -> Result<String, String> {
    let source = PathBuf::from(&path);
    let (ok, folder, what) = match purpose {
        FilePurpose::Background => (
            is_picture(&source) || is_video(&source),
            "backgrounds",
            "a picture (JPEG, PNG, WebP, GIF) or a video (MP4, MOV, M4V, WebM)",
        ),
        FilePurpose::Logo => (
            is_picture(&source),
            "settings",
            "a picture (PNG with a see-through background is best)",
        ),
        FilePurpose::Font => (
            is_font(&source),
            remnant_core::fonts::FONTS_FOLDER,
            "a font file (TTF, OTF, WOFF or WOFF2)",
        ),
        FilePurpose::Picture => (
            is_picture(&source),
            "freeform/pictures",
            "a picture (JPEG, PNG, WebP, GIF)",
        ),
    };
    if !ok {
        return Err(format!("That file can't be used here. Choose {what}."));
    }
    // A background can be a big video, so it is copied away from the app's
    // state and the async workers.
    let library = state
        .lock()
        .library
        .clone()
        .ok_or("Choose a library folder first.")?;
    tauri::async_runtime::spawn_blocking(move || library.bring_in(&source, folder))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// Deletes one of the church's fonts from the library. Words that used it
/// show in the standard font.
#[tauri::command]
pub async fn remove_font(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<(), String> {
    let inner = state.lock();
    let library = inner
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?;
    let in_fonts = path
        .strip_prefix(remnant_core::fonts::FONTS_FOLDER)
        .is_some_and(|rest| rest.starts_with('/') && !rest[1..].contains('/'));
    let full = library
        .resolve(&path)
        .filter(|p| in_fonts && is_font(p))
        .ok_or("That isn't one of the library's fonts.")?;
    std::fs::remove_file(&full).map_err(|e| format!("Couldn't delete the font: {e}"))?;
    refresh_studio(&app, &inner);
    Ok(())
}
