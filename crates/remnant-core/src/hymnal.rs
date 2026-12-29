//! Importing a church's hymnal and looking hymns up.
//!
//! The app ships with no hymns. A church imports a folder of hymn text files
//! (one per hymn, named `NNN - Title.txt`); the files are copied into the
//! library's `hymnal/` folder as UTF-8 text. Importing the folder again
//! updates any hymn whose file changed. Import never deletes a hymn.
//!
//! A hymn can also be edited, added or deleted in Settings → Library →
//! Hymnal ([`save_hymn`], [`delete_hymn`]). That changes only the library's
//! copy; importing the folder again puts the folder's versions back.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::library::{safe_file_name, write_atomic, LibraryError};
use crate::song::{decode_text, parse_file_name, parse_song, Song};

/// A hymn file that could not be used, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileProblem {
    pub file: String,
    pub problem: String,
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    /// Files that were not imported.
    pub failed: Vec<FileProblem>,
    /// Files that were imported but look odd (e.g. title differs from file name).
    pub warnings: Vec<FileProblem>,
}

fn is_candidate(path: &Path) -> bool {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy()) else {
        return false;
    };
    // Skip hidden files and macOS "._" resource-fork files.
    !name.starts_with('.')
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("txt"))
}

pub(crate) fn text_files(dir: &Path) -> Result<Vec<PathBuf>, LibraryError> {
    let entries = fs::read_dir(dir).map_err(|source| LibraryError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_candidate(p))
        .collect();
    files.sort();
    Ok(files)
}

/// The file name of hymn `number` in `hymnal_dir`, as [`Hymnal::load`]
/// would give it, without reading the other hymns: only files whose names
/// start with that number are read, to check that they are hymns.
pub fn file_of_number(hymnal_dir: &Path, number: u32) -> Option<String> {
    text_files(hymnal_dir)
        .ok()?
        .into_iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            (parse_file_name(&name).number == Some(number)).then_some((path, name))
        })
        .find(|(path, name)| {
            fs::read(path)
                .ok()
                .and_then(|b| parse_song(&decode_text(&b), Some(name)).ok())
                .is_some_and(|song| song.number == Some(number))
        })
        .map(|(_, name)| name)
}

/// Copies every hymn file from `source` into `hymnal_dir`.
///
/// Each file must parse and its name must start with a hymn number. A file
/// whose number matches an existing hymn replaces it (even if the title in
/// the file name changed). Files in `hymnal_dir` that are not in `source`
/// are left alone.
pub fn import_folder(source: &Path, hymnal_dir: &Path) -> Result<ImportReport, LibraryError> {
    fs::create_dir_all(hymnal_dir).map_err(|e| LibraryError::Io {
        path: hymnal_dir.to_path_buf(),
        source: e,
    })?;

    // Existing hymns by number, so a renamed file replaces the old one.
    let mut existing: HashMap<u32, PathBuf> = HashMap::new();
    for path in text_files(hymnal_dir)? {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if let Some(n) = parse_file_name(&name).number {
            existing.insert(n, path);
        }
    }

    let mut report = ImportReport::default();
    let mut seen: HashMap<u32, String> = HashMap::new();
    for path in text_files(source)? {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let fail = |problem: String| FileProblem {
            file: name.clone(),
            problem,
        };
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                report.failed.push(fail(format!("could not be read: {e}")));
                continue;
            }
        };
        let text = decode_text(&bytes);
        let song = match parse_song(&text, Some(&name)) {
            Ok(s) => s,
            Err(e) => {
                report.failed.push(fail(e.to_string()));
                continue;
            }
        };
        let Some(number) = song.number else {
            report.failed.push(fail(
                "the file name must start with the hymn number, like \"024 - Title.txt\"".into(),
            ));
            continue;
        };
        if let Some(first) = seen.get(&number) {
            report.failed.push(fail(format!(
                "hymn number {number} is also used by \"{first}\"; only that file was imported"
            )));
            continue;
        }
        seen.insert(number, name.clone());
        for w in &song.warnings {
            report.warnings.push(fail(w.clone()));
        }

        let dest = hymnal_dir.join(&name);
        let new_contents = text.into_bytes();
        match existing.get(&number) {
            Some(old) if *old == dest => {
                if fs::read(old).ok().as_deref() == Some(new_contents.as_slice()) {
                    report.unchanged += 1;
                    continue;
                }
                write_atomic(&dest, &new_contents)?;
                report.updated += 1;
            }
            Some(old) => {
                write_atomic(&dest, &new_contents)?;
                let _ = fs::remove_file(old);
                report.updated += 1;
            }
            None => {
                write_atomic(&dest, &new_contents)?;
                report.added += 1;
            }
        }
    }
    Ok(report)
}

