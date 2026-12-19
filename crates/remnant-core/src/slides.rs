//! Turning hymns, songs and Bible passages into slides.
//!
//! A [`Presentation`] is the list of slides for one item, already fitted to
//! the screen by [`crate::fit`]:
//!
//! - A hymn or song gets one slide per section (verse, refrain…), in the
//!   order the file lists them. A section too long for one slide at 30 pt is
//!   split into parts. Every slide of the song uses the same font size.
//! - A Bible passage is grouped into slides between verses. The reference is
//!   on every slide.

use serde::{Deserialize, Serialize};

use crate::bible::Passage;
use crate::fit::{self, TextBox};
use crate::look::CreditPlacement;
use crate::output::{OutputContent, SlideHeading, SlideLine, SlideStyle, TextLook};
use crate::song::{SectionKind, Song};

/// Preferred size for Bible text in px. Verses are grouped so each slide
/// fits at this size; short passages may still grow larger.
pub const BIBLE_PREFERRED_SIZE: u32 = 64;

/// One slide of a presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    /// What the operator sees in the slide list, e.g. "Verse 2", "Refrain",
    /// "Verse 3 (part 2 of 2)" or "16–18".
    pub label: String,
    /// For songs: which section of the song this slide comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<usize>,
    /// For songs: the verse number, used by the number-key shortcuts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verse_number: Option<u32>,
    pub content: OutputContent,
}

/// All the slides of one item, ready to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Presentation {
    /// Shown to the operator, e.g. "73 Holy, Holy, Holy" or "John 3:16–18 KJV".
    pub title: String,
    pub slides: Vec<Slide>,
}

impl Presentation {
    /// The index of the first slide of verse `n` (for the number keys).
    pub fn first_slide_of_verse(&self, n: u32) -> Option<usize> {
        self.slides.iter().position(|s| s.verse_number == Some(n))
    }
}

impl Presentation {
    /// Gives every slide the same background and transition.
    pub fn set_style(&mut self, style: &SlideStyle) {
        for slide in &mut self.slides {
            if let Some(s) = slide.content.style_mut() {
                *s = style.clone();
            }
        }
    }

    /// Gives every text slide the same font, color and alignment.
    pub fn set_text_look(&mut self, look: &TextLook) {
        for slide in &mut self.slides {
            if let OutputContent::Text { text_look, .. } = &mut slide.content {
                *text_look = look.clone();
            }
        }
    }

    /// Puts the corner label (the hymn number) at `spot` on every slide.
    pub fn set_corner_spot(&mut self, spot: crate::look::Spot) {
        for slide in &mut self.slides {
            if let OutputContent::Text { text_look, .. } = &mut slide.content {
                text_look.corner_spot = spot;
            }
        }
    }

    /// Puts the footer (the Bible reference) at `spot` on every slide.
    pub fn set_footer_spot(&mut self, spot: crate::look::Spot) {
        for slide in &mut self.slides {
            if let OutputContent::Text { text_look, .. } = &mut slide.content {
                text_look.footer_spot = spot;
            }
        }
    }

    /// Takes the corner label (the hymn number) off every slide.
    pub fn clear_corner(&mut self) {
        for slide in &mut self.slides {
            if let OutputContent::Text { corner, .. } = &mut slide.content {
                *corner = None;
            }
        }
    }

    /// Puts the song's credit line on its first or last slide, per
    /// `placement`, and takes it off every other slide.
    pub fn set_credit(&mut self, credit: Option<String>, placement: CreditPlacement) {
        let target = match placement {
            CreditPlacement::First => Some(0),
            CreditPlacement::Last => self.slides.len().checked_sub(1),
            CreditPlacement::Off => None,
        };
        for (i, slide) in self.slides.iter_mut().enumerate() {
            if let OutputContent::Text { credit: c, .. } = &mut slide.content {
                *c = if Some(i) == target {
                    credit.clone()
                } else {
                    None
                };
            }
        }
    }
}

/// The default slide in the standard layout. `logo` and `font` are full
/// paths on this computer.
pub fn default_slide(
    heading: &str,
    wording: &[String],
    logo: Option<String>,
    font: Option<String>,
) -> Presentation {
    default_slide_laid_out(heading, wording, logo, font, "", None, &Default::default())
}

