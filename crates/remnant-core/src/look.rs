//! How the slides look: the default slide, a background for each kind of
//! content and a transition for each kind of content (plan, "Backgrounds"
//! and "Transitions"). Saved in the library as `settings/look.json`, so the
//! home and church computers look the same. Paths are relative to the
//! library folder.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::library::{read_json, write_json, LibraryError};
use crate::output::{Transition, TransitionKind};

/// The kinds of content, each with its own background and transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContentKind {
    DefaultSlide,
    Announcements,
    Songs,
    Bible,
    Media,
    /// Readings, passages pasted from books (the Readings tab).
    Writings,
    /// The sermon title and speaker, on its own slide.
    Sermon,
}

/// The default slide: shown whenever nothing else is on screen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DefaultSlideLook {
    /// The season's photo (or a video), relative to the library.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// The church's logo, relative to the library. Each church adds its own;
    /// none ships with the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    /// The big line. Empty means the church name from Settings.
    pub heading: String,
    /// The church's wording under it, one entry per line.
    pub wording: Vec<String>,
    /// A font file for the default slide (TTF, OTF, WOFF or WOFF2),
    /// relative to the library.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Color of the heading and wording, `#rrggbb`. Empty is white.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Where the logo, heading and wording go and how big they are. `None`
    /// is the standard layout: everything centered in a column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<DefaultLayout>,
    /// The shadow behind the heading and wording.
    #[serde(skip_serializing_if = "TextShadow::is_default")]
    pub shadow: TextShadow,
    /// How much to fade the season's photo (or video): 0 is the photo as it
    /// is, 100 shows only the color behind it. Only the photo fades, never
    /// the logo or the words.
    #[serde(skip_serializing_if = "is_zero")]
    pub fade: u8,
    /// The color behind the photo, `#rrggbb`, that shows through as it
    /// fades and fills the screen when there is no photo. Empty is black.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub behind: String,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl DefaultSlideLook {
    /// How the season's photo is toned down, ready for the renderer:
    /// `None` when it is drawn as it always was (no fade, black behind).
    pub fn tone(&self) -> Option<BackgroundTone> {
        BackgroundTone {
            fade: self.fade,
            behind: self.behind.clone(),
        }
        .checked()
    }

    /// The default slide's logo, words and look, before its files are
    /// turned into full paths: `church_name` is the heading when Settings
    /// has none. The Default slide and every freeform page built on it are
    /// made from this, so they always match.
    pub fn base(&self, church_name: &str) -> crate::freeform::DefaultSlideBase {
        let heading = if self.heading.trim().is_empty() {
            church_name
        } else {
            self.heading.as_str()
        };
        crate::freeform::DefaultSlideBase {
            heading: heading.trim().to_string(),
            wording: self
                .wording
                .iter()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect(),
            logo: self.logo.clone(),
            font: self.font.clone(),
            color: safe_color(&self.color),
            layout: self.layout.map(|l| l.checked()),
            shadow: self.shadow.checked(),
        }
    }
}

/// How a background picture or video is toned down: faded over a color.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundTone {
    /// 0 (the picture as it is) to 100 (only the color shows).
    pub fade: u8,
    /// `#rrggbb` behind the picture.
    pub behind: String,
}

impl BackgroundTone {
    /// The tone with the fade at most 100 and a color that is one (black if
    /// not), or `None` when it changes nothing: no fade over black.
    pub fn checked(&self) -> Option<BackgroundTone> {
        let hex = self.behind.trim().strip_prefix('#').unwrap_or("");
        let behind = if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            format!("#{}", hex.to_ascii_lowercase())
        } else {
            "#000000".to_string()
        };
        let fade = self.fade.min(100);
        (fade != 0 || behind != "#000000").then_some(BackgroundTone { fade, behind })
    }
}

/// What kind of shadow sits behind the default slide's words.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShadowKind {
    /// A soft shadow just below the letters (the default).
    #[default]
    Soft,
    /// A darker, wider shadow, for busy photos.
    Strong,
    /// A thin line all round each letter.
    Outline,
    /// A soft haze all round the letters.
    Glow,
    /// No shadow.
    None,
}

/// The shadow behind the default slide's words: its kind and color.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TextShadow {
    pub kind: ShadowKind,
    /// `#rrggbb`; black when missing or not a color.
    pub color: String,
}

impl Default for TextShadow {
    fn default() -> Self {
        TextShadow {
            kind: ShadowKind::Soft,
            color: "#000000".into(),
        }
    }
}

impl TextShadow {
    fn is_default(&self) -> bool {
        *self == TextShadow::default()
    }

    /// The same shadow with its color checked (black if it isn't one).
    pub fn checked(&self) -> TextShadow {
        let hex = self.color.strip_prefix('#').unwrap_or("");
        let ok = hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
        TextShadow {
            kind: self.kind,
            color: if ok {
                self.color.to_ascii_lowercase()
            } else {
                "#000000".into()
            },
        }
    }
}

