//! Pictures, videos and guest slide decks in the library's `media/` folder.
//!
//! A picture or video is one file in `media/` and shows as one slide that
//! fills the screen. A guest deck (a Keynote or PowerPoint talk the guest
//! exported as a PDF) is a folder in `media/` with one picture per page,
//! `page-001.png`, `page-002.png` and so on; it shows one slide per page.
//! The studio window turns the PDF into pictures (with pdf.js); this module
//! only lists, reads and writes the files.
//!
//! A YouTube link is a small `.youtube` file in `media/` holding the link
//! (JSON, see [`YoutubeLink`]); it shows as one slide with the video filling
//! the screen, and needs the internet during the service.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::library::{is_plain_file_name, safe_file_name, write_atomic, LibraryError};
use crate::output::OutputContent;
use crate::slides::{Presentation, Slide};

const PICTURE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];
/// MP4 (H.264) plays on both Mac and Windows; the others may not play on
/// one of them.
const VIDEO_EXTENSIONS: [&str; 4] = ["mp4", "m4v", "mov", "webm"];

/// Prefix of the hidden folder a deck is written into before it is
/// renamed into place, so a half-imported deck never shows in the list.
pub const IMPORT_PREFIX: &str = ".import-";

/// What kind of media a file or folder is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    Picture,
    Video,
    /// A folder of page pictures (a guest's slides).
    Deck,
    /// A `.youtube` file holding a YouTube link.
    Youtube,
}

/// The extension of a saved YouTube link.
pub const YOUTUBE_EXTENSION: &str = "youtube";

/// What a `.youtube` file in `media/` holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YoutubeLink {
    /// The link as pasted, such as `https://youtu.be/dQw4w9WgXcQ?t=30`.
    pub url: String,
}

impl YoutubeLink {
    /// The video and where to start, or None when the link isn't a YouTube video.
    pub fn video(&self) -> Option<(String, u32)> {
        crate::freeform::youtube_video(&self.url)
    }
}

/// Whether a file is a saved YouTube link.
pub fn is_youtube_file(path: &Path) -> bool {
    extension(path) == YOUTUBE_EXTENSION
}

/// Reads a saved YouTube link.
pub fn read_youtube(path: &Path) -> Result<YoutubeLink, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    let link: YoutubeLink = serde_json::from_str(&text)
        .map_err(|_| format!("{} is not a YouTube link file.", path.display()))?;
    if link.video().is_none() {
        return Err(format!(
            "{} does not hold a YouTube video link.",
            path.display()
        ));
    }
    Ok(link)
}

/// Saves a YouTube link in `media_dir` as `<name>.youtube` (made safe, with
/// a number added if that name is taken) and returns its path inside the
/// library, such as `media/Mission story.youtube`.
pub fn add_youtube(media_dir: &Path, name: &str, url: &str) -> Result<String, String> {
    let link = YoutubeLink {
        url: url.trim().to_string(),
    };
    if link.video().is_none() {
        return Err("That isn't a YouTube video link. Copy the link from the video's Share button and paste it here.".into());
    }
    fs::create_dir_all(media_dir).map_err(|e| e.to_string())?;
    let wanted = match name.trim() {
        "" => "YouTube video".to_string(),
        n => safe_file_name(n),
    };
    let file = std::iter::once(wanted.clone())
        .chain((2..).map(|n| format!("{wanted} {n}")))
        .map(|n| format!("{n}.{YOUTUBE_EXTENSION}"))
        .find(|n| !media_dir.join(n).exists())
        .expect("some number is free");
    let json = serde_json::to_string_pretty(&link).map_err(|e| e.to_string())?;
    write_atomic(&media_dir.join(&file), json.as_bytes()).map_err(|e| e.to_string())?;
    Ok(format!("media/{file}"))
}

