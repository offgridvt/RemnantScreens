//! Packs: one schedule and every file it uses, as one `.rspack` file, for a
//! USB stick or another computer.
//!
//! A pack is a zip. Inside, the files sit at the same places as in a
//! library folder (`library.json`, `settings/look.json`, `schedules/…`,
//! `hymnal/…`, `songs/…`, `media/…` and so on), plus `pack.json`, which
//! names the schedule. Opening a pack unpacks it into a folder of its own,
//! which then works like a small library holding only that service; the
//! church's library is not touched. See docs/FILE-FORMATS.md.
//!
//! A pack holds no computer settings and no secrets: only the look of the
//! slides, the church's name and wording, the schedule and its files.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::announcement_list;
use crate::announcements;
use crate::freeform::{self, FreeformSet};
use crate::hymnal::{self, Hymnal};
use crate::items::ItemRef;
use crate::library::{is_plain_file_name, LIBRARY_FILE};
use crate::look::Look;
use crate::schedule::Schedule;
use crate::sermon;
use crate::sync::needed_files_with;

/// The file extension of a pack.
pub const PACK_EXTENSION: &str = "rspack";
/// The file inside a pack that says what it is.
pub const PACK_INFO: &str = "pack.json";
/// The pack format this version writes and reads.
pub const PACK_FORMAT: u32 = 1;

/// `pack.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackInfo {
    /// Always "RemnantScreens pack", so another zip is not taken for one.
    pub kind: String,
    pub format: u32,
    /// The schedule's file name inside `schedules/`.
    pub schedule: String,
    /// The version of the app that made it.
    pub app_version: String,
}

const PACK_KIND: &str = "RemnantScreens pack";

/// What went into a pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackReport {
    /// Files in the pack, `pack.json` not counted.
    pub files: usize,
    /// Their size before compressing, in bytes.
    pub bytes: u64,
    /// Files the schedule uses that could not be found or read, relative to
    /// the library. The pack is made without them, and the parts that use
    /// them show as missing, as they would in the library.
    pub missing: Vec<String>,
}

/// Files that are already compressed are stored as they are.
const STORED: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "heic", "mp4", "m4v", "mov", "webm", "mkv", "avi", "mp3",
    "m4a", "aac", "ogg", "zip", "pdf", "woff", "woff2",
];