/// A box on the 1920 × 1080 stage, in px from the top left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxPlace {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Where a block of text goes: its top left corner and width on the
/// 1920 × 1080 stage, its size and how its lines are lined up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextPlace {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    /// Font size in px, never below 30 pt (40 px).
    pub size: u32,
    #[serde(default)]
    pub align: Align,
}

/// The default slide's own layout (size and place of the logo,
/// and size, lining up and place of the heading and the wording).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultLayout {
    pub logo: BoxPlace,
    pub heading: TextPlace,
    pub wording: TextPlace,
}

impl Default for DefaultLayout {
    /// About where the standard layout puts things, as a starting point.
    fn default() -> Self {
        DefaultLayout {
            logo: BoxPlace {
                x: 610,
                y: 110,
                width: 700,
                height: 340,
            },
            heading: TextPlace {
                x: 120,
                y: 500,
                width: 1680,
                size: 100,
                align: Align::Center,
            },
            wording: TextPlace {
                x: 120,
                y: 650,
                width: 1680,
                size: 56,
                align: Align::Center,
            },
        }
    }
}

impl DefaultLayout {
    /// The same layout with every box kept on the stage, at least 40 px
    /// across, and every text size between 12 pt (the operator's own choice
    /// may go under 30 pt) and the largest allowed.
    pub fn checked(&self) -> DefaultLayout {
        DefaultLayout {
            logo: self.logo.checked(),
            heading: self.heading.checked(),
            wording: self.wording.checked(),
        }
    }
}

impl BoxPlace {
    /// The same box kept on the stage and at least 40 px each way.
    pub fn checked(&self) -> BoxPlace {
        let width = self.width.clamp(40, 1920);
        let height = self.height.clamp(40, 1080);
        BoxPlace {
            x: self.x.clamp(0, 1920 - width as i32),
            y: self.y.clamp(0, 1080 - height as i32),
            width,
            height,
        }
    }
}

impl TextPlace {
    /// The same place kept on the stage, at least 80 px across, with its
    /// size between 12 pt (the operator's own choice may go under 30 pt) and
    /// the largest allowed.
    pub fn checked(&self) -> TextPlace {
        let width = self.width.clamp(80, 1920);
        TextPlace {
            x: self.x.clamp(0, 1920 - width as i32),
            y: self.y.clamp(0, 1080 - MIN_CHOSEN_SIZE as i32),
            width,
            size: self.size.clamp(MIN_CHOSEN_SIZE, MAX_TEXT_SIZE),
            align: self.align,
        }
    }
}

/// One background per kind of content. Relative paths; `None` is black.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Backgrounds {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub songs: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bible: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announcements: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writings: Option<String>,
}

/// One transition per kind of content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Transitions {
    pub default_slide: Transition,
    pub announcements: Transition,
    pub songs: Transition,
    pub bible: Transition,
    pub media: Transition,
    pub writings: Transition,
    pub sermon: Transition,
}

impl Default for Transitions {
    /// The plan's suggested defaults: a 1 s fade for the default slide,
    /// 0.5 s fades for everything else.
    fn default() -> Self {
        let fade = |millis| Transition {
            kind: TransitionKind::Fade,
            millis,
        };
        Transitions {
            default_slide: fade(1000),
            announcements: fade(500),
            songs: fade(500),
            bible: fade(500),
            media: fade(500),
            writings: fade(500),
            sermon: fade(500),
        }
    }
}

impl Transitions {
    pub fn for_kind(&self, kind: ContentKind) -> Transition {
        match kind {
            ContentKind::DefaultSlide => self.default_slide,
            ContentKind::Announcements => self.announcements,
            ContentKind::Songs => self.songs,
            ContentKind::Bible => self.bible,
            ContentKind::Media => self.media,
            ContentKind::Writings => self.writings,
            ContentKind::Sermon => self.sermon,
        }
    }
}

/// Where a song's CCLI credit line goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CreditPlacement {
    /// On the song's first slide.
    #[default]
    First,
    /// On the song's last slide.
    Last,
    /// Not shown on any song.
    Off,
}

/// Which slides of a passage from API.Bible carry the version's copyright
/// line (0.10.0). Unlike a song's credit it can't be turned off: the
/// publishers ask for it. Read from text, so a value an earlier test build
/// wrote ("off") reads as the first slide.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", from = "String")]
pub enum BibleCreditPlacement {
    #[default]
    First,
    Last,
    /// On every slide of the passage.
    Every,
}

impl From<String> for BibleCreditPlacement {
    fn from(value: String) -> Self {
        match value.as_str() {
            "last" => BibleCreditPlacement::Last,
            "every" => BibleCreditPlacement::Every,
            _ => BibleCreditPlacement::First,
        }
    }
}

