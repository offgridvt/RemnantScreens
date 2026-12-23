//! Pictures, videos and guest slide decks: listing the library's `media/`
//! folder, bringing files in, importing a PDF's pages (drawn by pdf.js in
//! the studio window), and the video controls.

use std::path::PathBuf;

use remnant_core::hymnal::FileProblem;
use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::media::{self, MediaEntry};
use remnant_core::output::OutputContent;
use remnant_core::schedule;
use serde::{Deserialize, Serialize};
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{AppHandle, Emitter, State};

use crate::live::refresh_studio;
use crate::output_window::{MEDIA_CONTROL, SANCTUARY, STUDIO};
use crate::state::{AppState, Inner};

/// The largest PDF the app reads, so a wrong pick can't fill the memory.
const MAX_PDF_BYTES: u64 = 512 * 1024 * 1024;

fn library(inner: &Inner) -> Result<&Library, String> {
    inner
        .library
        .as_ref()
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

/// The pictures, videos and guest slides in the library's `media/` folder.
#[tauri::command]
pub async fn list_media(state: State<'_, AppState>) -> Result<Vec<MediaEntry>, String> {
    let inner = state.lock();
    Ok(media::list_media(&library(&inner)?.media_dir()))
}

/// Deletes a picture, video, YouTube link or slide deck from `media/`, and
/// takes it out of every schedule and template that uses it. Refused while
/// it is on the sanctuary screen.
#[tauri::command]
pub async fn delete_media(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<(), String> {
    let mut inner = state.lock();
    let library = library(&inner)?.clone();
    let item = if library
        .media_dir()
        .join(path.trim_start_matches("media/"))
        .is_dir()
    {
        ItemRef::Deck { path: path.clone() }
    } else {
        ItemRef::Media { path: path.clone() }
    };
    if inner.live.item.as_ref().is_some_and(|l| l.item == item) {
        return Err(
            "It is on the sanctuary screen now. Show something else first, then delete it.".into(),
        );
    }
    media::delete_media(&library.media_dir(), &path)?;
    schedule::clear_item_everywhere(&library.schedules_dir(), &library.templates_dir(), &item)
        .map_err(|e| e.to_string())?;
    if let Some(open) = inner.schedule.as_mut() {
        schedule::clear_item(&mut open.schedule, &item);
    }
    refresh_studio(&app, &inner);
    Ok(())
}

/// What happened when files were brought in.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaImport {
    /// Library paths of the files brought in.
    pub added: Vec<String>,
    pub failed: Vec<FileProblem>,
}

/// Copies picked pictures and videos into `media/`.
#[tauri::command]
pub async fn add_media_files(
    state: State<'_, AppState>,
    paths: Vec<PathBuf>,
) -> Result<MediaImport, String> {
    // Copying a big video takes a while, so it happens away from the app's
    // state: Next, Previous and the phone remote keep working meanwhile.
    let lib = library(&state.lock())?.clone();
    tauri::async_runtime::spawn_blocking(move || import_media(&lib, paths))
        .await
        .map_err(|e| e.to_string())
}

fn import_media(lib: &Library, paths: Vec<PathBuf>) -> MediaImport {
    let mut report = MediaImport {
        added: Vec::new(),
        failed: Vec::new(),
    };
    for path in paths {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let result = if media::file_kind(&path).is_none() {
            Err("only pictures (PNG, JPEG, GIF, WebP) and videos (MP4, MOV, M4V, WebM) can be added".to_string())
        } else {
            lib.bring_in(&path, "media")
                .map_err(|e| e.to_string())
                .and_then(|relative| match relative.strip_prefix("media/") {
                    Some(rest) if !rest.contains('/') => Ok(relative),
                    _ => Err(format!(
                        "it is already in the library at {relative}, outside the media folder"
                    )),
                })
        };
        match result {
            Ok(relative) => report.added.push(relative),
            Err(problem) => report.failed.push(FileProblem {
                file: name,
                problem,
            }),
        }
    }
    report
}

/// Saves a YouTube link in `media/` and returns its path in the library.
#[tauri::command]
pub async fn add_youtube_link(
    state: State<'_, AppState>,
    name: String,
    url: String,
) -> Result<String, String> {
    let inner = state.lock();
    media::add_youtube(&library(&inner)?.media_dir(), &name, &url)
}

/// The link in a saved YouTube link (`media/<name>.youtube`), for a
/// freeform page's YouTube layer. Only a `.youtube` file straight inside
/// `media/` is read.
#[tauri::command]
pub async fn read_youtube_link(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let inner = state.lock();
    let name = path
        .strip_prefix("media/")
        .filter(|n| !n.is_empty() && !n.contains(['/', '\\']) && *n != "..")
        .ok_or_else(|| "That isn't a saved YouTube link.".to_string())?;
    let full = library(&inner)?.media_dir().join(name);
    if !media::is_youtube_file(&full) {
        return Err("That isn't a saved YouTube link.".into());
    }
    Ok(media::read_youtube(&full)?.url)
}

/// The bytes of a PDF the operator picked, for pdf.js to draw. Only `.pdf`
/// files are read.
#[tauri::command]
pub async fn read_pdf(path: PathBuf) -> Result<Response, String> {
    let is_pdf = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    if !is_pdf {
        return Err("Pick a PDF file.".into());
    }
    let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    if size > MAX_PDF_BYTES {
        return Err("That PDF is too big (over 512 MB).".into());
    }
    // Read away from the async workers: a PDF can be hundreds of MB.
    let bytes = tauri::async_runtime::spawn_blocking(move || std::fs::read(&path))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"%PDF") {
        return Err("That file is not a PDF.".into());
    }
    Ok(Response::new(bytes))
}

