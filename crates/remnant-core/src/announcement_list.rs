//! New-style announcements (0.7.0): each announcement is typed in one rich
//! text box (its name is usually made bold at the start) and may have a
//! picture or QR code beside it, taking half the width. The app lays them
//! out on the announcements template from Settings ([`AnnouncementLook`]),
//! as many on each slide as fit. An announcement that is only a picture
//! gets a slide of its own on the announcements background, the picture as
//! big as the screen allows without being cropped or changing shape.
//!
//! Kept in the library as `announcements/list.json`, next to the freeform
//! announcement pages (`announcements/announcements.rsfree`), which are
//! still used when Settings says to make announcements as freeform pages.
//! When there is no list yet, it starts from the pages' words and pictures
//! (see [`load_list`]); the pages file itself is never changed here.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::announcements::{load_pages, PAGES_TITLE};
use crate::fit::{wrapped_line_count, LINE_HEIGHT};
use crate::freeform::{
    freeform_slides, plain_to_rich, rich_to_plain, FreeformError, FreeformPage, FreeformSet, Layer,
    LayerContent, PageBackground,
};
use crate::library::{read_json, write_json};
use crate::look::{AnnouncementLook, AnnouncementStyle, FontChoice, Look, TextStyle, Vertical};
use crate::schedule::new_id;
use crate::slides::Presentation;

/// The list's file in the announcements folder.
pub const LIST_FILE: &str = "list.json";

const FORMAT_NAME: &str = "remnantscreens-announcement-list";
const FORMAT_VERSION: u32 = 1;

/// Space between an announcement's words and its picture, in px.
pub const PICTURE_GAP: u32 = 40;

/// One announcement.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Announcement {
    /// Stays the same when announcements are moved.
    pub id: String,
    /// Only read, from lists saved by the first 0.7.0 test build, which had
    /// a title box: it is put at the start of the words in bold and never
    /// saved again (see [`Announcement::fold_title`]).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// The words, as rich text (bold, italic, underline, bullets; see
    /// [`crate::freeform::write_rich`]).
    pub text: String,
    /// A picture or QR code beside the words, relative to the library. With
    /// no words, it fills a slide of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
}

impl Announcement {
    fn has_words(&self) -> bool {
        !self.title.trim().is_empty() || !rich_to_plain(&self.text).trim().is_empty()
    }

    /// Moves an old separate title to the start of the words, in bold.
    fn fold_title(&mut self) {
        let title = std::mem::take(&mut self.title);
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        let bold = format!("**{}**", plain_to_rich(title));
        self.text = if rich_to_plain(&self.text).trim().is_empty() {
            bold
        } else {
            format!("{bold}\n{}", self.text.trim_start_matches('\n'))
        };
    }

    fn picture(&self) -> Option<&str> {
        self.picture.as_deref().filter(|p| !p.trim().is_empty())
    }
}

/// `announcements/list.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementList {
    #[serde(default = "format_name")]
    pub format: String,
    #[serde(default = "format_version")]
    pub format_version: u32,
    #[serde(default)]
    pub announcements: Vec<Announcement>,
}

fn format_name() -> String {
    FORMAT_NAME.to_string()
}

fn format_version() -> u32 {
    FORMAT_VERSION
}

impl Default for AnnouncementList {
    fn default() -> Self {
        AnnouncementList {
            format: format_name(),
            format_version: FORMAT_VERSION,
            announcements: Vec::new(),
        }
    }
}

impl AnnouncementList {
    /// Reads the file; `None` when there is none yet.
    /// Reads the list, or `None` if there is none yet. A list read before
    /// and unchanged since comes from memory (see [`crate::file_cache`]).
    pub fn load(path: &Path) -> Result<Option<AnnouncementList>, FreeformError> {
        crate::file_cache::read(path, "announcement list", || Self::read_file(path))
    }

