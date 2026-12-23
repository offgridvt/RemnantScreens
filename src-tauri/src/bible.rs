//! Bible versions from API.Bible (0.10.0): Settings → Bible, fetching and
//! keeping passages, and API.Bible's usage reports (FUMS).
//!
//! The church's key is in the library (`settings/bible.json`). Network
//! requests run on threads of their own and never while the app state is
//! locked, so Next never waits for the internet. Fetched passages are kept
//! in the library under `bible/` (see `remnant_core::bible::api`); a
//! background thread fetches the open schedule's passages that aren't kept
//! yet and fetches kept ones again before they are 30 days old.
//!
//! Usage reports: API.Bible asks apps that show Scripture in a web view to
//! report each time a passage is shown, with a random id for the device and
//! for the session and nothing else. The report is queued in this
//! computer's settings folder (`bible-usage.json`) while offline and sent
//! when the internet is back.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use remnant_core::bible::api::{
    self, all_cached, load_cached, now_seconds, passage_id, read_passage, read_versions,
    save_cached, BibleSettings, BibleVersion, CachedPassage, Freshness,
};
use remnant_core::bible::{Bible, Passage};
use remnant_core::items::ItemRef;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::state::{AppState, Src};

/// How long a request to API.Bible may take.
const TIMEOUT: Duration = Duration::from_secs(15);
/// How often the background thread looks for passages to fetch again.
const REFRESH_EVERY: Duration = Duration::from_secs(30 * 60);
/// The most usage tokens kept while offline (the oldest go first).
const MAX_QUEUED: usize = 2000;

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into()
}

/// What API.Bible's answer to a request means for the operator.
fn request_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(401) | ureq::Error::StatusCode(403) => {
            "API.Bible didn't accept the key. Check it in Settings → Bible.".into()
        }
        ureq::Error::StatusCode(404) => {
            "API.Bible doesn't have that passage in this version.".into()
        }
        ureq::Error::StatusCode(429) => {
            "API.Bible says the key has been used too much for now. Try again later.".into()
        }
        ureq::Error::StatusCode(code) => format!("API.Bible answered with an error ({code})."),
        _ => "API.Bible couldn't be reached. Check the internet connection.".into(),
    }
}

