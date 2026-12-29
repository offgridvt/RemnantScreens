//! Added songs: songs that are not in the hymnal, such as special music,
//! kept in the library's `songs/` folder in the same text format as hymn
//! files (see `docs/FILE-FORMATS.md`). They have no hymn number; a song is
//! named by its file name, which stays the same when the song is edited, so
//! schedules keep pointing at it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::hymnal::{normalize_words, text_files, FileProblem};
use crate::library::{is_plain_file_name, safe_file_name, write_atomic, LibraryError};
use crate::schedule::unused_path;
use crate::song::{decode_text, parse_song, Song, SongError};

/// A short entry for lists and search results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSummary {
    /// The file name in `songs/`, e.g. "Special Music.txt".
    pub file: String,
    pub title: String,
}

/// The songs in a library's `songs/` folder.
#[derive(Debug, Clone, Default)]
pub struct Songbook {
    songs: BTreeMap<String, Song>,
    /// Files in the folder that could not be read.
    pub problems: Vec<FileProblem>,
}

/// Parses a song file's text as an added song: a number at the start of the
/// file name is not a hymn number here.
fn parse_added(text: &str) -> Result<Song, SongError> {
    let mut song = parse_song(text, None)?;
    song.number = None;
    Ok(song)
}

impl Songbook {
    /// Loads every `.txt` file in `songs_dir`.
    pub fn load(songs_dir: &Path) -> Result<Songbook, LibraryError> {
        let mut book = Songbook::default();
        if !songs_dir.is_dir() {
            return Ok(book);
        }
        for path in text_files(songs_dir)? {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let parsed = fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|b| parse_added(&decode_text(&b)).map_err(|e| e.to_string()));
            match parsed {
                Ok(song) => {
                    book.songs.insert(name, song);
                }
                Err(problem) => book.problems.push(FileProblem {
                    file: name,
                    problem,
                }),
            }
        }
        Ok(book)
    }

    /// Reads one file of `songs_dir` again, after it was saved, instead of
    /// the whole folder.
    pub fn reload_file(&mut self, songs_dir: &Path, name: &str) {
        self.songs.remove(name);
        self.problems.retain(|p| p.file != name);
        let parsed = fs::read(songs_dir.join(name))
            .map_err(|e| e.to_string())
            .and_then(|b| parse_added(&decode_text(&b)).map_err(|e| e.to_string()));
        match parsed {
            Ok(song) => {
                self.songs.insert(name.to_string(), song);
            }
            Err(problem) => self.problems.push(FileProblem {
                file: name.to_string(),
                problem,
            }),
        }
    }

    pub fn len(&self) -> usize {
        self.songs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.songs.is_empty()
    }

    pub fn get(&self, file: &str) -> Option<&Song> {
        self.songs.get(file)
    }

    fn summary(file: &str, song: &Song) -> SongSummary {
        SongSummary {
            file: file.to_string(),
            title: song.title.clone(),
        }
    }

    /// All songs by title.
    pub fn list(&self) -> Vec<SongSummary> {
        let mut all: Vec<SongSummary> = self
            .songs
            .iter()
            .map(|(f, s)| Self::summary(f, s))
            .collect();
        all.sort_by(|a, b| {
            a.title
                .to_lowercase()
                .cmp(&b.title.to_lowercase())
                .then(a.file.cmp(&b.file))
        });
        all
    }

    /// Finds songs whose title, or first line of words, has all the words
    /// of `query` (ignoring case and punctuation). Titles that start with
    /// the first word come first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SongSummary> {
        let words = normalize_words(query);
        if words.is_empty() {
            return self.list().into_iter().take(limit).collect();
        }
        let mut found: Vec<(bool, SongSummary)> = self
            .songs
            .iter()
            .filter_map(|(file, song)| {
                let title = normalize_words(&song.title);
                let mut searchable = title.clone();
                if let Some(first) = song.sections.first().and_then(|s| s.lines.first()) {
                    searchable.extend(normalize_words(first));
                }
                let all = words
                    .iter()
                    .all(|w| searchable.iter().any(|t| t.starts_with(w.as_str())));
                all.then(|| {
                    let starts = title.first().is_some_and(|t| t.starts_with(&words[0]));
                    (!starts, Self::summary(file, song))
                })
            })
            .collect();
        found.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.title.to_lowercase().cmp(&b.1.title.to_lowercase()))
        });
        found.into_iter().take(limit).map(|(_, s)| s).collect()
    }
}

