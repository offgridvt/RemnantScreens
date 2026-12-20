//! Announcements, kept in the library so they carry over from week to week
//! and both computers have them (see `docs/FILE-FORMATS.md`).
//!
//! Each announcement is a small freeform
//! page (rich text, a photo, shapes), all kept in one freeform set,
//! `announcements/announcements.rsfree`. A page can use the announcements
//! background from Settings ([`PageBackground::Usual`]).
//!
//! Before that, each slide was typed text in `announcements.json`: one long
//! announcement or several short ones separated by a blank line. That file
//! is read once to make the pages (see [`load_pages`]) and then left alone.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::fit::{self, TextBox};
use crate::freeform::{
    plain_to_rich, FreeformError, FreeformSet, Layer, LayerContent, PageBackground,
};
use crate::library::{read_json, write_json, LibraryError};
use crate::look::TextStyle;
use crate::output::{OutputContent, SlideLine, TextLook};
use crate::schedule::new_id;
use crate::slides::{Presentation, Slide};

const FORMAT_NAME: &str = "remnantscreens-announcements";
const FORMAT_VERSION: u32 = 1;

/// One announcement slide as typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementSlide {
    /// Stays the same when slides are moved.
    #[serde(default)]
    pub id: String,
    /// The words, one line per line; a blank line separates announcements.
    #[serde(default)]
    pub text: String,
    /// Its own font, color, alignment and size instead of the
    /// announcements style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<TextStyle>,
}

/// `announcements/announcements.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Announcements {
    #[serde(default = "format_name")]
    pub format: String,
    #[serde(default = "format_version")]
    pub format_version: u32,
    #[serde(default)]
    pub slides: Vec<AnnouncementSlide>,
}

fn format_name() -> String {
    FORMAT_NAME.to_string()
}

fn format_version() -> u32 {
    FORMAT_VERSION
}

impl Default for Announcements {
    fn default() -> Self {
        Announcements {
            format: format_name(),
            format_version: FORMAT_VERSION,
            slides: Vec::new(),
        }
    }
}

impl Announcements {
    /// Reads the file; a missing file means no announcements. Missing or
    /// repeated ids are filled in.
    pub fn load(path: &Path) -> Result<Announcements, LibraryError> {
        let mut a: Announcements = read_json(path)?.unwrap_or_default();
        a.fill_ids();
        Ok(a)
    }

    pub fn save(&mut self, path: &Path) -> Result<(), LibraryError> {
        self.fill_ids();
        self.format = format_name();
        self.format_version = FORMAT_VERSION;
        write_json(path, self)
    }

    fn fill_ids(&mut self) {
        let mut seen = std::collections::HashSet::new();
        for s in &mut self.slides {
            if s.id.is_empty() || !seen.insert(s.id.clone()) {
                s.id = new_id();
                seen.insert(s.id.clone());
            }
        }
    }
}

/// The lines of a typed slide: surrounding blank lines dropped, runs of
/// blank lines kept as one.
fn lines_of(text: &str) -> Vec<SlideLine> {
    let mut out: Vec<SlideLine> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() && out.last().is_none_or(|l| l.text.is_empty()) {
            continue;
        }
        out.push(SlideLine::plain(line));
    }
    while out.last().is_some_and(|l| l.text.is_empty()) {
        out.pop();
    }
    out
}

