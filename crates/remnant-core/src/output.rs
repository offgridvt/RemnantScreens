//! What the sanctuary screen is showing.
//!
//! The sanctuary screen only ever shows the last [`OutputContent`] the
//! operator sent. Editing something in the studio window never changes the
//! screen until it is sent again. [`crate::slides`] builds these from hymns,
//! songs and Bible passages.

use serde::{Deserialize, Serialize};

use crate::look::{Align, DefaultLayout, Vertical};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OutputContent {
    /// A black screen. Shown when the output window first opens.
    #[default]
    Black,
    /// A test picture to check the display, its edges and its shape.
    TestPattern,
    /// Slide text with an optional corner label (hymn number) and footer
    /// (Bible reference).
    #[serde(rename_all = "camelCase")]
    Text {
        lines: Vec<SlideLine>,
        /// Font size in px on the 1920 × 1080 stage, chosen by
        /// [`crate::fit`]. Never below [`crate::fit::MIN_SIZE`] (30 pt).
        size: u32,
        corner: Option<String>,
        footer: Option<String>,
        /// The small CCLI credit line, on a song's first or last slide.
        /// The only text allowed below 30 pt.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        credit: Option<String>,
        /// The hymn or song's name, at the top of its first slide.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heading: Option<SlideHeading>,
        #[serde(default)]
        style: SlideStyle,
        /// Font, color, alignment and so on.
        #[serde(default)]
        text_look: TextLook,
    },
    /// The default slide: the season's photo with the church's name,
    /// wording and logo on top. Shown whenever nothing else is on screen.
    #[serde(rename_all = "camelCase")]
    DefaultSlide {
        /// The big line, usually the church name.
        heading: String,
        /// The church's wording, one entry per line.
        wording: Vec<String>,
        /// Full path of the logo picture on this computer.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        logo: Option<String>,
        /// Full path of the church's font file on this computer.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        font: Option<String>,
        /// Color of the words, `#rrggbb` (already checked).
        #[serde(default = "white")]
        color: String,
        /// The church's own layout; `None` is the standard centered column.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<DefaultLayout>,
        /// The shadow behind the words (color already checked).
        #[serde(default)]
        shadow: crate::look::TextShadow,
        #[serde(default)]
        style: SlideStyle,
    },
    /// A picture, video or page of a guest's slides, filling the screen
    /// (the whole picture shows, with black bars if its shape differs).
    #[serde(rename_all = "camelCase")]
    Media {
        /// Full path of the file on this computer.
        path: String,
        /// A video plays once, with sound, on the sanctuary screen; the
        /// studio has play, pause, restart and volume controls.
        video: bool,
        #[serde(default)]
        style: SlideStyle,
    },
    /// A page of the operator's own freeform slides: its background and
    /// layers, with full paths on this computer. The page's own background
    /// is used, not the style's.
    #[serde(rename_all = "camelCase")]
    Freeform {
        page: crate::freeform::FreeformPage,
        #[serde(default)]
        style: SlideStyle,
    },
}

impl OutputContent {
    /// The same slide with its words taken away, for Clear text: the
    /// background stays.
    pub fn without_text(&self) -> OutputContent {
        match self {
            OutputContent::Text {
                size,
                style,
                text_look,
                ..
            } => OutputContent::Text {
                lines: Vec::new(),
                size: *size,
                corner: None,
                footer: None,
                credit: None,
                heading: None,
                style: style.clone(),
                text_look: text_look.clone(),
            },
            OutputContent::DefaultSlide { style, .. } => OutputContent::DefaultSlide {
                heading: String::new(),
                wording: Vec::new(),
                logo: None,
                font: None,
                color: white(),
                layout: None,
                shadow: Default::default(),
                style: style.clone(),
            },
            OutputContent::Freeform { page, style } => {
                let mut page = page.clone();
                page.layers
                    .retain(|l| !matches!(l.content, crate::freeform::LayerContent::Text { .. }));
                // The default slide's words go too; its logo stays.
                if let Some(shown) = page.base.as_mut().and_then(|b| b.shown.as_mut()) {
                    shown.heading.clear();
                    shown.wording.clear();
                }
                OutputContent::Freeform {
                    page,
                    style: style.clone(),
                }
            }
            other => other.clone(),
        }
    }

    /// The background and transition, for content that has them.
    pub fn style_mut(&mut self) -> Option<&mut SlideStyle> {
        match self {
            OutputContent::Text { style, .. }
            | OutputContent::DefaultSlide { style, .. }
            | OutputContent::Media { style, .. }
            | OutputContent::Freeform { style, .. } => Some(style),
            _ => None,
        }
    }
}