/// The files, relative to the library folder at `root`, that the schedule
/// `schedules/<schedule_file>` needs: the schedule itself, the library's
/// own file, the look and the church settings, the hymns, songs, readings,
/// pictures, videos, guest slides, freeform slides and announcement pages
/// it uses, and the backgrounds, logo and fonts of their look. A guest
/// slide folder is listed page by page. Files that are not there are
/// listed too; [`write_pack`] reports them as missing.
pub fn pack_files(root: &Path, schedule_file: &str) -> Result<Vec<String>, String> {
    let schedule_rel = format!("schedules/{schedule_file}");
    let schedule = Schedule::load(&root.join(&schedule_rel)).map_err(|e| e.to_string())?;
    let look = Look::load(&root.join("settings/look.json")).unwrap_or_default();
    let mut files = BTreeSet::new();
    files.insert(LIBRARY_FILE.to_string());
    files.insert(schedule_rel);
    for optional in ["settings/look.json", "settings/church.json"] {
        if root.join(optional).is_file() {
            files.insert(optional.to_string());
        }
    }
    let items: Vec<&ItemRef> = schedule
        .entries
        .iter()
        .filter_map(|e| e.item.as_ref())
        .collect();
    if items.iter().any(|i| matches!(i, ItemRef::Hymn { .. })) {
        let hymnal = Hymnal::load(&root.join("hymnal")).unwrap_or_default();
        for item in &items {
            if let ItemRef::Hymn { number } = item {
                if let Some(file) = hymnal.file_of(*number) {
                    files.insert(format!("hymnal/{file}"));
                }
            }
        }
    }
    if items.iter().any(|i| matches!(i, ItemRef::Announcements)) {
        for name in [
            announcement_list::LIST_FILE,
            announcements::PAGES_FILE,
            "announcements.json",
        ] {
            let rel = format!("announcements/{name}");
            if root.join(&rel).is_file() {
                files.insert(rel);
            }
        }
    }
    // A reading in a version from API.Bible brings its kept text (never
    // the church's key, so a pack can be shared): the pack then runs with
    // no internet until the text is 30 days old.
    for item in &items {
        if let ItemRef::Passage {
            reference,
            bible: Some(bible),
        } = item
        {
            let kept = crate::bible::Bible::kjv()
                .locate(reference)
                .ok()
                .and_then(|span| {
                    crate::bible::api::cache_path(
                        root,
                        bible,
                        &crate::bible::api::passage_id(&span),
                    )
                });
            if let Some(path) = kept.filter(|p| p.is_file()) {
                if let Ok(rel) = path.strip_prefix(root) {
                    files.insert(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    let set_files = |item: &ItemRef| {
        let path = match item {
            ItemRef::Freeform { file } => freeform::set_path(&root.join(freeform::FOLDER), file),
            ItemRef::Announcements => {
                return announcement_list::needed_files(&root.join("announcements"), &look)
            }
            ItemRef::Sermon { .. } => {
                let template = sermon::load_template(root).ok().flatten();
                return sermon::needed_files(&look, template.as_ref());
            }
            _ => return Vec::new(),
        };
        path.and_then(|p| FreeformSet::load(&p))
            .map(|set| set.needed_files(&look))
            .unwrap_or_default()
    };
    for path in needed_files_with(&schedule, &look, &set_files).into_keys() {
        if !safe_relative(&path) {
            continue;
        }
        let full = root.join(&path);
        if full.is_dir() {
            // Guest slides: the pages in the folder.
            if let Ok(read) = fs::read_dir(&full) {
                for entry in read.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if !name.starts_with('.') && entry.file_type().is_ok_and(|t| t.is_file()) {
                        files.insert(format!("{path}/{name}"));
                    }
                }
            }
        } else {
            files.insert(path);
        }
    }
    Ok(files.into_iter().collect())
}

/// Packs the schedule `schedules/<schedule_file>` of the library folder at
/// `root`, with every file it uses, into `dest`. The pack is written next
/// to `dest` first and renamed into place when complete, so a pack that
/// fails part way never leaves a broken file, and saving over the pack
/// that is open is safe.
pub fn write_pack(
    root: &Path,
    schedule_file: &str,
    dest: &Path,
    app_version: &str,
) -> Result<PackReport, String> {
    let is_pack = dest
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(PACK_EXTENSION));
    if !is_pack {
        return Err(format!(
            "A pack can only be saved as a .{PACK_EXTENSION} file."
        ));
    }
    let files = pack_files(root, schedule_file)?;
    let info = PackInfo {
        kind: PACK_KIND.into(),
        format: PACK_FORMAT,
        schedule: schedule_file.to_string(),
        app_version: app_version.to_string(),
    };
    let part = dest.with_extension(format!("{PACK_EXTENSION}.part"));
    match write_zip(root, &files, &info, &part) {
        Ok(report) => {
            fs::rename(&part, dest).map_err(|e| {
                let _ = fs::remove_file(&part);
                format!("Couldn't save the pack: {e}")
            })?;
            Ok(report)
        }
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(format!("Couldn't save the pack: {e}"))
        }
    }
}

fn write_zip(
    root: &Path,
    files: &[String],
    info: &PackInfo,
    part: &Path,
) -> io::Result<PackReport> {
    let mut zip = ZipWriter::new(BufWriter::new(File::create(part)?));
    let mut report = PackReport {
        files: 0,
        bytes: 0,
        missing: Vec::new(),
    };
    let json = serde_json::to_string_pretty(info).expect("pack info serializes");
    zip.start_file(PACK_INFO, SimpleFileOptions::default())?;
    zip.write_all(json.as_bytes())?;
    for rel in files {
        let full = root.join(rel);
        let Ok(mut file) = File::open(&full) else {
            report.missing.push(rel.clone());
            continue;
        };
        let meta = file.metadata()?;
        if !meta.is_file() {
            report.missing.push(rel.clone());
            continue;
        }
        let stored = Path::new(rel)
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| STORED.iter().any(|s| s.eq_ignore_ascii_case(e)));
        let options = SimpleFileOptions::default()
            .compression_method(if stored {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            })
            .large_file(meta.len() >= u32::MAX as u64);
        zip.start_file(rel.as_str(), options)?;
        match io::copy(&mut file, &mut zip) {
            Ok(n) => {
                report.files += 1;
                report.bytes += n;
            }
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!("{rel} could not be read ({e})"),
                ))
            }
        }
    }
    zip.finish()?.flush()?;
    Ok(report)
}