/// The shape of the church's screens (0.10.0). Slides are drawn on a stage
/// 1080 px high and as wide as the shape needs; text sizes stay in stage
/// pixels, so 30 pt is still 40 px. Pages and templates are laid out on the
/// 16:9 stage and moved sideways in proportion on a narrower one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenShape {
    #[default]
    #[serde(rename = "16:9")]
    Wide,
    #[serde(rename = "16:10")]
    Sixteen10,
    #[serde(rename = "4:3")]
    Standard,
}

impl ScreenShape {
    /// The stage's width in px (its height is always 1080).
    pub fn stage_width(self) -> u32 {
        match self {
            ScreenShape::Wide => 1920,
            ScreenShape::Sixteen10 => 1728,
            ScreenShape::Standard => 1440,
        }
    }

    fn is_wide(&self) -> bool {
        *self == ScreenShape::Wide
    }
}

/// The font for slide words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FontChoice {
    /// Helvetica on a Mac, Arial on Windows: the font the text fitting
    /// measures with.
    #[default]
    Standard,
    /// A serif font (Georgia, Times New Roman).
    Serif,
    /// A font file the church added, relative to the library.
    File { path: String },
}

impl FontChoice {
    /// How much wider than the standard font's widths text may run, so the
    /// fitting leaves room. Georgia Bold runs about 8% wider than Helvetica
    /// Bold; an unknown font file gets 12%. The renderer still shrinks text
    /// that overflows (never below 30 pt) if a font is wider still.
    pub fn width_scale(&self) -> f64 {
        match self {
            FontChoice::Standard => 1.0,
            FontChoice::Serif => 1.08,
            FontChoice::File { .. } => 1.12,
        }
    }
}

/// Left, center or right.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}

/// Where the words sit up and down the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Vertical {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// The smallest size the app sizes slide words to by itself, in px on the
/// 1920 × 1080 stage (30 pt).
pub const MIN_TEXT_SIZE: u32 = crate::fit::MIN_SIZE;
/// The smallest size the operator can choose on purpose (12 pt), when they
/// override a size. The studio warns about any size under 30 pt.
pub const MIN_CHOSEN_SIZE: u32 = crate::fit::SMALLEST_CHOSEN_SIZE;
/// The largest size the settings allow, in px.
pub const MAX_TEXT_SIZE: u32 = 200;

/// How the words of one kind of slide look (font, color,
/// alignment and so on). Every field has a default, so a partial file reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TextStyle {
    pub font: FontChoice,
    /// `#rrggbb`.
    pub color: String,
    pub bold: bool,
    pub italic: bool,
    pub align: Align,
    pub vertical: Vertical,
    /// A soft shadow behind the words, so they read over a busy photo.
    pub shadow: bool,
    /// Automatic sizing: the largest size the words may grow to, in px.
    pub max_size: u32,
    /// A fixed size in px instead of automatic sizing. The operator may
    /// choose one under 30 pt (down to 12 pt, [`MIN_CHOSEN_SIZE`]); words
    /// that don't fit at this size go onto more slides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            font: FontChoice::Standard,
            color: "#ffffff".to_string(),
            bold: true,
            italic: false,
            align: Align::Center,
            vertical: Vertical::Middle,
            shadow: true,
            max_size: crate::fit::TextBox::SLIDE.max_size,
            size: None,
        }
    }
}

impl TextStyle {
    /// The text area to fit words into with this style: narrower for wider
    /// fonts, and with the sizes this style allows. Automatic sizes stay
    /// between 30 pt and [`MAX_TEXT_SIZE`]; a fixed size may go down to
    /// [`MIN_CHOSEN_SIZE`].
    pub fn text_box(&self, base: crate::fit::TextBox) -> crate::fit::TextBox {
        let (min, max) = match self.size {
            Some(s) => {
                let s = s.clamp(MIN_CHOSEN_SIZE, MAX_TEXT_SIZE);
                (s, s)
            }
            None => (
                base.min_size.max(MIN_TEXT_SIZE),
                self.max_size.clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE),
            ),
        };
        crate::fit::TextBox {
            width: base.width / self.font.width_scale(),
            height: base.height,
            min_size: min,
            max_size: max,
        }
    }

    /// The color if it is a valid `#rrggbb`, else white.
    pub fn safe_color(&self) -> String {
        safe_color(&self.color)
    }

    /// This style for the renderer. `resolve` turns a library path into a
    /// full path on this computer (`None` if it can't, and then the
    /// standard font is used).
    pub fn text_look(&self, resolve: impl Fn(&str) -> Option<String>) -> crate::output::TextLook {
        let (family, font_file) = match &self.font {
            FontChoice::Standard => (String::new(), None),
            FontChoice::Serif => ("serif".to_string(), None),
            FontChoice::File { path } => (String::new(), resolve(path)),
        };
        crate::output::TextLook {
            family,
            font_file,
            color: self.safe_color(),
            bold: self.bold,
            italic: self.italic,
            align: self.align,
            vertical: self.vertical,
            shadow: self.shadow,
            corner_spot: Spot::TopRight,
            footer_spot: Spot::BottomCenter,
            red_color: String::new(),
        }
    }
}

