//! App state shared by commands, the display watcher and the output window.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use remnant_core::displays::{DisplayInfo, SavedDisplay};
use remnant_core::hymnal::Hymnal;
use remnant_core::library::Library;
use remnant_core::live::LiveState;
use remnant_core::look::Look;
use remnant_core::songbook::Songbook;
use serde::{Deserialize, Serialize};

/// Settings that belong to this computer only (not the shared library),
/// because the home computer and the church computer have different screens
/// and folders. Saved as `computer-settings.json` in the app's config folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComputerSettings {
    /// The library folder last opened on this computer.
    pub library_path: Option<PathBuf>,
    /// The display chosen as the sanctuary output.
    pub sanctuary_display: Option<SavedDisplay>,
    /// A random id for this computer, made once, so the marker left next to
    /// an open schedule tells two computers apart even with the same name.
    pub computer_id: Option<String>,
    /// The operator's answer to "Send crash reports?" on this computer;
    /// `None` until asked.
    pub crash_reports: Option<bool>,
    /// The remote control page for a phone or tablet (off until turned on).
    pub remote: crate::remote::RemoteSettings,
    /// The studio window's size when the app last closed on this computer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub studio_size: Option<crate::window_size::WindowSize>,
    /// Words on phones (0.10.0): the live words on a page anyone on the
    /// church's Wi-Fi can open, with no PIN. Off until turned on.
    pub words_on_phones: bool,
    /// The speaker view (0.10.0): a third screen, a tablet page, or both.
    pub speaker: crate::speaker::SpeakerSettings,
    /// The newest app version that has used the library on this computer
    /// (0.10.0), so a newer one backs the library up first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_version: Option<String>,
}

impl ComputerSettings {
    pub fn load(path: &Path) -> ComputerSettings {
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        remnant_core::library::write_atomic(path, format!("{json}\n").as_bytes())
            .map_err(|e| e.to_string())
    }
}

/// Everything the app keeps in memory.
#[derive(Default)]
pub struct Inner {
    pub computer: ComputerSettings,
    pub library: Option<Library>,
    pub hymnal: Hymnal,
    /// Added songs from the library's `songs/` folder.
    pub songbook: Songbook,
    /// Backgrounds, the default slide and transitions, from the library.
    pub look: Look,
    /// What the sanctuary screen shows now. Only changed by an explicit send.
    pub live: LiveState,
    /// The schedule or template open in the studio window.
    pub schedule: Option<crate::schedules::OpenSchedule>,
    /// The operator wants the output window open (it may still be hidden
    /// while its display is unplugged).
    pub output_wanted: bool,
    /// The display the output window was last placed on.
    pub placed_on: Option<DisplayInfo>,
    /// Displays seen by the last check, to notice plugging and unplugging.
    pub last_displays: Vec<DisplayInfo>,
    /// Video volume set in the studio, in percent; `None` is full volume.
    pub media_volume: Option<u8>,
    /// The pack open in the studio window, if any. Its schedule is
    /// `schedule`, and its parts come from the pack, not the library.
    pub pack: Option<OpenPack>,
    /// Rehearsal mode (0.10.0): Go live shows only in the studio window.
    /// Never remembered, so the app always starts out of it.
    pub rehearsal: bool,
    /// What the sanctuary screen kept showing when rehearsal mode began.
    pub sanctuary_held: Option<remnant_core::output::OutputContent>,
    /// The church's switches for the features of 0.10.0, from the library.
    pub features: remnant_core::features::Features,
    /// The operator's message to the speaker (speaker view only).
    pub speaker_message: String,
    /// The display the speaker window was last placed on.
    pub speaker_placed_on: Option<DisplayInfo>,
}

/// A pack opened in the studio window: unpacked into a folder of its own
/// that works like a small library holding only that service. The
/// church's library is not touched while it is open.
pub struct OpenPack {
    /// The pack file it was opened from or last saved to.
    pub file: PathBuf,
    /// The folder it was unpacked into.
    pub work: Library,
    pub hymnal: Hymnal,
    pub songbook: Songbook,
    pub look: Look,
    /// Counts its changes, so saving knows whether a change came in while
    /// the pack was being written.
    pub edits: u64,
    /// `edits` when it was opened or last saved.
    pub saved_edits: u64,
}

impl OpenPack {
    pub fn new(file: PathBuf, work: Library) -> OpenPack {
        let mut pack = OpenPack {
            file,
            work,
            hymnal: Hymnal::default(),
            songbook: Songbook::default(),
            look: Look::default(),
            edits: 0,
            saved_edits: 0,
        };
        pack.reload();
        pack
    }

    /// Changed since it was opened or saved.
    pub fn dirty(&self) -> bool {
        self.edits != self.saved_edits
    }

