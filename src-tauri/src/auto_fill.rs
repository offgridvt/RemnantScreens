//! Auto fill from the bulletin sheet (see `remnant_core::auto_fill`).
//!
//! The sheet's link is the church's own: it is kept in the library and
//! never written to the log or a crash report.

use std::time::{Duration, Instant};

use remnant_core::auto_fill::{self, AutoFillSettings, FillPlan, Sheet};
use remnant_core::bible::Bible;
use remnant_core::items::ItemRef;
use remnant_core::schedule::Schedule;
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

fn root(state: &State<'_, AppState>) -> Result<std::path::PathBuf, String> {
    let inner = state.lock();
    inner
        .library
        .as_ref()
        .map(|l| l.root().to_path_buf())
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

/// How long a read of the sheet may take before it gives up. The studio
/// gives up a little later still, in case this one doesn't.
const TIME_LIMIT_SECS: u64 = 15;

/// Reads the sheet as CSV. Errors are plain words for the operator and
/// never hold the link.
fn fetch_csv(settings: &AutoFillSettings) -> Result<String, String> {
    if settings.sheet.trim().is_empty() {
        return Err("Paste the bulletin sheet's link in Settings → Auto-compile first.".into());
    }
    let address = auto_fill::csv_address(&settings.sheet, &settings.tab)?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_global(Some(Duration::from_secs(TIME_LIMIT_SECS)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(&address)
        .header(
            "User-Agent",
            concat!("RemnantScreens/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|_| {
            "The sheet couldn't be reached. Check that this computer is online.".to_string()
        })?;
    let status = response.status().as_u16();
    let is_html = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.contains("html"));
    if status == 401 || status == 403 || (status < 300 && is_html) {
        return Err("The sheet isn't open to the app. In Google Sheets, click Share and set General access to \"Anyone with the link\" (Viewer).".into());
    }
    if status == 404 || status == 400 {
        return Err(if settings.tab.trim().is_empty() {
            "The sheet wasn't found. Check the link in Settings → Auto-compile.".into()
        } else {
            "The sheet or its tab wasn't found. Check the link and the tab's name in Settings → Auto-compile.".into()
        });
    }
    if status >= 300 {
        return Err(format!(
            "The sheet couldn't be read just now (the server answered {status}). Try again in a minute."
        ));
    }
    response
        .body_mut()
        .with_config()
        .limit(10_000_000)
        .read_to_string()
        .map_err(|_| "The sheet couldn't be read. Try again in a minute.".to_string())
}

async fn fetch_sheet(settings: AutoFillSettings) -> Result<Sheet, String> {
    let text = tauri::async_runtime::spawn_blocking(move || fetch_csv(&settings))
        .await
        .map_err(|_| "The sheet couldn't be read. Try again in a minute.".to_string())??;
    let sheet = Sheet::from_csv(&text);
    if sheet.labels().is_empty() {
        return Err("The sheet has no rows named in its first column.".into());
    }
    Ok(sheet)
}

/// Reads the sheet, and notes in the log (for problem reports) when the
/// read started, how it went and how long it took. The log never holds the
/// link or anything from the sheet but its counts.
async fn read_sheet(settings: AutoFillSettings, why: &str) -> Result<Sheet, String> {
    crate::log::info(&format!("auto fill: reading the sheet ({why})"));
    let started = Instant::now();
    let result = fetch_sheet(settings).await;
    let took = started.elapsed().as_millis();
    match &result {
        Ok(sheet) => crate::log::info(&format!(
            "auto fill: read the sheet in {took} ms: {} rows, {} weeks",
            sheet.labels().len(),
            sheet.dates().len()
        )),
        Err(e) => crate::log::warn(&format!(
            "auto fill: the sheet couldn't be read after {took} ms: {e}"
        )),
    }
    result
}

/// Settings → Auto-compile, from the library.
#[tauri::command]
pub async fn get_auto_fill(state: State<'_, AppState>) -> Result<AutoFillSettings, String> {
    AutoFillSettings::load(&root(&state)?).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_auto_fill(
    state: State<'_, AppState>,
    settings: AutoFillSettings,
) -> Result<(), String> {
    if !settings.sheet.trim().is_empty() {
        auto_fill::csv_address(&settings.sheet, &settings.tab)?;
    }
    settings.save(&root(&state)?).map_err(|e| e.to_string())
}

/// A row of the sheet, with what it fills now (or what is suggested).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetRows {
    pub rows: Vec<auto_fill::RowMapping>,
    /// The week dates found in the first row, newest last.
    pub dates: Vec<String>,
}

/// Reads the sheet for Settings: its named rows, each with its saved
/// mapping, or a suggested one for a row not mapped yet.
#[tauri::command]
pub async fn read_auto_fill_sheet(settings: AutoFillSettings) -> Result<SheetRows, String> {
    let sheet = read_sheet(settings.clone(), "Settings").await?;
    let rows = sheet
        .rows_to_map()
        .into_iter()
        .map(|label| {
            settings
                .mapping(&label)
                .cloned()
                .map(|m| auto_fill::RowMapping {
                    row: label.clone(),
                    ..m
                })
                .unwrap_or_else(|| auto_fill::suggest(&label))
        })
        .collect();
    Ok(SheetRows {
        rows,
        dates: sheet.dates(),
    })
}

/// What Auto fill would change in `schedule`, from the sheet's column for
/// the schedule's date. Nothing is changed here; the studio asks before
/// replacing a filled part, then saves.
#[tauri::command]
pub async fn auto_fill_plan(
    state: State<'_, AppState>,
    schedule: Schedule,
) -> Result<FillPlan, String> {
    let settings = AutoFillSettings::load(&root(&state)?).map_err(|e| e.to_string())?;
    if !settings.on {
        return Err("Auto-compile is off in Settings.".into());
    }
    if settings
        .mappings
        .iter()
        .all(|m| m.fill == auto_fill::FillKind::Nothing)
    {
        return Err("Choose what the sheet's rows fill in Settings → Auto-compile first.".into());
    }
    let sheet = read_sheet(settings.clone(), "Auto fill").await?;
    let inner = state.lock();
    let has_hymn = |n: u32| inner.hymnal.get(n).is_some();
    let passage = |r: &str| {
        let bible = Bible::kjv();
        let found = bible.lookup(r).ok()?;
        // Kept as the app writes it, when the app reads that back the same.
        Some(if bible.lookup(&found.reference).is_ok() {
            found.reference
        } else {
            r.trim().to_string()
        })
    };
    let mut plan = auto_fill::plan(&sheet, &settings, &schedule, &has_hymn, &passage)?;
    // The sheet names no version: a reading comes in the default one from
    // Settings → Bible (0.10.0).
    let default_bible = inner.library.as_ref().and_then(|l| {
        remnant_core::bible::api::BibleSettings::load(l.root())
            .ok()
            .and_then(|s| s.default_version().map(str::to_string))
    });
    for part in &mut plan.parts {
        if let Some(ItemRef::Passage { bible, .. }) = &mut part.item {
            *bible = default_bible.clone();
        }
    }
    Ok(plan)
}

/// Notes in the log that a part of the studio couldn't be drawn, so a
/// problem report shows it. The studio sends only which part and the
/// error's own words (never the church's content), cut short.
#[tauri::command]
pub fn note_studio_problem(part: String, problem: String) {
    let clip = |s: &str, n: usize| s.chars().take(n).collect::<String>().replace('\n', " ");
    crate::log::warn(&format!(
        "studio: {} couldn't be drawn: {}",
        clip(&part, 40),
        clip(&problem, 200)
    ));
}