/// A YouTube link as one slide: the video fills a black screen. The app
/// fills in the player page (see `player` on the YouTube layer) before it
/// is shown.
pub fn youtube_slides(name: &str, link: &YoutubeLink) -> Presentation {
    use crate::freeform::{FreeformPage, Layer, LayerContent, PageBackground};
    let (video_id, start) = link.video().unwrap_or_default();
    Presentation {
        title: name.to_string(),
        slides: vec![Slide {
            label: "YouTube video".to_string(),
            section: None,
            verse_number: None,
            content: OutputContent::Freeform {
                page: FreeformPage {
                    id: "youtube".to_string(),
                    background: PageBackground::default(),
                    layers: vec![Layer {
                        id: "video".to_string(),
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 1080,
                        opacity: 100,
                        content: LayerContent::Youtube {
                            url: link.url.clone(),
                            video_id,
                            start,
                            player: String::new(),
                        },
                    }],
                    base: None,
                },
                style: Default::default(),
            },
        }],
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Whether a file is a picture or a video, by its extension.
pub fn file_kind(path: &Path) -> Option<MediaKind> {
    let ext = extension(path);
    if PICTURE_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Picture)
    } else if VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Video)
    } else {
        None
    }
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with('.'))
}

/// One entry of the media list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaEntry {
    /// Path inside the library, e.g. `media/Baptism.mp4` or `media/Guest talk`.
    pub path: String,
    /// The file or folder name, without a picture or video extension.
    pub name: String,
    pub kind: MediaKind,
    /// For a deck, how many pages it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<usize>,
}

/// Sorts names the way people expect: `page-2` before `page-10`.
fn natural_key(name: &str) -> Vec<(String, u64)> {
    let mut key = Vec::new();
    let mut text = String::new();
    let mut digits = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else {
            if !digits.is_empty() {
                key.push((
                    std::mem::take(&mut text),
                    digits.parse().unwrap_or(u64::MAX),
                ));
                digits.clear();
            }
            text.push(c);
        }
    }
    key.push((text, digits.parse().unwrap_or(0)));
    key
}

/// The page pictures of a deck folder, in page order.
pub fn deck_pages(dir: &Path) -> Result<Vec<PathBuf>, LibraryError> {
    let read = fs::read_dir(dir).map_err(io(dir))?;
    let mut pages: Vec<PathBuf> = read
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && !is_hidden(p) && file_kind(p) == Some(MediaKind::Picture))
        .collect();
    pages.sort_by_cached_key(|p| natural_key(&p.file_name().unwrap_or_default().to_string_lossy()));
    Ok(pages)
}

/// Everything in the `media/` folder that can be shown, sorted by name.
/// `media_dir` is the library's `media/` folder; a missing folder is empty.
pub fn list_media(media_dir: &Path) -> Vec<MediaEntry> {
    let Ok(read) = fs::read_dir(media_dir) else {
        return Vec::new();
    };
    let mut entries: Vec<MediaEntry> = read
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| !is_hidden(p))
        .filter_map(|p| {
            let file_name = p.file_name()?.to_string_lossy().into_owned();
            if p.is_dir() {
                let pages = deck_pages(&p).ok()?.len();
                (pages > 0).then(|| MediaEntry {
                    path: format!("media/{file_name}"),
                    name: file_name,
                    kind: MediaKind::Deck,
                    pages: Some(pages),
                })
            } else {
                let kind = if is_youtube_file(&p) {
                    MediaKind::Youtube
                } else {
                    file_kind(&p)?
                };
                let name = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| file_name.clone());
                Some(MediaEntry {
                    path: format!("media/{file_name}"),
                    name,
                    kind,
                    pages: None,
                })
            }
        })
        .collect();
    entries.sort_by_cached_key(|e| natural_key(&e.name));
    entries
}