/// Asks API.Bible for `url` with the church's key.
fn get(url: &str, key: &str) -> Result<String, String> {
    let mut response = agent()
        .get(url)
        .header("api-key", key.trim())
        .header("Accept", "application/json")
        .header(
            "User-Agent",
            concat!("RemnantScreens/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(request_error)?;
    response
        .body_mut()
        .with_config()
        .limit(5_000_000)
        .read_to_string()
        .map_err(|_| "API.Bible's answer couldn't be read.".to_string())
}

// ---------- Settings → Bible ----------

/// What Settings → Bible shows. The key itself never goes back to the
/// studio: only whether there is one and its last four characters.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleView {
    pub has_key: bool,
    pub key_end: String,
    pub versions: Vec<BibleVersion>,
    /// The ids of the versions the Bible tab offers.
    pub offered: Vec<String>,
    pub default_bible: Option<String>,
}

fn view(settings: &BibleSettings) -> BibleView {
    let key = settings.api_key.trim();
    let end: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    BibleView {
        has_key: !key.is_empty(),
        key_end: end,
        versions: settings.versions.clone(),
        offered: settings.offered.clone(),
        default_bible: settings.default_version().map(str::to_string),
    }
}

fn library_root(state: &AppState) -> Result<PathBuf, String> {
    state
        .lock()
        .library
        .as_ref()
        .map(|l| l.root().to_path_buf())
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

#[tauri::command]
pub async fn get_bible_settings(state: State<'_, AppState>) -> Result<BibleView, String> {
    let root = library_root(&state)?;
    Ok(view(&BibleSettings::load(&root)?))
}

/// Checks a key with API.Bible and, if it works, saves it with the list
/// of versions it allows. An empty key takes the key out (KJV only).
#[tauri::command]
pub async fn save_bible_key(state: State<'_, AppState>, key: String) -> Result<BibleView, String> {
    let root = library_root(&state)?;
    let key = key.trim().to_string();
    let mut settings = BibleSettings::load(&root)?;
    if key.is_empty() {
        settings.api_key.clear();
        settings.versions.clear();
        settings.offered.clear();
        settings.default_bible = None;
        settings.save(&root)?;
        return Ok(view(&settings));
    }
    let versions = list_versions(key.clone()).await?;
    settings.api_key = key;
    settings
        .offered
        .retain(|id| versions.iter().any(|v| &v.id == id));
    settings.versions = versions;
    settings.save(&root)?;
    wake();
    Ok(view(&settings))
}

/// Asks API.Bible again which versions the saved key allows.
#[tauri::command]
pub async fn test_bible_key(state: State<'_, AppState>) -> Result<BibleView, String> {
    let root = library_root(&state)?;
    let mut settings = BibleSettings::load(&root)?;
    if !settings.has_key() {
        return Err("Paste the church's API.Bible key first.".into());
    }
    let versions = list_versions(settings.api_key.clone()).await?;
    settings
        .offered
        .retain(|id| versions.iter().any(|v| &v.id == id));
    settings.versions = versions;
    settings.save(&root)?;
    Ok(view(&settings))
}

/// Sets which versions the Bible tab offers beside the KJV.
#[tauri::command]
pub async fn set_offered_bibles(
    state: State<'_, AppState>,
    offered: Vec<String>,
) -> Result<BibleView, String> {
    let root = library_root(&state)?;
    let mut settings = BibleSettings::load(&root)?;
    let mut kept: Vec<String> = Vec::new();
    for id in offered {
        if settings.versions.iter().any(|v| v.id == id) && !kept.contains(&id) {
            kept.push(id);
        }
    }
    settings.offered = kept;
    settings.save(&root)?;
    Ok(view(&settings))
}

async fn list_versions(key: String) -> Result<Vec<BibleVersion>, String> {
    let body = tauri::async_runtime::spawn_blocking(move || get(&api::versions_url(), &key))
        .await
        .map_err(|e| e.to_string())??;
    let versions = read_versions(&body)?;
    if versions.is_empty() {
        return Err("API.Bible accepted the key but lists no versions for it. Add versions on the API.Bible website, then press Test.".into());
    }
    Ok(versions)
}

/// Sets the version used when none is chosen (`None`: the built-in KJV).
#[tauri::command]
pub async fn set_default_bible(
    state: State<'_, AppState>,
    bible: Option<String>,
) -> Result<BibleView, String> {
    let root = library_root(&state)?;
    let mut settings = BibleSettings::load(&root)?;
    if let Some(id) = &bible {
        if !settings.versions.iter().any(|v| &v.id == id) {
            return Err(
                "That version isn't one the church's key allows. Press Test to see the list again."
                    .into(),
            );
        }
        // The default is always one of the versions offered.
        if !settings.offered.contains(id) {
            settings.offered.push(id.clone());
        }
    }
    settings.default_bible = bible;
    settings.save(&root)?;
    Ok(view(&settings))
}

// ---------- fetching and keeping passages ----------

/// Fetches a passage in a version and keeps it in the library, unless it
/// is kept already and not due to be fetched again. Called by the studio
/// before it shows a passage in another version than the KJV.
#[tauri::command]
pub async fn fetch_passage(
    app: AppHandle,
    state: State<'_, AppState>,
    reference: String,
    bible: String,
) -> Result<(), String> {
    let root = library_root(&state)?;
    let fetched = tauri::async_runtime::spawn_blocking(move || ensure(&root, &reference, &bible))
        .await
        .map_err(|e| e.to_string())??;
    if fetched {
        let inner = state.lock();
        crate::live::refresh_studio(&app, &inner);
    }
    Ok(())
}

/// Makes sure a passage is kept and fresh. True if it was fetched now.
fn ensure(root: &Path, reference: &str, bible: &str) -> Result<bool, String> {
    let span = Bible::kjv().locate(reference).map_err(|e| e.to_string())?;
    let id = passage_id(&span);
    if let Some(kept) = load_cached(root, bible, &id) {
        if kept.freshness(now_seconds()) == Freshness::Fresh {
            return Ok(false);
        }
    }
    let settings = BibleSettings::load(root)?;
    if !settings.has_key() {
        return Err("Paste the church's API.Bible key in Settings → Bible to use versions other than the KJV.".into());
    }
    let abbreviation = settings.abbreviation(Some(bible));
    let body = get(&api::passage_url(bible, &span), &settings.api_key)?;
    let passage = read_passage(&body, bible, &abbreviation, &span, now_seconds())?;
    save_cached(root, &passage)?;
    Ok(true)
}

/// A passage as it is shown, with the version's copyright line and, when
/// the version's text couldn't be used, why the KJV is shown instead.
pub struct Shown {
    pub passage: Passage,
    /// The copyright line for a version from API.Bible.
    pub copyright: Option<String>,
    pub notice: Option<String>,
}

/// The verses of a passage part in its version: the built-in KJV, or the
/// version's text kept in the library. Text that isn't kept, or is past
/// API.Bible's 30 days, is shown as the KJV with a notice for the studio.
pub fn passage_for(
    src: &Src,
    reference: &str,
    bible: Option<&str>,
    red_letters: bool,
) -> Result<Shown, String> {
    let kjv = || -> Result<Passage, String> {
        let mut p = Bible::kjv().lookup(reference).map_err(|e| e.to_string())?;
        if red_letters {
            Bible::kjv().mark_red_letters(&mut p);
        }
        Ok(p)
    };
    let (Some(bible), Some(library)) = (bible, src.library) else {
        return Ok(Shown {
            passage: kjv()?,
            copyright: None,
            notice: None,
        });
    };
    let root = library.root();
    let found = Bible::kjv().lookup(reference).map_err(|e| e.to_string())?;
    let span = Bible::kjv().locate(reference).map_err(|e| e.to_string())?;
    let kept = load_cached(root, bible, &passage_id(&span));
    match kept {
        Some(p) if p.freshness(now_seconds()) != Freshness::Expired => Ok(Shown {
            copyright: (!p.copyright.is_empty()).then(|| p.copyright.clone()),
            passage: p.passage(&found.reference, found.book_index),
            notice: None,
        }),
        kept => {
            let abbreviation = kept.map(|p| p.abbreviation).unwrap_or_else(|| {
                BibleSettings::load(root)
                    .map(|s| s.abbreviation(Some(bible)))
                    .unwrap_or_else(|_| "Bible".into())
            });
            let notice = if load_cached(root, bible, &passage_id(&span)).is_some() {
                format!("The {abbreviation} text of {} is more than 30 days old and couldn't be fetched again, so the KJV is shown. Connect to the internet to bring it back.", found.reference)
            } else {
                format!("The {abbreviation} text of {} isn't saved on this computer yet, so the KJV is shown. It is fetched when the computer is online.", found.reference)
            };
            Ok(Shown {
                passage: kjv()?,
                copyright: None,
                notice: Some(notice),
            })
        }
    }
}

/// Why a passage part would show the KJV in place of its version, if it
/// would (for the studio and the Sabbath morning check).
pub fn notice_for(src: &Src, item: &ItemRef) -> Option<String> {
    match item {
        ItemRef::Passage {
            reference,
            bible: Some(bible),
        } => passage_for(src, reference, Some(bible), false)
            .ok()
            .and_then(|s| s.notice),
        _ => None,
    }
}

// ---------- the background thread ----------

static WAKE: AtomicBool = AtomicBool::new(false);

/// Asks the background thread to look for passages to fetch now (after a
/// schedule opens or is saved, or a key is saved).
pub fn wake() {
    WAKE.store(true, Ordering::SeqCst);
}

/// Starts the thread that keeps passages fresh and sends usage reports.
pub fn start(app: AppHandle) {
    load_queue(&app);
    let _ = std::thread::Builder::new()
        .name("bible-versions".into())
        .spawn(move || {
            let mut last: Option<Instant> = None;
            let mut send_after: Option<Instant> = None;
            loop {
                let due = last.is_none_or(|t| t.elapsed() >= REFRESH_EVERY);
                if due || WAKE.swap(false, Ordering::SeqCst) {
                    last = Some(Instant::now());
                    refresh(&app);
                }
                // After a report fails (no internet), wait a few minutes.
                if send_after.is_none_or(|t| Instant::now() >= t) {
                    send_after =
                        (!send_usage(&app)).then(|| Instant::now() + Duration::from_secs(5 * 60));
                }
                std::thread::sleep(Duration::from_secs(5));
            }
        });
}

/// Fetches the open schedule's passages that aren't kept yet, fetches kept
/// passages again once they are due, and takes out kept passages past 30
/// days that couldn't be fetched again.
fn refresh(app: &AppHandle) {
    let (root, wanted) = {
        let state = app.state::<AppState>();
        let inner = state.lock();
        let Some(library) = inner.library.as_ref() else {
            return;
        };
        let wanted: BTreeSet<(String, String)> = inner
            .schedule
            .as_ref()
            .map(|s| &s.schedule.entries)
            .into_iter()
            .flatten()
            .filter_map(|e| match &e.item {
                Some(ItemRef::Passage {
                    reference,
                    bible: Some(bible),
                }) => Some((reference.clone(), bible.clone())),
                _ => None,
            })
            .collect();
        (library.root().to_path_buf(), wanted)
    };
    let Ok(settings) = BibleSettings::load(&root) else {
        return;
    };
    if !settings.has_key() {
        return;
    }
    let mut changed = false;
    for (reference, bible) in &wanted {
        match ensure(&root, reference, bible) {
            Ok(fetched) => changed |= fetched,
            Err(e) => crate::log::info(&format!("bible: could not fetch a passage: {e}")),
        }
    }
    let now = now_seconds();
    for (path, kept) in all_cached(&root) {
        match kept.freshness(now) {
            Freshness::Fresh => {}
            freshness => match refetch(&settings, &kept, now) {
                Ok(fresh) => {
                    changed |= save_cached(&root, &fresh).is_ok();
                }
                Err(_) if freshness == Freshness::Expired => {
                    // API.Bible's terms: never kept past 30 days.
                    let _ = std::fs::remove_file(&path);
                    changed = true;
                }
                Err(_) => {}
            },
        }
    }
    if changed {
        let state = app.state::<AppState>();
        let inner = state.lock();
        crate::live::refresh_studio(app, &inner);
    }
}

fn refetch(
    settings: &BibleSettings,
    kept: &CachedPassage,
    now: u64,
) -> Result<CachedPassage, String> {
    let (first, last) = kept
        .verses
        .first()
        .zip(kept.verses.last())
        .ok_or("no verses")?;
    let book = api::USFM
        .iter()
        .position(|b| kept.passage_id.starts_with(&format!("{b}.")))
        .ok_or("unknown book")?;
    let span = remnant_core::bible::Span {
        book,
        start_chapter: first.chapter,
        start_verse: first.verse,
        end_chapter: last.chapter,
        end_verse: last.verse,
    };
    // A passage whose numbering differs from the KJV's keeps its own id.
    let url = format!(
        "{}/bibles/{}/passages/{}?content-type=text&include-notes=false&include-titles=false&include-chapter-numbers=false&include-verse-numbers=true&include-verse-spans=false",
        api::API_BASE,
        kept.bible,
        kept.passage_id
    );
    let body = get(&url, &settings.api_key)?;
    let mut fresh = read_passage(&body, &kept.bible, &kept.abbreviation, &span, now)?;
    fresh.passage_id = kept.passage_id.clone();
    Ok(fresh)
}

// ---------- usage reports (FUMS) ----------

struct Usage {
    file: Option<PathBuf>,
    device: String,
    tokens: Vec<String>,
}

static USAGE: Mutex<Option<Usage>> = Mutex::new(None);
static SESSION: OnceLock<String> = OnceLock::new();

fn session_id() -> &'static str {
    SESSION.get_or_init(crate::remote::random_hex)
}

#[derive(serde::Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct UsageFile {
    device: String,
    tokens: Vec<String>,
}