/// A path relative to the library that stays inside it.
fn safe_relative(path: &str) -> bool {
    let p = Path::new(path);
    !path.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

/// The most files one pack may unpack. A service's pack holds far fewer;
/// the cap only stops a crafted zip.
pub const MAX_PACK_FILES: usize = 50_000;
/// The most bytes one pack may unpack, all files together (16 GiB). Room
/// for a service with long videos, while a crafted zip that would unpack
/// to far more can't fill the disk.
pub const MAX_PACK_BYTES: u64 = 16 * 1024 * 1024 * 1024;

/// How much one pack may unpack (see [`MAX_PACK_FILES`] and
/// [`MAX_PACK_BYTES`]).
#[derive(Debug, Clone, Copy)]
struct UnpackLimits {
    files: usize,
    bytes: u64,
}

/// The most bytes `pack.json` may hold (1 MiB). A real one is a few
/// hundred bytes; the cap stops a crafted pack from making the app read a
/// huge file into memory before the unpack limits start counting.
pub const MAX_PACK_INFO_BYTES: u64 = 1024 * 1024;

const TOO_BIG: &str =
    "This pack is too big to open: it would unpack more files or data than any service needs.";

/// Unpacks the pack at `pack` into `dest`, which is emptied first, and
/// returns what `pack.json` says. Only plain files at plain paths inside
/// `dest` are unpacked; anything else in the zip is left out. A pack that
/// would unpack more than [`MAX_PACK_FILES`] files or [`MAX_PACK_BYTES`]
/// bytes, or that lacks its library or schedule, is refused, and what was
/// unpacked is removed. A `pack.json` over [`MAX_PACK_INFO_BYTES`] is
/// refused before anything is unpacked.
pub fn open_pack(pack: &Path, dest: &Path) -> Result<PackInfo, String> {
    open_pack_within(
        pack,
        dest,
        UnpackLimits {
            files: MAX_PACK_FILES,
            bytes: MAX_PACK_BYTES,
        },
    )
}

fn open_pack_within(pack: &Path, dest: &Path, limits: UnpackLimits) -> Result<PackInfo, String> {
    let not_a_pack = || "That file is not a RemnantScreens pack.".to_string();
    let file = File::open(pack).map_err(|e| format!("Couldn't open the pack: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|_| not_a_pack())?;
    let info: PackInfo = {
        let entry = zip.by_name(PACK_INFO).map_err(|_| not_a_pack())?;
        // One byte past the cap shows the file is too big, whatever size
        // the zip claims for it.
        let mut text = String::new();
        entry
            .take(MAX_PACK_INFO_BYTES + 1)
            .read_to_string(&mut text)
            .map_err(|_| not_a_pack())?;
        if text.len() as u64 > MAX_PACK_INFO_BYTES {
            return Err(not_a_pack());
        }
        serde_json::from_str(&text).map_err(|_| not_a_pack())?
    };
    if info.kind != PACK_KIND {
        return Err(not_a_pack());
    }
    if info.format > PACK_FORMAT {
        return Err(
            "This pack was made by a newer version of RemnantScreens. Update the app to open it."
                .into(),
        );
    }
    if !is_plain_file_name(&info.schedule) {
        return Err(not_a_pack());
    }
    if dest.exists() {
        fs::remove_dir_all(dest).map_err(|e| format!("Couldn't clear the pack folder: {e}"))?;
    }
    fs::create_dir_all(dest).map_err(|e| format!("Couldn't make the pack folder: {e}"))?;
    if let Err(e) = unpack_files(&mut zip, dest, limits) {
        // Don't leave a half-unpacked (or overfull) folder behind.
        let _ = fs::remove_dir_all(dest);
        return Err(e);
    }
    if !dest.join(LIBRARY_FILE).is_file() || !dest.join("schedules").join(&info.schedule).is_file()
    {
        // Not a pack after all, so don't leave its files behind either.
        let _ = fs::remove_dir_all(dest);
        return Err(not_a_pack());
    }
    Ok(info)
}

/// Unpacks the plain files of `zip` into `dest`, within `limits`. The
/// bytes are counted as they are written, so a zip whose entries claim to
/// be smaller than they are is still stopped.
fn unpack_files(
    zip: &mut ZipArchive<File>,
    dest: &Path,
    limits: UnpackLimits,
) -> Result<(), String> {
    let not_a_pack = || "That file is not a RemnantScreens pack.".to_string();
    let unpack_error = |e: io::Error| format!("Couldn't unpack the pack: {e}");
    let mut files = 0usize;
    let mut bytes = 0u64;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|_| not_a_pack())?;
        if !entry.is_file() || entry.name().is_ok_and(|n| n == PACK_INFO) {
            continue;
        }
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
            continue;
        }
        files += 1;
        let room = limits.bytes - bytes;
        if files > limits.files || entry.size() > room {
            return Err(TOO_BIG.into());
        }
        let out: PathBuf = dest.join(&rel);
        if let Some(dir) = out.parent() {
            fs::create_dir_all(dir).map_err(unpack_error)?;
        }
        let mut target = File::create(&out).map_err(unpack_error)?;
        // One byte past the room left shows the entry is bigger than it said.
        let written = io::copy(&mut entry.take(room + 1), &mut target).map_err(unpack_error)?;
        if written > room {
            return Err(TOO_BIG.into());
        }
        bytes += written;
    }
    Ok(())
}