/// Starts importing a guest's slides; returns the hidden folder the pages
/// are written into.
#[tauri::command]
pub async fn start_deck(state: State<'_, AppState>) -> Result<String, String> {
    let inner = state.lock();
    media::start_deck(&library(&inner)?.media_dir()).map_err(|e| e.to_string())
}

/// Writes one page of a deck being imported. The body is the page as a
/// PNG; the headers `deck-folder` and `deck-page` say where it goes.
#[tauri::command]
pub async fn add_deck_page(state: State<'_, AppState>, request: Request<'_>) -> Result<(), String> {
    let InvokeBody::Raw(png) = request.body() else {
        return Err("The page picture is missing.".into());
    };
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
            .ok_or_else(|| format!("The {name} header is missing."))
    };
    let folder = header("deck-folder")?;
    let page: usize = header("deck-page")?
        .parse()
        .map_err(|_| "The page number is not a number.".to_string())?;
    let inner = state.lock();
    media::add_deck_page(&library(&inner)?.media_dir(), &folder, page, png)
}

/// Finishes importing a deck under `name`; returns its library path.
#[tauri::command]
pub async fn finish_deck(
    state: State<'_, AppState>,
    folder: String,
    name: String,
) -> Result<String, String> {
    let inner = state.lock();
    media::finish_deck(&library(&inner)?.media_dir(), &folder, &name)
}

/// Throws away a deck import that failed or was canceled.
#[tauri::command]
pub async fn cancel_deck(state: State<'_, AppState>, folder: String) -> Result<(), String> {
    let inner = state.lock();
    media::cancel_deck(&library(&inner)?.media_dir(), &folder)
}

/// Play, pause, restart, go to a spot in or set the volume of the live
/// video; for a YouTube video, also turn its captions on or off.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum MediaControl {
    Play,
    Pause,
    Restart,
    Volume {
        percent: u8,
    },
    Captions {
        on: bool,
    },
    /// Go to this many seconds into the video.
    Seek {
        seconds: f64,
    },
}

/// Whether the screen shows a video the controls can work: a video file,
/// or a page with a YouTube video on it (a YouTube link from Media).
fn video_on_screen(content: &OutputContent) -> bool {
    match content {
        OutputContent::Media { video, .. } => *video,
        OutputContent::Freeform { page, .. } => page.layers.iter().any(|l| {
            matches!(
                l.content,
                remnant_core::freeform::LayerContent::Youtube { .. }
            )
        }),
        _ => false,
    }
}

/// Sent to both windows: the control and the volume to use.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct MediaEvent {
    control: MediaControl,
    volume: u8,
}

/// The video controls in the studio window. Play, pause and restart work
/// only while a video is live; the volume can be set at any time and is
/// used for every video until the app is closed.
#[tauri::command]
pub async fn media_control(
    app: AppHandle,
    state: State<'_, AppState>,
    control: MediaControl,
) -> Result<u8, String> {
    let control = match control {
        MediaControl::Seek { seconds } if !seconds.is_finite() => {
            return Err("That isn't a spot in the video.".into())
        }
        // No video runs a day long; keep the number sensible.
        MediaControl::Seek { seconds } => MediaControl::Seek {
            seconds: seconds.clamp(0.0, 86_400.0),
        },
        other => other,
    };
    let mut inner = state.lock();
    if let MediaControl::Volume { percent } = control {
        inner.media_volume = Some(percent.min(100));
    } else {
        if !video_on_screen(&inner.live.content()) {
            return Err("No video is on the screen.".into());
        }
    }
    let event = MediaEvent {
        control,
        volume: inner.media_volume.unwrap_or(100),
    };
    // In rehearsal mode the sanctuary screen's own video is left alone
    // (the volume still carries over).
    if !inner.rehearsal || matches!(event.control, MediaControl::Volume { .. }) {
        let _ = app.emit_to(SANCTUARY, MEDIA_CONTROL, &event);
    }
    let _ = app.emit_to(STUDIO, MEDIA_CONTROL, &event);
    Ok(event.volume)
}

/// The video volume, in percent, for the sanctuary window when it opens.
#[tauri::command]
pub async fn get_media_volume(state: State<'_, AppState>) -> Result<u8, String> {
    Ok(state.lock().media_volume.unwrap_or(100))
}