    fn read_file(path: &Path) -> Result<Option<AnnouncementList>, FreeformError> {
        let list: Option<AnnouncementList> = read_json(path)?;
        Ok(list.map(|mut l| {
            l.fill_ids();
            l
        }))
    }

    pub fn save(&self, path: &Path) -> Result<(), FreeformError> {
        let mut list = self.clone();
        list.fill_ids();
        list.format = format_name();
        list.format_version = FORMAT_VERSION;
        write_json(path, &list)?;
        Ok(())
    }

    fn fill_ids(&mut self) {
        let mut seen = std::collections::HashSet::new();
        for a in &mut self.announcements {
            a.fold_title();
            if a.id.is_empty() || !seen.insert(a.id.clone()) {
                a.id = new_id();
                seen.insert(a.id.clone());
            }
        }
    }

    /// The pictures the announcements use, relative to the library.
    pub fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .announcements
            .iter()
            .filter_map(|a| a.picture().map(str::to_string))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// True when no announcement has words or a picture.
    pub fn is_empty(&self) -> bool {
        self.announcements
            .iter()
            .all(|a| !a.has_words() && a.picture().is_none())
    }
}

/// The announcements in the folder `dir`. With no list yet, the list is
/// made from the freeform announcement pages (or the typed slides before
/// them), but not saved until the operator changes it, so nothing changes
/// in the library just by looking.
pub fn load_list(dir: &Path, style: &TextStyle) -> Result<AnnouncementList, FreeformError> {
    if let Some(list) = AnnouncementList::load(&dir.join(LIST_FILE))? {
        return Ok(list);
    }
    Ok(list_from_pages(&load_pages(dir, style)?))
}

/// Saves the announcements.
pub fn save_list(dir: &Path, list: &AnnouncementList) -> Result<(), FreeformError> {
    list.save(&dir.join(LIST_FILE))
}

/// The library files the announcements need, relative to the library: the
/// pictures and the template's font for new-style announcements, or the
/// pages' files with `look`'s default slide when they are freeform pages.
/// `dir` is the announcements folder.
pub fn needed_files(dir: &Path, look: &Look) -> Vec<String> {
    let style = &look.text_styles.announcements;
    match look.announcement_look.style {
        AnnouncementStyle::Pages => load_pages(dir, style)
            .map(|set| set.needed_files(look))
            .unwrap_or_default(),
        AnnouncementStyle::List => {
            let mut out = load_list(dir, style).map(|l| l.files()).unwrap_or_default();
            if let FontChoice::File { path } = &look.announcement_look.font {
                out.push(path.clone());
            }
            out.sort();
            out.dedup();
            out
        }
    }
}

/// The announcements on freeform pages, as a list: each page's text boxes
/// (top to bottom) become one announcement's words, and its first picture
/// its picture.
pub fn list_from_pages(set: &FreeformSet) -> AnnouncementList {
    let mut list = AnnouncementList::default();
    for page in &set.pages {
        let mut texts: Vec<(i32, i32, &str)> = page
            .layers
            .iter()
            .filter_map(|l| match &l.content {
                LayerContent::Text { text, .. } => Some((l.y, l.x, text.as_str())),
                _ => None,
            })
            .collect();
        texts.sort();
        let words = texts
            .iter()
            .map(|(_, _, t)| t.trim_matches('\n'))
            .filter(|t| !t.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        let picture = page.layers.iter().find_map(|l| match &l.content {
            LayerContent::Picture { path } => Some(path.clone()),
            _ => None,
        });
        let a = Announcement {
            id: page.id.clone(),
            title: String::new(),
            text: words,
            picture,
        };
        if a.has_words() || a.picture().is_some() {
            list.announcements.push(a);
        }
    }
    list.fill_ids();
    list
}

/// One announcement, or a part of one too tall for a slide, ready to lay
/// out.
#[derive(Debug, Clone)]
struct Block {
    /// Rich text lines.
    body: Vec<String>,
    picture: Option<String>,
    /// The picture's width and height, when its file could be read.
    picture_size: Option<(u32, u32)>,
    /// The announcement's label (its first words).
    name: String,
}

/// The template's measurements for laying out.
struct Measure<'a> {
    look: &'a AnnouncementLook,
}