/// Saves the text of a song typed in the app. With `file`, that file is
/// replaced (its name stays the same even if the title changed); without,
/// a new file is named after the title. Returns the file name.
pub fn save_song(songs_dir: &Path, file: Option<&str>, text: &str) -> Result<String, String> {
    let song = parse_song(text, None).map_err(|e| e.to_string())?;
    if song.sections.is_empty() {
        return Err(
            "The song has no words yet. Add a heading such as \"Verse 1\" and the words under it."
                .into(),
        );
    }
    let name = match file {
        Some(f) => {
            if !is_plain_file_name(f) || !f.to_lowercase().ends_with(".txt") {
                return Err("That is not a song file name.".into());
            }
            f.to_string()
        }
        None => {
            fs::create_dir_all(songs_dir).map_err(|e| e.to_string())?;
            let path = unused_path(songs_dir, &format!("{}.txt", safe_file_name(&song.title)));
            path.file_name().unwrap().to_string_lossy().into_owned()
        }
    };
    let mut body = text.replace("\r\n", "\n");
    if !body.ends_with('\n') {
        body.push('\n');
    }
    write_atomic(&songs_dir.join(&name), body.as_bytes()).map_err(|e| e.to_string())?;
    Ok(name)
}

/// The text of a song file, for editing.
pub fn read_song_text(songs_dir: &Path, file: &str) -> Result<String, String> {
    if !is_plain_file_name(file) {
        return Err("That is not a song file name.".into());
    }
    let bytes = fs::read(songs_dir.join(file)).map_err(|e| e.to_string())?;
    Ok(decode_text(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_song_is_read_again_on_its_own() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let first = save_song(dir, None, "Morning Song\n\nVerse 1\nOne\n").unwrap();
        save_song(dir, None, "Evening Song\n\nVerse 1\nTwo\n").unwrap();
        let mut book = Songbook::load(dir).unwrap();
        save_song(dir, Some(&first), "Morning Hymn\n\nVerse 1\nChanged\n").unwrap();
        book.reload_file(dir, &first);
        assert_eq!(book.get(&first).unwrap().title, "Morning Hymn");
        assert_eq!(book.len(), 2);
        let fresh = Songbook::load(dir).unwrap();
        assert_eq!(book.list(), fresh.list());
    }

    // Made-up songs written for these tests (no copyrighted text).
    const SPECIAL: &str = "Light Upon the Water\nWords: A. Writer\nCCLI: 123\n\nVerse 1\nLight upon the water,\nMorning on the shore.\n\nChorus\nSing it out once more.\n";

    #[test]
    fn songs_are_named_by_file_and_have_no_hymn_number() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("12 - Light Upon the Water.txt"), SPECIAL).unwrap();
        fs::write(tmp.path().join("Broken.txt"), "").unwrap();
        let book = Songbook::load(tmp.path()).unwrap();
        assert_eq!(book.len(), 1);
        let song = book.get("12 - Light Upon the Water.txt").unwrap();
        assert_eq!(song.number, None);
        assert_eq!(song.credits.ccli_song_number.as_deref(), Some("123"));
        assert_eq!(book.problems.len(), 1);
        assert_eq!(book.problems[0].file, "Broken.txt");
    }

    #[test]
    fn search_finds_title_and_first_line_words() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a.txt"), SPECIAL).unwrap();
        fs::write(
            tmp.path().join("b.txt"),
            "Evening Water Song\n\nVerse 1\nQuiet now the evening.\n",
        )
        .unwrap();
        let book = Songbook::load(tmp.path()).unwrap();
        let titles =
            |q: &str| -> Vec<String> { book.search(q, 10).into_iter().map(|s| s.title).collect() };
        assert_eq!(
            titles("water"),
            ["Evening Water Song", "Light Upon the Water"]
        );
        assert_eq!(titles("light wat"), ["Light Upon the Water"]);
        assert_eq!(titles("quiet"), ["Evening Water Song"]);
        assert_eq!(titles("").len(), 2);
        assert!(titles("nothing").is_empty());
    }

    #[test]
    fn saving_a_typed_song() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("songs");
        let name = save_song(&dir, None, SPECIAL).unwrap();
        assert_eq!(name, "Light Upon the Water.txt");
        // A second song with the same title gets its own file.
        assert_eq!(
            save_song(&dir, None, SPECIAL).unwrap(),
            "Light Upon the Water 2.txt"
        );
        // Editing keeps the file name even when the title changes.
        let edited = SPECIAL.replace("Light Upon the Water\n", "Light on the Water\n");
        assert_eq!(save_song(&dir, Some(&name), &edited).unwrap(), name);
        let book = Songbook::load(&dir).unwrap();
        assert_eq!(book.get(&name).unwrap().title, "Light on the Water");
        assert_eq!(read_song_text(&dir, &name).unwrap(), edited);

        assert!(save_song(&dir, None, "Only a title\n").is_err());
        assert!(save_song(&dir, Some("../x.txt"), SPECIAL).is_err());
        assert!(save_song(&dir, Some("C:x.txt"), SPECIAL).is_err());
        assert!(read_song_text(&dir, "../library.json").is_err());
        assert!(read_song_text(&dir, "C:x.txt").is_err());
    }
}
