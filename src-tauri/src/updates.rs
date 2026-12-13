//! Checking for a new version of RemnantScreens.
//!
//! When the app opens, and when the operator asks in Settings, it asks
//! GitHub for the newest published release. If that is newer than this
//! version, the studio asks "Update now" or "Later". Nothing is ever
//! downloaded or installed on its own: Update now opens the release's
//! download page in the web browser. A failed check (no internet, GitHub
//! not answering) is only written to the log.

use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The newest published release, as GitHub's API gives it.
const LATEST: &str = "https://api.github.com/repos/offgridvt/RemnantScreens/releases/latest";
/// Every release page starts with this; anything else is not opened.
const RELEASES: &str = "https://github.com/offgridvt/RemnantScreens/releases/";

/// A newer version that can be installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewVersion {
    /// Its version, such as "0.3.0".
    pub version: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// The download page of the newer version found last, for Update now.
static FOUND: Mutex<Option<String>> = Mutex::new(None);

/// A version like "0.11.2" or "v0.11.2" as numbers, to compare.
fn numbers(version: &str) -> Option<(u64, u64, u64)> {
    let v = version.trim().trim_start_matches(['v', 'V']);
    let v = v.split(['-', '+']).next()?;
    let mut parts = v.split('.').map(|p| p.parse::<u64>().ok());
    let n = (
        parts.next()??,
        parts.next()??,
        parts.next().unwrap_or(Some(0))?,
    );
    parts.next().is_none().then_some(n)
}

/// The newer version in `release`, if it is newer than `current` and its
/// page is on this app's releases.
fn newer(release: &Release, current: &str) -> Option<NewVersion> {
    if release.draft || release.prerelease || !release.html_url.starts_with(RELEASES) {
        return None;
    }
    let (theirs, ours) = (numbers(&release.tag_name)?, numbers(current)?);
    (theirs > ours).then(|| NewVersion {
        version: release.tag_name.trim_start_matches(['v', 'V']).to_string(),
    })
}

fn fetch_latest() -> Result<Release, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut response = agent
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .header(
            "User-Agent",
            concat!("RemnantScreens/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|e| e.to_string())?;
    let body = response
        .body_mut()
        .with_config()
        .limit(1_000_000)
        .read_to_string()
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

/// Asks GitHub whether there is a newer version. None when this is the
/// newest, or when GitHub can't be reached (the reason goes to the log).
#[tauri::command]
pub async fn check_for_update() -> Result<Option<NewVersion>, String> {
    let found = tauri::async_runtime::spawn_blocking(fetch_latest)
        .await
        .map_err(|e| e.to_string())?;
    let release = match found {
        Ok(r) => r,
        Err(e) => {
            crate::log::info(&format!("update check: GitHub did not answer ({e})"));
            return Ok(None);
        }
    };
    let new = newer(&release, env!("CARGO_PKG_VERSION"));
    *FOUND.lock().unwrap_or_else(|e| e.into_inner()) =
        new.as_ref().map(|_| release.html_url.clone());
    if let Some(n) = &new {
        crate::log::info(&format!("update check: version {} is out", n.version));
    }
    Ok(new)
}

/// Opens the download page of the newer version found by the last check.
#[tauri::command]
pub async fn open_update_page() -> Result<(), String> {
    let page = FOUND
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .ok_or("Check for updates first.")?;
    crate::reports::open_in_browser(&page)
        .map_err(|e| format!("The web browser did not open ({e}). The page is {page}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, url: &str) -> Release {
        Release {
            tag_name: tag.into(),
            html_url: url.into(),
            draft: false,
            prerelease: false,
        }
    }

    #[test]
    fn only_a_newer_release_on_this_apps_page_counts() {
        let page = "https://github.com/offgridvt/RemnantScreens/releases/tag/v0.11.0";
        assert_eq!(
            newer(&release("v0.11.0", page), "0.2.0"),
            Some(NewVersion {
                version: "0.11.0".into()
            })
        );
        assert_eq!(newer(&release("v0.2.0", page), "0.2.0"), None);
        assert_eq!(newer(&release("v0.1.9", page), "0.2.0"), None);
        assert!(newer(&release("v1.0.0", page), "0.11.2").is_some());
        assert_eq!(
            newer(&release("v9.0.0", "https://example.org/x"), "0.2.0"),
            None
        );
        let mut draft = release("v9.0.0", page);
        draft.draft = true;
        assert_eq!(newer(&draft, "0.2.0"), None);
        assert_eq!(newer(&release("nightly", page), "0.2.0"), None);
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(numbers("v0.11.2"), Some((0, 11, 2)));
        assert_eq!(numbers("1.2"), Some((1, 2, 0)));
        assert_eq!(numbers("1.2.3-beta"), Some((1, 2, 3)));
        assert_eq!(numbers("1.2.3.4"), None);
        assert!(numbers("0.11.0") > numbers("0.9.9"));
    }
}