/// `color` if it is `#rgb` or `#rrggbb`, else white.
pub fn safe_color(color: &str) -> String {
    let hex = color.strip_prefix('#').unwrap_or("");
    if (hex.len() == 6 || hex.len() == 3) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        color.to_ascii_lowercase()
    } else {
        "#ffffff".to_string()
    }
}

/// One style for each kind of slide with words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TextStyles {
    pub songs: TextStyle,
    pub bible: TextStyle,
    pub announcements: TextStyle,
    pub writings: TextStyle,
}

impl TextStyles {
    /// The style for a kind of content (the songs style for anything else).
    pub fn for_kind(&self, kind: ContentKind) -> &TextStyle {
        match kind {
            ContentKind::Bible => &self.bible,
            ContentKind::Announcements => &self.announcements,
            ContentKind::Writings => &self.writings,
            _ => &self.songs,
        }
    }
}

/// Where the hymn number goes on each slide of a hymn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NumberPlace {
    #[default]
    TopRight,
    TopLeft,
    BottomLeft,
    BottomRight,
    /// Not shown.
    Off,
}

impl NumberPlace {
    /// Where on the slide, or `None` when it isn't shown.
    pub fn spot(self) -> Option<Spot> {
        match self {
            NumberPlace::TopRight => Some(Spot::TopRight),
            NumberPlace::TopLeft => Some(Spot::TopLeft),
            NumberPlace::BottomLeft => Some(Spot::BottomLeft),
            NumberPlace::BottomRight => Some(Spot::BottomRight),
            NumberPlace::Off => None,
        }
    }
}

/// One of six places along the top or bottom edge of a slide, for a small
/// label such as the hymn number or the Bible reference.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Spot {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    #[default]
    BottomCenter,
    BottomRight,
}

fn yes() -> bool {
    true
}

/// The red letters option: show the words of Jesus in a color, in Bible
/// passages from the built-in KJV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RedLetters {
    pub on: bool,
    /// `#rrggbb`.
    pub color: String,
}

/// The color red letter Bibles use, made a little lighter to read on a
/// dark background.
pub const RED_LETTERS_COLOR: &str = "#ff5c5c";

impl Default for RedLetters {
    fn default() -> Self {
        RedLetters {
            on: false,
            color: RED_LETTERS_COLOR.to_string(),
        }
    }
}

impl RedLetters {
    /// The color, or the usual red if the one saved isn't a color.
    pub fn safe_color(&self) -> String {
        let hex = self.color.strip_prefix('#').unwrap_or("");
        if (hex.len() == 6 || hex.len() == 3) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            self.color.to_ascii_lowercase()
        } else {
            RED_LETTERS_COLOR.to_string()
        }
    }

    fn is_default(&self) -> bool {
        *self == RedLetters::default()
    }
}

/// Everything about how slides look. `settings/look.json` in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    pub default_slide: DefaultSlideLook,
    pub backgrounds: Backgrounds,
    pub transitions: Transitions,
    pub credit_placement: CreditPlacement,
    /// How the words look on each kind of slide.
    pub text_styles: TextStyles,
    /// Show the hymn or song's name at the top of its first slide.
    #[serde(default = "yes")]
    pub song_title: bool,
    /// Where the hymn number goes.
    pub hymn_number: NumberPlace,
    /// Where a Bible passage's reference goes.
    pub bible_reference: Spot,
    /// Where a reading's reference goes.
    pub writing_reference: Spot,
    /// Show the words of Jesus in red.
    #[serde(skip_serializing_if = "RedLetters::is_default")]
    pub red_letters: RedLetters,
    /// How announcements are made and laid out.
    pub announcement_look: AnnouncementLook,
    /// Where the sermon title and speaker go, and how they look.
    pub sermon_look: SermonLook,
    /// The offering slide (0.8.0): "Offering" in `title`'s place and what
    /// the offering is for in `speaker`'s. Its `style` is not used.
    pub offering_look: SermonLook,
    /// The special music slide (0.8.0): "Special Music" in `title`'s place
    /// and the performer in `speaker`'s. Its `style` is not used.
    pub special_music_look: SermonLook,
    /// Where a Bible version's copyright line goes (0.10.0). The built-in
    /// KJV needs none.
    pub bible_credit_placement: BibleCreditPlacement,
    /// The shape of the church's screens (0.10.0); 16:9 unless changed.
    #[serde(skip_serializing_if = "ScreenShape::is_wide")]
    pub screen_shape: ScreenShape,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            default_slide: DefaultSlideLook::default(),
            backgrounds: Backgrounds::default(),
            transitions: Transitions::default(),
            credit_placement: CreditPlacement::default(),
            text_styles: TextStyles::default(),
            song_title: true,
            hymn_number: NumberPlace::default(),
            bible_reference: Spot::default(),
            writing_reference: Spot::default(),
            red_letters: RedLetters::default(),
            announcement_look: AnnouncementLook::default(),
            sermon_look: SermonLook::default(),
            offering_look: SermonLook::default(),
            special_music_look: SermonLook::default(),
            bible_credit_placement: BibleCreditPlacement::default(),
            screen_shape: ScreenShape::default(),
        }
    }
}

