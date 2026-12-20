//! The sermon slide: the sermon title and the speaker's name, on the
//! sermon template from Settings → Slide template formats → Sermon.
//!
//! The standard template is the default slide (its photo, and its logo,
//! heading and wording if wanted) with the title and speaker where [`SermonLook`] puts them, in the
//! default slide's font and color unless the template has its own. A church
//! that wants more can make the template a freeform page instead
//! (`settings/sermon.rsfree`), with `[Sermon title]` and `[Speaker]` typed
//! where the words go.

use std::path::Path;

use crate::fit::{wrapped_line_count, LINE_HEIGHT, MIN_SIZE};
use crate::freeform::{
    freeform_slides, plain_to_rich, BasePart, DefaultSlideFill, FreeformError, FreeformPage,
    FreeformSet, Layer, LayerContent, PageBackground, SlideBase,
};
use crate::look::{FontChoice, Look, SermonLook, SermonStyle, ShadowKind, TextPlace, Vertical};
use crate::schedule::new_id;
use crate::slides::Presentation;

/// The freeform sermon template, relative to the library.
pub const TEMPLATE_FILE: &str = "settings/sermon.rsfree";

/// Typed in a freeform template where the sermon title goes.
pub const TITLE_MARK: &str = "[Sermon title]";
/// Typed in a freeform template where the speaker's name goes.
pub const SPEAKER_MARK: &str = "[Speaker]";

/// The most lines a long title may take before it is made smaller (never
/// below 30 pt, or the size chosen if that is smaller).
const TITLE_LINES: usize = 3;

/// The font, color and shadow of the words: the template's own, or the
/// default slide's.
fn words_look(look: &Look, s: &SermonLook) -> (FontChoice, String, String, bool) {
    let d = &look.default_slide;
    let font = s.font.clone().unwrap_or_else(|| match &d.font {
        Some(path) if !path.is_empty() => FontChoice::File { path: path.clone() },
        _ => FontChoice::Standard,
    });
    let color = if s.color.trim().is_empty() {
        crate::look::safe_color(&d.color)
    } else {
        crate::look::safe_color(&s.color)
    };
    let speaker_color = if s.speaker_color.trim().is_empty() {
        color.clone()
    } else {
        crate::look::safe_color(&s.speaker_color)
    };
    let shadow = s.shadow.unwrap_or(d.shadow.kind != ShadowKind::None);
    (font, color, speaker_color, shadow)
}

fn lines_at(text: &str, size: u32, width: u32, font: &FontChoice) -> usize {
    wrapped_line_count(text, size as f64, width as f64 / font.width_scale(), 0.0)
}

/// A text layer for `text` at `place`, as tall as its lines. With `shrink`,
/// a long text is made smaller until it takes at most [`TITLE_LINES`].
#[allow(clippy::too_many_arguments)]
fn words_layer(
    text: &str,
    place: &TextPlace,
    font: &FontChoice,
    color: &str,
    bold: bool,
    italic: bool,
    shadow: bool,
    shrink: bool,
) -> Layer {
    let place = place.checked();
    let mut size = place.size;
    if shrink {
        let floor = size.min(MIN_SIZE);
        while size > floor && lines_at(text, size, place.width, font) > TITLE_LINES {
            size -= 2;
        }
        size = size.max(floor);
    }
    let lines = text
        .lines()
        .map(|l| lines_at(l, size, place.width, font))
        .sum::<usize>()
        .max(1);
    let height = (lines as f64 * size as f64 * LINE_HEIGHT).ceil() as u32;
    Layer {
        id: new_id(),
        x: place.x,
        y: place.y,
        width: place.width,
        height: height.min(1080),
        opacity: 100,
        content: LayerContent::Text {
            text: plain_to_rich(text),
            font: font.clone(),
            color: color.to_string(),
            bold,
            italic,
            align: place.align,
            vertical: Vertical::Top,
            shadow,
            size,
        },
    }
}

/// The page for the standard template: built on the default slide, showing
/// the default slide's logo, heading and wording where it puts them, each
/// only if the template says so, and the title and speaker on top. An empty
/// title or speaker is left out.
pub fn standard_page(look: &Look, title: &str, speaker: &str) -> FreeformPage {
    titled_page(look, &look.sermon_look, title, speaker)
}

