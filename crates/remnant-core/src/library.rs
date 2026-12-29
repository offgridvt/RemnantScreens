//! The library folder: everything a church creates or imports, as plain
//! files in a folder the church picks (which may sit in iCloud Drive,
//! OneDrive, Dropbox, Google Drive, a USB drive or a local folder).
//!
//! Layout (see `docs/FILE-FORMATS.md`):
//!
//! ```text
//! RemnantScreens Library/
//!   library.json     format version and church name
//!   settings/        church.json (church name, CCLI license number), look.json,
//!                    ccli-usage.json, the logo and fonts
//!   hymnal/          imported hymn files, one per hymn
//!   songs/           other songs, same format as hymn files
//!   templates/       weekly order-of-service templates
//!   schedules/       one file per service
//!   announcements/   the announcement pages
//!   backgrounds/     background pictures and videos
//!   media/           images, videos, imported guest decks
//! ```

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Name of the marker file at the top of every library folder.
pub const LIBRARY_FILE: &str = "library.json";
/// Name used when a new library folder has to be made inside a chosen folder.
pub const DEFAULT_FOLDER_NAME: &str = "RemnantScreens Library";
/// The library format this version of the app writes and understands.
pub const FORMAT_VERSION: u32 = 1;
const FORMAT_NAME: &str = "remnantscreens-library";

/// Sub-folders every library has.
pub const SUBFOLDERS: [&str; 8] = [
    "settings",
    "hymnal",
    "songs",
    "templates",
    "schedules",
    "announcements",
    "backgrounds",
    "media",
];

/// Contents of `library.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryManifest {
    pub format: String,
    pub format_version: u32,
    /// The app version that created the library, for troubleshooting.
    #[serde(default)]
    pub created_with: String,
}

/// Church-wide settings kept in `settings/church.json`, so they travel with
/// the library between the home computer and the church computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChurchSettings {
    pub church_name: String,
    /// The church's CCLI license number, shown in song credit lines.
    pub ccli_license_number: String,
    /// The web page the Readings tab's Look up button opens, for finding a
    /// passage to copy. Empty until the church sets one; the app names no
    /// site of its own.
    pub readings_lookup_url: String,
}

/// Checks a web address typed in Settings: it must start with `https://`
/// or `http://`, name a site, and hold no spaces. Gives it trimmed.
pub fn check_web_address(address: &str) -> Result<String, String> {
    const PROBLEM: &str =
        "The look-up address must be a web address that starts with https:// or http://, with no spaces.";
    let address = address.trim();
    let lower = address.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .ok_or(PROBLEM)?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let bad =
        |c: char| c.is_whitespace() || c.is_control() || matches!(c, '"' | '<' | '>' | '`' | '\\');
    if host.is_empty() || host.starts_with('@') || address.len() > 2000 || address.chars().any(bad)
    {
        return Err(PROBLEM.to_string());
    }
    Ok(address.to_string())
}

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{path} is not a RemnantScreens library file: {reason}")]
    BadManifest { path: PathBuf, reason: String },
    #[error("this library was made by a newer version of RemnantScreens (library format {found}); please update the app")]
    TooNew { found: u32 },
    #[error("{0} is not a folder")]
    NotAFolder(PathBuf),
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> LibraryError + '_ {
    move |source| LibraryError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Writes a file by writing a temporary file next to it and renaming it,
/// so a crash or a sync service never sees a half-written file.
pub fn write_atomic(path: &Path, contents: &[u8]) -> Result<(), LibraryError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{file_name}.tmp-{}", std::process::id()));
    fs::write(&tmp, contents).map_err(io_err(&tmp))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io_err(path)(e)
    })
}

/// Copies `source` to `path` the way [`write_atomic`] writes: into a
/// temporary file next to it, then renamed, so a half-copied file never
/// appears in the library. The file is copied a piece at a time.
fn copy_atomic(source: &Path, path: &Path) -> Result<(), LibraryError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{file_name}.tmp-{}", std::process::id()));
    if let Err(e) = fs::copy(source, &tmp) {
        let _ = fs::remove_file(&tmp);
        return Err(io_err(source)(e));
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io_err(path)(e)
    })
}

