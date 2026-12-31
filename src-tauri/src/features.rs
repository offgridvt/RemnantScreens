//! The features of 0.10.0 that are off until turned on: the church-wide
//! switches (`settings/features.json`), the Sabbath morning check and the
//! service log. Rehearsal mode is in `live.rs`, words on phones in
//! `remote.rs` and the speaker view in `speaker.rs`.

use std::sync::Mutex;
use std::time::Duration;

use remnant_core::features::Features;
use remnant_core::items::ItemRef;
use remnant_core::service_log::{self, DayLog, LogEntry, LogKind};
use remnant_core::sync::FileState;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::state::{AppState, Inner};

// ---------- the switches ----------

#[tauri::command]
pub async fn get_features(state: State<'_, AppState>) -> Result<Features, String> {
    Ok(state.lock().features.clone())
}

#[tauri::command]
pub async fn save_features(
    app: AppHandle,
    state: State<'_, AppState>,
    features: Features,
) -> Result<Features, String> {
    let mut inner = state.lock();
    let root = inner
        .library
        .as_ref()
        .map(|l| l.root().to_path_buf())
        .ok_or("Choose a library folder first.")?;
    features.save(&root)?;
    inner.features = features.clone();
    crate::live::refresh_studio(&app, &inner);
    Ok(features)
}

// ---------- the service log ----------

/// Writes to the log one at a time, in the order things went live.
static LOG_WRITES: Mutex<()> = Mutex::new(());

fn today_and_now() -> (String, String) {
    let now = chrono::Local::now();
    (
        now.format("%Y-%m-%d").to_string(),
        now.format("%H:%M:%S").to_string(),
    )
}

/// Deletes the service log's days older than six months
/// (`service_log::KEEP_MONTHS`), as the app opens. It runs on a thread of
/// its own, so opening never waits for a library in the cloud; a file that
/// can't be deleted is left and never stops the app.
pub fn remove_old_log_days(root: std::path::PathBuf) {
    let (today, _) = today_and_now();
    let _ = std::thread::Builder::new()
        .name("service-log-cleanup".into())
        .spawn(move || {
            let _turn = LOG_WRITES.lock().unwrap_or_else(|e| e.into_inner());
            let removed = service_log::remove_old_days(&root, &today);
            if removed > 0 {
                crate::log::info(&format!(
                    "deleted {removed} service log day(s) older than {} months",
                    service_log::KEEP_MONTHS
                ));
            }
        });
}

/// What is live now, as a line of the log (without its kind and time).
fn live_entry(inner: &Inner) -> Option<LogEntry> {
    let live = inner.live.item.as_ref()?;
    let part = live
        .schedule_entry
        .as_ref()
        .and_then(|id| {
            inner
                .schedule
                .as_ref()?
                .schedule
                .entries
                .iter()
                .find(|e| &e.id == id)
                .map(|e| e.label.clone())
        })
        .unwrap_or_default();
    Some(LogEntry {
        kind: LogKind::Live,
        time: String::new(),
        part,
        what: live.presentation.title.clone(),
        slide: live
            .presentation
            .slides
            .get(live.slide)
            .map(|s| s.label.clone())
            .unwrap_or_default(),
        note: String::new(),
    })
}

fn write_later(root: std::path::PathBuf, date: String, entry: LogEntry) {
    let _ = std::thread::Builder::new()
        .name("service-log".into())
        .spawn(move || {
            let _turn = LOG_WRITES.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(e) = service_log::append(&root, &date, entry) {
                crate::log::warn(&format!("could not write the service log: {e}"));
            }
        });
}

