//! Safety checks for a library that syncs between computers (plan, "Data,
//! files and sync"):
//!
//! - **Missing or not-yet-downloaded files.** When a schedule opens, every
//!   file it needs is checked. iCloud Drive and OneDrive can keep a file in
//!   the cloud until it is opened, leaving a placeholder on the disk:
//!   iCloud's older `.Name.jpg.icloud` files, and "dataless" files on newer
//!   macOS and OneDrive's "online-only" files, which look present but have
//!   no contents yet. [`file_state`] tells these apart from files that are
//!   really there or really gone.
//! - **Open on another computer.** When a schedule opens, a small marker
//!   file next to it names the computer ([`OpenMarker`]). If another
//!   computer's marker is there, the operator is warned that edits on both
//!   could overwrite each other.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::items::ItemRef;
use crate::library::{read_json, write_json, LibraryError};
use crate::look::Look;
use crate::schedule::Schedule;

/// Whether a file the schedule needs is ready on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileState {
    Present,
    /// Only a placeholder is here; the contents are still in the cloud.
    NotDownloaded,
    Missing,
}

/// iCloud's placeholder for a file that is not downloaded: `.Name.jpg.icloud`
/// in the same folder.
pub fn icloud_placeholder(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy();
    Some(path.with_file_name(format!(".{name}.icloud")))
}

/// True for a file that exists but whose contents are still in the cloud
/// (macOS "dataless" files, OneDrive and other Windows cloud files).
#[allow(unused_variables)]
fn is_cloud_only(meta: &fs::Metadata) -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::os::macos::fs::MetadataExt;
        const SF_DATALESS: u32 = 0x4000_0000;
        meta.st_flags() & SF_DATALESS != 0
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const OFFLINE: u32 = 0x1000;
        const RECALL_ON_OPEN: u32 = 0x4_0000;
        const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
        meta.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        false
    }
}

/// Whether `path` is here, only a cloud placeholder, or missing.
pub fn file_state(path: &Path) -> FileState {
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() && is_cloud_only(&meta) => FileState::NotDownloaded,
        Ok(_) => FileState::Present,
        Err(_) => {
            if icloud_placeholder(path).is_some_and(|p| p.exists()) {
                FileState::NotDownloaded
            } else {
                FileState::Missing
            }
        }
    }
}

/// A file a schedule needs, and the parts of the service that need it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileCheck {
    /// Path inside the library, e.g. `backgrounds/Winter.jpg`.
    pub path: String,
    pub state: FileState,
    /// Labels of the schedule entries that use it, e.g. "Opening hymn".
    pub used_by: Vec<String>,
}

/// The library files a schedule needs: added songs, pictures, videos, guest
/// slides, and the backgrounds, logo and font of the look its entries use.
/// Hymns and Bible passages are not files here (the hymnal is checked when
/// the library opens; the KJV is in the app). A guest slide folder is
/// listed as the folder; [`check_files`] looks at its pages.
pub fn needed_files(schedule: &Schedule, look: &Look) -> BTreeMap<String, Vec<String>> {
    needed_files_with(schedule, look, &|_| Vec::new())
}

/// [`needed_files`], plus the pictures, backgrounds and fonts inside each
/// freeform set and the announcement pages, which `set_files` lists for the
/// item (an empty list when the set can't be read; a freeform set's own file
/// is checked anyway).
pub fn needed_files_with(
    schedule: &Schedule,
    look: &Look,
    set_files: &dyn Fn(&ItemRef) -> Vec<String>,
) -> BTreeMap<String, Vec<String>> {
    let mut needed: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut add = |path: Option<&str>, label: &str| {
        if let Some(path) = path.filter(|p| !p.is_empty()) {
            let users = needed.entry(path.to_string()).or_default();
            if !users.iter().any(|u| u == label) {
                users.push(label.to_string());
            }
        }
    };
    for entry in &schedule.entries {
        let Some(item) = &entry.item else { continue };
        let label = entry.label.as_str();
        match item {
            ItemRef::Song { file } => add(Some(&format!("songs/{file}")), label),
            ItemRef::Media { path } | ItemRef::Deck { path } => add(Some(path), label),
            ItemRef::Freeform { file } => {
                add(Some(&format!("{}/{file}", crate::freeform::FOLDER)), label);
                for path in set_files(item) {
                    add(Some(&path), label);
                }
            }
            ItemRef::Writing { file } => {
                add(Some(&format!("{}/{file}", crate::writings::FOLDER)), label)
            }
            ItemRef::Announcements | ItemRef::Sermon { .. } => {
                for path in set_files(item) {
                    add(Some(&path), label);
                }
            }
            ItemRef::Offering { .. } | ItemRef::SpecialMusic { .. } => {
                if let Some(format) = item.titled_look(look) {
                    for path in crate::sermon::titled_needed_files(look, format) {
                        add(Some(&path), label);
                    }
                }
            }
            ItemRef::DefaultSlide => {
                add(look.default_slide.logo.as_deref(), label);
                add(look.default_slide.font.as_deref(), label);
            }
            _ => {}
        }
        // Pictures, videos and guest slides are shown without a background.
        if item.content_kind() != crate::look::ContentKind::Media {
            let background = entry
                .options
                .background
                .as_deref()
                .or_else(|| look.background_for(item.content_kind()));
            add(background, label);
            // The font file of its words, if the style uses one.
            if !matches!(
                item.content_kind(),
                crate::look::ContentKind::DefaultSlide | crate::look::ContentKind::Sermon
            ) {
                let style = entry
                    .options
                    .text_style
                    .as_ref()
                    .unwrap_or_else(|| look.text_styles.for_kind(item.content_kind()));
                if let crate::look::FontChoice::File { path } = &style.font {
                    add(Some(path), label);
                }
            }
        }
    }
    needed
}

