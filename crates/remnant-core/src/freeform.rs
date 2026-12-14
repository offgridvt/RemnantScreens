//! Freeform slides: people make their own slides with their own layout
//! and layers.
//!
//! A freeform set is a file in the library's `freeform/` folder with one or
//! more pages. Each page has a background (a color, a picture or a video)
//! and layers drawn in order, first at the back: text boxes, pictures,
//! shapes and YouTube videos. Every layer has a place and size on the
//! 1920 × 1080 stage and can be see-through. A set goes in the schedule
//! like a hymn, and each page is one slide.
//!
//! The file name is the set's handle: a schedule refers to the set by it, so
//! renaming a set changes only its title, never its file.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::library::{safe_file_name, write_atomic, LibraryError};
use crate::look::{safe_color, Align, FontChoice, Vertical, MAX_TEXT_SIZE, MIN_CHOSEN_SIZE};
use crate::output::{OutputContent, SlideStyle};
use crate::schedule::{new_id, unused_path};
use crate::slides::{Presentation, Slide};

/// The value of `format` in a freeform file.
pub const FORMAT: &str = "remnantscreens-freeform";
/// The newest version of the format this app writes.
pub const FORMAT_VERSION: u32 = 1;
/// The file extension of a freeform set.
pub const EXTENSION: &str = "rsfree";
/// The library folder freeform sets live in.
pub const FOLDER: &str = "freeform";

/// A set of freeform pages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeformSet {
    #[serde(default = "format_name")]
    pub format: String,
    #[serde(default = "format_version")]
    pub format_version: u32,
    pub title: String,
    #[serde(default)]
    pub pages: Vec<FreeformPage>,
}

fn format_name() -> String {
    FORMAT.to_string()
}

fn format_version() -> u32 {
    FORMAT_VERSION
}

/// One page: one slide on the screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeformPage {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub background: PageBackground,
    /// Drawn in order: the first layer is at the back.
    #[serde(default)]
    pub layers: Vec<Layer>,
}

/// What fills the page behind the layers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PageBackground {
    /// One color, `#rrggbb`.
    Color { color: String },
    /// A picture or video in the library (a video plays muted and loops).
    File { path: String },
    /// The background chosen in Settings for this kind of slide (offered
    /// for announcements). See [`FreeformSet::use_background`]; anywhere
    /// else it is black.
    Usual,
}

impl Default for PageBackground {
    fn default() -> Self {
        PageBackground::Color {
            color: "#000000".to_string(),
        }
    }
}

/// One layer: a box on the stage with something in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    #[serde(default)]
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// 0 (invisible) to 100 (solid).
    #[serde(default = "solid")]
    pub opacity: u8,
    #[serde(flatten)]
    pub content: LayerContent,
}

fn solid() -> u8 {
    100
}

/// What a layer holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LayerContent {
    /// A text box. The size is the operator's own: the words are not
    /// fitted, so a box too small cuts them off (the studio shows that).
    #[serde(rename_all = "camelCase")]
    Text {
        text: String,
        #[serde(default)]
        font: FontChoice,
        #[serde(default = "white")]
        color: String,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        italic: bool,
        #[serde(default)]
        align: Align,
        #[serde(default)]
        vertical: Vertical,
        #[serde(default)]
        shadow: bool,
        /// In px on the stage. Under 40 px (30 pt) the studio warns.
        size: u32,
    },
    /// A picture in the library, shown whole inside its box.
    Picture { path: String },
    /// A shape filled with one color.
    #[serde(rename_all = "camelCase")]
    Shape {
        shape: ShapeKind,
        #[serde(default = "white")]
        color: String,
    },
    /// A YouTube video, from a link the operator pasted. It needs the
    /// internet during the service, and YouTube may show its own controls
    /// or adverts.
    #[serde(rename_all = "camelCase")]
    Youtube {
        url: String,
        /// Filled in for the screen from `url`; not saved.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        video_id: String,
        /// Where to start, in seconds; filled in for the screen from `url`.
        #[serde(default, skip_serializing_if = "is_zero")]
        start: u32,
        /// The app's own player page for this video on this computer
        /// (`http://127.0.0.1:<port>/youtube?…`), filled in by the app for
        /// the screen; not saved. See [`player_page`].
        #[serde(default, skip_serializing_if = "String::is_empty")]
        player: String,
    },
}