/// The file name for a new hymn: `NNN - Title.txt`, the number with at
/// least three digits.
pub fn hymn_file_name(number: u32, title: &str) -> String {
    format!("{number:03} - {}.txt", safe_file_name(title))
}

fn no_hymn(number: u32) -> String {
    format!("There is no hymn {number} in the hymnal.")
}

/// The text of hymn `number`'s file, for the hymn editor.
pub fn read_hymn_text(hymnal_dir: &Path, number: u32) -> Result<String, String> {
    let file = file_of_number(hymnal_dir, number).ok_or_else(|| no_hymn(number))?;
    let bytes = fs::read(hymnal_dir.join(&file)).map_err(|e| format!("{file}: {e}"))?;
    Ok(decode_text(&bytes))
}

/// Saves `text` as hymn `number` in `hymnal_dir` and returns its file
/// name. With `new`, the number must not be in use yet; otherwise the hymn
/// must be there, and its number stays the same. The file keeps its name
/// unless the title (the first line) changed; then it is renamed to match,
/// keeping the number as the old name wrote it (`73` or `073`).
pub fn save_hymn(hymnal_dir: &Path, number: u32, text: &str, new: bool) -> Result<String, String> {
    if number == 0 {
        return Err("A hymn number must be 1 or more.".into());
    }
    let song = parse_song(text, None).map_err(|e| format!("The hymn can't be saved: {e}."))?;
    let old = file_of_number(hymnal_dir, number);
    let name = match (&old, new) {
        (Some(_), true) => {
            return Err(format!(
                "Hymn {number} is already in the hymnal. Choose another number, or edit that hymn."
            ))
        }
        (None, false) => return Err(no_hymn(number)),
        (None, true) => hymn_file_name(number, &song.title),
        (Some(old), false) => {
            let old_title = fs::read(hymnal_dir.join(old))
                .ok()
                .and_then(|b| parse_song(&decode_text(&b), Some(old)).ok())
                .map(|s| s.title);
            if old_title.as_deref() == Some(song.title.as_str()) {
                old.clone()
            } else {
                let digits: String = old.chars().take_while(|c| c.is_ascii_digit()).collect();
                format!("{digits} - {}.txt", safe_file_name(&song.title))
            }
        }
    };
    let mut body = text.replace("\r\n", "\n");
    if !body.ends_with('\n') {
        body.push('\n');
    }
    fs::create_dir_all(hymnal_dir).map_err(|e| e.to_string())?;
    let dest = hymnal_dir.join(&name);
    write_atomic(&dest, body.as_bytes()).map_err(|e| e.to_string())?;
    if let Some(old) = old.filter(|o| *o != name) {
        // The renamed hymn replaces its old file.
        let _ = fs::remove_file(hymnal_dir.join(old));
    }
    Ok(name)
}

/// Deletes hymn `number`'s file from `hymnal_dir` and returns its name.
/// Schedules that use it keep the part; it shows that the hymn isn't in
/// the hymnal until one with that number is added or imported again.
pub fn delete_hymn(hymnal_dir: &Path, number: u32) -> Result<String, String> {
    let file = file_of_number(hymnal_dir, number).ok_or_else(|| no_hymn(number))?;
    fs::remove_file(hymnal_dir.join(&file)).map_err(|e| format!("{file}: {e}"))?;
    Ok(file)
}

/// A short entry for lists and search results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HymnSummary {
    pub number: u32,
    pub title: String,
    pub file: String,
}

/// The hymns in a library's `hymnal/` folder.
#[derive(Debug, Clone, Default)]
pub struct Hymnal {
    hymns: BTreeMap<u32, Song>,
    files: BTreeMap<u32, String>,
    /// Each hymn's title as search words, worked out once when loading
    /// rather than on every letter typed in the search box.
    title_words: BTreeMap<u32, Vec<String>>,
    /// Files in the folder that could not be loaded.
    pub problems: Vec<FileProblem>,
}