/// The default slide from the same base freeform pages are built on, so the
/// two always match. `resolve` turns a library path into a full path on
/// this computer (`None` when the file isn't there: it is left off).
pub fn default_slide_from(
    base: &crate::freeform::DefaultSlideBase,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    default_slide_laid_out(
        &base.heading,
        &base.wording,
        base.logo.as_deref().and_then(resolve),
        base.font.as_deref().and_then(resolve),
        &base.color,
        base.layout.as_ref(),
        &base.shadow,
    )
}

/// The default slide with other words: `title` in place of its heading and
/// `line` (if any) in place of its wording, with the same logo, font, color,
/// layout and shadow. The offering and special music slides (0.8.0) are
/// made this way, so they always look like the church's default slide.
pub fn titled_default_slide(
    base: &crate::freeform::DefaultSlideBase,
    title: &str,
    line: &str,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Presentation {
    let mut base = base.clone();
    base.heading = title.trim().to_string();
    base.wording = Some(line.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .into_iter()
        .collect();
    let mut p = default_slide_from(&base, resolve);
    p.title = base.heading.clone();
    for slide in &mut p.slides {
        slide.label = base.heading.clone();
    }
    p
}

/// The default slide with a color for its words and, optionally, the
/// church's own layout (kept on the stage and at least 30 pt).
pub fn default_slide_laid_out(
    heading: &str,
    wording: &[String],
    logo: Option<String>,
    font: Option<String>,
    color: &str,
    layout: Option<&crate::look::DefaultLayout>,
    shadow: &crate::look::TextShadow,
) -> Presentation {
    Presentation {
        title: "Default slide".to_string(),
        slides: vec![Slide {
            label: "Default slide".to_string(),
            section: None,
            verse_number: None,
            content: OutputContent::DefaultSlide {
                heading: heading.trim().to_string(),
                wording: wording
                    .iter()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect(),
                logo,
                font,
                color: crate::look::safe_color(color),
                layout: layout.map(|l| l.checked()),
                shadow: shadow.checked(),
                style: SlideStyle::default(),
            },
        }],
    }
}

/// Slides for a hymn or song: one size for the whole song.
pub fn song_slides(song: &Song, area: &TextBox) -> Presentation {
    song_slides_titled(song, area, false)
}

/// Slides for a hymn or song, with its name at the top of the first slide
/// when `title` is true. The first slide has less room for words, and the
/// song still uses one size throughout.
pub fn song_slides_titled(song: &Song, area: &TextBox, title: bool) -> Presentation {
    let heading = (title && !song.title.trim().is_empty()).then(|| {
        let text = song.title.trim().to_string();
        let (size, space) = fit::heading_size(&text, area);
        SlideHeading { text, size, space }
    });
    let first_area = TextBox {
        height: (area.height - heading.as_ref().map_or(0.0, |h| h.space as f64)).max(0.0),
        ..*area
    };
    // Split each section into pieces that fit at the minimum size. The
    // first section is split to fit under the heading.
    let mut pieces: Vec<(usize, usize, usize, Vec<SlideLine>)> = Vec::new(); // (section, part, parts, lines)
    for (i, section) in song.sections.iter().enumerate() {
        let lines: Vec<SlideLine> = section.lines.iter().map(SlideLine::plain).collect();
        let parts = fit::split_to_fit(&lines, if i == 0 { &first_area } else { area });
        let count = parts.len();
        for (p, part) in parts.into_iter().enumerate() {
            pieces.push((i, p + 1, count, part));
        }
    }
    let groups: Vec<(&[SlideLine], &TextBox)> = pieces
        .iter()
        .enumerate()
        .map(|(n, p)| (p.3.as_slice(), if n == 0 { &first_area } else { area }))
        .collect();
    let size = fit::common_size_in(&groups);
    let corner = song.number.map(|n| n.to_string());
    let slides = pieces
        .into_iter()
        .enumerate()
        .map(|(n, (i, part, parts, lines))| {
            let section = &song.sections[i];
            let label = if parts > 1 {
                format!("{} (part {part} of {parts})", section.label)
            } else {
                section.label.clone()
            };
            Slide {
                label,
                section: Some(i),
                verse_number: (section.kind == SectionKind::Verse && part == 1)
                    .then_some(section.number)
                    .flatten(),
                content: OutputContent::Text {
                    lines,
                    size,
                    corner: corner.clone(),
                    footer: None,
                    credit: None,
                    heading: if n == 0 { heading.clone() } else { None },
                    style: Default::default(),
                    text_look: Default::default(),
                },
            }
        })
        .collect();
    let title = match song.number {
        Some(n) => format!("{n} {}", song.title),
        None => song.title.clone(),
    };
    Presentation { title, slides }
}

/// Slides for a Bible passage. Verse numbers are shown (superscript) when the
/// passage has more than one verse.
pub fn passage_slides(passage: &Passage, area: &TextBox) -> Presentation {
    let numbered = passage.verses.len() > 1;
    let first_chapter = passage.verses.first().map(|v| v.chapter);
    let lines: Vec<SlideLine> = passage
        .verses
        .iter()
        .map(|v| {
            let verse = numbered.then(|| {
                if Some(v.chapter) != first_chapter && v.verse == 1 {
                    format!("{}:{}", v.chapter, v.verse)
                } else {
                    v.verse.to_string()
                }
            });
            SlideLine {
                verse,
                text: v.text.clone(),
            }
        })
        .collect();
    let pages = fit::group_verses(&lines, BIBLE_PREFERRED_SIZE, area);
    let size = fit::common_size(&pages, area);
    let footer = format!("{} {}", passage.reference, passage.version);

    // Label each slide with the verses on it. A piece of a split verse has
    // no number and belongs to the verse before it.
    let mut next: usize = 0; // index into passage.verses of the next numbered verse
    let mut slides = Vec::new();
    for (page_index, page) in pages.into_iter().enumerate() {
        let owners: Vec<usize> = page
            .iter()
            .map(|line| {
                if !numbered {
                    0
                } else if line.verse.is_some() {
                    next += 1;
                    next - 1
                } else {
                    next.saturating_sub(1)
                }
            })
            .collect();
        let first = &passage.verses[owners[0]];
        let last = &passage.verses[owners[owners.len() - 1]];
        let mut label = if owners[0] == owners[owners.len() - 1] {
            format!("{}:{}", first.chapter, first.verse)
        } else if first.chapter == last.chapter {
            format!("{}:{}–{}", first.chapter, first.verse, last.verse)
        } else {
            format!(
                "{}:{}–{}:{}",
                first.chapter, first.verse, last.chapter, last.verse
            )
        };
        let continued = if numbered {
            page[0].verse.is_none()
        } else {
            page_index > 0
        };
        if continued {
            label.push_str(" (continued)");
        }
        slides.push(Slide {
            label,
            section: None,
            verse_number: None,
            content: OutputContent::Text {
                lines: page,
                size,
                corner: None,
                footer: Some(footer.clone()),
                credit: None,
                heading: None,
                style: Default::default(),
                text_look: Default::default(),
            },
        });
    }
    Presentation {
        title: footer,
        slides,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::Bible;
    use crate::fit::{fits, MIN_SIZE};
    use crate::song::parse_song;

    fn text_of(slide: &Slide) -> (&[SlideLine], u32, Option<&str>, Option<&str>) {
        match &slide.content {
            OutputContent::Text {
                lines,
                size,
                corner,
                footer,
                ..
            } => (lines, *size, corner.as_deref(), footer.as_deref()),
            other => panic!("not text: {other:?}"),
        }
    }

    // Made-up words, written for these tests.
    const SONG: &str = "Morning Light\n\nVerse 1\nMorning light is breaking,\nAll the hills awaking.\n\nRefrain\nSing, O sing!\nPraise the King!\nSing, O sing!\nPraise the King of all the earth and sky and sea!\n\nVerse 2\nEvening shadows falling,\nStill His voice is calling.\n";

    #[test]
    fn a_titled_default_slide_keeps_the_default_slides_look() {
        let base = crate::freeform::DefaultSlideBase {
            heading: "Example Church".into(),
            wording: vec!["Welcome".into(), "Happy Sabbath".into()],
            logo: Some("settings/logo.png".into()),
            font: Some("settings/fonts/Church.otf".into()),
            color: "#ffeedd".into(),
            layout: Some(crate::look::DefaultLayout::default()),
            shadow: Default::default(),
        };
        let resolve = |p: &str| Some(format!("/library/{p}"));
        let p = titled_default_slide(&base, " Offering ", " Local Church Budget ", &resolve);
        assert_eq!(p.title, "Offering");
        assert_eq!(p.slides.len(), 1);
        assert_eq!(p.slides[0].label, "Offering");
        let plain = default_slide_from(&base, &resolve);
        let OutputContent::DefaultSlide {
            heading,
            wording,
            logo,
            font,
            color,
            layout,
            ..
        } = &p.slides[0].content
        else {
            panic!("not a default slide")
        };
        assert_eq!(heading, "Offering");
        assert_eq!(wording, &["Local Church Budget"]);
        let OutputContent::DefaultSlide {
            logo: l2,
            font: f2,
            color: c2,
            layout: lay2,
            ..
        } = &plain.slides[0].content
        else {
            panic!("not a default slide")
        };
        assert_eq!((logo, font, color, layout), (l2, f2, c2, lay2));
        assert_eq!(logo.as_deref(), Some("/library/settings/logo.png"));
        // With nothing to say under it, the title stands alone.
        let p = titled_default_slide(&base, "Special Music", "  ", &resolve);
        let OutputContent::DefaultSlide {
            heading, wording, ..
        } = &p.slides[0].content
        else {
            panic!("not a default slide")
        };
        assert_eq!(heading, "Special Music");
        assert!(wording.is_empty());
    }

    #[test]
    fn default_slide_drops_empty_lines_and_takes_a_style() {
        let mut p = default_slide(
            " Example Church ",
            &["Welcome".into(), "  ".into(), "Sabbath School 9:30".into()],
            Some("/lib/settings/logo.png".into()),
            None,
        );
        assert_eq!(p.slides.len(), 1);
        let style = SlideStyle {
            background: Some("/lib/backgrounds/winter.jpg".into()),
            transition: crate::output::Transition {
                kind: crate::output::TransitionKind::Fade,
                millis: 1000,
            },
            tone: None,
        };
        p.set_style(&style);
        let OutputContent::DefaultSlide {
            heading,
            wording,
            style: got,
            ..
        } = &p.slides[0].content
        else {
            panic!("a default slide");
        };
        assert_eq!(heading, "Example Church");
        assert_eq!(wording, &["Welcome", "Sabbath School 9:30"]);
        assert_eq!(got, &style);
    }

    #[test]
    fn one_slide_per_section_with_number_in_corner() {
        let song = parse_song(SONG, Some("901 - Morning Light.txt")).unwrap();
        let p = song_slides(&song, &TextBox::SLIDE);
        assert_eq!(p.title, "901 Morning Light");
        let labels: Vec<_> = p.slides.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["Verse 1", "Refrain", "Verse 2"]);
        for s in &p.slides {
            assert_eq!(text_of(s).2, Some("901"));
        }
        assert_eq!(p.first_slide_of_verse(2), Some(2));
        assert_eq!(p.first_slide_of_verse(3), None);
    }

    #[test]
    fn the_title_goes_on_the_first_slide_and_the_song_keeps_one_size() {
        let song = parse_song(SONG, Some("901 - Morning Light.txt")).unwrap();
        let plain = song_slides(&song, &TextBox::SLIDE);
        let titled = song_slides_titled(&song, &TextBox::SLIDE, true);
        assert_eq!(plain.slides.len(), titled.slides.len());
        let heading = |s: &Slide| match &s.content {
            OutputContent::Text { heading, .. } => heading.clone(),
            _ => None,
        };
        let h = heading(&titled.slides[0]).expect("a heading on slide 1");
        assert_eq!(h.text, "Morning Light");
        assert!(h.size >= MIN_SIZE && h.size <= fit::HEADING_MAX);
        assert!(titled.slides[1..].iter().all(|s| heading(s).is_none()));
        assert!(plain.slides.iter().all(|s| heading(s).is_none()));
        let sizes: std::collections::HashSet<u32> = titled
            .slides
            .iter()
            .map(|s| match &s.content {
                OutputContent::Text { size, .. } => *size,
                _ => 0,
            })
            .collect();
        assert_eq!(sizes.len(), 1, "one size for the whole song");
        // The first slide's words fit in the room left under the title.
        let OutputContent::Text { lines, size, .. } = &titled.slides[0].content else {
            panic!()
        };
        let room = TextBox {
            height: TextBox::SLIDE.height - h.space as f64,
            ..TextBox::SLIDE
        };
        assert!(fits(lines, *size, &room));
    }

    #[test]
    fn a_long_first_verse_under_a_title_is_split_and_never_below_30_pt() {
        let verse: Vec<String> = (1..=15)
            .map(|i| format!("Line number {i} of a long first verse that runs on"))
            .collect();
        let text = format!(
            "Long Song\n\nVerse 1\n{}\n\nVerse 2\nShort\n",
            verse.join("\n")
        );
        let song = parse_song(&text, Some("950 - Long Song.txt")).unwrap();
        let p = song_slides_titled(&song, &TextBox::SLIDE, true);
        // 15 lines fit at 30 pt on a slide of their own, but not under the title.
        assert_eq!(song_slides(&song, &TextBox::SLIDE).slides.len(), 2);
        assert_eq!(p.slides.len(), 3);
        assert_eq!(p.slides[0].label, "Verse 1 (part 1 of 2)");
        for (n, s) in p.slides.iter().enumerate() {
            let OutputContent::Text {
                lines,
                size,
                heading,
                ..
            } = &s.content
            else {
                panic!()
            };
            assert!(*size >= MIN_SIZE);
            let room = TextBox {
                height: TextBox::SLIDE.height - heading.as_ref().map_or(0, |h| h.space) as f64,
                ..TextBox::SLIDE
            };
            assert!(fits(lines, *size, &room), "slide {n} fits");
        }
    }

    #[test]
    fn a_very_long_title_wraps_at_30_pt() {
        let (size, space) = fit::heading_size(&"Wonderful ".repeat(30), &TextBox::SLIDE);
        assert_eq!(size, MIN_SIZE);
        assert!(space > (MIN_SIZE as f64 * fit::LINE_HEIGHT) as u32 + fit::HEADING_GAP);
        let (size, _) = fit::heading_size("Amazing Grace", &TextBox::SLIDE);
        assert_eq!(size, fit::HEADING_MAX);
    }

    #[test]
    fn credit_goes_on_first_or_last_slide_only() {
        let song = parse_song(SONG, Some("901 - Morning Light.txt")).unwrap();
        let mut p = song_slides(&song, &TextBox::SLIDE);
        let credits = |p: &Presentation| -> Vec<bool> {
            p.slides
                .iter()
                .map(|s| {
                    matches!(
                        &s.content,
                        OutputContent::Text {
                            credit: Some(_),
                            ..
                        }
                    )
                })
                .collect()
        };
        p.set_credit(Some("Words: A".into()), CreditPlacement::First);
        assert_eq!(credits(&p), [true, false, false]);
        p.set_credit(Some("Words: A".into()), CreditPlacement::Last);
        assert_eq!(credits(&p), [false, false, true]);
        p.set_credit(Some("Words: A".into()), CreditPlacement::Off);
        assert_eq!(credits(&p), [false, false, false]);
    }

    #[test]
    fn one_font_size_for_the_whole_song() {
        let song = parse_song(SONG, Some("901 - Morning Light.txt")).unwrap();
        let p = song_slides(&song, &TextBox::SLIDE);
        let sizes: Vec<u32> = p.slides.iter().map(|s| text_of(s).1).collect();
        assert!(sizes.windows(2).all(|w| w[0] == w[1]), "{sizes:?}");
        // The size is set by the longest section (the refrain), and is the
        // largest at which it fits.
        let refrain = text_of(&p.slides[1]).0;
        assert!(fits(refrain, sizes[0], &TextBox::SLIDE));
        assert!(
            sizes[0] == TextBox::SLIDE.max_size || !fits(refrain, sizes[0] + 1, &TextBox::SLIDE)
        );
    }

    #[test]
    fn very_long_section_is_split_and_never_below_30_pt() {
        let mut text = String::from("Long Song\n\nVerse 1\n");
        for i in 0..40 {
            text.push_str(&format!(
                "This is line number {i} of a very long verse indeed\n"
            ));
        }
        text.push_str("\nVerse 2\nShort\n");
        let song = parse_song(&text, None).unwrap();
        let p = song_slides(&song, &TextBox::SLIDE);
        assert!(p.slides.len() >= 3);
        assert!(p.slides[0].label.starts_with("Verse 1 (part 1 of"));
        assert_eq!(p.slides[0].verse_number, Some(1));
        assert_eq!(p.slides[1].verse_number, None);
        for s in &p.slides {
            let (lines, size, _, _) = text_of(s);
            assert!(size >= MIN_SIZE);
            assert!(fits(lines, size, &TextBox::SLIDE), "{}", s.label);
        }
        // Every line is still there, in order.
        let all: Vec<String> = p.slides[..p.slides.len() - 1]
            .iter()
            .flat_map(|s| text_of(s).0.iter().map(|l| l.text.clone()))
            .collect();
        assert_eq!(all, song.sections[0].lines);
    }

    #[test]
    fn passage_slides_carry_reference_and_superscript_numbers() {
        let passage = Bible::kjv().lookup("Ps 23").unwrap();
        let p = passage_slides(&passage, &TextBox::SLIDE);
        assert!(!p.slides.is_empty());
        let size = text_of(&p.slides[0]).1;
        let mut numbers = Vec::new();
        for s in &p.slides {
            let (lines, sz, _, footer) = text_of(s);
            assert_eq!(footer, Some("Psalm 23 KJV"));
            assert_eq!(sz, size);
            assert!(sz >= MIN_SIZE);
            assert!(fits(lines, sz, &TextBox::SLIDE));
            numbers.extend(lines.iter().filter_map(|l| l.verse.clone()));
        }
        let expected: Vec<String> = (1..=6).map(|n| n.to_string()).collect();
        assert_eq!(numbers, expected);
    }

    #[test]
    fn long_passage_splits_between_verses() {
        let passage = Bible::kjv().lookup("John 3:1-21").unwrap();
        let p = passage_slides(&passage, &TextBox::SLIDE);
        assert!(p.slides.len() > 1);
        let count: usize = p.slides.iter().map(|s| text_of(s).0.len()).sum();
        assert_eq!(count, 21, "no verse is split");
        assert_eq!(
            p.slides[0].label,
            "3:1–".to_string() + &last_verse(&p.slides[0])
        );
    }

    fn last_verse(s: &Slide) -> String {
        text_of(s).0.last().unwrap().verse.clone().unwrap()
    }

    #[test]
    fn chapter_change_shows_chapter_number() {
        let passage = Bible::kjv().lookup("Gen 1:31-2:2").unwrap();
        let p = passage_slides(&passage, &TextBox::SLIDE);
        let numbers: Vec<String> = p
            .slides
            .iter()
            .flat_map(|s| text_of(s).0.iter().filter_map(|l| l.verse.clone()))
            .collect();
        assert_eq!(numbers, ["31", "2:1", "2"]);
        assert_eq!(p.slides[0].label, "1:31–2:2");
    }

    #[test]
    fn single_verse_has_no_number_and_grows() {
        let passage = Bible::kjv().lookup("John 11:35").unwrap();
        let p = passage_slides(&passage, &TextBox::SLIDE);
        assert_eq!(p.slides.len(), 1);
        let (lines, size, _, _) = text_of(&p.slides[0]);
        assert_eq!(lines[0].verse, None);
        assert_eq!(size, TextBox::SLIDE.max_size);
        assert_eq!(p.slides[0].label, "11:35");
    }

    #[test]
    fn very_long_verse_is_split_across_slides() {
        // Esther 8:9 is the longest verse in the KJV.
        let passage = Bible::kjv().lookup("Esth 8:8-10").unwrap();
        let narrow = TextBox {
            height: 300.0,
            ..TextBox::SLIDE
        };
        let p = passage_slides(&passage, &narrow);
        assert!(p.slides.len() > 3);
        for s in &p.slides {
            let (lines, size, _, _) = text_of(s);
            assert!(size >= MIN_SIZE);
            assert!(fits(lines, size, &narrow), "{}", s.label);
        }
        assert!(p.slides.iter().any(|s| s.label.ends_with("(continued)")));
    }
}