impl Look {
    /// The default slide as freeform pages built on it need it: its logo,
    /// words and look, and the season's photo with its fade. `church_name`
    /// is the heading when Settings has none.
    pub fn default_slide_fill(&self, church_name: &str) -> crate::freeform::DefaultSlideFill {
        crate::freeform::DefaultSlideFill {
            base: self.default_slide.base(church_name),
            background: self.default_slide.background.clone(),
            tone: self.default_slide.tone(),
        }
    }

    /// The background for a kind of content, relative to the library.
    pub fn background_for(&self, kind: ContentKind) -> Option<&str> {
        match kind {
            ContentKind::DefaultSlide => self.default_slide.background.as_deref(),
            ContentKind::Announcements => self.backgrounds.announcements.as_deref(),
            ContentKind::Songs => self.backgrounds.songs.as_deref(),
            ContentKind::Bible => self.backgrounds.bible.as_deref(),
            ContentKind::Media => None,
            ContentKind::Writings => self.backgrounds.writings.as_deref(),
            // The sermon slide has its own background, or the season's photo.
            ContentKind::Sermon => self
                .sermon_look
                .background
                .as_deref()
                .or(self.default_slide.background.as_deref()),
        }
    }

    /// Reads `look.json`; a missing file is the default look.
    pub fn load(path: &Path) -> Result<Look, LibraryError> {
        Ok(read_json(path)?.unwrap_or_default())
    }

    pub fn save(&self, path: &Path) -> Result<(), LibraryError> {
        write_json(path, self)
    }
}

/// How announcements are made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AnnouncementStyle {
    /// Each announcement typed in a text box, with a bold title and maybe a
    /// picture; the app lays them out on the announcements template, as many
    /// on each slide as fit (see [`crate::announcements::list_slides`]).
    #[default]
    List,
    /// Each announcement is a freeform page the operator lays out by hand.
    Pages,
}

/// The announcements template: where the announcements go and how their
/// words look. Settings → Slide template formats → Announcements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AnnouncementLook {
    pub style: AnnouncementStyle,
    /// The part of the screen the announcements are laid out in.
    pub area: BoxPlace,
    pub font: FontChoice,
    /// Color of the words, `#rrggbb`. Each announcement's own bold,
    /// italic and underline are kept.
    pub color: String,
    pub align: Align,
    /// Where the announcements sit when they don't fill the area.
    pub vertical: Vertical,
    pub shadow: bool,
    /// Size of the words in px (30 pt and up; the operator may choose less,
    /// down to 12 pt, with a warning). A picture or QR code beside them
    /// takes half the area's width.
    pub text_size: u32,
    /// Space between one announcement and the next, in px.
    pub gap: u32,
}

impl Default for AnnouncementLook {
    fn default() -> Self {
        AnnouncementLook {
            style: AnnouncementStyle::List,
            area: BoxPlace {
                x: 120,
                y: 90,
                width: 1680,
                height: 900,
            },
            font: FontChoice::Standard,
            color: "#ffffff".to_string(),
            align: Align::Left,
            vertical: Vertical::Top,
            shadow: true,
            text_size: 52,
            gap: 50,
        }
    }
}

impl AnnouncementLook {
    /// The same template with the area at least 400 × 200 px and on the
    /// stage and the size between 12 pt and the largest allowed.
    pub fn checked(&self) -> AnnouncementLook {
        let area = BoxPlace {
            width: self.area.width.max(400),
            height: self.area.height.max(200),
            ..self.area
        }
        .checked();
        AnnouncementLook {
            area,
            color: safe_color(&self.color),
            text_size: self.text_size.clamp(MIN_CHOSEN_SIZE, MAX_TEXT_SIZE),
            gap: self.gap.min(400),
            ..self.clone()
        }
    }
}

/// How the sermon slide is made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SermonStyle {
    /// The default slide with the sermon title and speaker placed as
    /// [`SermonLook`] says.
    #[default]
    Standard,
    /// A freeform page the operator made (`settings/sermon.rsfree`), with
    /// `[Sermon title]` and `[Speaker]` where the words go.
    Freeform,
}