/// [`standard_page`] laid out with `s`: the sermon template, or the
/// offering's or special music's format (0.8.0), which work the same way
/// with their heading in the title's place and their line in the
/// speaker's.
pub fn titled_page(look: &Look, s: &SermonLook, title: &str, speaker: &str) -> FreeformPage {
    let (font, color, speaker_color, shadow) = words_look(look, s);
    let mut page = FreeformPage::blank();
    page.background = match s.background.as_deref().filter(|p| !p.is_empty()) {
        Some(path) => PageBackground::file(path),
        None => PageBackground::DefaultSlide,
    };
    fn part<P>(show: bool) -> BasePart<P> {
        if show {
            BasePart::Follow
        } else {
            BasePart::Hidden
        }
    }
    page.base = Some(SlideBase {
        logo: part(s.show_logo),
        heading: part(s.show_heading),
        wording: part(s.show_wording),
        shown: None,
    });
    let title = title.trim();
    if !title.is_empty() {
        page.layers.push(words_layer(
            title,
            &s.title,
            &font,
            &color,
            s.title_bold,
            s.title_italic,
            shadow,
            true,
        ));
    }
    let speaker = speaker.trim();
    if !speaker.is_empty() {
        page.layers.push(words_layer(
            speaker,
            &s.speaker,
            &font,
            &speaker_color,
            s.speaker_bold,
            s.speaker_italic,
            shadow,
            false,
        ));
    }
    page
}

/// A freeform template to start from: the standard template as it is now,
/// with the marks where the words go.
pub fn starting_template(look: &Look) -> FreeformSet {
    let mut set = FreeformSet::new("Sermon");
    set.pages = vec![standard_page(look, TITLE_MARK, SPEAKER_MARK)];
    set
}

/// The freeform template in the library at `root`, or `None` when there is
/// none yet.
pub fn load_template(root: &Path) -> Result<Option<FreeformSet>, FreeformError> {
    let path = root.join(TEMPLATE_FILE);
    if !path.exists() {
        return Ok(None);
    }
    FreeformSet::load(&path).map(Some)
}

/// Saves the freeform template, keeping only its first page.
pub fn save_template(root: &Path, set: &FreeformSet) -> Result<(), FreeformError> {
    let mut set = set.clone();
    set.title = "Sermon".to_string();
    set.pages.truncate(1);
    let path = root.join(TEMPLATE_FILE);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| FreeformError::Io {
            file: TEMPLATE_FILE.to_string(),
            source: e,
        })?;
    }
    set.save(&path)
}

/// The template's first page with the marks replaced by the title and the
/// speaker's name.
pub fn fill_template(set: &FreeformSet, title: &str, speaker: &str) -> FreeformPage {
    let mut page = set
        .pages
        .first()
        .cloned()
        .unwrap_or_else(FreeformPage::blank);
    let (title, speaker) = (plain_to_rich(title.trim()), plain_to_rich(speaker.trim()));
    for layer in &mut page.layers {
        if let LayerContent::Text { text, .. } = &mut layer.content {
            *text = text
                .replace(TITLE_MARK, &title)
                .replace(SPEAKER_MARK, &speaker);
        }
    }
    page
}

/// The sermon's page as the template says: the freeform template when
/// Settings chose it and there is one, otherwise the standard template.
pub fn sermon_page(
    look: &Look,
    template: Option<&FreeformSet>,
    title: &str,
    speaker: &str,
) -> FreeformPage {
    match (look.sermon_look.style, template) {
        (SermonStyle::Freeform, Some(set)) if !set.pages.is_empty() => {
            fill_template(set, title, speaker)
        }
        _ => standard_page(look, title, speaker),
    }
}

/// The library files the sermon slide needs, relative to the library: the
/// default slide's photo, logo and font, the template's own background and
/// font, and a freeform template's files.
pub fn needed_files(look: &Look, template: Option<&FreeformSet>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let freeform = look.sermon_look.style == SermonStyle::Freeform;
    match template.filter(|_| freeform) {
        Some(set) => {
            out.push(TEMPLATE_FILE.to_string());
            out.extend(set.needed_files(look));
        }
        None => {
            let page = standard_page(look, "x", "x");
            let set = FreeformSet {
                pages: vec![page],
                ..FreeformSet::new("Sermon")
            };
            out.extend(set.needed_files(look));
        }
    }
    out.retain(|p| !p.is_empty());
    out.sort();
    out.dedup();
    out
}

