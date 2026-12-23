//! Church-wide switches for the features added in 0.10.0 that are off until
//! turned on in Settings: `settings/features.json` in the library, so every
//! computer of the church sees the same buttons. Switches that belong to one
//! computer (words on phones, the speaker view, rehearsal mode) are kept
//! with that computer's settings instead.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Features {
    /// The Sabbath morning check button above the order of service.
    pub sabbath_check: bool,
    /// The service log and its Note button under Live and Next.
    pub service_log: bool,
    /// The Rehearsal mode button in the toolbar.
    pub rehearsal: bool,
}

impl Features {
    pub fn path(library_root: &Path) -> PathBuf {
        library_root.join("settings").join("features.json")
    }

    /// The switches; all off when none were saved (or the file can't be read).
    pub fn load(library_root: &Path) -> Features {
        std::fs::read_to_string(Self::path(library_root))
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, library_root: &Path) -> Result<(), String> {
        let path = Self::path(library_root);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        crate::library::write_atomic(&path, format!("{json}\n").as_bytes())
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_start_off_and_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(Features::load(tmp.path()), Features::default());
        let f = Features {
            sabbath_check: true,
            service_log: false,
            rehearsal: true,
        };
        f.save(tmp.path()).unwrap();
        assert_eq!(Features::load(tmp.path()), f);
    }
}
