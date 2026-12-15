//! New-style announcements (0.7.0): each announcement is typed in one rich
//! text box, with a bold title above it and maybe a picture or QR code
//! beside it. The app lays them out on the announcements template from
//! Settings ([`AnnouncementLook`]), as many on each slide as fit. An
//! announcement that is only a picture gets a slide of its own, the picture
//! filling the screen without being stretched.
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
    /// Shown bold above the words, as typed (plain words).
    pub title: String,
    /// The words, as rich text (bold, italic, underline, bullets; see
    /// [`crate::freeform::write_rich`]).
    pub text: String,
    /// A picture or QR code beside the words, relative to the library. With
    /// no title or words, it fills a slide of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
}

impl Announcement {
    fn has_words(&self) -> bool {
        !self.title.trim().is_empty() || !rich_to_plain(&self.text).trim().is_empty()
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
    pub fn load(path: &Path) -> Result<Option<AnnouncementList>, FreeformError> {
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
/// its picture. A first line that is all bold becomes the title.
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
        let (title, text) = split_title(&words);
        let a = Announcement {
            id: page.id.clone(),
            title,
            text,
            picture,
        };
        if a.has_words() || a.picture().is_some() {
            list.announcements.push(a);
        }
    }
    list.fill_ids();
    list
}

/// A first line that is all bold (`**Potluck**`) as a plain title, and the
/// rest; otherwise no title and all the words.
fn split_title(rich: &str) -> (String, String) {
    let mut lines = rich.lines();
    let first = lines.next().unwrap_or("").trim();
    let all_bold = first.len() > 4
        && first.starts_with("**")
        && first.ends_with("**")
        && !first.ends_with("\\**")
        && !first[2..first.len() - 2].contains("**");
    if !all_bold {
        return (String::new(), rich.to_string());
    }
    let rest: Vec<&str> = lines.collect();
    let rest = rest.join("\n");
    (
        rich_to_plain(first).trim().to_string(),
        rest.trim_matches('\n').to_string(),
    )
}

/// One announcement, or a part of one too tall for a slide, ready to lay
/// out.
#[derive(Debug, Clone)]
struct Block {
    title: Option<String>,
    /// Rich text lines.
    body: Vec<String>,
    picture: Option<String>,
    /// The first block's label (its title or first words).
    name: String,
}

/// The template's measurements for laying out.
struct Measure<'a> {
    look: &'a AnnouncementLook,
}