/// The sermon template: the sermon title and speaker on the default
/// slide. Settings → Slide template formats → Sermon. Anything left empty
/// follows the default slide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SermonLook {
    pub style: SermonStyle,
    /// Where the title goes, its size and lining up.
    pub title: TextPlace,
    /// Where the speaker's name goes.
    pub speaker: TextPlace,
    /// Show the default slide's logo where the default slide puts it.
    pub show_logo: bool,
    /// Show the default slide's heading (the church name or Settings'
    /// heading) where the default slide puts it.
    pub show_heading: bool,
    /// Show the default slide's wording lines where the default slide puts
    /// them.
    pub show_wording: bool,
    /// The font; `None` is the default slide's font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<FontChoice>,
    /// Color of the title, `#rrggbb`; empty is the default slide's color.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Color of the speaker's name; empty is the same as the title.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub speaker_color: String,
    pub title_bold: bool,
    pub title_italic: bool,
    pub speaker_bold: bool,
    pub speaker_italic: bool,
    /// A shadow behind the words; `None` follows the default slide (a
    /// shadow unless it has none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<bool>,
    /// Its own background, relative to the library; `None` is the season's
    /// photo, faded as the default slide's is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

impl Default for SermonLook {
    /// Where the default slide's own layout starts its heading and wording.
    fn default() -> Self {
        let l = DefaultLayout::default();
        SermonLook {
            style: SermonStyle::Standard,
            title: l.heading,
            speaker: l.wording,
            show_logo: true,
            show_heading: false,
            show_wording: false,
            font: None,
            color: String::new(),
            speaker_color: String::new(),
            title_bold: true,
            title_italic: false,
            speaker_bold: false,
            speaker_italic: false,
            shadow: None,
            background: None,
        }
    }
}

/// Picture, video and font files the app accepts, by extension.
pub const PICTURE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];
pub const VIDEO_EXTENSIONS: [&str; 4] = ["mp4", "m4v", "mov", "webm"];
pub const FONT_EXTENSIONS: [&str; 4] = ["ttf", "otf", "woff", "woff2"];

fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn is_picture(path: &Path) -> bool {
    PICTURE_EXTENSIONS.contains(&extension(path).as_str())
}

pub fn is_video(path: &Path) -> bool {
    VIDEO_EXTENSIONS.contains(&extension(path).as_str())
}

pub fn is_font(path: &Path) -> bool {
    FONT_EXTENSIONS.contains(&extension(path).as_str())
}

#[cfg(test)]
mod tests {
    #[test]
    fn bible_credit_placement_is_never_off() {
        let read = |json: &str| serde_json::from_str::<BibleCreditPlacement>(json).unwrap();
        assert_eq!(read("\"first\""), BibleCreditPlacement::First);
        assert_eq!(read("\"last\""), BibleCreditPlacement::Last);
        assert_eq!(read("\"every\""), BibleCreditPlacement::Every);
        // A test build could write "off"; it reads as the first slide.
        assert_eq!(read("\"off\""), BibleCreditPlacement::First);
        assert_eq!(
            serde_json::to_string(&BibleCreditPlacement::Every).unwrap(),
            "\"every\""
        );
    }

    use super::*;

    #[test]
    fn red_letters_are_off_until_turned_on_and_keep_a_safe_color() {
        let look = Look::default();
        assert!(!look.red_letters.on);
        // Left out of the file while unchanged.
        let json = serde_json::to_string(&look).unwrap();
        assert!(!json.contains("redLetters"));
        let look: Look =
            serde_json::from_str(r##"{"redLetters":{"on":true,"color":"#C00000"}}"##).unwrap();
        assert!(look.red_letters.on);
        assert_eq!(look.red_letters.safe_color(), "#c00000");
        let odd = RedLetters {
            on: true,
            color: "red; x".into(),
        };
        assert_eq!(odd.safe_color(), RED_LETTERS_COLOR);
    }

    #[test]
    fn missing_file_is_the_default_look() {
        let tmp = tempfile::tempdir().unwrap();
        let look = Look::load(&tmp.path().join("look.json")).unwrap();
        assert_eq!(look, Look::default());
        assert_eq!(look.transitions.default_slide.millis, 1000);
        assert_eq!(look.transitions.songs.millis, 500);
        assert_eq!(look.credit_placement, CreditPlacement::First);
        assert!(look.song_title);
        assert_eq!(look.hymn_number, NumberPlace::TopRight);
        assert_eq!(look.text_styles.songs.color, "#ffffff");
        assert!(look.text_styles.bible.bold);
    }

    #[test]
    fn text_styles_read_from_partial_files_and_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("look.json");
        std::fs::write(
            &path,
            r##"{"songTitle":false,"textStyles":{"bible":{"color":"#FFEE00","align":"left","font":{"kind":"serif"}}}}"##,
        )
        .unwrap();
        let look = Look::load(&path).unwrap();
        assert!(!look.song_title);
        let bible = &look.text_styles.bible;
        assert_eq!(bible.align, Align::Left);
        assert_eq!(bible.font, FontChoice::Serif);
        assert!(bible.bold, "fields left out keep their defaults");
        assert_eq!(bible.safe_color(), "#ffee00");
        assert_eq!(look.text_styles.songs, TextStyle::default());

        let mut look = look;
        look.text_styles.announcements.font = FontChoice::File {
            path: "settings/fonts/Church.otf".into(),
        };
        look.text_styles.announcements.size = Some(60);
        look.save(&path).unwrap();
        assert_eq!(Look::load(&path).unwrap(), look);
    }