impl Hymnal {
    /// Loads every hymn file in `hymnal_dir`.
    pub fn load(hymnal_dir: &Path) -> Result<Hymnal, LibraryError> {
        let mut hymnal = Hymnal::default();
        if !hymnal_dir.is_dir() {
            return Ok(hymnal);
        }
        for path in text_files(hymnal_dir)? {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let parsed = fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|b| parse_song(&decode_text(&b), Some(&name)).map_err(|e| e.to_string()));
            match parsed {
                Ok(song) => match song.number {
                    Some(n) if !hymnal.hymns.contains_key(&n) => {
                        hymnal.files.insert(n, name);
                        hymnal.title_words.insert(n, normalize_words(&song.title));
                        hymnal.hymns.insert(n, song);
                    }
                    Some(n) => hymnal.problems.push(FileProblem {
                        file: name,
                        problem: format!("hymn number {n} is used by more than one file"),
                    }),
                    None => hymnal.problems.push(FileProblem {
                        file: name,
                        problem: "the file name does not start with a hymn number".into(),
                    }),
                },
                Err(problem) => hymnal.problems.push(FileProblem {
                    file: name,
                    problem,
                }),
            }
        }
        Ok(hymnal)
    }

    pub fn len(&self) -> usize {
        self.hymns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.hymns.is_empty()
    }

    pub fn get(&self, number: u32) -> Option<&Song> {
        self.hymns.get(&number)
    }

    /// The file name of hymn `number` in the hymnal folder.
    pub fn file_of(&self, number: u32) -> Option<&str> {
        self.files.get(&number).map(String::as_str)
    }

    fn summary(&self, number: u32) -> HymnSummary {
        HymnSummary {
            number,
            title: self.hymns[&number].title.clone(),
            file: self.files[&number].clone(),
        }
    }

    /// All hymns in number order.
    pub fn list(&self) -> Vec<HymnSummary> {
        self.hymns.keys().map(|&n| self.summary(n)).collect()
    }

    /// Finds hymns by number or by words in the title.
    ///
    /// - A number ("24", "024") puts that hymn first, then hymns whose
    ///   number starts with those digits.
    /// - Words ("star carol") find titles containing all of the words,
    ///   ignoring case and punctuation; titles starting with the first word
    ///   come first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<HymnSummary> {
        let query = query.trim();
        if query.is_empty() {
            return self.list().into_iter().take(limit).collect();
        }
        if query.chars().all(|c| c.is_ascii_digit()) {
            let wanted: u32 = query.parse().unwrap_or(u32::MAX);
            let digits = wanted.to_string();
            let mut found: Vec<u32> = Vec::new();
            if self.hymns.contains_key(&wanted) {
                found.push(wanted);
            }
            found.extend(
                self.hymns
                    .keys()
                    .copied()
                    .filter(|&n| n != wanted && n.to_string().starts_with(&digits)),
            );
            return found
                .into_iter()
                .take(limit)
                .map(|n| self.summary(n))
                .collect();
        }
        let words: Vec<String> = normalize_words(query);
        let mut found: Vec<(bool, u32)> = self
            .title_words
            .iter()
            .filter_map(|(&n, title_words)| {
                let all = words
                    .iter()
                    .all(|w| title_words.iter().any(|t| t.starts_with(w.as_str())));
                all.then(|| {
                    (
                        !title_words
                            .first()
                            .is_some_and(|t| t.starts_with(&words[0])),
                        n,
                    )
                })
            })
            .collect();
        found.sort();
        found
            .into_iter()
            .take(limit)
            .map(|(_, n)| self.summary(n))
            .collect()
    }
}