/// Splits a slide's lines into pieces that each fit at 30 pt: between
/// announcements first, then between lines, then inside a long line.
fn pieces(lines: &[SlideLine], area: &TextBox) -> Vec<Vec<SlideLine>> {
    let min = area.floor();
    if fit::fits(lines, min, area) {
        return vec![lines.to_vec()];
    }
    // Between announcements (at blank lines).
    let blocks: Vec<Vec<SlideLine>> = lines
        .split(|l| l.text.is_empty())
        .filter(|b| !b.is_empty())
        .map(<[SlideLine]>::to_vec)
        .collect();
    if blocks.len() > 1 {
        let mut out: Vec<Vec<SlideLine>> = Vec::new();
        let mut current: Vec<SlideLine> = Vec::new();
        for block in blocks {
            let mut candidate = current.clone();
            if !candidate.is_empty() {
                candidate.push(SlideLine::plain(""));
            }
            candidate.extend(block.iter().cloned());
            if fit::fits(&candidate, min, area) {
                current = candidate;
            } else {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
                if fit::fits(&block, min, area) {
                    current = block;
                } else {
                    out.extend(pieces(&block, area));
                }
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
        return out;
    }
    // One announcement: a line too long on its own is broken at a full
    // stop or comma, then the lines are shared out between slides.
    let mut long: Vec<SlideLine> = Vec::new();
    for line in lines {
        long.extend(fit::split_long_verse(line, area));
    }
    fit::split_to_fit(&long, area)
}

/// The slides for all the announcements. A slide with its own style uses
/// it; the others use `style`. `look_of` turns a style into what the
/// renderer needs (full paths for font files).
pub fn styled_announcement_slides(
    announcements: &Announcements,
    base: &TextBox,
    style: &TextStyle,
    look_of: &dyn Fn(&TextStyle) -> TextLook,
) -> Presentation {
    let mut slides = Vec::new();
    let typed: Vec<_> = announcements
        .slides
        .iter()
        .map(|s| (lines_of(&s.text), s.style.as_ref().unwrap_or(style)))
        .filter(|(l, _)| !l.is_empty())
        .collect();
    for (n, (lines, slide_style)) in typed.iter().enumerate() {
        let area = &slide_style.text_box(*base);
        let text_look = look_of(slide_style);
        let parts = pieces(lines, area);
        let count = parts.len();
        for (p, part) in parts.into_iter().enumerate() {
            let size = fit::largest_fitting_size(&part, area).unwrap_or(area.floor());
            let label = if count > 1 {
                format!("Slide {} (part {} of {count})", n + 1, p + 1)
            } else {
                format!("Slide {}", n + 1)
            };
            slides.push(Slide {
                label,
                section: None,
                verse_number: None,
                content: OutputContent::Text {
                    lines: part,
                    size,
                    corner: None,
                    footer: None,
                    credit: None,
                    heading: None,
                    style: Default::default(),
                    text_look: text_look.clone(),
                },
            });
        }
    }
    Presentation {
        title: "Announcements".to_string(),
        slides,
    }
}

/// The announcement pages' file in the announcements folder.
pub const PAGES_FILE: &str = "announcements.rsfree";

/// The pages' title (it is not shown or changed).
pub const PAGES_TITLE: &str = "Announcements";

/// Where the typed text sat on the old announcement slides: the standard
/// text area (see [`TextBox::SLIDE`]), 120 px from each side and 90 px from
/// the top.
const TEXT_X: i32 = 120;
const TEXT_Y: i32 = 90;

/// The announcement pages. When there is no pages file yet, the typed
/// slides in `announcements.json` (if any) are turned into pages, which are
/// saved, so the operator finds the same announcements in the new editor.
pub fn load_pages(dir: &Path, style: &TextStyle) -> Result<FreeformSet, FreeformError> {
    let path = dir.join(PAGES_FILE);
    if path.exists() {
        return FreeformSet::load(&path);
    }
    let typed = Announcements::load(&dir.join("announcements.json")).unwrap_or_default();
    let set = pages_from_typed(&typed, style);
    if !set.pages.is_empty() {
        fs_create(dir)?;
        set.save(&path)?;
    }
    Ok(set)
}

fn fs_create(dir: &Path) -> Result<(), FreeformError> {
    std::fs::create_dir_all(dir).map_err(|e| FreeformError::Io {
        file: PAGES_FILE.to_string(),
        source: e,
    })
}

/// Saves the announcement pages.
pub fn save_pages(dir: &Path, set: &FreeformSet) -> Result<(), FreeformError> {
    fs_create(dir)?;
    let mut set = set.clone();
    set.title = PAGES_TITLE.to_string();
    set.save(&dir.join(PAGES_FILE))
}

/// Turns typed slides into pages that look as they did: the announcements
/// background, one text box in the standard text area, at the size the old
/// slides were fitted to (a slide too long for one was split, and makes one
/// page for each part).
pub fn pages_from_typed(typed: &Announcements, style: &TextStyle) -> FreeformSet {
    let mut set = FreeformSet::new(PAGES_TITLE);
    set.pages.clear();
    for slide in &typed.slides {
        let slide_style = slide.style.as_ref().unwrap_or(style);
        let one = Announcements {
            slides: vec![slide.clone()],
            ..Default::default()
        };
        let made =
            styled_announcement_slides(&one, &TextBox::SLIDE, style, &|_| TextLook::default());
        for part in made.slides {
            let OutputContent::Text { lines, size, .. } = part.content else {
                continue;
            };
            let text: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
            let mut page = crate::freeform::FreeformPage::blank();
            page.background = PageBackground::Usual;
            page.layers.push(Layer {
                id: new_id(),
                x: TEXT_X,
                y: TEXT_Y,
                width: TextBox::SLIDE.width as u32,
                height: TextBox::SLIDE.height as u32,
                opacity: 100,
                content: LayerContent::Text {
                    text: plain_to_rich(&text.join("\n")),
                    font: slide_style.font.clone(),
                    color: slide_style.color.clone(),
                    bold: slide_style.bold,
                    italic: slide_style.italic,
                    align: slide_style.align,
                    vertical: slide_style.vertical,
                    shadow: slide_style.shadow,
                    size,
                },
            });
            set.pages.push(page);
        }
    }
    set
}

/// The slides for the announcement pages: one per page, labeled
/// "Announcement 1" and so on. `usual` is the announcements background
/// from Settings, for pages that use it, and `default_slide` the default
/// slide, for pages built on it or using its background.
pub fn page_slides(
    set: &FreeformSet,
    usual: Option<&str>,
    default_slide: &crate::freeform::DefaultSlideFill,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    let mut set = set.clone();
    set.use_background(usual);
    set.use_default_slide(default_slide);
    let mut p = crate::freeform::freeform_slides(&set, resolve);
    p.title = PAGES_TITLE.to_string();
    for (i, slide) in p.slides.iter_mut().enumerate() {
        slide.label = format!("Announcement {}", i + 1);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slides for all the typed announcements, in the standard style.
    /// Each typed slide gets the largest size that fits (never below 30 pt);
    /// one that doesn't fit at 30 pt is split into parts. Empty slides are
    /// left out.
    fn announcement_slides(announcements: &Announcements, area: &TextBox) -> Presentation {
        styled_announcement_slides(announcements, area, &TextStyle::default(), &|_| {
            TextLook::default()
        })
    }
    use crate::fit::fits;

    fn typed(texts: &[&str]) -> Announcements {
        Announcements {
            slides: texts
                .iter()
                .map(|t| AnnouncementSlide {
                    id: String::new(),
                    text: t.to_string(),
                    style: None,
                })
                .collect(),
            ..Default::default()
        }
    }

    fn sizes_and_lines(p: &Presentation) -> Vec<(u32, Vec<String>)> {
        p.slides
            .iter()
            .map(|s| match &s.content {
                OutputContent::Text { lines, size, .. } => {
                    (*size, lines.iter().map(|l| l.text.clone()).collect())
                }
                other => panic!("not text: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn typed_slides_become_pages_once_and_keep_their_look() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("announcements");
        // No files: no pages, and nothing written.
        let set = load_pages(&dir, &TextStyle::default()).unwrap();
        assert!(set.pages.is_empty());
        assert!(!dir.join(PAGES_FILE).exists());
        let mut typed = typed(&["Potluck *after* church\n\nPrayer meeting", "  "]);
        typed.save(&dir.join("announcements.json")).unwrap();
        let set = load_pages(&dir, &TextStyle::default()).unwrap();
        assert_eq!(set.pages.len(), 1, "the empty slide is left out");
        let page = &set.pages[0];
        assert_eq!(page.background, PageBackground::Usual);
        let LayerContent::Text { text, size, .. } = &page.layers[0].content else {
            panic!("not text");
        };
        assert_eq!(text, "Potluck \\*after\\* church\n\nPrayer meeting");
        assert!(*size >= fit::MIN_SIZE);
        assert!(dir.join(PAGES_FILE).exists());
        // Later reads use the pages, even after the old file changes.
        typed.slides.push(typed.slides[0].clone());
        typed.save(&dir.join("announcements.json")).unwrap();
        let again = load_pages(&dir, &TextStyle::default()).unwrap();
        assert_eq!(again.pages.len(), 1);
        assert_eq!(again.pages[0].id, page.id);
    }

    #[test]
    fn pages_use_the_announcements_background() {
        let mut set = FreeformSet::new("x");
        set.pages[0].background = PageBackground::Usual;
        set.pages.push(crate::freeform::FreeformPage::blank());
        let resolve = |p: &str| Some(format!("/lib/{p}"));
        let p = page_slides(
            &set,
            Some("backgrounds/sky.jpg"),
            &Default::default(),
            &resolve,
        );
        assert_eq!(p.title, "Announcements");
        assert_eq!(p.slides[1].label, "Announcement 2");
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!("not freeform");
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/sky.jpg")
        );
        let p = page_slides(&set, None, &Default::default(), &resolve);
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!("not freeform");
        };
        assert_eq!(page.background, PageBackground::default());
    }

    #[test]
    fn plain_words_survive_rich_text() {
        use crate::freeform::{plain_to_rich, rich_to_plain};
        let plain = "Bring 2*3 dishes \\ more\n• not a bullet";
        let rich = plain_to_rich(plain);
        assert_eq!(rich, "Bring 2\\*3 dishes \\\\ more\n\\• not a bullet");
        assert_eq!(rich_to_plain(&rich), plain);
        assert_eq!(rich_to_plain("**Potluck** *today*"), "Potluck today");
        let underscores = "snake_case and __two__";
        let rich = plain_to_rich(underscores);
        assert_eq!(rich, "snake\\_case and \\_\\_two\\_\\_");
        assert_eq!(rich_to_plain(&rich), underscores);
        assert_eq!(
            rich_to_plain("__Underlined__ and a_b"),
            "Underlined and a_b"
        );
    }

    #[test]
    fn short_announcements_are_large_and_blank_lines_kept_once() {
        let a = typed(&[
            "\n  Potluck after church\n\n\n\nPrayer meeting Wednesday 7 pm\n\n",
            "   ",
            "Welcome!",
        ]);
        let p = announcement_slides(&a, &TextBox::SLIDE);
        let s = sizes_and_lines(&p);
        assert_eq!(s.len(), 2, "the empty slide is left out");
        assert_eq!(
            s[0].1,
            ["Potluck after church", "", "Prayer meeting Wednesday 7 pm"]
        );
        assert_eq!(s[1].1, ["Welcome!"]);
        assert_eq!(s[1].0, TextBox::SLIDE.max_size);
        assert_eq!(p.slides[0].label, "Slide 1");
        assert_eq!(p.slides[1].label, "Slide 2");
    }

    #[test]
    fn too_much_for_one_slide_is_split_between_announcements_and_never_below_30_pt() {
        let block = "Pathfinders meet on Sunday at the church hall. Bring a packed lunch, water and shoes for walking, and a coat in case it rains.";
        let text = [block; 8].join("\n\n");
        let p = announcement_slides(&typed(&[&text]), &TextBox::SLIDE);
        assert!(p.slides.len() > 1);
        for (size, lines) in sizes_and_lines(&p) {
            assert!(size >= fit::MIN_SIZE);
            let lines: Vec<SlideLine> = lines.iter().map(SlideLine::plain).collect();
            assert!(fits(&lines, size, &TextBox::SLIDE));
            // Never starts or ends with a blank line.
            assert!(!lines.first().unwrap().text.is_empty());
            assert!(!lines.last().unwrap().text.is_empty());
        }
        assert!(p.slides[0]
            .label
            .ends_with(&format!("(part 1 of {})", p.slides.len())));
    }

    #[test]
    fn one_very_long_announcement_is_split_inside() {
        let text = "The church board meets next week, and every member is welcome to come and share ideas for the new year. ".repeat(12);
        let p = announcement_slides(&typed(&[&text]), &TextBox::SLIDE);
        assert!(p.slides.len() > 1);
        for (size, lines) in sizes_and_lines(&p) {
            let lines: Vec<SlideLine> = lines.iter().map(SlideLine::plain).collect();
            assert!(fits(&lines, size, &TextBox::SLIDE));
        }
    }

    #[test]
    fn a_slide_can_have_its_own_style_and_size() {
        let mut a = typed(&["Potluck after church", "Welcome!"]);
        a.slides[1].style = Some(TextStyle {
            color: "#ffcc00".into(),
            size: Some(60),
            ..TextStyle::default()
        });
        let look_of = |s: &TextStyle| s.text_look(|_| None);
        let standard = TextStyle {
            max_size: 80,
            ..TextStyle::default()
        };
        let p = styled_announcement_slides(&a, &TextBox::SLIDE, &standard, &look_of);
        let got: Vec<(u32, String)> = p
            .slides
            .iter()
            .map(|s| match &s.content {
                OutputContent::Text {
                    size, text_look, ..
                } => (*size, text_look.color.clone()),
                _ => panic!(),
            })
            .collect();
        assert_eq!(got, [(80, "#ffffff".into()), (60, "#ffcc00".into())]);
    }

    #[test]
    fn a_fixed_size_splits_text_that_does_not_fit() {
        let text = "Pathfinders meet on Sunday at the church hall at ten.\n\nBring a packed lunch and water.\n\nWear shoes for walking.";
        let mut a = typed(&[text]);
        a.slides[0].style = Some(TextStyle {
            size: Some(150),
            ..TextStyle::default()
        });
        let p = styled_announcement_slides(&a, &TextBox::SLIDE, &TextStyle::default(), &|s| {
            s.text_look(|_| None)
        });
        assert!(p.slides.len() > 1);
        for (size, lines) in sizes_and_lines(&p) {
            assert_eq!(size, 150);
            let lines: Vec<SlideLine> = lines.iter().map(SlideLine::plain).collect();
            let area = TextBox::SLIDE.with_max(150);
            assert!(fits(
                &lines,
                150,
                &TextBox {
                    min_size: 150,
                    ..area
                }
            ));
        }
    }

    #[test]
    fn a_chosen_size_under_30_pt_is_used_as_it_is() {
        let lines: Vec<String> = (1..=20).map(|n| format!("Item {n}")).collect();
        let text = lines.join("\n");
        let mut a = typed(&[text.as_str()]);
        let auto = styled_announcement_slides(&a, &TextBox::SLIDE, &TextStyle::default(), &|s| {
            s.text_look(|_| None)
        });
        assert!(auto.slides.len() > 1, "twenty lines don't fit at 30 pt");
        a.slides[0].style = Some(TextStyle {
            size: Some(24),
            ..TextStyle::default()
        });
        let small = styled_announcement_slides(&a, &TextBox::SLIDE, &TextStyle::default(), &|s| {
            s.text_look(|_| None)
        });
        assert_eq!(small.slides.len(), 1);
        assert_eq!(sizes_and_lines(&small)[0].0, 24);
    }

    #[test]
    fn file_round_trips_and_ids_are_filled() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("announcements/announcements.json");
        assert_eq!(Announcements::load(&path).unwrap().slides.len(), 0);
        let mut a = typed(&["One", "Two"]);
        a.slides[1].id = "same".into();
        a.slides[0].id = "same".into();
        a.save(&path).unwrap();
        let back = Announcements::load(&path).unwrap();
        assert_eq!(back.slides.len(), 2);
        assert_ne!(back.slides[0].id, back.slides[1].id);
        assert_eq!(back.slides[1].text, "Two");
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(raw.contains("\"format\": \"remnantscreens-announcements\""));
    }
}