impl Measure<'_> {
    /// Width of the box a picture or QR code sits in: half the area, less
    /// half the gap between it and the words.
    fn picture_width(&self) -> u32 {
        (self.look.area.width - PICTURE_GAP) / 2
    }

    /// Width the words get, in px on the stage, with or without a picture.
    fn text_width(&self, picture: bool) -> u32 {
        if picture {
            self.look.area.width - self.picture_width() - PICTURE_GAP
        } else {
            self.look.area.width
        }
    }

    /// Height of some rich text lines at `size`, wrapped to `width`.
    fn lines_height(&self, lines: &[String], size: u32, width: u32) -> u32 {
        let scale = self.look.font.width_scale();
        let size_f = size as f64;
        let count: usize = lines
            .iter()
            .map(|line| {
                let plain = rich_to_plain(line);
                // A bulleted line hangs its bullet in the first 1em.
                let (text, indent) = match plain.strip_prefix("• ") {
                    Some(rest) => (rest.to_string(), size_f),
                    None => (plain, 0.0),
                };
                let w = (width as f64 - indent).max(size_f) / scale;
                if text.trim().is_empty() {
                    1
                } else {
                    wrapped_line_count(&text, size_f, w, 0.0)
                }
            })
            .sum();
        (count as f64 * size_f * LINE_HEIGHT).ceil() as u32
    }

    fn body_height(&self, b: &Block) -> u32 {
        if b.body.is_empty() {
            0
        } else {
            self.lines_height(
                &b.body,
                self.look.text_size,
                self.text_width(b.picture.is_some()),
            )
        }
    }

    /// The height of a picture's box: the picture's own shape at the box's
    /// width (16:9 when its size is unknown), so it fills its half without
    /// being cropped or changing shape, and never taller than the area.
    fn picture_height(&self, b: &Block) -> u32 {
        let pw = self.picture_width() as u64;
        let (w, h) = b.picture_size.unwrap_or((16, 9));
        ((pw * h as u64 / w.max(1) as u64) as u32).clamp(1, self.look.area.height)
    }

    /// The whole block's height: its words, or its picture's box if that is
    /// taller.
    fn height(&self, b: &Block) -> u32 {
        let words = self.body_height(b);
        match b.picture {
            Some(_) => words.max(self.picture_height(b)),
            None => words,
        }
    }
}

/// The rich lines of an announcement's words, without blank lines at the
/// start or end.
fn body_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(|l| l.trim_end().to_string()).collect();
    while lines
        .first()
        .is_some_and(|l| rich_to_plain(l).trim().is_empty())
    {
        lines.remove(0);
    }
    while lines
        .last()
        .is_some_and(|l| rich_to_plain(l).trim().is_empty())
    {
        lines.pop();
    }
    lines
}

/// The name a block is known by in the slide list.
fn name_of(a: &Announcement) -> String {
    let name = rich_to_plain(&a.text)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("Picture")
        .to_string();
    // "Potluck: bring a dish" is known as "Potluck".
    let name = match name.split_once(':') {
        Some((label, _)) if !label.trim().is_empty() => label.trim().to_string(),
        _ => name,
    };
    short(&name, 40)
}

fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        text.to_string()
    } else {
        let cut: String = text.chars().take(most - 1).collect();
        format!("{}…", cut.trim_end())
    }
}

/// One slide of the list: the announcements on it, or one picture alone.
enum Planned {
    Words(Vec<Block>),
    Picture { path: String },
}