/// Notes in the service log that something went live, if the log is on.
/// Written on a thread of its own, so Go live never waits for it. The
/// default slide isn't noted: it goes up between every part.
pub fn log_live(inner: &Inner) {
    if !inner.features.service_log {
        return;
    }
    if inner
        .live
        .item
        .as_ref()
        .is_some_and(|l| l.item == ItemRef::DefaultSlide)
    {
        return;
    }
    let (Some(library), Some(mut entry)) = (inner.library.as_ref(), live_entry(inner)) else {
        return;
    };
    let (date, time) = today_and_now();
    entry.time = time;
    write_later(library.root().to_path_buf(), date, entry);
}

/// Adds the operator's note to the service log, tied to the slide that is
/// live.
#[tauri::command]
pub async fn add_log_note(state: State<'_, AppState>, note: String) -> Result<(), String> {
    let note = note.trim().to_string();
    if note.is_empty() {
        return Err("Type a note first.".into());
    }
    let inner = state.lock();
    if !inner.features.service_log {
        return Err("The service log is off. Turn it on in Settings → Service log.".into());
    }
    let root = inner
        .library
        .as_ref()
        .map(|l| l.root().to_path_buf())
        .ok_or("Choose a library folder first.")?;
    let mut entry = live_entry(&inner).unwrap_or(LogEntry {
        kind: LogKind::Note,
        time: String::new(),
        part: String::new(),
        what: "Nothing live".into(),
        slide: String::new(),
        note: String::new(),
    });
    entry.kind = LogKind::Note;
    entry.note = note;
    let (date, time) = today_and_now();
    entry.time = time;
    drop(inner);
    write_later(root, date, entry);
    Ok(())
}

fn library_root(state: &AppState) -> Result<std::path::PathBuf, String> {
    state
        .lock()
        .library
        .as_ref()
        .map(|l| l.root().to_path_buf())
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

/// The days that have a service log, newest first.
#[tauri::command]
pub async fn service_log_days(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    Ok(service_log::days(&library_root(&state)?))
}

/// One day's service log.
#[tauri::command]
pub async fn get_service_log(state: State<'_, AppState>, date: String) -> Result<DayLog, String> {
    // A note just written may still be on its way.
    let _turn = LOG_WRITES.lock().unwrap_or_else(|e| e.into_inner());
    service_log::load_day(&library_root(&state)?, &date)
}

/// Saves one day's log as a text file where the operator chose.
#[tauri::command]
pub async fn save_service_log(
    state: State<'_, AppState>,
    date: String,
    path: std::path::PathBuf,
) -> Result<(), String> {
    let is_txt = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("txt"));
    if !is_txt {
        return Err("The service log can only be saved as a .txt file.".into());
    }
    let (root, church) = {
        let inner = state.lock();
        let library = inner
            .library
            .as_ref()
            .ok_or("Choose a library folder first.")?;
        let church = library
            .church_settings()
            .map(|c| c.church_name)
            .unwrap_or_default();
        (library.root().to_path_buf(), church)
    };
    let log = service_log::load_day(&root, &date)?;
    remnant_core::library::write_atomic(&path, log.to_text(&church).as_bytes())
        .map_err(|e| e.to_string())
}

// ---------- the Sabbath morning check ----------

/// One thing the Sabbath morning check found.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// The schedule part it is about, to open it; none for the whole service.
    pub entry: Option<String>,
    /// The part's name, e.g. "Opening hymn".
    pub part: String,
    pub problem: String,
}

/// What the check found, and the videos for the studio to try loading
/// (only a web view can tell whether a video will play).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckReport {
    pub findings: Vec<Finding>,
    pub videos: Vec<VideoToTry>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoToTry {
    pub entry: String,
    pub part: String,
    /// Full path on this computer.
    pub path: String,
}