/// Checks each needed file under the library `root`. Only files that are
/// not ready are returned. A guest slide folder that is present is checked
/// page by page.
pub fn check_files(root: &Path, needed: &BTreeMap<String, Vec<String>>) -> Vec<FileCheck> {
    let mut problems = Vec::new();
    for (path, used_by) in needed {
        let full = root.join(path);
        let state = file_state(&full);
        if state != FileState::Present {
            problems.push(FileCheck {
                path: path.clone(),
                state,
                used_by: used_by.clone(),
            });
            continue;
        }
        if full.is_dir() {
            let Ok(read) = fs::read_dir(&full) else {
                continue;
            };
            let mut names: Vec<String> = read
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            for name in names {
                // A page still in iCloud shows only as its placeholder.
                let page = if let Some(real) = name
                    .strip_prefix('.')
                    .and_then(|n| n.strip_suffix(".icloud"))
                {
                    real.to_string()
                } else if name.starts_with('.') {
                    continue;
                } else {
                    name
                };
                let state = file_state(&full.join(&page));
                if state == FileState::NotDownloaded {
                    problems.push(FileCheck {
                        path: format!("{path}/{page}"),
                        state,
                        used_by: used_by.clone(),
                    });
                }
            }
        }
    }
    problems
}

/// The marker a computer leaves next to a schedule while it is open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenMarker {
    /// A random id made once per computer, so two computers with the same
    /// name are still told apart.
    pub computer_id: String,
    /// The computer's name, to show the operator ("Church Mac mini").
    pub computer_name: String,
    /// When it was opened, local time, `YYYY-MM-DD HH:MM`.
    pub opened_at: String,
}

/// Where the marker for `schedule_path` goes: the same name with `.open`
/// added (`2026-12-19 Sabbath.rsched.open`).
pub fn marker_path(schedule_path: &Path) -> PathBuf {
    let mut name = schedule_path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".open");
    schedule_path.with_file_name(name)
}

/// Leaves this computer's marker next to the schedule.
pub fn write_marker(schedule_path: &Path, marker: &OpenMarker) -> Result<(), LibraryError> {
    write_json(&marker_path(schedule_path), marker)
}

/// Another computer's marker next to the schedule, if there is one.
pub fn other_marker(schedule_path: &Path, computer_id: &str) -> Option<OpenMarker> {
    let marker: OpenMarker = read_json(&marker_path(schedule_path)).ok()??;
    (marker.computer_id != computer_id).then_some(marker)
}