/// Shares the announcements out between slides: in order, as many on each
/// as fit in the template's area. One too tall for a whole slide is split
/// between its lines; a single line
/// taller than the area is left on a slide of its own and runs off it.
fn plan(list: &AnnouncementList, look: &AnnouncementLook, size_of: SizeOf) -> Vec<Planned> {
    let m = Measure { look };
    let room = look.area.height;
    let mut slides = Vec::new();
    let mut current: Vec<Block> = Vec::new();
    let mut used = 0u32;
    let flush = |current: &mut Vec<Block>, used: &mut u32, slides: &mut Vec<Planned>| {
        if !current.is_empty() {
            slides.push(Planned::Words(std::mem::take(current)));
        }
        *used = 0;
    };
    for a in &list.announcements {
        let picture = a.picture().map(str::to_string);
        if !a.has_words() {
            if let Some(path) = picture {
                flush(&mut current, &mut used, &mut slides);
                slides.push(Planned::Picture { path });
            }
            continue;
        }
        let block = Block {
            body: body_lines(&a.text),
            picture_size: picture.as_deref().and_then(size_of),
            picture,
            name: name_of(a),
        };
        for piece in split_block(&m, block, room) {
            let h = m.height(&piece);
            let needed = if current.is_empty() {
                h
            } else {
                used + look.gap + h
            };
            if needed <= room || current.is_empty() {
                used = needed;
                current.push(piece);
            } else {
                flush(&mut current, &mut used, &mut slides);
                used = h;
                current.push(piece);
            }
        }
    }
    flush(&mut current, &mut used, &mut slides);
    slides
}

/// A block as parts that each fit in `room`, splitting between its lines.
fn split_block(m: &Measure, block: Block, room: u32) -> Vec<Block> {
    if m.height(&block) <= room || block.body.len() <= 1 {
        return vec![block];
    }
    let mut parts = Vec::new();
    let mut part = Block {
        body: Vec::new(),
        ..block.clone()
    };
    for line in &block.body {
        let mut next = part.clone();
        next.body.push(line.clone());
        if m.height(&next) <= room || part.body.is_empty() {
            part = next;
        } else {
            parts.push(part.clone());
            part = Block {
                body: vec![line.clone()],
                picture: None,
                picture_size: None,
                name: block.name.clone(),
            };
        }
    }
    parts.push(part);
    parts
}

/// Gives a picture's width and height from its library path, when known.
pub type SizeOf<'a> = &'a dyn Fn(&str) -> Option<(u32, u32)>;

/// The pages for the announcements, each with its label ("Announcements 1:
/// Potluck, Prayer meeting"). Every page uses the announcements background
/// ([`PageBackground::Usual`]), which shows around a picture alone when it
/// doesn't fill the screen. Pictures grow or shrink to fill their box
/// without being cropped or changing shape; `size_of` gives each picture's
/// shape for the box beside the words.
pub fn list_pages(
    list: &AnnouncementList,
    look: &AnnouncementLook,
    size_of: SizeOf,
) -> Vec<(String, FreeformPage)> {
    let look = look.checked();
    let m = Measure { look: &look };
    let area = look.area;
    let mut out = Vec::new();
    for (n, planned) in plan(list, &look, size_of).into_iter().enumerate() {
        let mut page = FreeformPage::blank();
        page.background = PageBackground::Usual;
        let label = match planned {
            Planned::Picture { path } => {
                page.layers.push(Layer {
                    id: new_id(),
                    x: 0,
                    y: 0,
                    width: 1920,
                    height: 1080,
                    opacity: 100,
                    content: LayerContent::Picture { path },
                });
                format!("Announcements {}: picture", n + 1)
            }
            Planned::Words(blocks) => {
                let heights: Vec<u32> = blocks.iter().map(|b| m.height(b)).collect();
                let total: u32 = heights.iter().sum::<u32>() + look.gap * (blocks.len() as u32 - 1);
                let spare = area.height.saturating_sub(total);
                let mut y = area.y
                    + match look.vertical {
                        Vertical::Top => 0,
                        Vertical::Middle => spare as i32 / 2,
                        Vertical::Bottom => spare as i32,
                    };
                let mut names: Vec<String> = Vec::new();
                for (b, h) in blocks.iter().zip(&heights) {
                    if !names.contains(&b.name) {
                        names.push(b.name.clone());
                    }
                    let width = m.text_width(b.picture.is_some());
                    if !b.body.is_empty() {
                        page.layers.push(Layer {
                            id: new_id(),
                            x: area.x,
                            y,
                            width,
                            height: m.body_height(b).max(look.text_size),
                            opacity: 100,
                            content: LayerContent::Text {
                                text: b.body.join("\n"),
                                font: look.font.clone(),
                                color: look.color.clone(),
                                bold: false,
                                italic: false,
                                align: look.align,
                                vertical: Vertical::Top,
                                shadow: look.shadow,
                                size: look.text_size,
                            },
                        });
                    }
                    if let Some(path) = &b.picture {
                        let pw = m.picture_width();
                        page.layers.push(Layer {
                            id: new_id(),
                            x: area.x + (area.width - pw) as i32,
                            y,
                            width: pw,
                            height: m.picture_height(b),
                            opacity: 100,
                            content: LayerContent::Picture { path: path.clone() },
                        });
                    }
                    y += (*h + look.gap) as i32;
                }
                short(
                    &format!("Announcements {}: {}", n + 1, names.join(", ")),
                    70,
                )
            }
        };
        out.push((label, page));
    }
    out
}