fn load_queue(app: &AppHandle) {
    let file = app
        .path()
        .app_config_dir()
        .ok()
        .map(|d| d.join("bible-usage.json"));
    let saved: UsageFile = file
        .as_ref()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    let device = if saved.device.len() >= 16 {
        saved.device
    } else {
        crate::remote::random_hex()
    };
    let usage = Usage {
        file,
        device,
        tokens: saved.tokens,
    };
    save_queue(&usage);
    *USAGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(usage);
}

fn save_queue(usage: &Usage) {
    let Some(file) = &usage.file else { return };
    let saved = UsageFile {
        device: usage.device.clone(),
        tokens: usage.tokens.clone(),
    };
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(&saved) {
        let _ = remnant_core::library::write_atomic(file, json.as_bytes());
    }
}

/// Notes that a passage in a version from API.Bible was shown on the
/// sanctuary screen, for the next usage report.
pub fn note_shown(src: &Src, item: &ItemRef) {
    let ItemRef::Passage {
        reference,
        bible: Some(bible),
    } = item
    else {
        return;
    };
    let Some(library) = src.library else { return };
    let Ok(span) = Bible::kjv().locate(reference) else {
        return;
    };
    let Some(kept) = load_cached(library.root(), bible, &passage_id(&span)) else {
        return;
    };
    if kept.fums_token.is_empty() || kept.freshness(now_seconds()) == Freshness::Expired {
        return;
    }
    let mut guard = USAGE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(usage) = guard.as_mut() {
        usage.tokens.push(kept.fums_token);
        if usage.tokens.len() > MAX_QUEUED {
            let extra = usage.tokens.len() - MAX_QUEUED;
            usage.tokens.drain(..extra);
        }
        save_queue(usage);
    }
}

/// Sends the queued usage tokens, up to 20 at a time. Anything that can't
/// be sent stays queued for later. False when sending failed.
fn send_usage(_app: &AppHandle) -> bool {
    let (batch, device) = {
        let guard = USAGE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(usage) = guard.as_ref() else {
            return true;
        };
        if usage.tokens.is_empty() {
            return true;
        }
        let batch: Vec<String> = usage.tokens.iter().take(20).cloned().collect();
        (batch, usage.device.clone())
    };
    let url = api::fums_url(&batch, &device, session_id());
    let sent = agent()
        .get(&url)
        .header(
            "User-Agent",
            concat!("RemnantScreens/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .is_ok();
    if !sent {
        return false;
    }
    let mut guard = USAGE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(usage) = guard.as_mut() {
        let n = batch.len().min(usage.tokens.len());
        usage.tokens.drain(..n);
        save_queue(usage);
    }
    true
}