/// Whether the file at `other` holds the same bytes as `source`, which is
/// `size` bytes long. Files of another size are not read at all; others are
/// compared a piece at a time.
fn same_contents(source: &Path, size: u64, other: &Path) -> bool {
    use std::io::Read;
    if !fs::metadata(other).is_ok_and(|m| m.is_file() && m.len() == size) {
        return false;
    }
    let (Ok(a), Ok(b)) = (fs::File::open(source), fs::File::open(other)) else {
        return false;
    };
    let (mut a, mut b) = (io::BufReader::new(a), io::BufReader::new(b));
    let mut buf_a = vec![0u8; 64 * 1024];
    let mut buf_b = vec![0u8; 64 * 1024];
    loop {
        let n = match a.read(&mut buf_a) {
            Ok(n) => n,
            Err(_) => return false,
        };
        if n == 0 {
            // Both are the same size, so `other` is at its end too.
            return true;
        }
        if b.read_exact(&mut buf_b[..n]).is_err() || buf_a[..n] != buf_b[..n] {
            return false;
        }
    }
}

/// Reads a JSON file, or `None` if it does not exist.
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>, LibraryError> {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw)
            .map(Some)
            .map_err(|e| LibraryError::BadManifest {
                path: path.to_path_buf(),
                reason: e.to_string(),
            }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_err(path)(e)),
    }
}

/// Writes a value as pretty JSON, atomically. Creates the folder if needed.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), LibraryError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io_err(dir))?;
    }
    let json = serde_json::to_string_pretty(value).map_err(|e| LibraryError::BadManifest {
        path: path.to_path_buf(),
        reason: e.to_string(),
    })?;
    write_atomic(path, format!("{json}\n").as_bytes())
}

/// Makes a name safe to use as a file name on Mac, Windows and cloud
/// services: no slashes or other reserved characters, no leading dots, and
/// not too long.
pub fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    let mut out: String = trimmed.chars().take(80).collect();
    out = out.trim_end_matches(['.', ' ']).to_string();
    if out.is_empty() {
        "Untitled".to_string()
    } else {
        out
    }
}

/// True when `file` is one plain file name that stays inside whatever
/// folder it is joined onto, on every system: not empty, no folders, no
/// drive (such as `C:x` on Windows, which `Path::join` would follow), not
/// hidden. Check a name that came from the web UI with this before joining
/// it onto a library folder.
pub fn is_plain_file_name(file: &str) -> bool {
    let mut parts = Path::new(file).components();
    !file.is_empty()
        && !file.contains(['/', '\\', ':', '\0'])
        && !file.starts_with('.')
        && matches!(parts.next(), Some(Component::Normal(_)))
        && parts.next().is_none()
}

/// An open library folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    root: PathBuf,
    pub manifest: LibraryManifest,
}

/// What [`Library::open_or_create`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenOutcome {
    /// The folder already was a library.
    Opened,
    /// The folder was empty and is now a library.
    CreatedHere,
    /// The folder had other files in it, so a "RemnantScreens Library"
    /// folder was made (or found) inside it.
    CreatedInside,
}

impl Library {
    /// Top folder of the library.
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn hymnal_dir(&self) -> PathBuf {
        self.root.join("hymnal")
    }

    pub fn songs_dir(&self) -> PathBuf {
        self.root.join("songs")
    }

    pub fn settings_dir(&self) -> PathBuf {
        self.root.join("settings")
    }

    /// `settings/look.json`: backgrounds, the default slide, transitions.
    pub fn look_path(&self) -> PathBuf {
        self.settings_dir().join("look.json")
    }

    /// `settings/ccli-usage.json`: the songs with a CCLI number that went
    /// live, for the usage report.
    pub fn ccli_usage_path(&self) -> PathBuf {
        self.settings_dir().join("ccli-usage.json")
    }