/// The library files a slide laid out with `s` (an offering's or special
/// music's format) needs: the default slide's photo, logo and font, and the
/// format's own background and font.
pub fn titled_needed_files(look: &Look, s: &SermonLook) -> Vec<String> {
    let set = FreeformSet {
        pages: vec![titled_page(look, s, "x", "x")],
        ..FreeformSet::new("Slide")
    };
    let mut out = set.needed_files(look);
    out.retain(|p| !p.is_empty());
    out.sort();
    out.dedup();
    out
}

/// An offering or special music slide (0.8.0): `heading` and `line` laid
/// out with `s`, labeled with the heading. `own_background` is the schedule
/// part's own background, shown in place of the format's; `fill` is the
/// default slide.
pub fn titled_slides(
    look: &Look,
    s: &SermonLook,
    heading: &str,
    line: &str,
    own_background: Option<&str>,
    fill: &DefaultSlideFill,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    let mut page = titled_page(look, s, heading, line);
    if let Some(path) = own_background.filter(|p| !p.is_empty()) {
        page.background = PageBackground::file(path);
    }
    let mut set = FreeformSet::new(heading.trim());
    set.pages = vec![page];
    set.use_default_slide(fill);
    let mut p = freeform_slides(&set, resolve);
    p.title = heading.trim().to_string();
    for slide in &mut p.slides {
        slide.label = p.title.clone();
    }
    p
}