/// Copies the file at `rel` from the library folder `from` into the pack
/// folder `to`, replacing what is there. A guest slide folder is copied
/// page by page, and its old pages are removed first. Missing files are
/// skipped.
pub fn copy_in(from: &Path, to: &Path, rel: &str) -> io::Result<()> {
    if !safe_relative(rel) {
        return Ok(());
    }
    let source = from.join(rel);
    let target = to.join(rel);
    if source.is_dir() {
        if target.is_dir() {
            fs::remove_dir_all(&target)?;
        }
        fs::create_dir_all(&target)?;
        for entry in fs::read_dir(&source)?.filter_map(|e| e.ok()) {
            let name = entry.file_name();
            if !name.to_string_lossy().starts_with('.') && entry.file_type()?.is_file() {
                fs::copy(entry.path(), target.join(name))?;
            }
        }
    } else if source.is_file() {
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::copy(&source, &target)?;
    }
    Ok(())
}

/// Brings `item` from the library folder `library` into the pack folder
/// `pack`, as the library has it now, replacing the pack's own copy: its
/// file (for a hymn, the hymnal file for that number, after removing the
/// pack's own file for it) and the pictures and fonts inside freeform
/// slides or announcement pages.
pub fn bring_item_in(library: &Path, pack: &Path, item: &ItemRef) -> io::Result<()> {
    match item {
        ItemRef::Hymn { number } => {
            // Only the files for that number are read, not the whole hymnal.
            let Some(file) = hymnal::file_of_number(&library.join("hymnal"), *number) else {
                return Ok(());
            };
            if let Some(old) = hymnal::file_of_number(&pack.join("hymnal"), *number) {
                fs::remove_file(pack.join("hymnal").join(old))?;
            }
            copy_in(library, pack, &format!("hymnal/{file}"))
        }
        ItemRef::Song { file } => copy_in(library, pack, &format!("songs/{file}")),
        ItemRef::Media { path } | ItemRef::Deck { path } => copy_in(library, pack, path),
        ItemRef::Writing { file } => copy_in(
            library,
            pack,
            &format!("{}/{file}", crate::writings::FOLDER),
        ),
        ItemRef::Freeform { file } => {
            let rel = format!("{}/{file}", freeform::FOLDER);
            copy_in(library, pack, &rel)?;
            set_files_in(library, pack, &library.join(&rel))
        }
        ItemRef::Announcements => {
            for name in [
                announcement_list::LIST_FILE,
                announcements::PAGES_FILE,
                "announcements.json",
            ] {
                copy_in(library, pack, &format!("announcements/{name}"))?;
            }
            let look = Look::load(&pack.join("settings/look.json")).unwrap_or_default();
            for rel in announcement_list::needed_files(&library.join("announcements"), &look) {
                copy_in(library, pack, &rel)?;
            }
            Ok(())
        }
        ItemRef::Sermon { .. } => {
            copy_in(library, pack, sermon::TEMPLATE_FILE)?;
            let look = Look::load(&pack.join("settings/look.json")).unwrap_or_default();
            let template = sermon::load_template(library).ok().flatten();
            for rel in sermon::needed_files(&look, template.as_ref()) {
                copy_in(library, pack, &rel)?;
            }
            Ok(())
        }
        ItemRef::Offering { .. } | ItemRef::SpecialMusic { .. } => {
            let look = Look::load(&pack.join("settings/look.json")).unwrap_or_default();
            if let Some(format) = item.titled_look(&look) {
                for rel in sermon::titled_needed_files(&look, format) {
                    copy_in(library, pack, &rel)?;
                }
            }
            Ok(())
        }
        ItemRef::Passage {
            reference,
            bible: Some(bible),
        } => {
            let Ok(span) = crate::bible::Bible::kjv().locate(reference) else {
                return Ok(());
            };
            let id = crate::bible::api::passage_id(&span);
            if crate::bible::api::cache_path(library, bible, &id).is_none() {
                return Ok(());
            }
            copy_in(library, pack, &format!("bible/{bible}/{id}.json"))
        }
        ItemRef::DefaultSlide | ItemRef::Passage { .. } => Ok(()),
    }
}