    /// Brings a file the operator picked into the library, so the other
    /// computer has it too, and returns its path relative to the library.
    /// A file already inside the library is used where it is. Otherwise it
    /// is copied into `folder` ("backgrounds", "settings"…), reusing a file
    /// of the same name and contents, or adding a number to the name.
    pub fn bring_in(&self, source: &Path, folder: &str) -> Result<String, LibraryError> {
        let source = fs::canonicalize(source).map_err(io_err(source))?;
        let root = fs::canonicalize(&self.root).map_err(io_err(&self.root))?;
        if let Ok(rel) = source.strip_prefix(&root) {
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            return Ok(parts.join("/"));
        }
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".to_string());
        // Copied a piece at a time, so a big video is never held in memory.
        let size = fs::metadata(&source).map_err(io_err(&source))?.len();
        self.keep_as(
            &name,
            folder,
            |existing| same_contents(&source, size, existing),
            |path| copy_atomic(&source, path),
        )
    }

    /// Keeps `bytes` as a file called `name` (made safe) in `folder`, and
    /// gives back its path in the library. The same bytes already there are
    /// used again; a different file with that name gets a number added.
    /// (Only the tests use it now; the app copies files with `bring_in`.)
    #[cfg(test)]
    pub fn keep_bytes(
        &self,
        name: &str,
        bytes: &[u8],
        folder: &str,
    ) -> Result<String, LibraryError> {
        self.keep_as(
            name,
            folder,
            |existing| {
                fs::metadata(existing).is_ok_and(|m| m.len() == bytes.len() as u64)
                    && fs::read(existing).is_ok_and(|b| b == bytes)
            },
            |path| write_atomic(path, bytes),
        )
    }

    /// Finds the name for a file called `name` (made safe) in `folder`: a
    /// file already there that is `same` is used again; otherwise the first
    /// free name, adding a number if needed, is given to `write`.
    fn keep_as(
        &self,
        name: &str,
        folder: &str,
        same: impl Fn(&Path) -> bool,
        write: impl FnOnce(&Path) -> Result<(), LibraryError>,
    ) -> Result<String, LibraryError> {
        let dir = self
            .resolve(folder)
            .ok_or_else(|| LibraryError::NotAFolder(PathBuf::from(folder)))?;
        fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        let name = safe_file_name(name);
        let (stem, ext) = match name.rsplit_once('.') {
            Some((s, e)) => (s.to_string(), format!(".{e}")),
            None => (name.clone(), String::new()),
        };
        for n in 1.. {
            let candidate = if n == 1 {
                name.clone()
            } else {
                format!("{stem} {n}{ext}")
            };
            let path = dir.join(&candidate);
            if fs::metadata(&path).is_err() {
                write(&path)?;
                return Ok(format!("{folder}/{candidate}"));
            }
            if same(&path) {
                return Ok(format!("{folder}/{candidate}"));
            }
        }
        unreachable!("some name is free")
    }

    pub fn schedules_dir(&self) -> PathBuf {
        self.root.join("schedules")
    }

    pub fn templates_dir(&self) -> PathBuf {
        self.root.join("templates")
    }

    pub fn announcements_dir(&self) -> PathBuf {
        self.root.join("announcements")
    }

    pub fn media_dir(&self) -> PathBuf {
        self.root.join("media")
    }

    /// `freeform/`: the operator's own freeform slides.
    pub fn freeform_dir(&self) -> PathBuf {
        self.root.join(crate::freeform::FOLDER)
    }

    /// `writings/`: readings, passages pasted from books.
    pub fn writings_dir(&self) -> PathBuf {
        self.root.join(crate::writings::FOLDER)
    }