impl Measure<'_> {
    /// Width the words get, in px on the stage, with or without a picture.
    fn text_width(&self, picture: bool) -> u32 {
        let l = self.look;
        if picture {
            l.area.width - l.picture_width - PICTURE_GAP
        } else {
            l.area.width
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

    fn title_height(&self, b: &Block) -> u32 {
        match &b.title {
            Some(t) => self.lines_height(
                &[plain_to_rich(t)],
                self.look.title_size,
                self.text_width(b.picture.is_some()),
            ),
            None => 0,
        }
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

    /// The whole block's height: its words, or its picture if that is taller
    /// (a picture box is at least as tall as it is wide, up to the area).
    fn height(&self, b: &Block) -> u32 {
        let words = self.title_height(b) + self.body_height(b);
        match b.picture {
            Some(_) => words.max(self.look.picture_width.min(self.look.area.height)),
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
    let title = a.title.trim();
    let name = if title.is_empty() {
        rich_to_plain(&a.text)
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("Picture")
            .to_string()
    } else {
        title.to_string()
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
/// between its lines (the title stays with the first part); a single line
/// taller than the area is left on a slide of its own and runs off it.
fn plan(list: &AnnouncementList, look: &AnnouncementLook) -> Vec<Planned> {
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
        let title = Some(a.title.trim().to_string()).filter(|t| !t.is_empty());
        let block = Block {
            title,
            body: body_lines(&a.text),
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
                title: None,
                body: vec![line.clone()],
                picture: None,
                name: block.name.clone(),
            };
        }
    }
    parts.push(part);
    parts
}

/// The pages for the announcements, each with its label ("Announcements 1:
/// Potluck, Prayer meeting"). Pages with words use the announcements
/// background ([`PageBackground::Usual`]); a picture alone is on black.
pub fn list_pages(list: &AnnouncementList, look: &AnnouncementLook) -> Vec<(String, FreeformPage)> {
    let look = look.checked();
    let m = Measure { look: &look };
    let area = look.area;
    let mut out = Vec::new();
    for (n, planned) in plan(list, &look).into_iter().enumerate() {
        let mut page = FreeformPage::blank();
        let label;
        match planned {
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
                label = format!("Announcements {}: picture", n + 1);
            }
            Planned::Words(blocks) => {
                page.background = PageBackground::Usual;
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
                    let text_layer = |text: String, y: i32, height: u32, size: u32, bold: bool| {
                        let color = if bold {
                            look.title_color.clone()
                        } else {
                            look.color.clone()
                        };
                        Layer {
                            id: new_id(),
                            x: area.x,
                            y,
                            width,
                            height: height.max(size),
                            opacity: 100,
                            content: LayerContent::Text {
                                text,
                                font: look.font.clone(),
                                color,
                                bold,
                                italic: false,
                                align: look.align,
                                vertical: Vertical::Top,
                                shadow: look.shadow,
                                size,
                            },
                        }
                    };
                    let title_h = m.title_height(b);
                    if let Some(t) = &b.title {
                        page.layers.push(text_layer(
                            plain_to_rich(t),
                            y,
                            title_h,
                            look.title_size,
                            true,
                        ));
                    }
                    if !b.body.is_empty() {
                        page.layers.push(text_layer(
                            b.body.join("\n"),
                            y + title_h as i32,
                            m.body_height(b),
                            look.text_size,
                            false,
                        ));
                    }
                    if let Some(path) = &b.picture {
                        page.layers.push(Layer {
                            id: new_id(),
                            x: area.x + (area.width - look.picture_width) as i32,
                            y,
                            width: look.picture_width,
                            height: *h,
                            opacity: 100,
                            content: LayerContent::Picture { path: path.clone() },
                        });
                    }
                    y += (*h + look.gap) as i32;
                }
                label = short(
                    &format!("Announcements {}: {}", n + 1, names.join(", ")),
                    70,
                );
            }
        }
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
    let pages = list_pages(list, look);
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

    fn one(title: &str, text: &str, picture: Option<&str>) -> Announcement {
        Announcement {
            id: String::new(),
            title: title.into(),
            text: text.into(),
            picture: picture.map(str::to_string),
        }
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
    fn short_announcements_share_a_slide_with_bold_titles() {
        let look = AnnouncementLook::default();
        let l = list(vec![
            one("Potluck", "After church, **everyone** welcome.", None),
            one("Prayer meeting", "Wednesday at 7 pm.", None),
            one("", "   ", None),
        ]);
        let pages = list_pages(&l, &look);
        assert_eq!(pages.len(), 1, "the empty one is left out");
        let (label, page) = &pages[0];
        assert_eq!(label, "Announcements 1: Potluck, Prayer meeting");
        assert_eq!(page.background, PageBackground::Usual);
        assert_eq!(
            texts(page),
            [
                "Potluck",
                "After church, **everyone** welcome.",
                "Prayer meeting",
                "Wednesday at 7 pm."
            ]
        );
        let LayerContent::Text { bold, size, .. } = &page.layers[0].content else {
            panic!()
        };
        assert!(*bold);
        assert_eq!(*size, look.title_size);
        let LayerContent::Text { bold, size, .. } = &page.layers[1].content else {
            panic!()
        };
        assert!(!*bold);
        assert_eq!(*size, look.text_size);
        // The second announcement is below the first, with the gap between.
        assert!(page.layers[2].y >= page.layers[1].y + page.layers[1].height as i32);
        assert!(words_fit(page, &look));
    }

    #[test]
    fn as_many_as_fit_go_on_each_slide_in_order() {
        let look = AnnouncementLook::default();
        let words = "Pathfinders meet on Sunday at the church hall. Bring a packed lunch, water and shoes for walking.";
        let l = list(
            (1..=9)
                .map(|n| one(&format!("Item {n}"), words, None))
                .collect(),
        );
        let pages = list_pages(&l, &look);
        assert!(pages.len() > 1 && pages.len() < 9, "{}", pages.len());
        let mut seen = Vec::new();
        for (_, page) in &pages {
            assert!(words_fit(page, &look));
            for t in texts(page) {
                if t.starts_with("Item") {
                    seen.push(t);
                }
            }
        }
        let want: Vec<String> = (1..=9).map(|n| format!("Item {n}")).collect();
        assert_eq!(seen, want);
    }

    #[test]
    fn a_picture_sits_beside_the_words_and_a_picture_alone_fills_the_screen() {
        let look = AnnouncementLook::default();
        let l = list(vec![
            one(
                "Bake sale",
                "Sign up with the QR code.",
                Some("announcements/qr.png"),
            ),
            one("", "", Some("announcements/poster.jpg")),
            one("Choir", "Practice on Friday.", None),
        ]);
        let pages = list_pages(&l, &look);
        assert_eq!(pages.len(), 3, "the poster splits the others");
        let page = &pages[0].1;
        let pic = page
            .layers
            .iter()
            .find(|l| matches!(l.content, LayerContent::Picture { .. }))
            .unwrap();
        assert_eq!(pic.width, look.picture_width);
        assert_eq!(
            pic.x + pic.width as i32,
            look.area.x + look.area.width as i32
        );
        let words = &page.layers[0];
        assert!(words.x + (words.width as i32) <= pic.x);
        let (label, poster) = &pages[1];
        assert_eq!(label, "Announcements 2: picture");
        assert_eq!(poster.background, PageBackground::default());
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
    fn one_too_long_for_a_slide_is_split_between_its_lines() {
        let look = AnnouncementLook::default();
        let lines: Vec<String> = (1..=30).map(|n| format!("Line {n} of the news")).collect();
        let l = list(vec![one("Long news", &lines.join("\n"), None)]);
        let pages = list_pages(&l, &look);
        assert!(pages.len() > 1);
        assert_eq!(texts(&pages[0].1)[0], "Long news");
        assert!(!texts(&pages[1].1).contains(&"Long news".to_string()));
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
        let l = list(vec![one("Potluck", "After church.", None)]);
        let top = list_pages(&l, &look)[0].1.layers[0].y;
        assert_eq!(top, look.area.y);
        look.vertical = Vertical::Middle;
        let middle = list_pages(&l, &look)[0].1.layers[0].y;
        assert!(middle > top);
        look.vertical = Vertical::Bottom;
        let page = &list_pages(&l, &look)[0].1;
        let last = page.layers.last().unwrap();
        assert!(last.y + last.height as i32 <= look.area.y + look.area.height as i32);
        assert!(page.layers[0].y > middle);
    }

    #[test]
    fn slides_use_the_announcements_background_and_full_paths() {
        let l = list(vec![
            one("Potluck", "After church.", Some("pictures/food.jpg")),
            one("", "", Some("pictures/poster.jpg")),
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
        assert_eq!(a.title, "Potluck");
        assert_eq!(a.text, "After church.");
        assert_eq!(a.picture.as_deref(), Some("freeform/pictures/food.jpg"));
        assert!(!dir.join(LIST_FILE).exists());
        let before = std::fs::read_to_string(dir.join(PAGES_FILE)).unwrap();
        let mut changed = l.clone();
        changed.announcements[0].title = "Church potluck".into();
        save_list(&dir, &changed).unwrap();
        let back = load_list(&dir, &style).unwrap();
        assert_eq!(back.announcements[0].title, "Church potluck");
        let raw = std::fs::read_to_string(dir.join(LIST_FILE)).unwrap();
        assert!(raw.contains("\"format\": \"remnantscreens-announcement-list\""));
        assert_eq!(
            std::fs::read_to_string(dir.join(PAGES_FILE)).unwrap(),
            before,
            "the pages are left as they were"
        );
    }

    #[test]
    fn a_title_comes_only_from_a_wholly_bold_first_line() {
        assert_eq!(
            split_title("**Potluck**\nAfter church"),
            ("Potluck".into(), "After church".into())
        );
        assert_eq!(
            split_title("**Potluck** after church"),
            (String::new(), "**Potluck** after church".into())
        );
        assert_eq!(split_title("Plain"), (String::new(), "Plain".into()));
    }

    #[test]
    fn needed_files_follow_the_chosen_style() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("announcements");
        save_list(
            &dir,
            &list(vec![one("Bake sale", "", Some("announcements/qr.png"))]),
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