fn white() -> String {
    "#ffffff".to_string()
}

/// How a slide looks and how it arrives: its background and transition.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SlideStyle {
    /// Background picture or video, as a full path on this computer. `None`
    /// is plain black.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// How this slide replaces the one before it.
    pub transition: Transition,
    /// How the background is toned down (the season's photo faded over a
    /// color). `None` is the picture as it is, over black.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<crate::look::BackgroundTone>,
}

/// A title line above the words, such as a hymn's name on its first slide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideHeading {
    pub text: String,
    /// Font size in px, never below 30 pt (40 px).
    pub size: u32,
    /// Height in px taken from the top of the text area for the heading;
    /// the words start below it.
    pub space: u32,
}

/// How slide words look, ready for the renderer: paths are full paths on
/// this computer. Built from [`crate::look::TextStyle`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TextLook {
    /// `serif` for the serif font; empty for the standard font.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub family: String,
    /// Full path of the church's font file, which wins over `family`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_file: Option<String>,
    /// `#rrggbb`, already checked.
    pub color: String,
    pub bold: bool,
    pub italic: bool,
    pub align: Align,
    pub vertical: Vertical,
    pub shadow: bool,
    /// Where the corner label (the hymn number) goes.
    pub corner_spot: crate::look::Spot,
    /// Where the footer (the Bible reference) goes.
    pub footer_spot: crate::look::Spot,
    /// `#rrggbb` for words that start with [`RED_MARK`] (the words of Jesus
    /// when the red letters option is on); empty when there are none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub red_color: String,
}

impl Default for TextLook {
    fn default() -> Self {
        TextLook {
            family: String::new(),
            font_file: None,
            color: "#ffffff".into(),
            bold: true,
            italic: false,
            align: Align::Center,
            vertical: Vertical::Middle,
            shadow: true,
            corner_spot: crate::look::Spot::TopRight,
            footer_spot: crate::look::Spot::BottomCenter,
            red_color: String::new(),
        }
    }
}

/// Put in front of each word of a verse that Jesus spoke, when the red
/// letters option is on. It is a private-use character: it takes no room
/// when the words are fitted (see [`crate::fit::char_width`]), the screen
/// draws the word in the red letters color and leaves the mark out, and it
/// stays with its word when a verse is split across slides.
pub const RED_MARK: char = '\u{E000}';

/// A transition between slides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Transition {
    pub kind: TransitionKind,
    /// Length in milliseconds.
    pub millis: u32,
}

impl Default for Transition {
    fn default() -> Self {
        Transition {
            kind: TransitionKind::Fade,
            millis: 500,
        }
    }
}

/// The kinds of transition (plan: cut, fade and fade through black).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransitionKind {
    Cut,
    #[default]
    Fade,
    FadeThroughBlack,
}

/// One line (or, for Bible verses, one paragraph) of slide text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideLine {
    /// A Bible verse number, drawn small and raised (superscript) in front
    /// of the text. Left out for song lines and single verses.
    /// Usually just the verse number ("16"); the first verse of a new
    /// chapter inside a passage shows the chapter too ("4:1").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verse: Option<String>,
    pub text: String,
}

impl SlideLine {
    pub fn plain(text: impl Into<String>) -> SlideLine {
        SlideLine {
            verse: None,
            text: text.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_with_kind_tag() {
        let json = serde_json::to_string(&OutputContent::Black).unwrap();
        assert_eq!(json, r#"{"kind":"black"}"#);
    }

    #[test]
    fn clear_text_keeps_the_background() {
        let style = SlideStyle {
            background: Some("/lib/backgrounds/winter.jpg".into()),
            transition: Transition::default(),
            tone: None,
        };
        let slide = OutputContent::DefaultSlide {
            heading: "Example Church".into(),
            wording: vec!["Welcome".into()],
            logo: Some("/lib/settings/logo.png".into()),
            font: None,
            color: white(),
            layout: None,
            shadow: Default::default(),
            style: style.clone(),
        };
        let OutputContent::DefaultSlide {
            heading,
            wording,
            logo,
            style: kept,
            ..
        } = slide.without_text()
        else {
            panic!("still the default slide");
        };
        assert!(heading.is_empty() && wording.is_empty() && logo.is_none());
        assert_eq!(kept, style);
    }

    #[test]
    fn line_without_verse_leaves_it_out() {
        let json = serde_json::to_string(&SlideLine::plain("a")).unwrap();
        assert_eq!(json, r#"{"text":"a"}"#);
    }
}