    /// A path inside the library, from a path relative to it as stored in
    /// schedules and settings ("backgrounds/winter.jpg"). Paths that try to
    /// leave the library ("../x", "/x") are refused.
    pub fn resolve(&self, relative: &str) -> Option<PathBuf> {
        let rel = Path::new(relative);
        let safe = !relative.is_empty()
            && rel
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)));
        safe.then(|| self.root.join(rel))
    }

    /// The path of `path` relative to the library, written with `/` so it is
    /// the same on Mac and Windows. `None` if it is outside the library.
    pub fn relative(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(&self.root).ok()?;
        let parts: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        (!parts.is_empty()).then(|| parts.join("/"))
    }

    /// True if `dir` has a `library.json`.
    pub fn is_library(dir: &Path) -> bool {
        dir.join(LIBRARY_FILE).is_file()
    }

    /// Opens an existing library. Missing sub-folders are recreated.
    pub fn open(dir: &Path) -> Result<Library, LibraryError> {
        let manifest_path = dir.join(LIBRARY_FILE);
        let raw = fs::read_to_string(&manifest_path).map_err(io_err(&manifest_path))?;
        let manifest: LibraryManifest =
            serde_json::from_str(&raw).map_err(|e| LibraryError::BadManifest {
                path: manifest_path.clone(),
                reason: e.to_string(),
            })?;
        if manifest.format != FORMAT_NAME {
            return Err(LibraryError::BadManifest {
                path: manifest_path,
                reason: format!("unexpected format \"{}\"", manifest.format),
            });
        }
        if manifest.format_version > FORMAT_VERSION {
            return Err(LibraryError::TooNew {
                found: manifest.format_version,
            });
        }
        let library = Library {
            root: dir.to_path_buf(),
            manifest,
        };
        library.ensure_subfolders()?;
        Ok(library)
    }

    /// Makes `dir` into a new library. `dir` is created if needed.
    pub fn create(dir: &Path, app_version: &str) -> Result<Library, LibraryError> {
        fs::create_dir_all(dir).map_err(io_err(dir))?;
        let manifest = LibraryManifest {
            format: FORMAT_NAME.to_string(),
            format_version: FORMAT_VERSION,
            created_with: format!("RemnantScreens {app_version}"),
        };
        let json = serde_json::to_string_pretty(&manifest).expect("manifest serializes");
        write_atomic(&dir.join(LIBRARY_FILE), format!("{json}\n").as_bytes())?;
        let library = Library {
            root: dir.to_path_buf(),
            manifest,
        };
        library.ensure_subfolders()?;
        Ok(library)
    }

    /// What the operator gets when they pick a folder in Setup:
    /// - a library folder is opened;
    /// - an empty folder becomes a library;
    /// - any other folder gets a "RemnantScreens Library" folder inside it
    ///   (or that inner folder is opened if it is already there), so the
    ///   app never mixes its files with someone else's.
    pub fn open_or_create(
        dir: &Path,
        app_version: &str,
    ) -> Result<(Library, OpenOutcome), LibraryError> {
        if !dir.is_dir() {
            return Err(LibraryError::NotAFolder(dir.to_path_buf()));
        }
        if Library::is_library(dir) {
            return Ok((Library::open(dir)?, OpenOutcome::Opened));
        }
        let is_empty = fs::read_dir(dir)
            .map_err(io_err(dir))?
            .filter_map(Result::ok)
            .all(|e| e.file_name().to_string_lossy().starts_with('.'));
        if is_empty {
            return Ok((Library::create(dir, app_version)?, OpenOutcome::CreatedHere));
        }
        let inner = dir.join(DEFAULT_FOLDER_NAME);
        if Library::is_library(&inner) {
            return Ok((Library::open(&inner)?, OpenOutcome::Opened));
        }
        Ok((
            Library::create(&inner, app_version)?,
            OpenOutcome::CreatedInside,
        ))
    }

    fn ensure_subfolders(&self) -> Result<(), LibraryError> {
        for sub in SUBFOLDERS {
            let p = self.root.join(sub);
            fs::create_dir_all(&p).map_err(io_err(&p))?;
        }
        Ok(())
    }

    fn church_settings_path(&self) -> PathBuf {
        self.settings_dir().join("church.json")
    }

    /// Reads `settings/church.json`, or defaults if it does not exist yet.
    /// Read before and unchanged since, it comes from memory (see
    /// [`crate::file_cache`]).
    pub fn church_settings(&self) -> Result<ChurchSettings, LibraryError> {
        let path = self.church_settings_path();
        crate::file_cache::read(&path, "church settings", || read_church_settings(&path))
    }

    /// Saves `settings/church.json`.
    pub fn save_church_settings(&self, settings: &ChurchSettings) -> Result<(), LibraryError> {
        let json = serde_json::to_string_pretty(settings).expect("settings serialize");
        write_atomic(&self.church_settings_path(), format!("{json}\n").as_bytes())
    }
}