/// Takes this computer's marker away. Another computer's marker is left.
pub fn remove_marker(schedule_path: &Path, computer_id: &str) {
    let path = marker_path(schedule_path);
    let ours = read_json::<OpenMarker>(&path)
        .ok()
        .flatten()
        .is_some_and(|m| m.computer_id == computer_id);
    if ours {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::ScheduleEntry;

    fn entry(label: &str, item: ItemRef) -> ScheduleEntry {
        ScheduleEntry::new(label, Some(item))
    }

    #[test]
    fn tells_present_missing_and_icloud_placeholders_apart() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("here.jpg"), b"x").unwrap();
        fs::write(tmp.path().join(".cloud.jpg.icloud"), b"").unwrap();
        assert_eq!(file_state(&tmp.path().join("here.jpg")), FileState::Present);
        assert_eq!(
            file_state(&tmp.path().join("cloud.jpg")),
            FileState::NotDownloaded
        );
        assert_eq!(file_state(&tmp.path().join("gone.jpg")), FileState::Missing);
    }

    #[test]
    fn lists_the_files_a_schedule_needs() {
        let mut look = Look::default();
        look.backgrounds.songs = Some("backgrounds/songs.jpg".into());
        look.default_slide.logo = Some("settings/logo.png".into());
        look.text_styles.bible.font = crate::look::FontChoice::File {
            path: "settings/fonts/Bible.otf".into(),
        };
        let mut s = Schedule::new("Sabbath", "2026-12-19");
        s.entries = vec![
            entry("Welcome", ItemRef::DefaultSlide),
            entry("Opening hymn", ItemRef::Hymn { number: 73 }),
            entry(
                "Special music",
                ItemRef::Song {
                    file: "Light.txt".into(),
                },
            ),
            entry(
                "Sermon",
                ItemRef::Deck {
                    path: "media/Guest talk".into(),
                },
            ),
            entry(
                "Reading",
                ItemRef::Passage {
                    reference: "Ps 23".into(),
                    bible: None,
                },
            ),
        ];
        s.entries[4].options.background = Some("backgrounds/sea.jpg".into());
        let needed = needed_files(&s, &look);
        let paths: Vec<_> = needed.keys().map(String::as_str).collect();
        assert_eq!(
            paths,
            [
                "backgrounds/sea.jpg",
                "backgrounds/songs.jpg",
                "media/Guest talk",
                "settings/fonts/Bible.otf",
                "settings/logo.png",
                "songs/Light.txt"
            ]
        );
        assert_eq!(
            needed["backgrounds/songs.jpg"],
            ["Opening hymn", "Special music"]
        );
    }

    #[test]
    fn offering_and_special_music_need_the_default_slides_files() {
        let mut look = Look::default();
        look.default_slide.background = Some("backgrounds/winter.jpg".into());
        look.default_slide.logo = Some("settings/logo.png".into());
        look.default_slide.font = Some("settings/fonts/Church.otf".into());
        let mut s = Schedule::new("Sabbath", "2026-12-19");
        s.entries = vec![
            entry(
                "Offering",
                ItemRef::Offering {
                    designation: "Local Church Budget".into(),
                },
            ),
            entry(
                "Special music",
                ItemRef::SpecialMusic {
                    performer: String::new(),
                },
            ),
        ];
        let needed = needed_files(&s, &look);
        for path in [
            "backgrounds/winter.jpg",
            "settings/logo.png",
            "settings/fonts/Church.otf",
        ] {
            assert_eq!(needed[path], ["Offering", "Special music"], "{path}");
        }
        // Each format's own background and font.
        look.offering_look.background = Some("backgrounds/offering.jpg".into());
        look.special_music_look.font = Some(crate::look::FontChoice::File {
            path: "settings/fonts/Music.otf".into(),
        });
        let needed = needed_files(&s, &look);
        assert_eq!(needed["backgrounds/offering.jpg"], ["Offering"]);
        assert_eq!(needed["settings/fonts/Music.otf"], ["Special music"]);
    }

    #[test]
    fn a_freeform_set_needs_its_file_and_the_pictures_in_it() {
        let mut s = Schedule::new("Sabbath", "2026-12-19");
        s.entries = vec![entry(
            "Baptism",
            ItemRef::Freeform {
                file: "Baptism.rsfree".into(),
            },
        )];
        let needed = needed_files_with(&s, &Look::default(), &|item| {
            assert_eq!(
                item,
                &ItemRef::Freeform {
                    file: "Baptism.rsfree".into()
                }
            );
            vec!["freeform/pictures/dove.png".into()]
        });
        let paths: Vec<_> = needed.keys().map(String::as_str).collect();
        assert_eq!(
            paths,
            ["freeform/Baptism.rsfree", "freeform/pictures/dove.png"]
        );
    }

    #[test]
    fn checks_files_and_deck_pages() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("media/Talk")).unwrap();
        fs::write(root.join("media/Talk/page-001.png"), b"x").unwrap();
        fs::write(root.join("media/Talk/.page-002.png.icloud"), b"").unwrap();
        fs::create_dir_all(root.join("backgrounds")).unwrap();
        fs::write(root.join("backgrounds/.snow.jpg.icloud"), b"").unwrap();
        let mut needed = BTreeMap::new();
        needed.insert("media/Talk".to_string(), vec!["Sermon".to_string()]);
        needed.insert("backgrounds/snow.jpg".to_string(), vec!["Hymn".to_string()]);
        needed.insert("songs/Gone.txt".to_string(), vec!["Special".to_string()]);
        let problems = check_files(root, &needed);
        let got: Vec<_> = problems
            .iter()
            .map(|p| (p.path.as_str(), p.state))
            .collect();
        assert_eq!(
            got,
            [
                ("backgrounds/snow.jpg", FileState::NotDownloaded),
                ("media/Talk/page-002.png", FileState::NotDownloaded),
                ("songs/Gone.txt", FileState::Missing),
            ]
        );
    }

    #[test]
    fn markers_name_the_other_computer_and_only_ours_is_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let schedule = tmp.path().join("2026-12-19 Sabbath.rsched");
        assert_eq!(
            marker_path(&schedule).file_name().unwrap(),
            "2026-12-19 Sabbath.rsched.open"
        );
        let church = OpenMarker {
            computer_id: "church".into(),
            computer_name: "Church Mac mini".into(),
            opened_at: "2026-12-19 09:02".into(),
        };
        write_marker(&schedule, &church).unwrap();
        assert_eq!(other_marker(&schedule, "home"), Some(church.clone()));
        assert_eq!(other_marker(&schedule, "church"), None);
        remove_marker(&schedule, "home");
        assert!(marker_path(&schedule).exists(), "not ours to remove");
        remove_marker(&schedule, "church");
        assert!(!marker_path(&schedule).exists());
        assert_eq!(other_marker(&schedule, "home"), None);
    }
}