/// One picture or video, as a single slide. `full_path` is where the file
/// is on this computer; `name` is shown to the operator.
pub fn media_slides(name: &str, full_path: &str, kind: MediaKind) -> Presentation {
    let label = match kind {
        MediaKind::Video => "Video",
        _ => "Picture",
    };
    Presentation {
        title: name.to_string(),
        slides: vec![Slide {
            label: label.to_string(),
            section: None,
            verse_number: None,
            content: OutputContent::Media {
                path: full_path.to_string(),
                video: kind == MediaKind::Video,
                style: Default::default(),
            },
        }],
    }
}

/// A guest deck: one slide per page picture, in order.
pub fn deck_slides(name: &str, pages: &[String]) -> Presentation {
    Presentation {
        title: name.to_string(),
        slides: pages
            .iter()
            .enumerate()
            .map(|(i, page)| Slide {
                label: format!("Page {}", i + 1),
                section: None,
                verse_number: None,
                content: OutputContent::Media {
                    path: page.clone(),
                    video: false,
                    style: Default::default(),
                },
            })
            .collect(),
    }
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> LibraryError + '_ {
    move |source| LibraryError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Starts importing a deck: makes a new hidden folder in `media_dir` for
/// its pages and returns the folder's name.
pub fn start_deck(media_dir: &Path) -> Result<String, LibraryError> {
    fs::create_dir_all(media_dir).map_err(io(media_dir))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let name = format!("{IMPORT_PREFIX}{stamp:x}");
    let dir = media_dir.join(&name);
    fs::create_dir(&dir).map_err(io(&dir))?;
    Ok(name)
}

/// Checks that `folder` is the name of a deck import folder, so the
/// commands below can't be pointed anywhere else.
fn import_dir(media_dir: &Path, folder: &str) -> Result<PathBuf, String> {
    let ok = folder.starts_with(IMPORT_PREFIX)
        && folder.len() > IMPORT_PREFIX.len()
        && folder[IMPORT_PREFIX.len()..]
            .chars()
            .all(|c| c.is_ascii_hexdigit());
    if !ok {
        return Err("That is not a slide import folder.".into());
    }
    let dir = media_dir.join(folder);
    if !dir.is_dir() {
        return Err("The slide import was canceled.".into());
    }
    Ok(dir)
}

/// Writes page `number` (from 1) of a deck being imported. `png` is the
/// page as a PNG picture.
pub fn add_deck_page(
    media_dir: &Path,
    folder: &str,
    number: usize,
    png: &[u8],
) -> Result<(), String> {
    let dir = import_dir(media_dir, folder)?;
    if number == 0 || !png.starts_with(b"\x89PNG") {
        return Err("That page is not a PNG picture.".into());
    }
    write_atomic(&dir.join(format!("page-{number:03}.png")), png).map_err(|e| e.to_string())
}

/// Finishes importing a deck: renames the import folder to `name` (made
/// safe, with a number added if that name is taken) and returns its path
/// inside the library, e.g. `media/Guest talk`.
pub fn finish_deck(media_dir: &Path, folder: &str, name: &str) -> Result<String, String> {
    let dir = import_dir(media_dir, folder)?;
    if deck_pages(&dir).map_err(|e| e.to_string())?.is_empty() {
        return Err("The slides have no pages.".into());
    }
    let wanted = safe_file_name(name);
    let final_name = std::iter::once(wanted.clone())
        .chain((2..).map(|n| format!("{wanted} {n}")))
        .find(|n| !media_dir.join(n).exists())
        .expect("some number is free");
    let target = media_dir.join(&final_name);
    fs::rename(&dir, &target).map_err(|e| e.to_string())?;
    Ok(format!("media/{final_name}"))
}

/// Deletes a picture, video, YouTube link or guest slide deck from
/// `media_dir`. `path` is its library path as `list_media` gives it
/// (`media/Baptism.mp4`); only something the Media tab lists can be deleted,
/// so nothing outside `media/`, and no other file in it, can go this way.
pub fn delete_media(media_dir: &Path, path: &str) -> Result<(), String> {
    let entry = list_media(media_dir)
        .into_iter()
        .find(|e| e.path == path)
        .ok_or_else(|| format!("\"{path}\" is no longer in the library's media folder."))?;
    let name = entry
        .path
        .strip_prefix("media/")
        .filter(|n| is_plain_file_name(n))
        .ok_or_else(|| format!("\"{path}\" is not in the media folder."))?;
    let full = media_dir.join(name);
    let result = if entry.kind == MediaKind::Deck {
        fs::remove_dir_all(&full)
    } else {
        fs::remove_file(&full)
    };
    result.map_err(|e| format!("{}: {e}", full.display()))
}

/// Throws away a deck import that failed or was canceled.
pub fn cancel_deck(media_dir: &Path, folder: &str) -> Result<(), String> {
    let dir = import_dir(media_dir, folder)?;
    fs::remove_dir_all(&dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nnot really a picture";

    #[test]
    fn only_listed_media_can_be_deleted() {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        fs::create_dir_all(media.join("Guest talk")).unwrap();
        fs::write(media.join("Guest talk").join("page-001.png"), PNG).unwrap();
        fs::write(media.join("Baptism.mp4"), b"").unwrap();
        fs::write(media.join("notes.txt"), b"").unwrap();
        fs::write(tmp.path().join("library.json"), b"{}").unwrap();

        delete_media(&media, "media/Baptism.mp4").unwrap();
        assert!(!media.join("Baptism.mp4").exists());
        delete_media(&media, "media/Guest talk").unwrap();
        assert!(!media.join("Guest talk").exists());
        for bad in [
            "media/notes.txt",
            "media/../library.json",
            "library.json",
            "media/Baptism.mp4",
        ] {
            assert!(delete_media(&media, bad).is_err(), "{bad}");
        }
        // A drive-style name is refused even when the Media tab lists it
        // (such a name can be made on a Mac or Linux by hand).
        fs::write(media.join("C:Baptism.mp4"), b"").unwrap();
        assert!(delete_media(&media, "media/C:Baptism.mp4").is_err());
        assert!(media.join("C:Baptism.mp4").exists());
        assert!(media.join("notes.txt").exists());
        assert!(tmp.path().join("library.json").exists());
    }

    #[test]
    fn lists_pictures_videos_and_decks_by_name() {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        fs::create_dir_all(media.join("Guest talk")).unwrap();
        fs::create_dir_all(media.join("Empty folder")).unwrap();
        fs::create_dir_all(media.join(".import-1f")).unwrap();
        fs::write(media.join("Guest talk").join("page-001.png"), PNG).unwrap();
        fs::write(media.join("Guest talk").join("page-002.png"), PNG).unwrap();
        fs::write(media.join("Baptism.MP4"), b"").unwrap();
        fs::write(media.join("Mission story 2.jpg"), b"").unwrap();
        fs::write(media.join("Mission story 10.jpg"), b"").unwrap();
        fs::write(media.join("notes.txt"), b"").unwrap();
        fs::write(media.join(".DS_Store"), b"").unwrap();

        let list = list_media(&media);
        let names: Vec<_> = list.iter().map(|e| (e.name.as_str(), e.kind)).collect();
        assert_eq!(
            names,
            [
                ("Baptism", MediaKind::Video),
                ("Guest talk", MediaKind::Deck),
                ("Mission story 2", MediaKind::Picture),
                ("Mission story 10", MediaKind::Picture),
            ]
        );
        assert_eq!(list[1].path, "media/Guest talk");
        assert_eq!(list[1].pages, Some(2));
        assert_eq!(list[0].path, "media/Baptism.MP4");
        assert!(list_media(&tmp.path().join("missing")).is_empty());
    }

    #[test]
    fn youtube_links_are_saved_listed_and_shown() {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        assert!(add_youtube(&media, "Talk", "https://example.com/video").is_err());
        let path = add_youtube(
            &media,
            " Mission story ",
            "https://youtu.be/dQw4w9WgXcQ?t=30",
        )
        .unwrap();
        assert_eq!(path, "media/Mission story.youtube");
        assert_eq!(
            add_youtube(&media, "Mission story", "https://youtu.be/dQw4w9WgXcQ").unwrap(),
            "media/Mission story 2.youtube"
        );
        assert_eq!(
            add_youtube(&media, "", "https://youtu.be/dQw4w9WgXcQ").unwrap(),
            "media/YouTube video.youtube"
        );

        let list = list_media(&media);
        assert_eq!(list[0].name, "Mission story");
        assert_eq!(list[0].kind, MediaKind::Youtube);

        let link = read_youtube(&media.join("Mission story.youtube")).unwrap();
        let shown = youtube_slides("Mission story", &link);
        assert_eq!(shown.slides.len(), 1);
        let OutputContent::Freeform { page, .. } = &shown.slides[0].content else {
            panic!("a YouTube link shows as a freeform page");
        };
        let layer = &page.layers[0];
        assert_eq!(
            (layer.x, layer.y, layer.width, layer.height),
            (0, 0, 1920, 1080)
        );
        assert!(matches!(
            &layer.content,
            crate::freeform::LayerContent::Youtube { video_id, start: 30, .. } if video_id == "dQw4w9WgXcQ"
        ));

        fs::write(
            media.join("Bad.youtube"),
            b"{\"url\":\"https://example.com\"}",
        )
        .unwrap();
        assert!(read_youtube(&media.join("Bad.youtube")).is_err());
        // A .youtube file is not a picture or video to copy in.
        assert_eq!(file_kind(&media.join("Bad.youtube")), None);
    }

    #[test]
    fn deck_pages_are_in_page_order() {
        let tmp = tempfile::tempdir().unwrap();
        for n in [10, 2, 1] {
            fs::write(tmp.path().join(format!("page-{n}.png")), PNG).unwrap();
        }
        let pages: Vec<_> = deck_pages(tmp.path())
            .unwrap()
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(pages, ["page-1.png", "page-2.png", "page-10.png"]);
        let slides = deck_slides("Talk", &["/a/1.png".into(), "/a/2.png".into()]);
        assert_eq!(slides.slides[1].label, "Page 2");
    }

    #[test]
    fn imports_a_deck_through_a_hidden_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        fs::create_dir_all(media.join("Guest talk")).unwrap();
        let folder = start_deck(&media).unwrap();
        assert!(list_media(&media).is_empty(), "the import folder is hidden");
        add_deck_page(&media, &folder, 1, PNG).unwrap();
        add_deck_page(&media, &folder, 2, PNG).unwrap();
        assert!(add_deck_page(&media, &folder, 3, b"<svg>").is_err());
        let path = finish_deck(&media, &folder, "Guest talk").unwrap();
        assert_eq!(path, "media/Guest talk 2");
        assert_eq!(deck_pages(&media.join("Guest talk 2")).unwrap().len(), 2);
        assert!(!media.join(&folder).exists());

        // The commands only work on import folders.
        assert!(add_deck_page(&media, "../songs", 1, PNG).is_err());
        assert!(add_deck_page(&media, "Guest talk", 1, PNG).is_err());
        assert!(cancel_deck(&media, ".import-../..").is_err());

        let folder = start_deck(&media).unwrap();
        assert!(finish_deck(&media, &folder, "Nothing").is_err());
        cancel_deck(&media, &folder).unwrap();
        assert!(!media.join(&folder).exists());
    }

    #[test]
    fn a_picture_or_video_is_one_slide() {
        let p = media_slides("Baptism", "/lib/media/Baptism.mp4", MediaKind::Video);
        assert_eq!(p.slides.len(), 1);
        assert!(matches!(
            &p.slides[0].content,
            OutputContent::Media { video: true, path, .. } if path == "/lib/media/Baptism.mp4"
        ));
    }
}