/// Looks over the open schedule before the service: parts with nothing in
/// them, files missing or still in the cloud, Bible versions not saved,
/// videos to try and, when the service has a YouTube video, whether the
/// internet is reachable.
#[tauri::command]
pub async fn sabbath_check(state: State<'_, AppState>) -> Result<CheckReport, String> {
    let (mut findings, videos, youtube) = {
        let inner = state.lock();
        let open = inner
            .schedule
            .as_ref()
            .ok_or("Open this week's schedule first.")?;
        let src = inner.schedule_src();
        let entries = &open.schedule.entries;
        let mut findings = Vec::new();
        let mut videos = Vec::new();
        let mut youtube = Vec::new();
        let name = |e: &remnant_core::schedule::ScheduleEntry| {
            if e.label.trim().is_empty() {
                e.item.as_ref().map(|i| i.describe()).unwrap_or_default()
            } else {
                e.label.clone()
            }
        };
        for e in entries {
            let part = name(e);
            let mut say = |problem: String| {
                findings.push(Finding {
                    entry: Some(e.id.clone()),
                    part: part.clone(),
                    problem,
                })
            };
            match &e.item {
                None => {
                    say("Nothing is in this part. That's fine for a prayer or a heading.".into())
                }
                Some(ItemRef::Sermon { title, .. }) if title.trim().is_empty() => {
                    say("The sermon title is empty.".into())
                }
                Some(ItemRef::SpecialMusic { performer }) if performer.trim().is_empty() => {
                    say("No one is named for the special music.".into())
                }
                Some(item) => {
                    if let Err(problem) =
                        crate::live::build_presentation(&src, item, Some(&e.options))
                    {
                        say(problem);
                    } else if let Some(notice) = crate::bible::notice_for(&src, item) {
                        say(notice);
                    }
                    if let ItemRef::Media { path } = item {
                        let full = src.library.and_then(|l| l.resolve(path));
                        if let Some(full) = full {
                            if remnant_core::media::is_youtube_file(&full) {
                                youtube.push((e.id.clone(), part.clone()));
                            } else if remnant_core::media::file_kind(&full)
                                == Some(remnant_core::media::MediaKind::Video)
                                && full.exists()
                            {
                                videos.push(VideoToTry {
                                    entry: e.id.clone(),
                                    part: part.clone(),
                                    path: full.to_string_lossy().into_owned(),
                                });
                            }
                        }
                    }
                    if let ItemRef::Freeform { .. } | ItemRef::Announcements = item {
                        if let Ok(p) = crate::live::build_presentation(&src, item, Some(&e.options))
                        {
                            let has_youtube = p.slides.iter().any(|s| {
                                matches!(&s.content, remnant_core::output::OutputContent::Freeform { page, .. }
                                    if page.layers.iter().any(|l| matches!(l.content, remnant_core::freeform::LayerContent::Youtube { .. })))
                            });
                            if has_youtube {
                                youtube.push((e.id.clone(), part.clone()));
                            }
                        }
                    }
                }
            }
        }
        for f in crate::sync::check(&inner).files {
            let why = match f.state {
                FileState::NotDownloaded => {
                    format!("{} is still in the cloud, not on this computer.", f.path)
                }
                _ => format!("{} is missing from the library.", f.path),
            };
            for label in &f.used_by {
                let entry = entries
                    .iter()
                    .find(|e| &name(e) == label)
                    .map(|e| e.id.clone());
                findings.push(Finding {
                    entry,
                    part: label.clone(),
                    problem: why.clone(),
                });
            }
        }
        (findings, videos, youtube)
    };
    if !youtube.is_empty() && !internet_reachable().await {
        for (entry, part) in youtube {
            findings.push(Finding {
                entry: Some(entry),
                part,
                problem: "This part has a YouTube video, and YouTube can't be reached from this computer. Check the internet connection.".into(),
            });
        }
    }
    Ok(CheckReport { findings, videos })
}

/// Whether YouTube answers within a few seconds.
async fn internet_reachable() -> bool {
    tauri::async_runtime::spawn_blocking(|| {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(6)))
            .http_status_as_error(false)
            .build()
            .into();
        agent.head("https://www.youtube.com/").call().is_ok()
    })
    .await
    .unwrap_or(false)
}