/// Copies the files a set uses into the pack, with the default slide's
/// photo, logo and font (from the pack's own look) for pages built on it.
fn set_files_in(library: &Path, pack: &Path, set: &Path) -> io::Result<()> {
    if let Ok(set) = FreeformSet::load(set) {
        let look = Look::load(&pack.join("settings/look.json")).unwrap_or_default();
        for rel in set.needed_files(&look) {
            copy_in(library, pack, &rel)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::ScheduleEntry;

    fn entry(label: &str, item: ItemRef) -> ScheduleEntry {
        ScheduleEntry::new(label, Some(item))
    }

    /// A library with two hymns, a song, a picture, a guest slide folder and
    /// a background, and a schedule that uses some of them.
    fn library() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("lib");
        crate::library::Library::create(&root, "0.4.0").unwrap();
        fs::write(
            root.join("hymnal/024 - Lift Up the Trumpet.txt"),
            "Lift Up the Trumpet\n\nVerse 1\nLift up the trumpet\n",
        )
        .unwrap();
        fs::write(
            root.join("hymnal/100 - Morning Light.txt"),
            "Morning Light\n\nVerse 1\nMorning light is here\n",
        )
        .unwrap();
        fs::write(
            root.join("songs/Amazing Grace.txt"),
            "Amazing Grace\n\nVerse 1\nAmazing grace\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("media/Guest")).unwrap();
        fs::write(root.join("media/Guest/page-001.png"), b"png").unwrap();
        fs::write(root.join("media/Guest/.DS_Store"), b"mac").unwrap();
        fs::write(root.join("media/photo.jpg"), b"jpg").unwrap();
        fs::write(root.join("media/unused.jpg"), b"jpg").unwrap();
        fs::write(root.join("backgrounds/sky.jpg"), b"sky").unwrap();
        let look = Look {
            backgrounds: crate::look::Backgrounds {
                songs: Some("backgrounds/sky.jpg".into()),
                ..Default::default()
            },
            ..Look::default()
        };
        crate::library::write_json(&root.join("settings/look.json"), &look).unwrap();
        let mut schedule = Schedule::new("Sabbath", "2026-12-19");
        schedule.entries = vec![
            entry("Opening hymn", ItemRef::Hymn { number: 24 }),
            entry(
                "Song",
                ItemRef::Song {
                    file: "Amazing Grace.txt".into(),
                },
            ),
            entry(
                "Photo",
                ItemRef::Media {
                    path: "media/photo.jpg".into(),
                },
            ),
            entry(
                "Guest",
                ItemRef::Deck {
                    path: "media/Guest".into(),
                },
            ),
            entry(
                "Gone",
                ItemRef::Media {
                    path: "media/gone.mp4".into(),
                },
            ),
        ];
        schedule
            .save(&root.join("schedules/2026-12-19 Sabbath.rsched"))
            .unwrap();
        (tmp, root)
    }

    fn names(pack: &Path) -> Vec<String> {
        let mut zip = ZipArchive::new(File::open(pack).unwrap()).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().to_string()).collect();
        names.sort();
        let _ = zip.by_name(PACK_INFO).unwrap();
        names
    }

    #[test]
    fn a_pack_holds_the_schedule_and_only_the_files_it_uses() {
        let (tmp, root) = library();
        let dest = tmp.path().join("Sabbath.rspack");
        let report = write_pack(&root, "2026-12-19 Sabbath.rsched", &dest, "0.4.0").unwrap();
        assert_eq!(report.missing, ["media/gone.mp4"]);
        assert_eq!(
            names(&dest),
            [
                "backgrounds/sky.jpg",
                "hymnal/024 - Lift Up the Trumpet.txt",
                "library.json",
                "media/Guest/page-001.png",
                "media/photo.jpg",
                "pack.json",
                "schedules/2026-12-19 Sabbath.rsched",
                "settings/look.json",
                "songs/Amazing Grace.txt",
            ]
        );
        assert_eq!(report.files, 8);
        assert!(!tmp.path().join("Sabbath.rspack.part").exists());
    }

    #[test]
    fn a_pack_opens_into_a_folder_of_its_own() {
        let (tmp, root) = library();
        let dest = tmp.path().join("Sabbath.rspack");
        write_pack(&root, "2026-12-19 Sabbath.rsched", &dest, "0.4.0").unwrap();
        let work = tmp.path().join("open");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("left over.txt"), b"old").unwrap();
        let info = open_pack(&dest, &work).unwrap();
        assert_eq!(info.schedule, "2026-12-19 Sabbath.rsched");
        assert!(!work.join("left over.txt").exists());
        let library = crate::library::Library::open(&work).unwrap();
        let hymnal = Hymnal::load(&library.hymnal_dir()).unwrap();
        assert_eq!(hymnal.len(), 1);
        assert!(hymnal.get(24).is_some());
        assert!(work.join("media/Guest/page-001.png").is_file());
        // Packing the opened pack again gives the same files.
        let again = tmp.path().join("Again.rspack");
        write_pack(&work, &info.schedule, &again, "0.4.0").unwrap();
        assert_eq!(names(&again), names(&dest));
    }

    #[test]
    fn only_a_pack_opens() {
        let tmp = tempfile::tempdir().unwrap();
        let other = tmp.path().join("other.rspack");
        fs::write(&other, b"not a zip").unwrap();
        let err = open_pack(&other, &tmp.path().join("open")).unwrap_err();
        assert!(err.contains("not a RemnantScreens pack"), "{err}");
        assert!(
            write_pack(tmp.path(), "x.rsched", &tmp.path().join("x.zip"), "0.4.0")
                .unwrap_err()
                .contains(".rspack")
        );
    }

    #[test]
    fn unsafe_paths_in_a_pack_are_left_out() {
        let tmp = tempfile::tempdir().unwrap();
        let pack = tmp.path().join("bad.rspack");
        {
            let mut zip = ZipWriter::new(File::create(&pack).unwrap());
            let info = PackInfo {
                kind: PACK_KIND.into(),
                format: PACK_FORMAT,
                schedule: "s.rsched".into(),
                app_version: "0.4.0".into(),
            };
            zip.start_file(PACK_INFO, SimpleFileOptions::default())
                .unwrap();
            zip.write_all(serde_json::to_string(&info).unwrap().as_bytes())
                .unwrap();
            for name in ["library.json", "schedules/s.rsched", "../escape.txt"] {
                zip.start_file(name, SimpleFileOptions::default()).unwrap();
                zip.write_all(b"{}").unwrap();
            }
            zip.finish().unwrap();
        }
        let work = tmp.path().join("open");
        open_pack(&pack, &work).unwrap();
        assert!(!tmp.path().join("escape.txt").exists());
        assert!(work.join("schedules/s.rsched").is_file());
    }

    /// A pack zip with a valid `pack.json`, the files a pack needs, and
    /// `extra` more files of `size` bytes each.
    fn crafted_pack(path: &Path, extra: usize, size: usize) {
        crafted_pack_with(
            path,
            "",
            &["library.json", "schedules/s.rsched"],
            extra,
            size,
        );
    }

    /// Like [`crafted_pack`], with `padding` added to the end of
    /// `pack.json` (it stays valid JSON when it is only spaces) and
    /// `needed` as the files a pack needs.
    fn crafted_pack_with(path: &Path, padding: &str, needed: &[&str], extra: usize, size: usize) {
        crafted_pack_named(path, "s.rsched", padding, needed, extra, size);
    }

    /// Like [`crafted_pack_with`], with `schedule` as the schedule's name
    /// in `pack.json`.
    fn crafted_pack_named(
        path: &Path,
        schedule: &str,
        padding: &str,
        needed: &[&str],
        extra: usize,
        size: usize,
    ) {
        let mut zip = ZipWriter::new(File::create(path).unwrap());
        let info = PackInfo {
            kind: PACK_KIND.into(),
            format: PACK_FORMAT,
            schedule: schedule.into(),
            app_version: "0.4.0".into(),
        };
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file(PACK_INFO, options).unwrap();
        zip.write_all(serde_json::to_string(&info).unwrap().as_bytes())
            .unwrap();
        zip.write_all(padding.as_bytes()).unwrap();
        for name in needed {
            zip.start_file(*name, options).unwrap();
            zip.write_all(b"{}").unwrap();
        }
        let filler = vec![0u8; size];
        for i in 0..extra {
            zip.start_file(format!("media/{i}.bin"), options).unwrap();
            zip.write_all(&filler).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn a_pack_with_a_huge_info_file_is_refused_before_unpacking() {
        let tmp = tempfile::tempdir().unwrap();
        let work = tmp.path().join("open");

        // Just under the cap still opens.
        let pack = tmp.path().join("ok.rspack");
        let room = MAX_PACK_INFO_BYTES as usize - 200;
        crafted_pack_with(
            &pack,
            &" ".repeat(room),
            &["library.json", "schedules/s.rsched"],
            1,
            10,
        );
        open_pack(&pack, &work).unwrap();
        assert!(work.join("media/0.bin").is_file());
        fs::remove_dir_all(&work).unwrap();

        // Past the cap is refused, and nothing is unpacked.
        let pack = tmp.path().join("huge.rspack");
        let over = MAX_PACK_INFO_BYTES as usize + 1;
        crafted_pack_with(
            &pack,
            &" ".repeat(over),
            &["library.json", "schedules/s.rsched"],
            1,
            10,
        );
        let err = open_pack(&pack, &work).unwrap_err();
        assert!(err.contains("not a RemnantScreens pack"), "{err}");
        assert!(!work.exists(), "nothing is unpacked");
    }

    #[test]
    fn a_pack_whose_schedule_name_is_not_plain_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let work = tmp.path().join("open");
        for name in ["C:s.rsched", "../s.rsched", "a\\s.rsched", ".s.rsched"] {
            let pack = tmp.path().join("named.rspack");
            crafted_pack_named(&pack, name, "", &["library.json"], 0, 0);
            let err = open_pack(&pack, &work).unwrap_err();
            assert!(err.contains("not a RemnantScreens pack"), "{name}: {err}");
            assert!(!work.exists(), "{name}");
        }
    }

    #[test]
    fn a_pack_missing_its_library_or_schedule_leaves_nothing_behind() {
        let tmp = tempfile::tempdir().unwrap();
        let work = tmp.path().join("open");
        for needed in [["library.json"], ["schedules/s.rsched"]] {
            let pack = tmp.path().join("missing.rspack");
            crafted_pack_with(&pack, "", &needed, 2, 10);
            let err = open_pack(&pack, &work).unwrap_err();
            assert!(err.contains("not a RemnantScreens pack"), "{err}");
            assert!(!work.exists(), "{needed:?}: the unpacked files are removed");
        }
    }

    #[test]
    fn a_pack_that_unpacks_too_much_is_refused_and_cleared() {
        let tmp = tempfile::tempdir().unwrap();
        let pack = tmp.path().join("big.rspack");
        // Four files of 1,000 zero bytes: tiny in the zip, 4,004 bytes out.
        crafted_pack(&pack, 4, 1000);
        let work = tmp.path().join("open");
        let roomy = UnpackLimits {
            files: 10,
            bytes: 10_000,
        };
        open_pack_within(&pack, &work, roomy).unwrap();
        assert!(work.join("media/3.bin").is_file());

        let few_bytes = UnpackLimits {
            files: 10,
            bytes: 2_500,
        };
        let err = open_pack_within(&pack, &work, few_bytes).unwrap_err();
        assert!(err.contains("too big"), "{err}");
        assert!(!work.exists(), "a refused pack leaves nothing behind");

        let few_files = UnpackLimits {
            files: 3,
            bytes: 10_000,
        };
        let err = open_pack_within(&pack, &work, few_files).unwrap_err();
        assert!(err.contains("too big"), "{err}");
        assert!(!work.exists());
    }

    #[test]
    fn an_item_added_from_the_library_replaces_the_packs_own_copy() {
        let (tmp, root) = library();
        let dest = tmp.path().join("Sabbath.rspack");
        write_pack(&root, "2026-12-19 Sabbath.rsched", &dest, "0.4.0").unwrap();
        let work = tmp.path().join("open");
        open_pack(&dest, &work).unwrap();
        // The pack's hymn 24 was edited and renamed in the pack.
        fs::remove_file(work.join("hymnal/024 - Lift Up the Trumpet.txt")).unwrap();
        fs::write(
            work.join("hymnal/024 - Edited.txt"),
            "Edited\n\nVerse 1\nChanged words\n",
        )
        .unwrap();
        bring_item_in(&root, &work, &ItemRef::Hymn { number: 24 }).unwrap();
        let hymnal = Hymnal::load(&work.join("hymnal")).unwrap();
        assert!(hymnal.problems.is_empty());
        assert_eq!(hymnal.get(24).unwrap().title, "Lift Up the Trumpet");
        // A hymn the pack did not have comes in too.
        bring_item_in(&root, &work, &ItemRef::Hymn { number: 100 }).unwrap();
        assert!(Hymnal::load(&work.join("hymnal"))
            .unwrap()
            .get(100)
            .is_some());
        // And the library itself is untouched.
        assert!(root.join("hymnal/024 - Lift Up the Trumpet.txt").is_file());
        assert!(!root.join("hymnal/024 - Edited.txt").exists());
    }
}