    #[test]
    fn only_a_chosen_size_may_go_under_30_pt() {
        use crate::fit::{TextBox, MIN_SIZE};
        // A fixed size the operator chose may be under 30 pt (the maintainer's choice),
        // down to 12 pt.
        let mut style = TextStyle {
            size: Some(28),
            ..TextStyle::default()
        };
        let b = style.text_box(TextBox::SLIDE);
        assert_eq!((b.min_size, b.max_size), (28, 28));
        style.size = Some(2);
        let b = style.text_box(TextBox::SLIDE);
        assert_eq!((b.min_size, b.max_size), (MIN_CHOSEN_SIZE, MIN_CHOSEN_SIZE));
        style.size = Some(72);
        let b = style.text_box(TextBox::SLIDE);
        assert_eq!((b.min_size, b.max_size), (72, 72));
        // Automatic sizing never goes under 30 pt, whatever the largest size.
        style.size = None;
        style.max_size = 10;
        let b = style.text_box(TextBox::SLIDE);
        assert_eq!((b.min_size, b.max_size), (MIN_SIZE, MIN_SIZE));
        style.max_size = 5000;
        assert_eq!(style.text_box(TextBox::SLIDE).max_size, MAX_TEXT_SIZE);
        // A wider font gets a narrower box, so the words still fit.
        style.font = FontChoice::Serif;
        assert!(style.text_box(TextBox::SLIDE).width < TextBox::SLIDE.width);
    }

    #[test]
    fn a_style_becomes_a_text_look_with_full_paths() {
        let style = TextStyle {
            font: FontChoice::File {
                path: "settings/fonts/Church.otf".into(),
            },
            color: "#FF0000".into(),
            align: Align::Right,
            ..TextStyle::default()
        };
        let look = style.text_look(|p| Some(format!("/lib/{p}")));
        assert_eq!(
            look.font_file.as_deref(),
            Some("/lib/settings/fonts/Church.otf")
        );
        assert_eq!(look.color, "#ff0000");
        assert_eq!(look.align, Align::Right);
        let serif = TextStyle {
            font: FontChoice::Serif,
            ..TextStyle::default()
        };
        assert_eq!(serif.text_look(|_| None).family, "serif");
        assert_eq!(
            TextStyle::default().text_look(|_| None),
            crate::output::TextLook::default()
        );
    }

    #[test]
    fn a_custom_default_layout_stays_on_the_stage_and_at_least_12_pt() {
        let mut layout = DefaultLayout::default();
        assert_eq!(
            layout.checked(),
            layout,
            "the starting layout is already fine"
        );
        layout.heading.size = 30;
        assert_eq!(
            layout.checked().heading.size,
            30,
            "a chosen size under 30 pt stays"
        );
        layout.heading.size = 4;
        layout.wording.x = -50;
        layout.wording.width = 5000;
        layout.logo = BoxPlace {
            x: 1900,
            y: 1070,
            width: 300,
            height: 2,
        };
        let c = layout.checked();
        assert_eq!(c.heading.size, MIN_CHOSEN_SIZE);
        assert_eq!((c.wording.x, c.wording.width), (0, 1920));
        assert_eq!(
            (c.logo.x, c.logo.y, c.logo.width, c.logo.height),
            (1620, 1040, 300, 40)
        );

        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("look.json");
        let mut look = Look::default();
        look.default_slide.layout = Some(c);
        look.default_slide.color = "#ffeedd".into();
        look.save(&path).unwrap();
        assert_eq!(Look::load(&path).unwrap(), look);
    }

    #[test]
    fn bad_colors_become_white() {
        assert_eq!(safe_color("#00ff00"), "#00ff00");
        assert_eq!(safe_color("#abc"), "#abc");
        assert_eq!(safe_color("red; background: url(x)"), "#ffffff");
        assert_eq!(safe_color("#12345g"), "#ffffff");
    }

    #[test]
    fn round_trips_and_reads_partial_files() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("look.json");
        let mut look = Look::default();
        look.default_slide.background = Some("backgrounds/winter.jpg".into());
        look.default_slide.wording = vec!["Welcome".into(), "Sabbath School 9:30".into()];
        look.backgrounds.songs = Some("backgrounds/clouds.mp4".into());
        look.transitions.bible.kind = TransitionKind::Cut;
        look.save(&path).unwrap();
        assert_eq!(Look::load(&path).unwrap(), look);

        // A file from an older version with only some fields still reads.
        std::fs::write(&path, r#"{"backgrounds":{"bible":"backgrounds/b.png"}}"#).unwrap();
        let old = Look::load(&path).unwrap();
        assert_eq!(
            old.background_for(ContentKind::Bible),
            Some("backgrounds/b.png")
        );
        assert_eq!(old.transitions, Transitions::default());
    }