    /// Reads the hymns, songs and look in the pack folder again.
    pub fn reload(&mut self) {
        self.hymnal = Hymnal::load(&self.work.hymnal_dir()).unwrap_or_default();
        self.songbook = Songbook::load(&self.work.songs_dir()).unwrap_or_default();
        self.look = Look::load(&self.work.look_path()).unwrap_or_default();
    }
}

/// Where items are read from: the church's library, or an open pack.
#[derive(Clone, Copy)]
pub struct Src<'a> {
    pub library: Option<&'a Library>,
    pub hymnal: &'a Hymnal,
    pub songbook: &'a Songbook,
    pub look: &'a Look,
}

impl Inner {
    /// What the sanctuary screen shows: what is live, or, in rehearsal
    /// mode, what it kept showing when rehearsal began.
    pub fn sanctuary_content(&self) -> remnant_core::output::OutputContent {
        match (&self.sanctuary_held, self.rehearsal) {
            (Some(held), true) => held.clone(),
            _ => self.live.content(),
        }
    }

    /// The church's library, for the tabs and Settings.
    pub fn library_src(&self) -> Src<'_> {
        Src {
            library: self.library.as_ref(),
            hymnal: &self.hymnal,
            songbook: &self.songbook,
            look: &self.look,
        }
    }

    /// Where the open schedule's parts come from: the open pack, if there
    /// is one, else the library.
    pub fn schedule_src(&self) -> Src<'_> {
        match &self.pack {
            Some(pack) => Src {
                library: Some(&pack.work),
                hymnal: &pack.hymnal,
                songbook: &pack.songbook,
                look: &pack.look,
            },
            None => self.library_src(),
        }
    }

    /// The folder the open schedule lives in: the open pack's, or the
    /// library.
    pub fn schedule_library(&self) -> Option<&Library> {
        match &self.pack {
            Some(pack) => Some(&pack.work),
            None => self.library.as_ref(),
        }
    }
}

pub struct AppState {
    pub inner: Mutex<Inner>,
    pub computer_settings_path: PathBuf,
}

impl AppState {
    pub fn new(computer_settings_path: PathBuf) -> AppState {
        let computer = ComputerSettings::load(&computer_settings_path);
        let state = AppState {
            inner: Mutex::new(Inner {
                computer,
                ..Inner::default()
            }),
            computer_settings_path,
        };
        {
            let mut inner = state.lock();
            if crate::sync::ensure_computer_id(&mut inner) {
                if let Err(e) = state.save_computer_settings(&inner) {
                    crate::log::warn(&format!("could not save computer settings: {e}"));
                }
            }
        }
        state
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        // A panic while holding the lock must not take the whole app down
        // during a service, so recover the data.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn save_computer_settings(&self, inner: &Inner) -> Result<(), String> {
        inner.computer.save(&self.computer_settings_path)
    }
}

/// Opens a library and loads its hymnal into `inner`.
pub fn load_library(inner: &mut Inner, library: Library) {
    inner.hymnal = Hymnal::load(&library.hymnal_dir()).unwrap_or_default();
    inner.songbook = Songbook::load(&library.songs_dir()).unwrap_or_default();
    inner.look = Look::load(&library.look_path()).unwrap_or_default();
    inner.features = remnant_core::features::Features::load(library.root());
    inner.computer.library_path = Some(library.root().to_path_buf());
    // A schedule belongs to the library it came from.
    crate::sync::release(inner);
    inner.schedule = None;
    inner.pack = None;
    inner.library = Some(library);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computer_settings_round_trip() {
        let tmp = tempfile_dir();
        let path = tmp.join("nested/computer-settings.json");
        assert_eq!(ComputerSettings::load(&path), ComputerSettings::default());
        let s = ComputerSettings {
            library_path: Some(PathBuf::from("/Users/x/Library")),
            sanctuary_display: Some(SavedDisplay {
                name: Some("Projector".into()),
                x: 1920,
                y: 0,
                width: 1920,
                height: 1080,
            }),
            computer_id: Some("3f9a".into()),
            crash_reports: Some(false),
            remote: crate::remote::RemoteSettings {
                on: true,
                pin: "042917".into(),
                port: 9000,
            },
            studio_size: Some(crate::window_size::WindowSize {
                width: 1280,
                height: 800,
            }),
            words_on_phones: true,
            speaker: crate::speaker::SpeakerSettings {
                screen_on: true,
                ..Default::default()
            },
            last_version: Some("0.10.0".into()),
        };
        s.save(&path).unwrap();
        assert_eq!(ComputerSettings::load(&path), s);
        let _ = fs::remove_dir_all(&tmp);
    }

    fn tempfile_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rs-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}