fn white() -> String {
    "#ffffff".to_string()
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// The shapes a shape layer can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShapeKind {
    Rectangle,
    Rounded,
    Ellipse,
    /// A line: a thin box (the studio starts it 1200 × 12).
    Line,
}

/// A freeform set in the list, without its pages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeformSummary {
    pub file: String,
    pub title: String,
    pub pages: usize,
}

/// What can go wrong with freeform files, in words for the operator.
#[derive(Debug, thiserror::Error)]
pub enum FreeformError {
    #[error("Give the slides a name.")]
    NoName,
    #[error("{0} is not a freeform slides file.")]
    NotAFreeformFile(String),
    #[error("The freeform slides {0} are not in the library.")]
    Missing(String),
    #[error("The freeform slides {file} could not be read: {message}")]
    Unreadable { file: String, message: String },
    #[error("{file} was made by a newer version of RemnantScreens. Update the app to open it.")]
    TooNew { file: String },
    #[error("The freeform slides {file} could not be changed: {source}")]
    Io {
        file: String,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Library(#[from] LibraryError),
}

impl FreeformSet {
    /// A new set with one black page.
    pub fn new(title: &str) -> FreeformSet {
        FreeformSet {
            format: FORMAT.to_string(),
            format_version: FORMAT_VERSION,
            title: title.to_string(),
            pages: vec![FreeformPage::blank()],
        }
    }

    /// Reads a set. Missing ids are filled in, and repeated ones replaced.
    pub fn load(path: &Path) -> Result<FreeformSet, FreeformError> {
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                FreeformError::Missing(file.clone())
            } else {
                FreeformError::Io {
                    file: file.clone(),
                    source: e,
                }
            }
        })?;
        let mut set: FreeformSet =
            serde_json::from_str(&text).map_err(|e| FreeformError::Unreadable {
                file: file.clone(),
                message: e.to_string(),
            })?;
        if set.format_version > FORMAT_VERSION {
            return Err(FreeformError::TooNew { file });
        }
        set.fill_ids();
        Ok(set)
    }

    /// Writes the set atomically, without the values filled in for the
    /// screen.
    pub fn save(&self, path: &Path) -> Result<(), FreeformError> {
        let mut clean = self.clone();
        clean.format = FORMAT.to_string();
        clean.format_version = FORMAT_VERSION;
        clean.fill_ids();
        for page in &mut clean.pages {
            for layer in &mut page.layers {
                if let LayerContent::Youtube {
                    video_id,
                    start,
                    player,
                    ..
                } = &mut layer.content
                {
                    video_id.clear();
                    *start = 0;
                    player.clear();
                }
            }
        }
        let json = serde_json::to_string_pretty(&clean).expect("a set always serializes");
        write_atomic(path, format!("{json}\n").as_bytes())?;
        Ok(())
    }

    pub(crate) fn fill_ids(&mut self) {
        let mut seen = std::collections::HashSet::new();
        for page in &mut self.pages {
            if page.id.is_empty() || !seen.insert(page.id.clone()) {
                page.id = new_id();
                seen.insert(page.id.clone());
            }
            for layer in &mut page.layers {
                if layer.id.is_empty() || !seen.insert(layer.id.clone()) {
                    layer.id = new_id();
                    seen.insert(layer.id.clone());
                }
            }
        }
    }

    /// Every library file the set uses (pictures and backgrounds), for the
    /// sync checks.
    pub fn files(&self) -> Vec<String> {
        let mut out = Vec::new();
        for page in &self.pages {
            if let PageBackground::File { path } = &page.background {
                out.push(path.clone());
            }
            for layer in &page.layers {
                match &layer.content {
                    LayerContent::Picture { path } => out.push(path.clone()),
                    LayerContent::Text {
                        font: FontChoice::File { path },
                        ..
                    } => out.push(path.clone()),
                    _ => {}
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

impl FreeformSet {
    /// Gives every page that uses the usual background `usual` (a picture
    /// or video in the library), or black when there is none.
    pub fn use_background(&mut self, usual: Option<&str>) {
        for page in &mut self.pages {
            if page.background == PageBackground::Usual {
                page.background = match usual {
                    Some(path) => PageBackground::File {
                        path: path.to_string(),
                    },
                    None => PageBackground::default(),
                };
            }
        }
    }
}

/// Marks `text` so it shows as written in a rich text box: stars,
/// underscores and backslashes get a backslash, and a line that starts with
/// a bullet gets one too (see `src/shared/rich.ts`).
pub fn plain_to_rich(text: &str) -> String {
    text.lines()
        .map(|line| {
            let escaped = escape_rich(line);
            if escaped.starts_with("• ") {
                format!("\\{escaped}")
            } else {
                escaped
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A backslash before every mark character, so the words show as written.
fn escape_rich(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('*', "\\*")
        .replace('_', "\\_")
}

/// One piece of a line of rich text, with its own bold, italic and
/// underline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

/// Writes lines of runs as rich text, each line `(bullet, runs)`: the same
/// marks as `writeRich` in `src/shared/rich.ts`.
pub fn write_rich(lines: &[(bool, Vec<RichRun>)]) -> String {
    lines
        .iter()
        .map(|(bullet, runs)| {
            let mut out = if *bullet {
                "• ".to_string()
            } else {
                String::new()
            };
            let (mut bold, mut italic, mut underline) = (false, false, false);
            let mut first = true;
            for run in runs.iter().filter(|r| !r.text.is_empty()) {
                if run.bold != bold {
                    out.push_str("**");
                    bold = run.bold;
                }
                if run.italic != italic {
                    out.push('*');
                    italic = run.italic;
                }
                if run.underline != underline {
                    out.push_str("__");
                    underline = run.underline;
                }
                let mut text = escape_rich(&run.text);
                if first && !bullet && text.starts_with("• ") {
                    text.insert(0, '\\');
                }
                first = false;
                out.push_str(&text);
            }
            if bold {
                out.push_str("**");
            }
            if italic {
                out.push('*');
            }
            if underline {
                out.push_str("__");
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words of rich text without its marks (see [`plain_to_rich`]).
pub fn rich_to_plain(text: &str) -> String {
    text.lines()
        .map(|line| {
            let mut out = String::new();
            let mut chars = line.chars();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => {
                        if let Some(next) = chars.next() {
                            out.push(next);
                        } else {
                            out.push(c);
                        }
                    }
                    '*' => {}
                    '_' if chars.clone().next() == Some('_') => {
                        chars.next();
                    }
                    _ => out.push(c),
                }
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl FreeformPage {
    /// An empty black page.
    pub fn blank() -> FreeformPage {
        FreeformPage {
            id: new_id(),
            background: PageBackground::default(),
            layers: Vec::new(),
        }
    }

    /// The page for the screen: every box kept on the stage, colors and
    /// sizes checked, library paths turned into full paths with `resolve`
    /// (a file that can't be found is left out), and YouTube links turned
    /// into video ids (a link that isn't YouTube is left out).
    pub fn for_screen(&self, resolve: &dyn Fn(&str) -> Option<String>) -> FreeformPage {
        let background = match &self.background {
            PageBackground::Color { color } => PageBackground::Color {
                color: safe_color_or(color, "#000000"),
            },
            PageBackground::File { path } => match resolve(path) {
                Some(full) => PageBackground::File { path: full },
                None => PageBackground::default(),
            },
            PageBackground::Usual => PageBackground::default(),
        };
        let layers = self
            .layers
            .iter()
            .filter_map(|layer| {
                let content = match &layer.content {
                    LayerContent::Text {
                        text,
                        font,
                        color,
                        bold,
                        italic,
                        align,
                        vertical,
                        shadow,
                        size,
                    } => LayerContent::Text {
                        text: text.clone(),
                        font: match font {
                            FontChoice::File { path } => match resolve(path) {
                                Some(full) => FontChoice::File { path: full },
                                None => FontChoice::Standard,
                            },
                            other => other.clone(),
                        },
                        color: safe_color(color),
                        bold: *bold,
                        italic: *italic,
                        align: *align,
                        vertical: *vertical,
                        shadow: *shadow,
                        size: (*size).clamp(MIN_CHOSEN_SIZE, MAX_TEXT_SIZE),
                    },
                    LayerContent::Picture { path } => LayerContent::Picture {
                        path: resolve(path)?,
                    },
                    LayerContent::Shape { shape, color } => LayerContent::Shape {
                        shape: *shape,
                        color: safe_color(color),
                    },
                    LayerContent::Youtube { url, .. } => {
                        let (video_id, start) = youtube_video(url)?;
                        LayerContent::Youtube {
                            url: url.clone(),
                            video_id,
                            start,
                            player: String::new(),
                        }
                    }
                };
                Some(Layer {
                    content,
                    opacity: layer.opacity.min(100),
                    ..layer.on_stage()
                })
            })
            .collect();
        FreeformPage {
            id: self.id.clone(),
            background,
            layers,
        }
    }
}

/// The largest a layer's box may be: four screens each way, so that a
/// picture can be made bigger than the screen and placed so only part of
/// it shows.
pub const MAX_LAYER_WIDTH: u32 = 1920 * 4;
pub const MAX_LAYER_HEIGHT: u32 = 1080 * 4;

impl Layer {
    /// The same layer with at least 8 px of its box on the stage, and the
    /// box between 8 px and four screens each way.
    pub fn on_stage(&self) -> Layer {
        let width = self.width.clamp(8, MAX_LAYER_WIDTH);
        let height = self.height.clamp(8, MAX_LAYER_HEIGHT);
        Layer {
            x: self.x.clamp(-(width as i32) + 8, 1920 - 8),
            y: self.y.clamp(-(height as i32) + 8, 1080 - 8),
            width,
            height,
            ..self.clone()
        }
    }
}

fn safe_color_or(color: &str, fallback: &str) -> String {
    let c = color.trim();
    if c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|ch| ch.is_ascii_hexdigit()) {
        c.to_ascii_lowercase()
    } else {
        fallback.to_string()
    }
}

/// The path of the app's YouTube player page for a video, such as
/// `/youtube?v=dQw4w9WgXcQ&start=30`. The app serves it on the loopback
/// address so that YouTube sees a normal web page with a `Referer`; a page
/// from the app's own `tauri://` address sends none, and YouTube then
/// refuses to play (Error 153).
pub fn player_path(video_id: &str, start: u32) -> String {
    if start > 0 {
        format!("/youtube?v={video_id}&start={start}")
    } else {
        format!("/youtube?v={video_id}")
    }
}

/// The video id and start time asked for by a request for the player page
/// (the path and query of an HTTP request line). `None` for any other path
/// or a video id that isn't one.
pub fn parse_player_path(target: &str) -> Option<(String, u32)> {
    let query = target.strip_prefix("/youtube?")?;
    let mut id = None;
    let mut start = 0;
    for pair in query.split('&') {
        match pair.split_once('=') {
            Some(("v", v)) => id = Some(v.to_string()),
            Some(("start", v)) => start = v.parse().ok()?,
            _ => {}
        }
    }
    let id = id.filter(|id| is_video_id(id))?;
    Some((id, start))
}

fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The player page: YouTube's privacy-enhanced embed filling the window,
/// playing at once, with a referrer policy that sends this page's origin.
/// `origin` is where the page is served, such as `http://127.0.0.1:52100`.
/// The id must already be checked ([`parse_player_path`] does).
pub fn player_page(video_id: &str, start: u32, origin: &str) -> String {
    let mut src = format!(
        "https://www.youtube-nocookie.com/embed/{video_id}?autoplay=1&rel=0&playsinline=1&modestbranding=1&origin={}",
        origin.replace(':', "%3A").replace('/', "%2F")
    );
    if start > 0 {
        src.push_str(&format!("&start={start}"));
    }
    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\">\
<meta name=\"referrer\" content=\"strict-origin-when-cross-origin\">\
<title>YouTube video</title>\
<style>html,body{{margin:0;height:100%;background:#000;overflow:hidden}}iframe{{display:block;border:0;width:100%;height:100%}}</style>\
</head><body><iframe src=\"{src}\" allow=\"autoplay; encrypted-media; picture-in-picture; fullscreen\" \
referrerpolicy=\"strict-origin-when-cross-origin\" title=\"YouTube video\"></iframe></body></html>\n"
    )
}

/// The video id and start time (seconds) in a YouTube link, such as
/// `https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42`,
/// `https://youtu.be/dQw4w9WgXcQ?t=1m5s`, `/embed/…`, `/shorts/…` or
/// `/live/…`. `None` for anything that isn't a YouTube video link.
pub fn youtube_video(url: &str) -> Option<(String, u32)> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let (host, path_and_query) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let host = host.strip_prefix("m.").unwrap_or(host);
    let (path, query) = path_and_query
        .split_once('?')
        .unwrap_or((path_and_query, ""));
    let query = query.split('#').next().unwrap_or("");
    let param = |name: &str| {
        query.split('&').find_map(|pair| {
            let (k, v) = pair.split_once('=')?;
            (k == name).then(|| v.to_string())
        })
    };
    let id = match host {
        "youtu.be" => path.split('/').next().map(str::to_string),
        "youtube.com" | "youtube-nocookie.com" | "music.youtube.com" => {
            let mut parts = path.split('/');
            match parts.next() {
                Some("watch") => param("v"),
                Some("embed") | Some("shorts") | Some("live") | Some("v") => {
                    parts.next().map(str::to_string)
                }
                _ => None,
            }
        }
        _ => None,
    }?;
    if !is_video_id(&id) {
        return None;
    }
    let start = param("t")
        .or_else(|| param("start"))
        .map(|t| parse_time(&t))
        .unwrap_or(0);
    Some((id, start))
}

/// "90", "90s", "1m30s" or "1h2m3s" as seconds; anything else is 0.
fn parse_time(t: &str) -> u32 {
    if let Ok(n) = t.parse::<u32>() {
        return n;
    }
    let mut total = 0u32;
    let mut number = String::new();
    for c in t.chars() {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        let n: u32 = number.parse().unwrap_or(0);
        number.clear();
        total += match c {
            'h' => n * 3600,
            'm' => n * 60,
            's' => n,
            _ => return 0,
        };
    }
    total
}

/// One slide per page.
pub fn freeform_slides(
    set: &FreeformSet,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    Presentation {
        title: set.title.clone(),
        slides: set
            .pages
            .iter()
            .enumerate()
            .map(|(i, page)| Slide {
                label: format!("Page {}", i + 1),
                section: None,
                verse_number: None,
                content: OutputContent::Freeform {
                    page: page.for_screen(resolve),
                    style: SlideStyle::default(),
                },
            })
            .collect(),
    }
}

/// The sets in `dir`, by title.
pub fn list(dir: &Path) -> Vec<FreeformSummary> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<FreeformSummary> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let file = path.file_name()?.to_string_lossy().into_owned();
            if file.starts_with('.') || !file.ends_with(&format!(".{EXTENSION}")) {
                return None;
            }
            let set = FreeformSet::load(&path).ok()?;
            Some(FreeformSummary {
                file,
                title: set.title,
                pages: set.pages.len(),
            })
        })
        .collect();
    out.sort_by_cached_key(|s| s.title.to_lowercase());
    out
}

/// The path of set `file` in `dir`, refusing names that try to leave the
/// folder or aren't freeform files.
pub fn set_path(dir: &Path, file: &str) -> Result<PathBuf, FreeformError> {
    let bad = file.contains('/')
        || file.contains('\\')
        || file.starts_with('.')
        || !file.ends_with(&format!(".{EXTENSION}"));
    if bad {
        return Err(FreeformError::NotAFreeformFile(file.to_string()));
    }
    Ok(dir.join(file))
}

fn clean_title(title: &str) -> Result<&str, FreeformError> {
    let title = title.trim();
    if title.is_empty() {
        Err(FreeformError::NoName)
    } else {
        Ok(title)
    }
}

fn io_err(file: &str) -> impl Fn(std::io::Error) -> FreeformError + '_ {
    move |source| FreeformError::Io {
        file: file.to_string(),
        source,
    }
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn write_new(dir: &Path, set: &FreeformSet) -> Result<FreeformSummary, FreeformError> {
    fs::create_dir_all(dir).map_err(io_err(FOLDER))?;
    let path = unused_path(dir, &format!("{}.{EXTENSION}", safe_file_name(&set.title)));
    set.save(&path)?;
    Ok(FreeformSummary {
        file: file_name_of(&path),
        title: set.title.clone(),
        pages: set.pages.len(),
    })
}

/// Saves `set` as a new set in `dir`.
pub fn add(dir: &Path, set: &FreeformSet) -> Result<FreeformSummary, FreeformError> {
    clean_title(&set.title)?;
    write_new(dir, set)
}

/// Makes a new set called `title` with one black page.
pub fn create(dir: &Path, title: &str) -> Result<FreeformSummary, FreeformError> {
    write_new(dir, &FreeformSet::new(clean_title(title)?))
}

/// Copies set `file` to a new set called `title`, with new ids.
pub fn duplicate(dir: &Path, file: &str, title: &str) -> Result<FreeformSummary, FreeformError> {
    let title = clean_title(title)?;
    let mut set = FreeformSet::load(&set_path(dir, file)?)?;
    set.title = title.to_string();
    for page in &mut set.pages {
        page.id.clear();
        for layer in &mut page.layers {
            layer.id.clear();
        }
    }
    set.fill_ids();
    write_new(dir, &set)
}

/// Renames set `file`. Only the title changes: the file keeps its name, so
/// schedules that use the set still find it.
pub fn rename(dir: &Path, file: &str, title: &str) -> Result<FreeformSummary, FreeformError> {
    let title = clean_title(title)?;
    let path = set_path(dir, file)?;
    let mut set = FreeformSet::load(&path)?;
    set.title = title.to_string();
    set.save(&path)?;
    Ok(FreeformSummary {
        file: file.to_string(),
        title: set.title,
        pages: set.pages.len(),
    })
}

/// Deletes set `file`. Pictures it used stay in the library.
pub fn delete(dir: &Path, file: &str) -> Result<(), FreeformError> {
    let path = set_path(dir, file)?;
    if !path.exists() {
        return Err(FreeformError::Missing(file.to_string()));
    }
    fs::remove_file(&path).map_err(io_err(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_layer(size: u32) -> Layer {
        Layer {
            id: String::new(),
            x: 100,
            y: 100,
            width: 800,
            height: 200,
            opacity: 100,
            content: LayerContent::Text {
                text: "Welcome".into(),
                font: FontChoice::Standard,
                color: "#FFCC00".into(),
                bold: true,
                italic: false,
                align: Align::Left,
                vertical: Vertical::Top,
                shadow: false,
                size,
            },
        }
    }

    fn sample() -> FreeformSet {
        let mut set = FreeformSet::new("Baptism");
        set.pages[0].background = PageBackground::File {
            path: "backgrounds/lake.jpg".into(),
        };
        set.pages[0].layers = vec![
            Layer {
                id: String::new(),
                x: 0,
                y: 800,
                width: 1920,
                height: 280,
                opacity: 60,
                content: LayerContent::Shape {
                    shape: ShapeKind::Rectangle,
                    color: "#000000".into(),
                },
            },
            text_layer(80),
            Layer {
                id: String::new(),
                x: 1500,
                y: 60,
                width: 300,
                height: 300,
                opacity: 100,
                content: LayerContent::Picture {
                    path: "freeform/pictures/dove.png".into(),
                },
            },
        ];
        set.pages.push(FreeformPage {
            id: String::new(),
            background: PageBackground::default(),
            layers: vec![Layer {
                id: String::new(),
                x: 160,
                y: 90,
                width: 1600,
                height: 900,
                opacity: 100,
                content: LayerContent::Youtube {
                    url: "https://youtu.be/dQw4w9WgXcQ?t=1m5s".into(),
                    video_id: String::new(),
                    start: 0,
                    player: String::new(),
                },
            }],
        });
        set
    }

    #[test]
    fn a_set_round_trips_with_ids_filled_and_nothing_for_the_screen_saved() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("Baptism.rsfree");
        let mut set = sample();
        if let LayerContent::Youtube {
            video_id, start, ..
        } = &mut set.pages[1].layers[0].content
        {
            *video_id = "dQw4w9WgXcQ".into();
            *start = 65;
        }
        set.save(&path).unwrap();
        let raw = fs::read_to_string(&path).unwrap();
        assert!(raw.contains("\"format\": \"remnantscreens-freeform\""));
        assert!(!raw.contains("videoId"), "the video id isn't saved");
        let back = FreeformSet::load(&path).unwrap();
        assert_eq!(back.pages.len(), 2);
        assert_eq!(back.pages[0].layers.len(), 3);
        let ids: std::collections::HashSet<_> = back
            .pages
            .iter()
            .flat_map(|p| {
                std::iter::once(p.id.clone()).chain(p.layers.iter().map(|l| l.id.clone()))
            })
            .collect();
        assert_eq!(ids.len(), 6, "every page and layer has its own id");
        assert!(ids.iter().all(|id| !id.is_empty()));
        assert_eq!(
            back.files(),
            ["backgrounds/lake.jpg", "freeform/pictures/dove.png"]
        );
    }

    #[test]
    fn a_newer_file_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("New.rsfree");
        fs::write(
            &path,
            r#"{"format":"remnantscreens-freeform","formatVersion":99,"title":"New","pages":[]}"#,
        )
        .unwrap();
        assert!(matches!(
            FreeformSet::load(&path),
            Err(FreeformError::TooNew { .. })
        ));
    }

    #[test]
    fn the_player_page_is_asked_for_and_built_safely() {
        let path = player_path("dQw4w9WgXcQ", 30);
        assert_eq!(path, "/youtube?v=dQw4w9WgXcQ&start=30");
        assert_eq!(parse_player_path(&path), Some(("dQw4w9WgXcQ".into(), 30)));
        assert_eq!(
            parse_player_path(&player_path("dQw4w9WgXcQ", 0)),
            Some(("dQw4w9WgXcQ".into(), 0))
        );
        for bad in [
            "/",
            "/youtube",
            "/youtube?v=short",
            "/youtube?v=dQw4w9WgXc%22",
            "/youtube?v=<script>abc",
            "/youtube?v=dQw4w9WgXcQ&start=soon",
            "/other?v=dQw4w9WgXcQ",
        ] {
            assert_eq!(parse_player_path(bad), None, "{bad}");
        }
        let page = player_page("dQw4w9WgXcQ", 30, "http://127.0.0.1:52100");
        assert!(page.contains(
            "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?autoplay=1&rel=0&playsinline=1&modestbranding=1&origin=http%3A%2F%2F127.0.0.1%3A52100&start=30"
        ));
        assert!(page.contains("referrerpolicy=\"strict-origin-when-cross-origin\""));
        assert!(page.contains("allow=\"autoplay"));
        assert!(!player_page("dQw4w9WgXcQ", 0, "http://127.0.0.1:1").contains("start="));
    }

    #[test]
    fn youtube_links_of_every_usual_shape_are_understood() {
        let id = "dQw4w9WgXcQ".to_string();
        for (url, start) in [
            ("https://www.youtube.com/watch?v=dQw4w9WgXcQ", 0),
            (
                "https://youtube.com/watch?feature=share&v=dQw4w9WgXcQ&t=42",
                42,
            ),
            ("https://m.youtube.com/watch?v=dQw4w9WgXcQ&t=90s", 90),
            ("https://youtu.be/dQw4w9WgXcQ?t=1m5s", 65),
            ("youtu.be/dQw4w9WgXcQ", 0),
            ("https://www.youtube.com/embed/dQw4w9WgXcQ?start=10", 10),
            ("https://www.youtube.com/shorts/dQw4w9WgXcQ", 0),
            ("https://www.youtube.com/live/dQw4w9WgXcQ", 0),
            ("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ", 0),
        ] {
            assert_eq!(youtube_video(url), Some((id.clone(), start)), "{url}");
        }
        for url in [
            "https://vimeo.com/123456",
            "https://www.youtube.com/channel/UCabc",
            "https://evil.example/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/watch?v=short",
            "https://youtube.com.evil.example/watch?v=dQw4w9WgXcQ",
            "",
        ] {
            assert_eq!(youtube_video(url), None, "{url}");
        }
    }

    #[test]
    fn pages_for_the_screen_have_full_paths_and_checked_values() {
        let set = sample();
        let resolve = |p: &str| (p != "freeform/pictures/dove.png").then(|| format!("/lib/{p}"));
        let p = freeform_slides(&set, &resolve);
        assert_eq!(p.slides.len(), 2);
        assert_eq!(p.slides[1].label, "Page 2");
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!("a freeform slide");
        };
        assert_eq!(
            page.background,
            PageBackground::File {
                path: "/lib/backgrounds/lake.jpg".into()
            }
        );
        assert_eq!(page.layers.len(), 2, "the missing picture is left out");
        let LayerContent::Text { color, .. } = &page.layers[1].content else {
            panic!("text");
        };
        assert_eq!(color, "#ffcc00");
        let OutputContent::Freeform { page, .. } = &p.slides[1].content else {
            panic!("a freeform slide");
        };
        assert_eq!(
            page.layers[0].content,
            LayerContent::Youtube {
                url: "https://youtu.be/dQw4w9WgXcQ?t=1m5s".into(),
                video_id: "dQw4w9WgXcQ".into(),
                start: 65,
                player: String::new(),
            }
        );
    }

    #[test]
    fn a_text_size_may_be_under_30_pt_but_not_under_12_pt() {
        let mut page = FreeformPage::blank();
        page.layers = vec![text_layer(24), text_layer(2)];
        let screen = page.for_screen(&|_| None);
        let sizes: Vec<u32> = screen
            .layers
            .iter()
            .map(|l| match l.content {
                LayerContent::Text { size, .. } => size,
                _ => 0,
            })
            .collect();
        assert_eq!(sizes, [24, MIN_CHOSEN_SIZE]);
    }

    #[test]
    fn layers_are_kept_on_the_stage() {
        let mut layer = text_layer(60);
        layer.x = 5000;
        layer.y = -5000;
        layer.width = 0;
        let l = layer.on_stage();
        assert_eq!((l.x, l.y, l.width), (1912, -192, 8));

        // A picture may be bigger than the screen, up to four screens.
        layer.x = -600;
        layer.y = -300;
        layer.width = 3000;
        layer.height = 2000;
        let l = layer.on_stage();
        assert_eq!((l.x, l.y, l.width, l.height), (-600, -300, 3000, 2000));
        layer.width = 99_999;
        layer.height = 99_999;
        layer.x = -99_999;
        let l = layer.on_stage();
        assert_eq!((l.width, l.height), (MAX_LAYER_WIDTH, MAX_LAYER_HEIGHT));
        assert_eq!(l.x, -(MAX_LAYER_WIDTH as i32) + 8);
    }

    #[test]
    fn sets_are_made_copied_renamed_and_deleted() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("freeform");
        assert!(list(&dir).is_empty());
        let made = create(&dir, " Baptism ").unwrap();
        assert_eq!(
            (made.file.as_str(), made.title.as_str(), made.pages),
            ("Baptism.rsfree", "Baptism", 1)
        );
        assert!(matches!(create(&dir, "  "), Err(FreeformError::NoName)));
        let copy = duplicate(&dir, &made.file, "Baptism").unwrap();
        assert_eq!(copy.file, "Baptism 2.rsfree");
        let renamed = rename(&dir, &copy.file, "Child dedication").unwrap();
        assert_eq!(renamed.file, "Baptism 2.rsfree", "the file keeps its name");
        let titles: Vec<String> = list(&dir).into_iter().map(|s| s.title).collect();
        assert_eq!(titles, ["Baptism", "Child dedication"]);
        delete(&dir, &made.file).unwrap();
        assert_eq!(list(&dir).len(), 1);
        assert!(matches!(
            delete(&dir, "../x.rsfree"),
            Err(FreeformError::NotAFreeformFile(_))
        ));
        assert!(matches!(
            rename(&dir, "Gone.rsfree", "X"),
            Err(FreeformError::Missing(_))
        ));
    }

    #[test]
    fn rich_runs_are_written_with_underline_marks() {
        let run = |text: &str, bold, italic, underline| RichRun {
            text: text.to_string(),
            bold,
            italic,
            underline,
        };
        let lines = vec![(
            false,
            vec![
                run("Plain ", false, false, false),
                run("under_lined", false, false, true),
                run(" both", true, false, true),
            ],
        )];
        let rich = write_rich(&lines);
        assert_eq!(rich, "Plain __under\\_lined** both**__");
        assert_eq!(rich_to_plain(&rich), "Plain under_lined both");
    }
}