/// The slides for the announcements. `usual` is the announcements
/// background from Settings; `resolve` turns library paths into full paths.
pub fn list_slides(
    list: &AnnouncementList,
    look: &AnnouncementLook,
    usual: Option<&str>,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    let size_of = |relative: &str| {
        resolve(relative).and_then(|full| crate::picture_size::picture_size(Path::new(&full)))
    };
    let pages = list_pages(list, look, &size_of);
    let mut set = FreeformSet::new(PAGES_TITLE);
    set.pages = pages.iter().map(|(_, p)| p.clone()).collect();
    set.use_background(usual);
    let mut p = freeform_slides(&set, resolve);
    for (slide, (label, _)) in p.slides.iter_mut().zip(&pages) {
        slide.label = label.clone();
    }
    p
}

/// Whether the words of a block fit where the layout put them, for tests.
#[cfg(test)]
fn words_fit(page: &FreeformPage, look: &AnnouncementLook) -> bool {
    page.layers.iter().all(|l| match &l.content {
        LayerContent::Text { text, size, .. } => {
            let m = Measure { look };
            m.lines_height(
                &text.lines().map(str::to_string).collect::<Vec<_>>(),
                *size,
                l.width,
            ) <= l.height
                && l.y >= look.area.y
                && l.y + l.height as i32 <= look.area.y + look.area.height as i32
        }
        _ => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcements::{save_pages, PAGES_FILE};

    fn one(text: &str, picture: Option<&str>) -> Announcement {
        Announcement {
            id: String::new(),
            title: String::new(),
            text: text.into(),
            picture: picture.map(str::to_string),
        }
    }

    fn no_sizes(_: &str) -> Option<(u32, u32)> {
        None
    }

    fn list(items: Vec<Announcement>) -> AnnouncementList {
        AnnouncementList {
            announcements: items,
            ..Default::default()
        }
    }

    fn texts(page: &FreeformPage) -> Vec<String> {
        page.layers
            .iter()
            .filter_map(|l| match &l.content {
                LayerContent::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn short_announcements_share_a_slide_each_in_one_box() {
        let look = AnnouncementLook::default();
        let l = list(vec![
            one("**Potluck:** after church, *everyone* welcome.", None),
            one("**Prayer meeting**\nWednesday at 7 pm.", None),
            one("   ", None),
        ]);
        let pages = list_pages(&l, &look, &no_sizes);
        assert_eq!(pages.len(), 1, "the empty one is left out");
        let (label, page) = &pages[0];
        assert_eq!(label, "Announcements 1: Potluck, Prayer meeting");
        assert_eq!(page.background, PageBackground::Usual);
        assert_eq!(
            texts(page),
            [
                "**Potluck:** after church, *everyone* welcome.",
                "**Prayer meeting**\nWednesday at 7 pm.",
            ]
        );
        let LayerContent::Text { bold, size, .. } = &page.layers[0].content else {
            panic!()
        };
        assert!(!*bold, "only the words made bold are bold");
        assert_eq!(*size, look.text_size);
        // The second announcement is below the first, with the gap between.
        assert!(page.layers[1].y >= page.layers[0].y + (page.layers[0].height + look.gap) as i32);
        assert!(words_fit(page, &look));
    }

    #[test]
    fn an_old_title_moves_into_the_words_in_bold() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(LIST_FILE);
        std::fs::write(
            &path,
            r#"{"announcements":[{"id":"a","title":"Potluck","text":"After church."},{"id":"b","title":"Choir","text":""}]}"#,
        )
        .unwrap();
        let l = AnnouncementList::load(&path).unwrap().unwrap();
        assert_eq!(l.announcements[0].title, "");
        assert_eq!(l.announcements[0].text, "**Potluck**\nAfter church.");
        assert_eq!(l.announcements[1].text, "**Choir**");
        l.save(&path).unwrap();
        assert!(!std::fs::read_to_string(&path)
            .unwrap()
            .contains("\"title\""));
    }

    #[test]
    fn as_many_as_fit_go_on_each_slide_in_order() {
        let look = AnnouncementLook::default();
        let words = "Pathfinders meet on Sunday at the church hall. Bring a packed lunch, water and shoes for walking.";
        let l = list(
            (1..=9)
                .map(|n| one(&format!("Item {n}\n{words}"), None))
                .collect(),
        );
        let pages = list_pages(&l, &look, &no_sizes);
        assert!(pages.len() > 1 && pages.len() < 9, "{}", pages.len());
        let mut seen = Vec::new();
        for (_, page) in &pages {
            assert!(words_fit(page, &look));
            for t in texts(page) {
                if let Some(first) = t.lines().next().filter(|l| l.starts_with("Item")) {
                    seen.push(first.to_string());
                }
            }
        }
        let want: Vec<String> = (1..=9).map(|n| format!("Item {n}")).collect();
        assert_eq!(seen, want);
    }

    #[test]
    fn a_picture_takes_half_the_width_and_a_picture_alone_fills_the_screen() {
        let look = AnnouncementLook::default();
        let l = list(vec![
            one(
                "**Bake sale**\nSign up with the QR code.",
                Some("announcements/qr.png"),
            ),
            one("", Some("announcements/poster.jpg")),
            one("**Choir**\nPractice on Friday.", None),
        ]);
        let pages = list_pages(&l, &look, &no_sizes);
        assert_eq!(pages.len(), 3, "the poster splits the others");
        let page = &pages[0].1;
        let pic = page
            .layers
            .iter()
            .find(|l| matches!(l.content, LayerContent::Picture { .. }))
            .unwrap();
        assert_eq!(pic.width, (look.area.width - PICTURE_GAP) / 2);
        assert!(pic.height >= pic.width * 9 / 16, "tall enough for a photo");
        assert_eq!(
            pic.x + pic.width as i32,
            look.area.x + look.area.width as i32
        );
        let words = &page.layers[0];
        assert_eq!(words.width, pic.width, "the words get the other half");
        assert!(words.x + (words.width as i32) <= pic.x);
        let (label, poster) = &pages[1];
        assert_eq!(label, "Announcements 2: picture");
        assert_eq!(
            poster.background,
            PageBackground::Usual,
            "the background shows around it"
        );
        assert_eq!(poster.layers.len(), 1);
        assert_eq!(
            (
                poster.layers[0].x,
                poster.layers[0].y,
                poster.layers[0].width,
                poster.layers[0].height
            ),
            (0, 0, 1920, 1080)
        );
    }

    #[test]
    fn a_picture_box_takes_the_pictures_own_shape() {
        let look = AnnouncementLook::default();
        let l = list(vec![
            one("**Square**", Some("qr.png")),
            one("**Tall**", Some("tall.jpg")),
        ]);
        let sizes = |p: &str| match p {
            "qr.png" => Some((300, 300)),
            "tall.jpg" => Some((1000, 4000)),
            _ => None,
        };
        let pages = list_pages(&l, &look, &sizes);
        let pw = (look.area.width - PICTURE_GAP) / 2;
        let boxes: Vec<(u32, u32)> = pages
            .iter()
            .flat_map(|(_, p)| &p.layers)
            .filter(|l| matches!(l.content, LayerContent::Picture { .. }))
            .map(|l| (l.width, l.height))
            .collect();
        assert_eq!(boxes[0], (pw, pw), "a square fills its half");
        assert_eq!(
            boxes[1],
            (pw, look.area.height),
            "a tall one is as tall as the area"
        );
    }

    #[test]
    fn one_too_long_for_a_slide_is_split_between_its_lines() {
        let look = AnnouncementLook::default();
        let lines: Vec<String> = (1..=30).map(|n| format!("Line {n} of the news")).collect();
        let l = list(vec![one(
            &format!("**Long news**\n{}", lines.join("\n")),
            None,
        )]);
        let pages = list_pages(&l, &look, &no_sizes);
        assert!(pages.len() > 1);
        assert!(texts(&pages[0].1)[0].starts_with("**Long news**"));
        assert!(!texts(&pages[1].1)[0].contains("Long news"));
        assert!(pages[1].0.ends_with("Long news"), "{}", pages[1].0);
        for (label, page) in &pages {
            assert!(words_fit(page, &look), "{label}");
        }
        let all: Vec<String> = pages
            .iter()
            .flat_map(|(_, p)| texts(p))
            .flat_map(|t| t.lines().map(str::to_string).collect::<Vec<_>>())
            .filter(|t| t.starts_with("Line"))
            .collect();
        assert_eq!(all, lines);
    }

    #[test]
    fn the_template_places_the_block_up_and_down() {
        let mut look = AnnouncementLook::default();
        let l = list(vec![one("**Potluck**\nAfter church.", None)]);
        let top = list_pages(&l, &look, &no_sizes)[0].1.layers[0].y;
        assert_eq!(top, look.area.y);
        look.vertical = Vertical::Middle;
        let middle = list_pages(&l, &look, &no_sizes)[0].1.layers[0].y;
        assert!(middle > top);
        look.vertical = Vertical::Bottom;
        let page = &list_pages(&l, &look, &no_sizes)[0].1;
        let last = page.layers.last().unwrap();
        assert!(last.y + last.height as i32 <= look.area.y + look.area.height as i32);
        assert!(page.layers[0].y > middle);
    }

    #[test]
    fn slides_use_the_announcements_background_and_full_paths() {
        let l = list(vec![
            one("**Potluck:** after church.", Some("pictures/food.jpg")),
            one("", Some("pictures/poster.jpg")),
        ]);
        let resolve = |p: &str| Some(format!("/lib/{p}"));
        let p = list_slides(
            &l,
            &AnnouncementLook::default(),
            Some("backgrounds/sky.jpg"),
            &resolve,
        );
        assert_eq!(p.slides.len(), 2);
        let crate::output::OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!()
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/sky.jpg")
        );
        assert!(page.layers.iter().any(|l| l.content
            == LayerContent::Picture {
                path: "/lib/pictures/food.jpg".into()
            }));
        assert_eq!(p.slides[0].label, "Announcements 1: Potluck");
    }

    #[test]
    fn the_list_starts_from_the_pages_and_is_saved_only_when_changed() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("announcements");
        let style = TextStyle::default();
        assert!(load_list(&dir, &style).unwrap().announcements.is_empty());
        let mut set = FreeformSet::new(PAGES_TITLE);
        let page = &mut set.pages[0];
        page.layers.push(Layer {
            id: "w".into(),
            x: 100,
            y: 300,
            width: 800,
            height: 400,
            opacity: 100,
            content: LayerContent::Text {
                text: "After church.".into(),
                font: FontChoice::Standard,
                color: "#ffffff".into(),
                bold: false,
                italic: false,
                align: Default::default(),
                vertical: Default::default(),
                shadow: true,
                size: 52,
            },
        });
        page.layers.push(Layer {
            id: "t".into(),
            x: 100,
            y: 100,
            width: 800,
            height: 100,
            opacity: 100,
            content: LayerContent::Text {
                text: "**Potluck**".into(),
                font: FontChoice::Standard,
                color: "#ffffff".into(),
                bold: false,
                italic: false,
                align: Default::default(),
                vertical: Default::default(),
                shadow: true,
                size: 72,
            },
        });
        page.layers.push(Layer {
            id: "p".into(),
            x: 1000,
            y: 100,
            width: 400,
            height: 400,
            opacity: 100,
            content: LayerContent::Picture {
                path: "freeform/pictures/food.jpg".into(),
            },
        });
        set.pages.push(FreeformPage::blank());
        save_pages(&dir, &set).unwrap();
        let l = load_list(&dir, &style).unwrap();
        assert_eq!(l.announcements.len(), 1, "the empty page is left out");
        let a = &l.announcements[0];
        assert_eq!(a.title, "");
        assert_eq!(a.text, "**Potluck**\nAfter church.");
        assert_eq!(a.picture.as_deref(), Some("freeform/pictures/food.jpg"));
        assert!(!dir.join(LIST_FILE).exists());
        let before = std::fs::read_to_string(dir.join(PAGES_FILE)).unwrap();
        let mut changed = l.clone();
        changed.announcements[0].text = "**Church potluck**".into();
        save_list(&dir, &changed).unwrap();
        let back = load_list(&dir, &style).unwrap();
        assert_eq!(back.announcements[0].text, "**Church potluck**");
        let raw = std::fs::read_to_string(dir.join(LIST_FILE)).unwrap();
        assert!(raw.contains("\"format\": \"remnantscreens-announcement-list\""));
        assert_eq!(
            std::fs::read_to_string(dir.join(PAGES_FILE)).unwrap(),
            before,
            "the pages are left as they were"
        );
    }

    #[test]
    fn needed_files_follow_the_chosen_style() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("announcements");
        save_list(
            &dir,
            &list(vec![one("**Bake sale**", Some("announcements/qr.png"))]),
        )
        .unwrap();
        let mut look = Look::default();
        look.announcement_look.font = FontChoice::File {
            path: "settings/fonts/Church.otf".into(),
        };
        assert_eq!(
            needed_files(&dir, &look),
            ["announcements/qr.png", "settings/fonts/Church.otf"]
        );
        look.announcement_look.style = AnnouncementStyle::Pages;
        assert!(needed_files(&dir, &look).is_empty());
    }

    #[test]
    fn under_text_size_the_measure_uses_the_font() {
        // A wider font takes more lines, never fewer.
        let mut look = AnnouncementLook::default();
        let words = "Everyone is welcome to the church picnic by the lake next Sunday afternoon.";
        let m = Measure { look: &look };
        let standard = m.lines_height(&[words.into()], 52, 900);
        look.font = FontChoice::Serif;
        let m = Measure { look: &look };
        assert!(m.lines_height(&[words.into()], 52, 900) >= standard);
        assert!(
            crate::fit::text_width(words, 52.0) > 900.0,
            "the line wraps"
        );
    }
}
