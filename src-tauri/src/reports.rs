//! The CCLI usage report: which songs with a CCLI number were shown, and
//! how often, over a range of dates. The church copies these into CCLI's
//! own reporting site; nothing is sent anywhere by the app.

use std::path::PathBuf;

use remnant_core::ccli::{report_csv, ReportRow, UsageLog};
use remnant_core::library::write_atomic;
use tauri::{AppHandle, Manager, State};

use crate::state::AppState;

fn rows(state: &AppState, from: &str, to: &str) -> Result<Vec<ReportRow>, String> {
    let inner = state.lock();
    let library = inner
        .library
        .as_ref()
        .ok_or("Choose the library folder first.")?;
    let log = UsageLog::load(&library.ccli_usage_path()).map_err(|e| e.to_string())?;
    Ok(log.report(from, to))
}

/// The songs used from `from` to `to` (inclusive, `YYYY-MM-DD`).
#[tauri::command]
pub async fn ccli_report(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Vec<ReportRow>, String> {
    rows(&state, &from, &to)
}

/// Saves the report as a CSV file where the operator chose in the save
/// dialog. Only `.csv` files are written.
#[tauri::command]
pub async fn save_ccli_report(
    state: State<'_, AppState>,
    from: String,
    to: String,
    path: PathBuf,
) -> Result<(), String> {
    let is_csv = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("csv"));
    if !is_csv {
        return Err("The report can only be saved as a .csv file.".into());
    }
    let csv = report_csv(&rows(&state, &from, &to)?);
    write_atomic(&path, csv.as_bytes()).map_err(|e| e.to_string())
}

/// The page where problems are reported. Nothing is sent by the app: the
/// operator reads the saved report and attaches it there themselves.
const ISSUE_PAGE: &str = "https://github.com/offgridvt/RemnantScreens/issues/new";

/// What a problem report holds: the app's version, the system, and the
/// app's own log (warnings and crashes, no church content).
fn problem_report(app: &AppHandle) -> String {
    let log = app
        .path()
        .app_log_dir()
        .map(|dir| crate::log::read_all(&dir))
        .unwrap_or_default();
    format!(
        "RemnantScreens problem report\n\
         Version: {}\n\
         System: {} {}\n\
         Saved: {}\n\
         \n\
         Log (the app's own messages; no songs, schedules or names):\n\
         {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        chrono::Local::now().format("%Y-%m-%d %H:%M"),
        if log.is_empty() { "(empty)\n" } else { &log },
    )
}

/// Saves a problem report as a text file where the operator chose. With
/// `service_log` (0.10.0; the operator ticks it, off by default), today's
/// service log is added at the end, without the church's name: what went
/// live and when, and the notes, which often say what went wrong. It is
/// the one piece of church content a report can hold, and only because the
/// operator asked for it and reads the file before attaching it.
#[tauri::command]
pub async fn save_problem_report(
    app: AppHandle,
    path: PathBuf,
    service_log: Option<bool>,
) -> Result<(), String> {
    let is_txt = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("txt"));
    if !is_txt {
        return Err("The report can only be saved as a .txt file.".into());
    }
    let mut report = problem_report(&app);
    if service_log == Some(true) {
        report.push_str(&todays_service_log(&app));
    }
    write_atomic(&path, report.as_bytes()).map_err(|e| e.to_string())
}

/// Today's service log as text for a problem report, or a line saying why
/// there is none.
fn todays_service_log(app: &AppHandle) -> String {
    let root = {
        let state = app.state::<crate::state::AppState>();
        let inner = state.lock();
        inner.library.as_ref().map(|l| l.root().to_path_buf())
    };
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let text = match root {
        None => "(no library is open)\n".to_string(),
        Some(root) => match remnant_core::service_log::load_day(&root, &date) {
            Ok(day) if !day.entries.is_empty() => day.to_text(""),
            Ok(_) => "(nothing was logged today)\n".to_string(),
            Err(e) => format!("({e})\n"),
        },
    };
    format!("\nService log, added by the operator:\n{text}")
}

/// Percent-encodes text for a web address.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn issue_url() -> String {
    let body = format!(
        "What happened:\n\n\nWhat you expected:\n\n\nSteps to make it happen again:\n1. \n\n\
         Please attach the problem report file you saved from Settings.\n\n\
         RemnantScreens {} on {} {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    format!(
        "{ISSUE_PAGE}?title={}&body={}",
        encode("Problem: "),
        encode(&body)
    )
}

/// Opens the page for reporting a problem in the web browser.
#[tauri::command]
pub async fn open_problem_page() -> Result<(), String> {
    match open_in_browser(&issue_url()) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!(
            "The web browser did not open ({e}). The page is {ISSUE_PAGE}"
        )),
    }
}

/// The user guides (install and setup, the volunteer guide and the
/// shortcuts), copied from the docs folder to the GitHub wiki.
const GUIDES_PAGE: &str = "https://github.com/offgridvt/RemnantScreens/wiki";

/// Opens the user guides on the wiki (Settings, Help and updates).
#[tauri::command]
pub async fn open_guides_page() -> Result<(), String> {
    open_in_browser(GUIDES_PAGE)
        .map_err(|e| format!("The web browser did not open ({e}). The guides are at {GUIDES_PAGE}"))
}

/// The blank bulletin sheet that Auto fill reads (Settings → Auto-compile),
/// downloaded from the repository.
const BULLETIN_TEMPLATE: &str =
    "https://github.com/offgridvt/RemnantScreens/raw/main/docs/bulletin-template.xlsx";

/// Downloads the blank bulletin sheet in the web browser.
#[tauri::command]
pub async fn open_bulletin_template() -> Result<(), String> {
    open_in_browser(BULLETIN_TEMPLATE).map_err(|e| {
        format!("The web browser did not open ({e}). The template is at {BULLETIN_TEMPLATE}")
    })
}

/// Opens a web address in the computer's web browser. Only for addresses
/// the app made or the church typed in Settings, checked first.
pub fn open_in_browser(url: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).status();
    #[cfg(windows)]
    let result = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .status();
    #[cfg(not(any(target_os = "macos", windows)))]
    let result = std::process::Command::new("xdg-open").arg(url).status();
    result.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_address_is_encoded() {
        assert_eq!(encode("a b/ä&"), "a%20b%2F%C3%A4%26");
        let url = issue_url();
        assert!(url.starts_with(ISSUE_PAGE));
        assert!(!url.contains(' ') && !url.contains('\n'));
    }
}