    #[test]
    fn file_kinds() {
        assert!(is_picture(Path::new("a/Winter.JPG")));
        assert!(is_video(Path::new("clouds.mov")));
        assert!(is_font(Path::new("Church.otf")));
        assert!(!is_picture(Path::new("notes.txt")));
        assert!(!is_video(Path::new("photo.png")));
    }

    #[test]
    fn hymn_number_and_bible_reference_places() {
        let old: Look = serde_json::from_str(r#"{"hymnNumber":"topLeft"}"#).unwrap();
        assert_eq!(
            old.bible_reference,
            Spot::BottomCenter,
            "older files keep the reference centered at the bottom"
        );
        assert_eq!(old.hymn_number.spot(), Some(Spot::TopLeft));
        let new: Look =
            serde_json::from_str(r#"{"hymnNumber":"bottomRight","bibleReference":"topCenter"}"#)
                .unwrap();
        assert_eq!(new.hymn_number.spot(), Some(Spot::BottomRight));
        assert_eq!(new.bible_reference, Spot::TopCenter);
        assert_eq!(NumberPlace::Off.spot(), None);
    }

    #[test]
    fn the_default_slide_shadow_is_soft_black_unless_chosen() {
        let old: Look =
            serde_json::from_str(r#"{"defaultSlide":{"heading":"","wording":[]}}"#).unwrap();
        assert_eq!(old.default_slide.shadow, TextShadow::default());
        let raw = serde_json::to_string(&old.default_slide).unwrap();
        assert!(!raw.contains("shadow"), "the usual shadow isn't written");
        let chosen = TextShadow {
            kind: ShadowKind::Outline,
            color: "not a color".into(),
        };
        assert_eq!(chosen.checked().color, "#000000");
        assert_eq!(chosen.checked().kind, ShadowKind::Outline);
    }

    #[test]
    fn the_season_photo_is_not_faded_until_asked_and_the_fade_is_checked() {
        let look = Look::default();
        assert_eq!(
            look.default_slide.tone(),
            None,
            "today's look: as it is, over black"
        );
        let json = serde_json::to_string(&look.default_slide).unwrap();
        assert!(!json.contains("fade") && !json.contains("behind"));
        let mut d = DefaultSlideLook {
            fade: 250,
            behind: "#ABCDEF".into(),
            ..Default::default()
        };
        assert_eq!(
            d.tone(),
            Some(BackgroundTone {
                fade: 100,
                behind: "#abcdef".into()
            })
        );
        d.fade = 30;
        d.behind = "blue".into();
        assert_eq!(
            d.tone(),
            Some(BackgroundTone {
                fade: 30,
                behind: "#000000".into()
            }),
            "a color that isn't one is black"
        );
        let back: Look = serde_json::from_str(
            r##"{"defaultSlide":{"heading":"","wording":[],"fade":40,"behind":"#ffffff"}}"##,
        )
        .unwrap();
        assert_eq!(back.default_slide.fade, 40);
        assert_eq!(back.default_slide.behind, "#ffffff");
    }

    #[test]
    fn the_default_slides_base_uses_the_church_name_when_there_is_no_heading() {
        let mut d = DefaultSlideLook {
            wording: vec![" Welcome ".into(), " ".into()],
            ..Default::default()
        };
        let base = d.base("Example Church");
        assert_eq!(base.heading, "Example Church");
        assert_eq!(base.wording, ["Welcome"]);
        assert_eq!(base.color, "#ffffff");
        d.heading = "Easter".into();
        assert_eq!(d.base("Example Church").heading, "Easter");
    }

    #[test]
    fn an_older_look_gets_typed_announcements_and_the_standard_sermon() {
        let old: Look = serde_json::from_str(r#"{"hymnNumber":"topLeft"}"#).unwrap();
        assert_eq!(old.announcement_look.style, AnnouncementStyle::List);
        assert_eq!(old.sermon_look.style, SermonStyle::Standard);
        assert_eq!(old.offering_look, SermonLook::default());
        assert_eq!(old.special_music_look, SermonLook::default());
        assert_eq!(
            old.transitions.for_kind(ContentKind::Sermon).kind,
            TransitionKind::Fade
        );
        // Both are always written, so the studio window always has them.
        let text = serde_json::to_string(&old).unwrap();
        assert!(text.contains("\"announcementLook\""));
        assert!(text.contains("\"sermonLook\""));
        let pages: Look = serde_json::from_str(
            r#"{"announcementLook":{"style":"pages"},"sermonLook":{"style":"freeform"}}"#,
        )
        .unwrap();
        assert_eq!(pages.announcement_look.style, AnnouncementStyle::Pages);
        assert_eq!(
            pages.announcement_look.text_size,
            AnnouncementLook::default().text_size
        );
        assert_eq!(pages.sermon_look.style, SermonStyle::Freeform);
    }
}