/// The sermon's one slide, labeled with its title. `own_background` is the
/// schedule part's own background (relative to the library), shown in place
/// of the template's; `fill` is the default slide, for the template built on
/// it; `resolve` makes full paths.
pub fn sermon_slides(
    look: &Look,
    template: Option<&FreeformSet>,
    title: &str,
    speaker: &str,
    own_background: Option<&str>,
    fill: &DefaultSlideFill,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    let mut page = sermon_page(look, template, title, speaker);
    if let Some(path) = own_background.filter(|p| !p.is_empty()) {
        page.background = PageBackground::file(path);
    }
    let mut set = FreeformSet::new("Sermon");
    set.pages = vec![page];
    set.use_default_slide(fill);
    let mut p = freeform_slides(&set, resolve);
    let label = if title.trim().is_empty() {
        "Sermon".to_string()
    } else {
        title.trim().to_string()
    };
    p.title = label.clone();
    for slide in &mut p.slides {
        slide.label = label.clone();
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Align;
    use crate::output::OutputContent;

    fn words(page: &FreeformPage) -> Vec<(String, u32, bool, String)> {
        page.layers
            .iter()
            .filter_map(|l| match &l.content {
                LayerContent::Text {
                    text,
                    size,
                    bold,
                    color,
                    ..
                } => Some((text.clone(), *size, *bold, color.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_standard_template_follows_the_default_slide() {
        let mut look = Look::default();
        look.default_slide.color = "#FFEEDD".into();
        look.default_slide.font = Some("settings/fonts/Church.otf".into());
        let page = standard_page(&look, "Living hope", "Pastor Jones");
        assert_eq!(page.background, PageBackground::DefaultSlide);
        let base = page.base.as_ref().unwrap();
        assert_eq!(base.logo, BasePart::Follow);
        assert_eq!(base.heading, BasePart::Hidden);
        assert_eq!(base.wording, BasePart::Hidden);
        let w = words(&page);
        assert_eq!(w[0], ("Living hope".into(), 100, true, "#ffeedd".into()));
        assert_eq!(w[1], ("Pastor Jones".into(), 56, false, "#ffeedd".into()));
        let LayerContent::Text { font, shadow, .. } = &page.layers[0].content else {
            panic!()
        };
        assert_eq!(
            *font,
            FontChoice::File {
                path: "settings/fonts/Church.otf".into()
            }
        );
        assert!(*shadow);
        // The title sits where the default slide's heading would.
        assert_eq!((page.layers[0].x, page.layers[0].y), (120, 500));
    }

    #[test]
    fn the_template_can_change_place_look_and_background() {
        let mut look = Look::default();
        let s = &mut look.sermon_look;
        s.title = TextPlace {
            x: 100,
            y: 200,
            width: 900,
            size: 80,
            align: Align::Left,
        };
        s.show_logo = false;
        s.show_heading = true;
        s.show_wording = true;
        s.color = "#112233".into();
        s.speaker_color = "#445566".into();
        s.font = Some(FontChoice::Serif);
        s.shadow = Some(false);
        s.background = Some("backgrounds/Sermon.jpg".into());
        let page = standard_page(&look, "Living hope", "");
        assert_eq!(
            page.background,
            PageBackground::file("backgrounds/Sermon.jpg")
        );
        let base = page.base.as_ref().unwrap();
        assert_eq!(base.logo, BasePart::Hidden);
        assert_eq!(base.heading, BasePart::Follow, "the heading can be shown");
        assert_eq!(base.wording, BasePart::Follow, "the wording can be shown");
        assert_eq!(page.layers.len(), 1, "no speaker, no speaker box");
        let l = &page.layers[0];
        assert_eq!((l.x, l.y, l.width), (100, 200, 900));
        let LayerContent::Text {
            font,
            color,
            shadow,
            align,
            ..
        } = &l.content
        else {
            panic!()
        };
        assert_eq!(*font, FontChoice::Serif);
        assert_eq!(color, "#112233");
        assert!(!shadow);
        assert_eq!(*align, Align::Left);
    }

    #[test]
    fn a_long_title_gets_smaller_but_not_below_30_pt() {
        let look = Look::default();
        let long = "When the storms of life are raging and every wave seems higher than the last, the Lord who calmed the sea still speaks peace to every troubled heart";
        let page = standard_page(&look, long, "");
        let w = words(&page);
        assert!(w[0].1 < 100);
        assert!(w[0].1 >= MIN_SIZE);
        let LayerContent::Text { .. } = &page.layers[0].content else {
            panic!()
        };
        assert!(page.layers[0].height <= 1080);
    }

    #[test]
    fn a_freeform_template_gets_the_words_in_place_of_the_marks() {
        let mut look = Look::default();
        let template = starting_template(&look);
        let w = words(&template.pages[0]);
        assert_eq!(w[0].0, "[Sermon title]");
        assert_eq!(w[1].0, "[Speaker]");
        // Not used until Settings says freeform.
        let page = sermon_page(&look, Some(&template), "Grace *alone*", "Ann");
        assert_eq!(words(&page)[0].0, "Grace \\*alone\\*");
        look.sermon_look.style = SermonStyle::Freeform;
        let mut custom = template.clone();
        if let LayerContent::Text { text, .. } = &mut custom.pages[0].layers[0].content {
            *text = "**Today:** [Sermon title]".into();
        }
        let page = sermon_page(&look, Some(&custom), "Grace", "Ann");
        assert_eq!(words(&page)[0].0, "**Today:** Grace");
        assert_eq!(words(&page)[1].0, "Ann");
        // With no template file yet, the standard one is used.
        let page = sermon_page(&look, None, "Grace", "Ann");
        assert_eq!(words(&page)[0].0, "Grace");
    }

    #[test]
    fn the_template_file_keeps_one_page() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(load_template(tmp.path()).unwrap().is_none());
        let mut set = starting_template(&Look::default());
        set.pages.push(FreeformPage::blank());
        save_template(tmp.path(), &set).unwrap();
        let back = load_template(tmp.path()).unwrap().unwrap();
        assert_eq!(back.pages.len(), 1);
        assert_eq!(back.pages[0].layers.len(), 2);
    }

    #[test]
    fn offering_and_special_music_have_their_own_formats() {
        let mut look = Look::default();
        look.default_slide.background = Some("backgrounds/Winter.jpg".into());
        look.default_slide.color = "#FFEEDD".into();
        look.offering_look.title.y = 300;
        look.offering_look.speaker.y = 450;
        look.offering_look.show_logo = false;
        look.offering_look.show_wording = true;
        look.offering_look.color = "#112233".into();
        look.offering_look.background = Some("backgrounds/Offering.jpg".into());
        let fill = look.default_slide_fill("First Church");
        let resolve = |p: &str| Some(format!("/lib/{p}"));
        let item = crate::items::ItemRef::Offering {
            designation: "Local Church Budget".into(),
        };
        let (heading, line) = item.titled_words().unwrap();
        let format = item.titled_look(&look).unwrap();
        let p = titled_slides(&look, format, heading, line, None, &fill, &resolve);
        assert_eq!(p.title, "Offering");
        assert_eq!(p.slides[0].label, "Offering");
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!()
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/Offering.jpg")
        );
        let base = page.base.as_ref().unwrap();
        assert_eq!(base.logo, BasePart::Hidden);
        assert_eq!(base.wording, BasePart::Follow);
        let w = words(page);
        assert_eq!(w[0].0, "Offering");
        assert_eq!(w[0].3, "#112233");
        assert_eq!(w[1].0, "Local Church Budget");
        assert_eq!((page.layers[0].y, page.layers[1].y), (300, 450));
        // A part's own background wins over the format's.
        let p = titled_slides(
            &look,
            format,
            heading,
            line,
            Some("backgrounds/Own.jpg"),
            &fill,
            &resolve,
        );
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!()
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/Own.jpg")
        );
        // Special music keeps the untouched default format: the logo, the
        // default slide's photo and color, and its heading alone when no
        // one is named.
        let music = crate::items::ItemRef::SpecialMusic {
            performer: String::new(),
        };
        let (heading, line) = music.titled_words().unwrap();
        let format = music.titled_look(&look).unwrap();
        let p = titled_slides(&look, format, heading, line, None, &fill, &resolve);
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!()
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/Winter.jpg")
        );
        assert_eq!(page.base.as_ref().unwrap().logo, BasePart::Follow);
        let w = words(page);
        assert_eq!(w.len(), 1);
        assert_eq!(
            (w[0].0.as_str(), w[0].3.as_str()),
            ("Special Music", "#ffeedd")
        );
        // The files each needs.
        assert!(titled_needed_files(&look, &look.offering_look)
            .contains(&"backgrounds/Offering.jpg".to_string()));
        assert!(titled_needed_files(&look, &look.special_music_look)
            .contains(&"backgrounds/Winter.jpg".to_string()));
    }

    #[test]
    fn slides_are_labeled_and_filled_for_the_screen() {
        let mut look = Look::default();
        look.default_slide.background = Some("backgrounds/Winter.jpg".into());
        let fill = look.default_slide_fill("First Church");
        let resolve = |p: &str| Some(format!("/lib/{p}"));
        let p = sermon_slides(&look, None, "Living hope", "Ann", None, &fill, &resolve);
        assert_eq!(p.slides.len(), 1);
        assert_eq!(p.slides[0].label, "Living hope");
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!()
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/Winter.jpg")
        );
        let shown = page.base.as_ref().unwrap().shown.as_ref().unwrap();
        assert_eq!(shown.heading, "First Church");
        let p = sermon_slides(
            &look,
            None,
            "  ",
            "",
            Some("backgrounds/Own.jpg"),
            &fill,
            &resolve,
        );
        assert_eq!(p.slides[0].label, "Sermon");
        let OutputContent::Freeform { page, .. } = &p.slides[0].content else {
            panic!()
        };
        assert_eq!(
            page.background,
            PageBackground::file("/lib/backgrounds/Own.jpg")
        );
    }

    #[test]
    fn needed_files_follow_the_template() {
        let mut look = Look::default();
        look.default_slide.background = Some("backgrounds/Winter.jpg".into());
        look.default_slide.logo = Some("settings/logo.png".into());
        assert_eq!(
            needed_files(&look, None),
            ["backgrounds/Winter.jpg", "settings/logo.png"]
        );
        look.sermon_look.style = SermonStyle::Freeform;
        let mut template = FreeformSet::new("Sermon");
        template.pages[0].layers.push(Layer {
            id: "p".into(),
            x: 0,
            y: 0,
            width: 100,
            height: 100,
            opacity: 100,
            content: LayerContent::Picture {
                path: "freeform/pictures/cross.png".into(),
            },
        });
        assert_eq!(
            needed_files(&look, Some(&template)),
            ["freeform/pictures/cross.png", TEMPLATE_FILE]
        );
    }
}