pub(crate) fn normalize_words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .map(|w| w.replace(['\'', '’'], "").to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hymns_file_is_found_from_its_number() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::write(
            dir.join("024 - Every Star.txt"),
            "Every Star\n\nVerse 1\nWords\n",
        )
        .unwrap();
        fs::write(dir.join("100 - Another.txt"), "Another\n\nVerse 1\nWords\n").unwrap();
        fs::write(dir.join("notes.txt"), "not a hymn").unwrap();
        assert_eq!(
            file_of_number(dir, 24).as_deref(),
            Hymnal::load(dir).unwrap().file_of(24)
        );
        assert_eq!(
            file_of_number(dir, 100).as_deref(),
            Some("100 - Another.txt")
        );
        assert_eq!(file_of_number(dir, 7), None);
        assert_eq!(file_of_number(&dir.join("missing"), 24), None);
    }

    const MADE_UP: &str = "Morning Light\nWords: Test Writer\n\nVerse 1\nThe morning light is on the hill\n\nRefrain\nSing, all you fields\n";

    #[test]
    fn a_hymn_is_added_edited_and_deleted() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("hymnal");

        // Added: a new number, named after its title.
        let file = save_hymn(&dir, 7, MADE_UP, true).unwrap();
        assert_eq!(file, "007 - Morning Light.txt");
        let hymnal = Hymnal::load(&dir).unwrap();
        assert_eq!(hymnal.get(7).unwrap().title, "Morning Light");
        assert_eq!(read_hymn_text(&dir, 7).unwrap(), MADE_UP);
        assert!(save_hymn(&dir, 7, MADE_UP, true)
            .unwrap_err()
            .contains("already in the hymnal"));
        assert!(save_hymn(&dir, 0, MADE_UP, true).is_err());
        assert!(save_hymn(&dir, 8, "Only a title\n", true).is_err());
        assert!(save_hymn(&dir, 9, MADE_UP, false)
            .unwrap_err()
            .contains("There is no hymn 9"));

        // Edited words: the file keeps its name.
        let words = MADE_UP.replace("on the hill", "on the hills");
        assert_eq!(save_hymn(&dir, 7, &words, false).unwrap(), file);
        assert!(read_hymn_text(&dir, 7).unwrap().contains("on the hills"));

        // Edited title: the file is renamed, the number stays.
        let retitled = words.replace("Morning Light", "Evening Light");
        let renamed = save_hymn(&dir, 7, &retitled, false).unwrap();
        assert_eq!(renamed, "007 - Evening Light.txt");
        assert!(!dir.join(&file).exists());
        let hymnal = Hymnal::load(&dir).unwrap();
        assert_eq!(hymnal.len(), 1);
        assert_eq!(hymnal.get(7).unwrap().title, "Evening Light");

        // Deleted.
        assert_eq!(delete_hymn(&dir, 7).unwrap(), renamed);
        assert!(Hymnal::load(&dir).unwrap().is_empty());
        assert!(delete_hymn(&dir, 7)
            .unwrap_err()
            .contains("There is no hymn 7"));
        assert!(read_hymn_text(&dir, 7).is_err());
    }

    #[test]
    fn a_renamed_hymn_keeps_its_numbers_digits() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        write(dir, "73 - Old Name.txt", "Old Name\n\nVerse 1\nWords\n");
        let renamed = save_hymn(dir, 73, "New Name\n\nVerse 1\nWords\n", false).unwrap();
        assert_eq!(renamed, "73 - New Name.txt");
        assert!(!dir.join("73 - Old Name.txt").exists());
    }

    #[test]
    fn importing_again_puts_back_edited_and_deleted_hymns() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("folder");
        let dir = tmp.path().join("hymnal");
        fs::create_dir_all(&source).unwrap();
        write(&source, "007 - Morning Light.txt", MADE_UP);
        write(&source, "008 - Second.txt", "Second\n\nVerse 1\nWords\n");
        import_folder(&source, &dir).unwrap();

        let retitled = MADE_UP.replace("Morning Light", "Changed in the app");
        save_hymn(&dir, 7, &retitled, false).unwrap();
        delete_hymn(&dir, 8).unwrap();
        save_hymn(&dir, 9, "Added Here\n\nVerse 1\nWords\n", true).unwrap();

        let report = import_folder(&source, &dir).unwrap();
        assert_eq!((report.added, report.updated), (1, 1));
        let hymnal = Hymnal::load(&dir).unwrap();
        assert_eq!(hymnal.get(7).unwrap().title, "Morning Light");
        assert_eq!(hymnal.file_of(7), Some("007 - Morning Light.txt"));
        assert!(hymnal.get(8).is_some(), "a deleted hymn comes back");
        assert!(hymnal.get(9).is_some(), "a hymn added in the app stays");
        assert_eq!(hymnal.len(), 3);
        // The folder itself is never changed by the app.
        assert!(!source.join("009 - Added Here.txt").exists());
    }

    // Made-up hymns written for these tests (no copyrighted text).
    fn write(dir: &Path, name: &str, text: &str) {
        fs::write(dir.join(name), text).unwrap();
    }

    fn hymn(title: &str) -> String {
        format!("{title}\n\nVerse 1\nFirst line of {title}\n\nVerse 2\nSecond verse\n")
    }

    #[test]
    fn imports_then_updates_then_leaves_unchanged() {
        let src = tempfile::tempdir().unwrap();
        let lib = tempfile::tempdir().unwrap();
        write(src.path(), "001 - Morning Song.txt", &hymn("Morning Song"));
        write(src.path(), "002 - Evening Song.txt", &hymn("Evening Song"));

        let r = import_folder(src.path(), lib.path()).unwrap();
        assert_eq!((r.added, r.updated, r.unchanged), (2, 0, 0));
        assert!(r.failed.is_empty());

        let r = import_folder(src.path(), lib.path()).unwrap();
        assert_eq!((r.added, r.updated, r.unchanged), (0, 0, 2));

        write(
            src.path(),
            "002 - Evening Song.txt",
            &hymn("Evening Song").replace("Second", "2nd"),
        );
        let r = import_folder(src.path(), lib.path()).unwrap();
        assert_eq!((r.added, r.updated, r.unchanged), (0, 1, 1));
    }

    #[test]
    fn renamed_file_replaces_old_hymn_with_same_number() {
        let src = tempfile::tempdir().unwrap();
        let lib = tempfile::tempdir().unwrap();
        write(src.path(), "005 - Old Name.txt", &hymn("Old Name"));
        import_folder(src.path(), lib.path()).unwrap();
        fs::remove_file(src.path().join("005 - Old Name.txt")).unwrap();
        write(src.path(), "005 - New Name.txt", &hymn("New Name"));
        let r = import_folder(src.path(), lib.path()).unwrap();
        assert_eq!(r.updated, 1);
        assert!(!lib.path().join("005 - Old Name.txt").exists());
        assert!(lib.path().join("005 - New Name.txt").exists());
    }

    #[test]
    fn bad_files_are_reported_not_imported() {
        let src = tempfile::tempdir().unwrap();
        let lib = tempfile::tempdir().unwrap();
        write(src.path(), "010 - Good.txt", &hymn("Good"));
        write(src.path(), "011 - Empty.txt", "");
        write(src.path(), "No Number.txt", &hymn("No Number"));
        write(src.path(), "10 - Duplicate.txt", &hymn("Duplicate"));
        write(src.path(), "notes.md", "not a hymn");
        write(src.path(), "._010 - Good.txt", "mac junk");
        let r = import_folder(src.path(), lib.path()).unwrap();
        assert_eq!(r.added, 1, "{r:?}");
        let failed: Vec<_> = r.failed.iter().map(|f| f.file.as_str()).collect();
        // Files are read in name order.
        assert_eq!(
            failed,
            ["011 - Empty.txt", "10 - Duplicate.txt", "No Number.txt"]
        );
    }

    #[test]
    fn windows_1252_file_is_stored_as_utf8() {
        let src = tempfile::tempdir().unwrap();
        let lib = tempfile::tempdir().unwrap();
        fs::write(
            src.path().join("020 - Caf\u{e9}.txt"),
            b"Caf\xe9\n\nVerse 1\nIt\x92s fine\n",
        )
        .unwrap();
        import_folder(src.path(), lib.path()).unwrap();
        let stored = fs::read_to_string(lib.path().join("020 - Café.txt")).unwrap();
        assert!(stored.contains("It’s fine"));
    }

    #[test]
    fn load_and_search() {
        let dir = tempfile::tempdir().unwrap();
        write(
            dir.path(),
            "024 - Every Star Shall Sing.txt",
            &hymn("Every Star Shall Sing"),
        );
        write(dir.path(), "240 - Morning Star.txt", &hymn("Morning Star"));
        write(dir.path(), "002 - Star of Hope.txt", &hymn("Star of Hope"));
        write(
            dir.path(),
            "100 - Quiet Evening.txt",
            &hymn("Quiet Evening"),
        );
        write(dir.path(), "bad.txt", "");
        let h = Hymnal::load(dir.path()).unwrap();
        assert_eq!(h.len(), 4);
        assert_eq!(h.problems.len(), 1);

        let nums = |q: &str| h.search(q, 10).iter().map(|s| s.number).collect::<Vec<_>>();
        assert_eq!(nums("24"), [24, 240]);
        assert_eq!(nums("024"), [24, 240]);
        assert_eq!(nums("100"), [100]);
        // Titles starting with the word come first.
        assert_eq!(nums("star"), [2, 24, 240]);
        assert_eq!(nums("STAR sing"), [24]);
        assert_eq!(nums("quiet even"), [100]);
        assert!(nums("nothing like this").is_empty());
        assert_eq!(h.get(24).unwrap().title, "Every Star Shall Sing");
        assert_eq!(h.list().len(), 4);
    }

    #[test]
    fn missing_hymnal_folder_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let h = Hymnal::load(&dir.path().join("nope")).unwrap();
        assert!(h.is_empty());
    }
}
