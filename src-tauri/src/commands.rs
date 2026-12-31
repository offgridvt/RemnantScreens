//! Commands the studio and output windows call (via `invoke` in TypeScript).
//! Errors are returned as plain sentences the studio window can show.

use std::path::PathBuf;

use remnant_core::bible::{Bible, BookOutline, Passage, Span};
use remnant_core::displays::{describe, find_saved, suggest, SavedDisplay};
use remnant_core::hymnal::{self, import_folder, HymnSummary, Hymnal, ImportReport};
use remnant_core::library::{ChurchSettings, Library, OpenOutcome};
use remnant_core::song::Song;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::live::{live_view, refresh_studio, LiveView};
use crate::output_window;
use crate::state::{load_library, AppState};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayView {
    pub label: String,
    pub display: SavedDisplay,
    pub is_primary: bool,
    pub is_sanctuary: bool,
    pub is_suggested: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SanctuaryStatus {
    /// A sanctuary display has been chosen on this computer.
    pub chosen: bool,
    /// The chosen display is connected now.
    pub connected: bool,
    /// The output window is showing on it.
    pub showing: bool,
    /// The operator has the output switched on (it may be hidden while the
    /// display is unplugged).
    pub wanted: bool,
    pub label: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryView {
    pub path: String,
    pub church: ChurchSettings,
    pub hymn_count: usize,
    pub hymnal_problems: Vec<remnant_core::hymnal::FileProblem>,
    /// The church's fonts, the only ones offered in font lists.
    pub fonts: Vec<remnant_core::fonts::LibraryFont>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub app_version: String,
    pub library: Option<LibraryView>,
    pub displays: Vec<DisplayView>,
    pub sanctuary: SanctuaryStatus,
    pub live: LiveView,
    pub crash_reports: CrashReports,
    /// The church's switches for the features of 0.10.0.
    pub features: remnant_core::features::Features,
    /// The Bible versions the Bible tab offers (the KJV, built in, is not
    /// listed), and the default one (`None`: the KJV).
    pub bible_versions: Vec<remnant_core::bible::api::BibleVersion>,
    pub default_bible: Option<String>,
}

/// Whether crash reports can be sent, and the operator's answer.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashReports {
    /// False in a build made without a Sentry DSN.
    pub available: bool,
    /// `None` until the operator has been asked on this computer.
    pub enabled: Option<bool>,
}

fn library_view(inner: &crate::state::Inner) -> Option<LibraryView> {
    inner.library.as_ref().map(|lib| LibraryView {
        path: lib.root().display().to_string(),
        church: lib.church_settings().unwrap_or_default(),
        hymn_count: inner.hymnal.len(),
        hymnal_problems: inner.hymnal.problems.clone(),
        fonts: remnant_core::fonts::list_fonts(lib.root()),
    })
}

/// Everything the studio window needs to draw itself.
#[tauri::command]
pub async fn get_overview(app: AppHandle, state: State<'_, AppState>) -> Result<Overview, String> {
    let displays = output_window::list_displays(&app);
    let showing = output_window::is_showing(&app);
    let inner = state.lock();
    let saved = inner.computer.sanctuary_display.clone();
    let found = saved.as_ref().and_then(|s| find_saved(s, &displays));
    let suggested = if saved.is_none() {
        suggest(&displays)
    } else {
        None
    };
    let bible = inner
        .library
        .as_ref()
        .and_then(|l| remnant_core::bible::api::BibleSettings::load(l.root()).ok())
        .unwrap_or_default();
    let views = displays
        .iter()
        .enumerate()
        .map(|(i, d)| DisplayView {
            label: describe(d, i),
            display: SavedDisplay::from(d),
            is_primary: d.is_primary,
            is_sanctuary: found == Some(i),
            is_suggested: suggested == Some(i),
        })
        .collect();
    Ok(Overview {
        app_version: APP_VERSION.to_string(),
        library: library_view(&inner),
        displays: views,
        sanctuary: SanctuaryStatus {
            chosen: saved.is_some(),
            connected: found.is_some(),
            showing,
            wanted: inner.output_wanted,
            label: found.map(|i| describe(&displays[i], i)),
        },
        live: live_view(&inner),
        crash_reports: CrashReports {
            available: crate::crash::available(),
            enabled: inner.computer.crash_reports,
        },
        features: inner.features.clone(),
        bible_versions: bible.offered_versions().cloned().collect(),
        default_bible: bible.default_version().map(str::to_string),
    })
}

/// Saves the answer to "Send crash reports?" on this computer and turns
/// them on or off at once.
#[tauri::command]
pub async fn set_crash_reports(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    let mut inner = state.lock();
    inner.computer.crash_reports = Some(enabled);
    state.save_computer_settings(&inner)?;
    crate::crash::set_enabled(enabled);
    Ok(())
}

/// Saves the sanctuary display choice. If the output is on, it moves there.
#[tauri::command]
pub async fn set_sanctuary_display(
    app: AppHandle,
    state: State<'_, AppState>,
    display: SavedDisplay,
) -> Result<(), String> {
    let wanted = {
        let mut inner = state.lock();
        inner.computer.sanctuary_display = Some(display);
        inner.placed_on = None;
        state.save_computer_settings(&inner)?;
        inner.output_wanted
    };
    if wanted {
        output_window::open(&app)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn open_output(app: AppHandle) -> Result<(), String> {
    output_window::open(&app)
}

#[tauri::command]
pub async fn close_output(app: AppHandle) -> Result<(), String> {
    output_window::close(&app);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryOpened {
    pub outcome: OpenOutcome,
    pub path: String,
}

/// Opens or creates the library folder the operator picked.
#[tauri::command]
pub async fn choose_library(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<LibraryOpened, String> {
    if state.lock().pack.is_some() {
        return Err("Close the pack first, then choose the library folder.".into());
    }
    let (library, outcome) =
        Library::open_or_create(&PathBuf::from(&path), APP_VERSION).map_err(|e| e.to_string())?;
    let opened = LibraryOpened {
        outcome,
        path: library.root().display().to_string(),
    };
    crate::appearance::allow_library_files(&app, library.root());
    let mut inner = state.lock();
    load_library(&mut inner, library);
    crate::recovery::note_version(&mut inner);
    state.save_computer_settings(&inner)?;
    Ok(opened)
}

#[tauri::command]
pub async fn save_church_settings(
    state: State<'_, AppState>,
    mut settings: ChurchSettings,
) -> Result<(), String> {
    if !settings.readings_lookup_url.trim().is_empty() {
        settings.readings_lookup_url =
            remnant_core::library::check_web_address(&settings.readings_lookup_url)?;
    } else {
        settings.readings_lookup_url.clear();
    }
    let inner = state.lock();
    let lib = inner
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?;
    lib.save_church_settings(&settings)
        .map_err(|e| e.to_string())
}

/// A public-domain hymn in the hymn file format, to show how a hymn file is
/// laid out (Settings > Hymnal > Save sample hymn file).
const SAMPLE_HYMN: &str = include_str!("../../samples/hymnal/462 - Blessed Assurance.txt");

/// Saves the sample hymn file at `path`, a `.txt` file the operator chose.
#[tauri::command]
pub async fn save_sample_hymn(path: PathBuf) -> Result<(), String> {
    let is_txt = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("txt"));
    if !is_txt {
        return Err("The sample hymn can only be saved as a .txt file.".into());
    }
    remnant_core::library::write_atomic(&path, SAMPLE_HYMN.as_bytes()).map_err(|e| e.to_string())
}

/// Saves the whole library folder as one `.zip` file at `path` (Settings →
/// Library → Back up library…). It runs off the main thread, since a
/// library with videos can take a while.
#[tauri::command]
pub async fn backup_library(
    state: State<'_, AppState>,
    path: PathBuf,
) -> Result<remnant_core::backup::BackupReport, String> {
    let root = state
        .lock()
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?
        .root()
        .to_path_buf();
    tauri::async_runtime::spawn_blocking(move || remnant_core::backup::backup_library(&root, &path))
        .await
        .map_err(|e| e.to_string())?
}

/// Imports (or re-imports) a folder of hymn files into the library.
#[tauri::command]
pub async fn import_hymnal(
    state: State<'_, AppState>,
    path: String,
) -> Result<ImportReport, String> {
    let hymnal_dir = state
        .lock()
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?
        .hymnal_dir();
    // Hundreds of files, so read and written away from the async workers.
    let (report, hymnal) = tauri::async_runtime::spawn_blocking(move || {
        let report = import_folder(&PathBuf::from(path), &hymnal_dir)?;
        Ok::<_, remnant_core::library::LibraryError>((report, Hymnal::load(&hymnal_dir)?))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    state.lock().hymnal = hymnal;
    Ok(report)
}

fn hymnal_dir(state: &State<'_, AppState>) -> Result<PathBuf, String> {
    Ok(state
        .lock()
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?
        .hymnal_dir())
}

/// The text of a hymn's file, for the hymn editor in Settings → Library.
#[tauri::command]
pub async fn get_hymn_text(state: State<'_, AppState>, number: u32) -> Result<String, String> {
    let dir = hymnal_dir(&state)?;
    tauri::async_runtime::spawn_blocking(move || hymnal::read_hymn_text(&dir, number))
        .await
        .map_err(|e| e.to_string())?
}

/// Saves a hymn edited or added in Settings → Library (`new` for an added
/// one) and loads the hymnal again, so the Hymns tab shows it at once.
/// Only the library's copy changes. Returns the file name.
#[tauri::command]
pub async fn save_hymn(
    app: AppHandle,
    state: State<'_, AppState>,
    number: u32,
    text: String,
    new: bool,
) -> Result<String, String> {
    let dir = hymnal_dir(&state)?;
    let (file, loaded) = tauri::async_runtime::spawn_blocking(move || {
        let file = hymnal::save_hymn(&dir, number, &text, new)?;
        Ok::<_, String>((file, Hymnal::load(&dir).map_err(|e| e.to_string())?))
    })
    .await
    .map_err(|e| e.to_string())??;
    let mut inner = state.lock();
    inner.hymnal = loaded;
    refresh_studio(&app, &inner);
    Ok(file)
}

/// Deletes a hymn from the library's hymnal (Settings → Library). Schedules
/// that use it keep the part, which says the hymn isn't in the hymnal.
#[tauri::command]
pub async fn delete_hymn(
    app: AppHandle,
    state: State<'_, AppState>,
    number: u32,
) -> Result<(), String> {
    let dir = hymnal_dir(&state)?;
    let loaded = tauri::async_runtime::spawn_blocking(move || {
        hymnal::delete_hymn(&dir, number)?;
        Hymnal::load(&dir).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())??;
    let mut inner = state.lock();
    inner.hymnal = loaded;
    refresh_studio(&app, &inner);
    Ok(())
}

#[tauri::command]
pub async fn search_hymns(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<HymnSummary>, String> {
    Ok(state.lock().hymnal.search(&query, 200))
}

#[tauri::command]
pub async fn get_hymn(state: State<'_, AppState>, number: u32) -> Result<Song, String> {
    state
        .lock()
        .hymnal
        .get(number)
        .cloned()
        .ok_or_else(|| format!("There is no hymn {number} in the hymnal."))
}

#[tauri::command]
pub async fn lookup_bible(reference: String) -> Result<Passage, String> {
    Bible::kjv().lookup(&reference).map_err(|e| e.to_string())
}

/// The books, chapters and verse counts for the Bible tab's browser.
#[tauri::command]
pub async fn bible_outline() -> Vec<BookOutline> {
    Bible::kjv().outline()
}

/// Where a reference lies, so the Bible tab's browser can open at it.
#[tauri::command]
pub async fn locate_bible(reference: String) -> Result<Span, String> {
    Bible::kjv().locate(&reference).map_err(|e| e.to_string())
}