fn read_church_settings(path: &Path) -> Result<ChurchSettings, LibraryError> {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).map_err(|e| LibraryError::BadManifest {
            path: path.to_path_buf(),
            reason: e.to_string(),
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(ChurchSettings::default()),
        Err(e) => Err(io_err(path)(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_folder_becomes_a_library() {
        let tmp = tempfile::tempdir().unwrap();
        let (lib, outcome) = Library::open_or_create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(outcome, OpenOutcome::CreatedHere);
        assert_eq!(lib.root(), tmp.path());
        assert!(tmp.path().join(LIBRARY_FILE).is_file());
        for sub in SUBFOLDERS {
            assert!(tmp.path().join(sub).is_dir(), "{sub} missing");
        }
        // Opening it again finds the same library.
        let (again, outcome) = Library::open_or_create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(outcome, OpenOutcome::Opened);
        assert_eq!(again, lib);
    }

    #[test]
    fn busy_folder_gets_a_library_inside() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("someone-elses-file.docx"), b"x").unwrap();
        let (lib, outcome) = Library::open_or_create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(outcome, OpenOutcome::CreatedInside);
        assert_eq!(lib.root(), tmp.path().join(DEFAULT_FOLDER_NAME));
        // Picking the outer folder again opens the inner library.
        let (again, outcome) = Library::open_or_create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(outcome, OpenOutcome::Opened);
        assert_eq!(again.root(), lib.root());
    }

    #[test]
    fn picked_files_are_brought_into_the_library() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("lib")).unwrap();
        let (lib, _) = Library::open_or_create(&tmp.path().join("lib"), "0.1.0").unwrap();
        let outside = tmp.path().join("Winter Photo.jpg");
        fs::write(&outside, b"one").unwrap();
        assert_eq!(
            lib.bring_in(&outside, "backgrounds").unwrap(),
            "backgrounds/Winter Photo.jpg"
        );
        // The same file again is reused, not copied twice.
        assert_eq!(
            lib.bring_in(&outside, "backgrounds").unwrap(),
            "backgrounds/Winter Photo.jpg"
        );
        // A different file with the same name gets a number.
        fs::write(&outside, b"two").unwrap();
        assert_eq!(
            lib.bring_in(&outside, "backgrounds").unwrap(),
            "backgrounds/Winter Photo 2.jpg"
        );
        // A file already in the library stays where it is.
        let inside = lib.media_dir().join("clip.mp4");
        fs::create_dir_all(lib.media_dir()).unwrap();
        fs::write(&inside, b"v").unwrap();
        assert_eq!(
            lib.bring_in(&inside, "backgrounds").unwrap(),
            "media/clip.mp4"
        );
    }

    #[test]
    fn big_files_are_compared_a_piece_at_a_time() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("lib")).unwrap();
        let (lib, _) = Library::open_or_create(&tmp.path().join("lib"), "0.1.0").unwrap();
        // Bigger than one piece, so the comparison reads more than once.
        let mut video: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let outside = tmp.path().join("clip.mp4");
        fs::write(&outside, &video).unwrap();
        assert_eq!(lib.bring_in(&outside, "media").unwrap(), "media/clip.mp4");
        assert_eq!(fs::read(lib.media_dir().join("clip.mp4")).unwrap(), video);
        // The same contents again are reused.
        assert_eq!(lib.bring_in(&outside, "media").unwrap(), "media/clip.mp4");
        // Same size, one byte different near the end: a new file.
        *video.last_mut().unwrap() ^= 1;
        fs::write(&outside, &video).unwrap();
        assert_eq!(lib.bring_in(&outside, "media").unwrap(), "media/clip 2.mp4");
        // No temporary files are left behind.
        let names: Vec<String> = fs::read_dir(lib.media_dir())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
        // Bytes kept the same way reuse a file with the same contents.
        assert_eq!(
            lib.keep_bytes("clip.mp4", &video, "media").unwrap(),
            "media/clip 2.mp4"
        );
    }

    #[test]
    fn paths_stay_inside_the_library() {
        let tmp = tempfile::tempdir().unwrap();
        let (lib, _) = Library::open_or_create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(
            lib.resolve("backgrounds/a.jpg"),
            Some(tmp.path().join("backgrounds/a.jpg"))
        );
        assert_eq!(lib.resolve("../secret"), None);
        assert_eq!(lib.resolve("/etc/passwd"), None);
        assert_eq!(lib.resolve(""), None);
        assert_eq!(
            lib.relative(&tmp.path().join("media").join("x.mp4"))
                .as_deref(),
            Some("media/x.mp4")
        );
        assert_eq!(lib.relative(Path::new("/elsewhere/x")), None);
    }

    #[test]
    fn file_names_are_made_safe() {
        assert_eq!(safe_file_name("Sabbath: 12/19"), "Sabbath- 12-19");
        assert_eq!(safe_file_name("  ..hidden"), "hidden");
        assert_eq!(safe_file_name("???"), "---");
        assert_eq!(safe_file_name(""), "Untitled");
        assert_eq!(safe_file_name(&"x".repeat(200)).len(), 80);
    }

    #[test]
    fn plain_file_names_stay_in_their_folder() {
        for good in ["Sabbath.rsched", "2026-12-19 Sabbath.rstemplate", "a b.txt"] {
            assert!(is_plain_file_name(good), "{good}");
        }
        for bad in [
            "",
            ".",
            "..",
            ".hidden.rsched",
            "../x.rsched",
            "a/b.rsched",
            "..\\x.rsched",
            "/etc/x.rsched",
            "C:x.rstemplate",
            "C:\\x.rstemplate",
            "x:y.rsched",
            "nul\0.rsched",
        ] {
            assert!(!is_plain_file_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn json_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a/b.json");
        assert_eq!(read_json::<ChurchSettings>(&path).unwrap(), None);
        let s = ChurchSettings {
            church_name: "X".into(),
            ..Default::default()
        };
        write_json(&path, &s).unwrap();
        assert_eq!(read_json::<ChurchSettings>(&path).unwrap(), Some(s));
    }

    #[test]
    fn hidden_files_do_not_count() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join(".DS_Store"), b"x").unwrap();
        let (_, outcome) = Library::open_or_create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(outcome, OpenOutcome::CreatedHere);
    }

    #[test]
    fn missing_subfolders_are_recreated() {
        let tmp = tempfile::tempdir().unwrap();
        Library::create(tmp.path(), "0.1.0").unwrap();
        fs::remove_dir(tmp.path().join("songs")).unwrap();
        Library::open(tmp.path()).unwrap();
        assert!(tmp.path().join("songs").is_dir());
    }

    #[test]
    fn newer_format_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join(LIBRARY_FILE),
            r#"{"format":"remnantscreens-library","formatVersion":99}"#,
        )
        .unwrap();
        assert!(matches!(
            Library::open(tmp.path()),
            Err(LibraryError::TooNew { found: 99 })
        ));
    }

    #[test]
    fn foreign_json_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join(LIBRARY_FILE),
            r#"{"format":"other","formatVersion":1}"#,
        )
        .unwrap();
        assert!(matches!(
            Library::open(tmp.path()),
            Err(LibraryError::BadManifest { .. })
        ));
    }

    #[test]
    fn web_addresses_are_checked() {
        assert_eq!(
            check_web_address("  https://example.org/books?x=1 ").unwrap(),
            "https://example.org/books?x=1"
        );
        assert!(check_web_address("http://example.org").is_ok());
        for bad in [
            "",
            "example.org",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://",
            "https:///path",
            "https://example.org/a b",
            "https://example.org/\"x",
        ] {
            assert!(check_web_address(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn church_settings_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let lib = Library::create(tmp.path(), "0.1.0").unwrap();
        assert_eq!(lib.church_settings().unwrap(), ChurchSettings::default());
        let s = ChurchSettings {
            church_name: "Example Church".into(),
            ccli_license_number: "1234567".into(),
            readings_lookup_url: "https://example.org/books".into(),
        };
        lib.save_church_settings(&s).unwrap();
        assert_eq!(lib.church_settings().unwrap(), s);
        // The file is readable JSON with camelCase keys.
        let raw = fs::read_to_string(tmp.path().join("settings/church.json")).unwrap();
        assert!(raw.contains("\"ccliLicenseNumber\": \"1234567\""));
    }

    #[test]
    fn not_a_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("file.txt");
        fs::write(&f, b"x").unwrap();
        assert!(matches!(
            Library::open_or_create(&f, "0.1.0"),
            Err(LibraryError::NotAFolder(_))
        ));
    }
}
