//! Bringing in a PowerPoint file (`.pptx`) as freeform slides that can be
//! changed.
//!
//! A `.pptx` is a zip of XML parts. Each slide becomes one freeform page:
//!
//! - text boxes and placeholders become text layers, with bold and italic
//!   words, bullet points, size, colour and lining up kept;
//! - filled rectangles, rounded rectangles, ovals and lines become shapes
//!   (other filled shapes become rectangles);
//! - pictures (PNG, JPEG, GIF, WebP) become picture layers;
//! - the slide's background colour or picture becomes the page background.
//!
//! Positions are scaled from the slide to the 1920 × 1080 stage; a 4:3
//! slide sits in the middle with bars at the sides. Tables, charts,
//! diagrams, videos and pictures in other formats are left out and counted,
//! so the operator is told. Fonts become the standard font, and turned
//! shapes are placed unturned. The words are only ever read, never run.

use std::collections::HashMap;

use crate::freeform::{
    write_rich, FreeformPage, FreeformSet, Layer, LayerContent, PageBackground, RichRun, ShapeKind,
};
use crate::look::{Align, FontChoice, Vertical};

const STAGE_W: f64 = 1920.0;
const STAGE_H: f64 = 1080.0;
/// The default slide size (16:9) when the file doesn't say.
const DEFAULT_CX: f64 = 12_192_000.0;
const DEFAULT_CY: f64 = 6_858_000.0;
/// English Metric Units in one point.
const EMU_PER_PT: f64 = 12_700.0;
/// No part of a file is read bigger than this.
const MAX_PART: usize = 200 * 1024 * 1024;
const MAX_ENTRIES: usize = 20_000;
/// Groups inside groups deeper than this are left out.
const MAX_DEPTH: usize = 32;

#[derive(Debug, thiserror::Error)]
pub enum PptxError {
    #[error("This doesn't look like a PowerPoint (.pptx) file. An older .ppt file has to be saved as .pptx in PowerPoint or Keynote first.")]
    NotPptx,
    #[error("The PowerPoint file is damaged: {0}")]
    Damaged(String),
    #[error("The PowerPoint file has no slides.")]
    NoSlides,
    #[error("Couldn't keep a picture from the PowerPoint file: {0}")]
    Picture(String),
}

/// What was brought in, and what was left out.
#[derive(Debug)]
pub struct ImportedDeck {
    pub set: FreeformSet,
    /// How many of each kind of thing could not be brought in.
    pub left_out: LeftOut,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LeftOut {
    pub tables_charts_diagrams: usize,
    pub videos_and_sounds: usize,
    pub pictures: usize,
    pub hidden_slides: usize,
}

impl LeftOut {
    /// "2 tables, charts or diagrams and 1 video", or empty.
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        let mut add = |n: usize, one: &str, many: &str| {
            if n > 0 {
                parts.push(format!("{n} {}", if n == 1 { one } else { many }));
            }
        };
        add(
            self.tables_charts_diagrams,
            "table, chart or diagram",
            "tables, charts or diagrams",
        );
        add(self.videos_and_sounds, "video or sound", "videos or sounds");
        add(
            self.pictures,
            "picture in a format the app can't show",
            "pictures in formats the app can't show",
        );
        add(self.hidden_slides, "hidden slide", "hidden slides");
        match parts.len() {
            0 => String::new(),
            1 => parts.remove(0),
            _ => {
                let last = parts.pop().unwrap_or_default();
                format!("{} and {last}", parts.join(", "))
            }
        }
    }
}

/// Keeps one picture (file name, bytes) in the library and gives back its
/// path there.
pub type KeepPicture<'a> = dyn FnMut(&str, &[u8]) -> Result<String, String> + 'a;

/// Reads `bytes` (a whole `.pptx` file) as freeform slides called `title`.
/// Each picture is handed to `keep` with its file name and bytes, once, and
/// `keep` gives back its path in the library.
pub fn read_pptx(
    bytes: &[u8],
    title: &str,
    keep: &mut KeepPicture,
) -> Result<ImportedDeck, PptxError> {
    let zip = Zip::open(bytes)?;
    if !zip.has("ppt/presentation.xml") {
        return Err(PptxError::NotPptx);
    }
    let mut deck = Deck {
        zip: &zip,
        keep,
        kept: HashMap::new(),
        left_out: LeftOut::default(),
        parts: HashMap::new(),
    };
    let presentation = deck.part("ppt/presentation.xml")?;
    let size = presentation.child("sldSz");
    let cx = size.and_then(|s| s.num("cx")).unwrap_or(DEFAULT_CX);
    let cy = size.and_then(|s| s.num("cy")).unwrap_or(DEFAULT_CY);
    let scale = (STAGE_W / cx).min(STAGE_H / cy);
    let root = Transform {
        sx: scale,
        sy: scale,
        dx: (STAGE_W - cx * scale) / 2.0,
        dy: (STAGE_H - cy * scale) / 2.0,
    };
    let rels = deck.rels("ppt/presentation.xml")?;
    let slide_parts: Vec<String> = presentation
        .child("sldIdLst")
        .map(|l| {
            l.children_named("sldId")
                .filter_map(|s| s.attr("r:id"))
                .filter_map(|id| rels.get(id).cloned())
                .collect()
        })
        .unwrap_or_default();
    let mut set = FreeformSet::new(title);
    set.pages.clear();
    for part in slide_parts {
        if let Some(page) = deck.slide(&part, root, scale)? {
            set.pages.push(page);
        }
    }
    if set.pages.is_empty() {
        return Err(PptxError::NoSlides);
    }
    set.fill_ids();
    Ok(ImportedDeck {
        set,
        left_out: deck.left_out,
    })
}

// ---------- the slides ----------

/// Maps slide units (EMU) to the stage: `x * sx + dx`.
#[derive(Debug, Clone, Copy)]
struct Transform {
    sx: f64,
    sy: f64,
    dx: f64,
    dy: f64,
}

/// A box in slide units.
#[derive(Debug, Clone, Copy)]
struct Frame {
    x: f64,
    y: f64,
    cx: f64,
    cy: f64,
}

impl Transform {
    /// The transform for the children of a group with this `xfrm`.
    fn into_group(self, xfrm: &Node) -> Transform {
        let off = point(xfrm.child("off"), "x", "y");
        let ext = point(xfrm.child("ext"), "cx", "cy");
        let ch_off = point(xfrm.child("chOff"), "x", "y");
        let ch_ext = point(xfrm.child("chExt"), "cx", "cy");
        let kx = if ch_ext.0 > 0.0 {
            ext.0 / ch_ext.0
        } else {
            1.0
        };
        let ky = if ch_ext.1 > 0.0 {
            ext.1 / ch_ext.1
        } else {
            1.0
        };
        // child x → off.x + (x - chOff.x) * kx → then this transform.
        Transform {
            sx: self.sx * kx,
            sy: self.sy * ky,
            dx: self.dx + self.sx * (off.0 - ch_off.0 * kx),
            dy: self.dy + self.sy * (off.1 - ch_off.1 * ky),
        }
    }

    /// Where `frame` lands on the stage, as a layer's x, y, width, height.
    fn place(self, f: Frame) -> (i32, i32, u32, u32) {
        let x = (f.x * self.sx + self.dx).round();
        let y = (f.y * self.sy + self.dy).round();
        let w = (f.cx * self.sx)
            .round()
            .clamp(1.0, f64::from(crate::freeform::MAX_LAYER_WIDTH));
        let h = (f.cy * self.sy)
            .round()
            .clamp(1.0, f64::from(crate::freeform::MAX_LAYER_HEIGHT));
        (
            x.clamp(-20_000.0, 20_000.0) as i32,
            y.clamp(-20_000.0, 20_000.0) as i32,
            w as u32,
            h as u32,
        )
    }
}

fn point(node: Option<&Node>, a: &str, b: &str) -> (f64, f64) {
    node.map(|n| (n.num(a).unwrap_or(0.0), n.num(b).unwrap_or(0.0)))
        .unwrap_or((0.0, 0.0))
}

fn frame_of(xfrm: &Node) -> Option<Frame> {
    let off = xfrm.child("off")?;
    let ext = xfrm.child("ext")?;
    Some(Frame {
        x: off.num("x")?,
        y: off.num("y")?,
        cx: ext.num("cx")?,
        cy: ext.num("cy")?,
    })
}

/// A placeholder's kind and number, as `<p:ph type="…" idx="…">` gives them.
#[derive(Debug, Clone)]
struct Ph {
    kind: String,
    idx: Option<String>,
}

impl Ph {
    fn of(shape: &Node) -> Option<Ph> {
        let nv = shape.children.iter().find(|c| c.name.starts_with("nv"))?;
        let ph = nv.child("nvPr")?.child("ph")?;
        Some(Ph {
            kind: ph.attr("type").unwrap_or("body").to_string(),
            idx: ph.attr("idx").map(str::to_string),
        })
    }

    /// Title-like placeholders share the title's look.
    fn is_title(&self) -> bool {
        matches!(self.kind.as_str(), "title" | "ctrTitle")
    }

    fn text_style(&self) -> &'static str {
        if self.is_title() {
            "titleStyle"
        } else if matches!(self.kind.as_str(), "body" | "subTitle" | "obj") {
            "bodyStyle"
        } else {
            "otherStyle"
        }
    }

    fn matches(&self, other: &Ph) -> bool {
        if let (Some(a), Some(b)) = (&self.idx, &other.idx) {
            if a == b {
                return true;
            }
        }
        let norm = |k: &str| match k {
            "ctrTitle" => "title".to_string(),
            "subTitle" | "obj" => "body".to_string(),
            k => k.to_string(),
        };
        self.idx.is_none() && norm(&self.kind) == norm(&other.kind)
    }
}

/// The layout and master behind a slide, for what its shapes leave out.
struct Inherited<'n> {
    /// The layout first, then the master.
    trees: Vec<&'n Node>,
    master: Option<&'n Node>,
    theme: &'n Theme,
}

impl<'n> Inherited<'n> {
    /// The placeholder shapes that match `ph`: the layout's, then the master's.
    fn placeholders(&self, ph: &Ph) -> Vec<&'n Node> {
        let by_kind = Ph {
            kind: ph.kind.clone(),
            idx: None,
        };
        let mut found = Vec::new();
        for tree in &self.trees {
            let Some(shapes) = tree.child("cSld").and_then(|c| c.child("spTree")) else {
                continue;
            };
            let has = |want: &Ph| {
                shapes
                    .children
                    .iter()
                    .find(|s| Ph::of(s).is_some_and(|p| want.matches(&p)))
            };
            // By number first, then by kind (a master's placeholders have
            // kinds, and often no numbers).
            if let Some(s) = has(ph).or_else(|| has(&by_kind)) {
                found.push(s);
            }
        }
        found
    }

    /// The master's `<p:txStyles>` entry for a placeholder kind and level.
    fn master_level(&self, style: &str, level: usize) -> Option<&'n Node> {
        self.master?
            .child("txStyles")?
            .child(style)?
            .child(&format!("lvl{level}pPr"))
    }
}

/// Theme colours by name (dk1, lt1, accent1…).
#[derive(Debug, Default)]
struct Theme {
    colors: HashMap<String, String>,
}

impl Theme {
    fn read(node: &Node) -> Theme {
        let mut colors = HashMap::new();
        let scheme = node
            .child("themeElements")
            .and_then(|t| t.child("clrScheme"));
        if let Some(scheme) = scheme {
            for c in &scheme.children {
                let value = c
                    .child("srgbClr")
                    .and_then(|s| s.attr("val"))
                    .or_else(|| c.child("sysClr").and_then(|s| s.attr("lastClr")));
                if let Some(v) = value.and_then(hex6) {
                    colors.insert(c.name.clone(), v);
                }
            }
        }
        Theme { colors }
    }

    fn scheme(&self, name: &str) -> Option<String> {
        let name = match name {
            "bg1" => "lt1",
            "tx1" | "phClr" => "dk1",
            "bg2" => "lt2",
            "tx2" => "dk2",
            n => n,
        };
        self.colors.get(name).cloned().or_else(|| match name {
            "lt1" => Some("#ffffff".into()),
            "dk1" => Some("#000000".into()),
            _ => None,
        })
    }
}

fn hex6(v: &str) -> Option<String> {
    (v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| format!("#{}", v.to_ascii_lowercase()))
}

/// The colour (and opacity, 0–100) a fill or colour element holds.
fn color_in(node: &Node, theme: &Theme) -> Option<(String, u8)> {
    for c in &node.children {
        let base = match c.name.as_str() {
            "srgbClr" => c.attr("val").and_then(hex6),
            "schemeClr" => c.attr("val").and_then(|v| theme.scheme(v)),
            "sysClr" => c.attr("lastClr").and_then(hex6),
            "prstClr" => match c.attr("val") {
                Some("black") => Some("#000000".into()),
                Some("white") => Some("#ffffff".into()),
                Some("red") => Some("#ff0000".into()),
                Some("blue") => Some("#0000ff".into()),
                Some("green") => Some("#008000".into()),
                Some("yellow") => Some("#ffff00".into()),
                _ => None,
            },
            _ => continue,
        };
        let base = base?;
        return Some(adjust(&base, c));
    }
    None
}

/// Applies `lumMod`, `lumOff`, `tint`, `shade` and `alpha` to a colour.
fn adjust(hex: &str, color: &Node) -> (String, u8) {
    let v = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
    let mut rgb = [
        f64::from((v >> 16) & 255) / 255.0,
        f64::from((v >> 8) & 255) / 255.0,
        f64::from(v & 255) / 255.0,
    ];
    let mut alpha = 100.0;
    for m in &color.children {
        let val = m.num("val").unwrap_or(100_000.0) / 100_000.0;
        match m.name.as_str() {
            "lumMod" | "lumOff" => {
                let (h, s, mut l) = to_hsl(rgb);
                if m.name == "lumMod" {
                    l *= val;
                } else {
                    l += val;
                }
                rgb = from_hsl(h, s, l.clamp(0.0, 1.0));
            }
            "shade" => rgb = rgb.map(|c| c * val),
            "tint" => rgb = rgb.map(|c| c + (1.0 - c) * (1.0 - val)),
            "alpha" => alpha = val * 100.0,
            _ => {}
        }
    }
    let [r, g, b] = rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    (
        format!("#{r:02x}{g:02x}{b:02x}"),
        alpha.clamp(0.0, 100.0).round() as u8,
    )
}

fn to_hsl([r, g, b]: [f64; 3]) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

fn from_hsl(h: f64, s: f64, l: f64) -> [f64; 3] {
    if s == 0.0 {
        return [l, l, l];
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f64| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0)]
}

struct Deck<'z, 'k> {
    zip: &'z Zip<'z>,
    keep: &'k mut KeepPicture<'k>,
    /// Pictures already kept, by part name.
    kept: HashMap<String, String>,
    left_out: LeftOut,
    parts: HashMap<String, std::rc::Rc<Node>>,
}

fn damaged(e: impl std::fmt::Display) -> PptxError {
    PptxError::Damaged(e.to_string())
}

/// `ppt/slides/slide1.xml` → `ppt/slides/_rels/slide1.xml.rels`.
fn rels_name(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

/// A relationship's target, from the part's folder (`../media/a.png` from
/// `ppt/slides/slide1.xml` is `ppt/media/a.png`).
fn resolve_target(part: &str, target: &str) -> String {
    if let Some(abs) = target.strip_prefix('/') {
        return abs.to_string();
    }
    let mut segments: Vec<&str> = part.split('/').collect();
    segments.pop();
    for seg in target.split('/') {
        match seg {
            ".." => {
                segments.pop();
            }
            "." | "" => {}
            s => segments.push(s),
        }
    }
    segments.join("/")
}

impl Deck<'_, '_> {
    fn part(&mut self, name: &str) -> Result<std::rc::Rc<Node>, PptxError> {
        if let Some(n) = self.parts.get(name) {
            return Ok(n.clone());
        }
        let bytes = self
            .zip
            .read(name)
            .ok_or_else(|| damaged(format!("{name} is missing")))??;
        let text = String::from_utf8_lossy(&bytes);
        let node = std::rc::Rc::new(parse_xml(&text).map_err(|e| damaged(format!("{name}: {e}")))?);
        self.parts.insert(name.to_string(), node.clone());
        Ok(node)
    }

    /// A part's relationships: id → part name (external links left out).
    fn rels(&mut self, part: &str) -> Result<HashMap<String, String>, PptxError> {
        let name = rels_name(part);
        let mut map = HashMap::new();
        if !self.zip.has(&name) {
            return Ok(map);
        }
        let node = self.part(&name)?;
        for r in node.children_named("Relationship") {
            if r.attr("TargetMode") == Some("External") {
                continue;
            }
            if let (Some(id), Some(target)) = (r.attr("Id"), r.attr("Target")) {
                map.insert(id.to_string(), resolve_target(part, target));
            }
        }
        Ok(map)
    }

    /// The first relationship of a part whose target is in `folder`.
    fn related(rels: &HashMap<String, String>, folder: &str) -> Option<String> {
        let mut found: Vec<&String> = rels.values().filter(|t| t.contains(folder)).collect();
        found.sort();
        found.first().map(|s| s.to_string())
    }

    /// Keeps a picture part in the library; None for a format the app
    /// can't show.
    fn picture(&mut self, part: &str) -> Result<Option<String>, PptxError> {
        if let Some(path) = self.kept.get(part) {
            return Ok(Some(path.clone()));
        }
        let ext = part.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
            self.left_out.pictures += 1;
            return Ok(None);
        }
        let Some(bytes) = self.zip.read(part) else {
            return Ok(None);
        };
        let bytes = bytes?;
        let name = part.rsplit('/').next().unwrap_or("picture.png");
        let path = (self.keep)(name, &bytes).map_err(PptxError::Picture)?;
        self.kept.insert(part.to_string(), path.clone());
        Ok(Some(path))
    }

    fn slide(
        &mut self,
        part: &str,
        root: Transform,
        scale: f64,
    ) -> Result<Option<FreeformPage>, PptxError> {
        let slide = self.part(part)?;
        if slide.attr("show") == Some("0") {
            self.left_out.hidden_slides += 1;
            return Ok(None);
        }
        let rels = self.rels(part)?;
        let layout_part = Self::related(&rels, "slideLayouts/");
        let (layout, layout_rels) = match &layout_part {
            Some(p) => (Some(self.part(p)?), self.rels(p)?),
            None => (None, HashMap::new()),
        };
        let master_part = Self::related(&layout_rels, "slideMasters/");
        let (master, master_rels) = match &master_part {
            Some(p) => (Some(self.part(p)?), self.rels(p)?),
            None => (None, HashMap::new()),
        };
        let theme = match Self::related(&master_rels, "theme/") {
            Some(p) => Theme::read(&*self.part(&p)?),
            None => Theme::default(),
        };

        // The background: the slide's own, else the layout's, else the master's.
        let mut background = None;
        let sources = [
            (Some(slide.clone()), &rels),
            (layout.clone(), &layout_rels),
            (master.clone(), &master_rels),
        ];
        for (node, node_rels) in &sources {
            let Some(node) = node else { continue };
            if let Some(bg) = node.child("cSld").and_then(|c| c.child("bg")) {
                background = self.background(bg, node_rels, &theme)?;
                if background.is_some() {
                    break;
                }
            }
        }
        let background = background.unwrap_or(PageBackground::Color {
            color: theme.scheme("bg1").unwrap_or_else(|| "#ffffff".into()),
        });

        let mut trees = Vec::new();
        if let Some(l) = &layout {
            trees.push(&**l);
        }
        if let Some(m) = &master {
            trees.push(&**m);
        }
        let inherited = Inherited {
            trees,
            master: master.as_deref(),
            theme: &theme,
        };
        let mut layers = Vec::new();
        if let Some(tree) = slide.child("cSld").and_then(|c| c.child("spTree")) {
            self.shapes(tree, root, scale, &rels, &inherited, &mut layers, 0)?;
        }
        Ok(Some(FreeformPage {
            id: String::new(),
            background,
            layers,
        }))
    }

    fn background(
        &mut self,
        bg: &Node,
        rels: &HashMap<String, String>,
        theme: &Theme,
    ) -> Result<Option<PageBackground>, PptxError> {
        if let Some(pr) = bg.child("bgPr") {
            if let Some(fill) = pr.child("solidFill") {
                return Ok(color_in(fill, theme).map(|(color, _)| PageBackground::Color { color }));
            }
            if let Some(fill) = pr.child("gradFill") {
                let first = fill.child("gsLst").and_then(|l| l.children.first());
                return Ok(first
                    .and_then(|g| color_in(g, theme))
                    .map(|(color, _)| PageBackground::Color { color }));
            }
            if let Some(embed) = pr
                .child("blipFill")
                .and_then(|f| f.child("blip"))
                .and_then(|b| b.attr("r:embed"))
            {
                if let Some(target) = rels.get(embed).cloned() {
                    if let Some(path) = self.picture(&target)? {
                        return Ok(Some(PageBackground::File { path }));
                    }
                }
            }
        }
        if let Some(r) = bg.child("bgRef") {
            return Ok(color_in(r, theme).map(|(color, _)| PageBackground::Color { color }));
        }
        Ok(None)
    }

    #[allow(clippy::too_many_arguments)]
    fn shapes(
        &mut self,
        tree: &Node,
        tf: Transform,
        scale: f64,
        rels: &HashMap<String, String>,
        inherited: &Inherited,
        layers: &mut Vec<Layer>,
        depth: usize,
    ) -> Result<(), PptxError> {
        if depth > MAX_DEPTH {
            return Ok(());
        }
        for shape in &tree.children {
            let nv = shape.children.iter().find(|c| c.name.starts_with("nv"));
            let hidden = nv
                .and_then(|n| n.child("cNvPr"))
                .is_some_and(|c| c.attr("hidden") == Some("1") || c.attr("hidden") == Some("true"));
            if hidden {
                continue;
            }
            match shape.name.as_str() {
                "sp" | "cxnSp" => self.shape(shape, tf, scale, inherited, layers),
                "pic" => self.pic(shape, tf, rels, inherited, layers)?,
                "grpSp" => {
                    let inner = shape
                        .child("grpSpPr")
                        .and_then(|p| p.child("xfrm"))
                        .map(|x| tf.into_group(x))
                        .unwrap_or(tf);
                    self.shapes(shape, inner, scale, rels, inherited, layers, depth + 1)?;
                }
                "graphicFrame" => self.left_out.tables_charts_diagrams += 1,
                "AlternateContent" => {
                    // Newer content with an older fallback: use the fallback.
                    if let Some(fallback) = shape.child("Fallback") {
                        self.shapes(fallback, tf, scale, rels, inherited, layers, depth + 1)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The shape's frame, from itself or the placeholder it fills.
    fn frame(shape: &Node, props: &str, inherited: &Inherited) -> Option<Frame> {
        if let Some(f) = shape
            .child(props)
            .and_then(|p| p.child("xfrm"))
            .and_then(frame_of)
        {
            return Some(f);
        }
        let ph = Ph::of(shape)?;
        inherited.placeholders(&ph).into_iter().find_map(|s| {
            s.child("spPr")
                .and_then(|p| p.child("xfrm"))
                .and_then(frame_of)
        })
    }

    fn pic(
        &mut self,
        shape: &Node,
        tf: Transform,
        rels: &HashMap<String, String>,
        inherited: &Inherited,
        layers: &mut Vec<Layer>,
    ) -> Result<(), PptxError> {
        let nv_pr = shape.child("nvPicPr").and_then(|n| n.child("nvPr"));
        let media = nv_pr.is_some_and(|n| {
            n.children.iter().any(|c| {
                matches!(
                    c.name.as_str(),
                    "videoFile" | "audioFile" | "quickTimeFile" | "wavAudioFile" | "audioCd"
                )
            })
        });
        if media {
            self.left_out.videos_and_sounds += 1;
            return Ok(());
        }
        let Some(frame) = Self::frame(shape, "spPr", inherited) else {
            return Ok(());
        };
        let embed = shape
            .child("blipFill")
            .and_then(|f| f.child("blip"))
            .and_then(|b| b.attr("r:embed"));
        let Some(target) = embed.and_then(|e| rels.get(e)).cloned() else {
            return Ok(());
        };
        if let Some(path) = self.picture(&target)? {
            let (x, y, width, height) = tf.place(frame);
            layers.push(Layer {
                id: String::new(),
                x,
                y,
                width,
                height,
                opacity: 100,
                content: LayerContent::Picture { path },
            });
        }
        Ok(())
    }

    fn shape(
        &mut self,
        shape: &Node,
        tf: Transform,
        scale: f64,
        inherited: &Inherited,
        layers: &mut Vec<Layer>,
    ) {
        let Some(frame) = Self::frame(shape, "spPr", inherited) else {
            return;
        };
        let (x, y, width, height) = tf.place(frame);
        let theme = inherited.theme;
        let props = shape.child("spPr");
        let geometry = props
            .and_then(|p| p.child("prstGeom"))
            .and_then(|g| g.attr("prst"))
            .unwrap_or("rect");
        let is_line = shape.name == "cxnSp" || geometry == "line" || geometry.contains("Connector");
        // The fill: its own, else none if it says so, else the theme style's.
        let fill = if is_line {
            props
                .and_then(|p| p.child("ln"))
                .filter(|l| l.child("noFill").is_none())
                .and_then(|l| l.child("solidFill"))
                .and_then(|f| color_in(f, theme))
                .or_else(|| {
                    shape
                        .child("style")
                        .and_then(|s| s.child("lnRef"))
                        .and_then(|r| color_in(r, theme))
                })
        } else if props.is_some_and(|p| p.child("noFill").is_some()) {
            None
        } else if let Some(f) = props.and_then(|p| p.child("solidFill")) {
            color_in(f, theme)
        } else if let Some(g) = props.and_then(|p| p.child("gradFill")) {
            g.child("gsLst")
                .and_then(|l| l.children.first())
                .and_then(|s| color_in(s, theme))
        } else if Ph::of(shape).is_none() {
            shape
                .child("style")
                .and_then(|s| s.child("fillRef"))
                .filter(|r| r.attr("idx") != Some("0"))
                .and_then(|r| color_in(r, theme))
        } else {
            None
        };
        if let Some((color, opacity)) = fill {
            let kind = if is_line {
                ShapeKind::Line
            } else {
                match geometry {
                    "ellipse" => ShapeKind::Ellipse,
                    "roundRect" => ShapeKind::Rounded,
                    _ => ShapeKind::Rectangle,
                }
            };
            let (lx, ly, lw, lh) = if is_line {
                // A line is a thin box along its longer side.
                let thick = props
                    .and_then(|p| p.child("ln"))
                    .and_then(|l| l.num("w"))
                    .unwrap_or(EMU_PER_PT)
                    * tf.sx;
                let thick = thick.round().max(2.0) as u32;
                if width >= height {
                    (x, y + height as i32 / 2 - thick as i32 / 2, width, thick)
                } else {
                    (x + width as i32 / 2 - thick as i32 / 2, y, thick, height)
                }
            } else {
                (x, y, width, height)
            };
            layers.push(Layer {
                id: String::new(),
                x: lx,
                y: ly,
                width: lw,
                height: lh,
                opacity,
                content: LayerContent::Shape { shape: kind, color },
            });
        }
        if let Some(body) = shape.child("txBody") {
            if let Some(layer) =
                text_layer(shape, body, (x, y, width, height), tf, scale, inherited)
            {
                layers.push(layer);
            }
        }
    }
}

/// The first value found by `get` in the paragraph's own properties, the
/// shape's list style, the placeholders behind it, then the master's text
/// style for its kind.
fn inherit<T>(
    ppr: Option<&Node>,
    shape: &Node,
    ph: Option<&Ph>,
    level: usize,
    inherited: &Inherited,
    get: &dyn Fn(&Node) -> Option<T>,
) -> Option<T> {
    let lvl = format!("lvl{level}pPr");
    if let Some(v) = ppr.and_then(get) {
        return Some(v);
    }
    let list_level = |s: &Node| {
        s.child("txBody")
            .and_then(|b| b.child("lstStyle"))
            .and_then(|l| l.child(&lvl))
            .and_then(get)
    };
    if let Some(v) = list_level(shape) {
        return Some(v);
    }
    let ph = ph?;
    for s in inherited.placeholders(ph) {
        if let Some(v) = list_level(s) {
            return Some(v);
        }
    }
    inherited.master_level(ph.text_style(), level).and_then(get)
}

fn text_layer(
    shape: &Node,
    body: &Node,
    (x, y, width, height): (i32, i32, u32, u32),
    tf: Transform,
    scale: f64,
    inherited: &Inherited,
) -> Option<Layer> {
    let theme = inherited.theme;
    let ph = Ph::of(shape);
    let ph = ph.as_ref();
    let mut lines: Vec<(bool, Vec<RichRun>)> = Vec::new();
    let mut size_pt: Option<f64> = None;
    let mut color: Option<String> = None;
    let mut align: Option<Align> = None;
    for p in body.children_named("p") {
        let ppr = p.child("pPr");
        let level = ppr.and_then(|r| r.num("lvl")).unwrap_or(0.0) as usize + 1;
        let level = level.clamp(1, 9);
        let bullet = inherit(ppr, shape, ph, level, inherited, &|n: &Node| {
            if n.child("buNone").is_some() {
                Some(false)
            } else if n.child("buChar").is_some() || n.child("buAutoNum").is_some() {
                Some(true)
            } else {
                None
            }
        })
        .unwrap_or(false);
        if align.is_none() {
            align = inherit(
                ppr,
                shape,
                ph,
                level,
                inherited,
                &|n: &Node| match n.attr("algn") {
                    Some("ctr") => Some(Align::Center),
                    Some("r") => Some(Align::Right),
                    Some("l") | Some("just") | Some("dist") => Some(Align::Left),
                    _ => None,
                },
            );
        }
        let def_rpr = |n: &Node| n.child("defRPr").cloned();
        let defaults = inherit(ppr, shape, ph, level, inherited, &def_rpr);
        let mut runs = Vec::new();
        let mut line_bullet = bullet;
        for r in &p.children {
            match r.name.as_str() {
                "r" | "fld" => {
                    let text = r.child("t").map(|t| t.text.clone()).unwrap_or_default();
                    if text.is_empty() {
                        continue;
                    }
                    let rpr = r.child("rPr");
                    let flag = |name: &str| {
                        rpr.and_then(|p| p.attr(name))
                            .or_else(|| defaults.as_ref().and_then(|d| d.attr(name)))
                            .is_some_and(|v| v == "1" || v == "true")
                    };
                    let (bold, italic) = (flag("b"), flag("i"));
                    if size_pt.is_none() {
                        size_pt = rpr
                            .and_then(|p| p.num("sz"))
                            .or_else(|| defaults.as_ref().and_then(|d| d.num("sz")))
                            .map(|s| s / 100.0);
                    }
                    if color.is_none() {
                        color = rpr
                            .and_then(|p| p.child("solidFill"))
                            .or_else(|| defaults.as_ref().and_then(|d| d.child("solidFill")))
                            .and_then(|f| color_in(f, theme))
                            .map(|(c, _)| c);
                    }
                    runs.push(RichRun { text, bold, italic });
                }
                "br" => {
                    lines.push((line_bullet, std::mem::take(&mut runs)));
                    line_bullet = false;
                }
                _ => {}
            }
        }
        // An empty paragraph is a gap, never a bullet.
        let has_words = runs.iter().any(|r| !r.text.trim().is_empty());
        lines.push((line_bullet && has_words, runs));
    }
    while lines
        .last()
        .is_some_and(|(_, r)| r.iter().all(|r| r.text.trim().is_empty()))
    {
        lines.pop();
    }
    if lines
        .iter()
        .all(|(_, r)| r.iter().all(|r| r.text.trim().is_empty()))
    {
        return None;
    }
    // When every word is bold (or italic), say so for the whole box instead.
    let all = |f: &dyn Fn(&RichRun) -> bool| {
        lines
            .iter()
            .flat_map(|(_, r)| r.iter())
            .filter(|r| !r.text.trim().is_empty())
            .all(f)
    };
    let all_bold = all(&|r| r.bold);
    let all_italic = all(&|r| r.italic);
    for (_, runs) in &mut lines {
        for r in runs.iter_mut() {
            r.bold &= !all_bold;
            r.italic &= !all_italic;
        }
    }
    let size_pt = size_pt.unwrap_or(match ph {
        Some(p) if p.is_title() => 44.0,
        Some(p) if p.text_style() == "bodyStyle" => 28.0,
        _ => 18.0,
    });
    // Shrink-on-overflow text (`normAutofit fontScale`) is drawn smaller.
    let font_scale = body
        .child("bodyPr")
        .and_then(|b| b.child("normAutofit"))
        .and_then(|a| a.num("fontScale"))
        .map(|s| s / 100_000.0)
        .unwrap_or(1.0);
    let size_px = (size_pt * EMU_PER_PT * scale * font_scale).round().max(1.0) as u32;
    let body_pr = |s: &Node| s.child("txBody").and_then(|b| b.child("bodyPr")).cloned();
    let mut body_prs: Vec<Node> = body.child("bodyPr").cloned().into_iter().collect();
    if let Some(ph) = ph {
        body_prs.extend(inherited.placeholders(ph).into_iter().filter_map(body_pr));
    }
    let vertical = body_prs
        .iter()
        .find_map(|b| b.attr("anchor"))
        .map(|a| match a {
            "ctr" => Vertical::Middle,
            "b" => Vertical::Bottom,
            _ => Vertical::Top,
        })
        .unwrap_or(match ph.map(|p| p.kind.as_str()) {
            Some("ctrTitle") => Vertical::Bottom,
            Some("title") => Vertical::Middle,
            _ => Vertical::Top,
        });
    // Text sits inside the box's margins (0.1" left and right, 0.05" above
    // and below unless the file says otherwise).
    let inset =
        |name: &str, default: f64| body_prs.iter().find_map(|b| b.num(name)).unwrap_or(default);
    let l = (inset("lIns", 91_440.0) * tf.sx).round() as i32;
    let r = (inset("rIns", 91_440.0) * tf.sx).round() as i32;
    let t = (inset("tIns", 45_720.0) * tf.sy).round() as i32;
    let b = (inset("bIns", 45_720.0) * tf.sy).round() as i32;
    let width = (width as i32 - l - r).max(20) as u32;
    let height = (height as i32 - t - b).max(20) as u32;
    let color = color
        .or_else(|| {
            // Text on a filled shape takes the style's font colour.
            shape
                .child("style")
                .and_then(|s| s.child("fontRef"))
                .and_then(|f| color_in(f, theme))
                .map(|(c, _)| c)
        })
        .unwrap_or_else(|| theme.scheme("tx1").unwrap_or_else(|| "#000000".into()));
    Some(Layer {
        id: String::new(),
        x: x + l,
        y: y + t,
        width,
        height,
        opacity: 100,
        content: LayerContent::Text {
            text: write_rich(&lines),
            font: FontChoice::Standard,
            color,
            bold: all_bold,
            italic: all_italic,
            align: align.unwrap_or(match ph.map(|p| p.kind.as_str()) {
                Some("ctrTitle") | Some("subTitle") => Align::Center,
                _ => Align::Left,
            }),
            vertical,
            shadow: false,
            size: size_px,
        },
    })
}

// ---------- a small XML reader ----------

/// One element: its name without the namespace prefix, its attributes
/// (names keep their prefix, as in `r:embed`), its children and its text.
#[derive(Debug, Clone, Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Node>,
    text: String,
}

impl Node {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    fn num(&self, name: &str) -> Option<f64> {
        self.attr(name)?
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    }

    fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }
}

fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// Reads `&amp;`, `&lt;`, `&#233;` and the like.
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e <= 12) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let ch = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            e if e.starts_with("#x") || e.starts_with("#X") => u32::from_str_radix(&e[2..], 16)
                .ok()
                .and_then(char::from_u32),
            e if e.starts_with('#') => e[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Parses an XML document into its root element. Comments, processing
/// instructions and declarations are skipped; a DOCTYPE is refused.
fn parse_xml(text: &str) -> Result<Node, String> {
    let mut stack: Vec<Node> = vec![Node::default()];
    let mut rest = text;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            if let Some(top) = stack.last_mut() {
                top.text.push_str(&unescape(rest));
            }
            break;
        };
        if lt > 0 {
            let t = &rest[..lt];
            if let Some(top) = stack.last_mut() {
                top.text.push_str(&unescape(t));
            }
        }
        rest = &rest[lt..];
        if let Some(r) = rest.strip_prefix("<!--") {
            let end = r.find("-->").ok_or("a comment never ends")?;
            rest = &r[end + 3..];
        } else if let Some(r) = rest.strip_prefix("<![CDATA[") {
            let end = r.find("]]>").ok_or("a CDATA section never ends")?;
            if let Some(top) = stack.last_mut() {
                top.text.push_str(&r[..end]);
            }
            rest = &r[end + 3..];
        } else if rest.starts_with("<!") {
            return Err("it has a DOCTYPE, which isn't allowed".into());
        } else if let Some(r) = rest.strip_prefix("<?") {
            let end = r.find("?>").ok_or("a declaration never ends")?;
            rest = &r[end + 2..];
        } else if let Some(r) = rest.strip_prefix("</") {
            let end = r.find('>').ok_or("a closing tag never ends")?;
            let name = local(r[..end].trim());
            let node = stack.pop().ok_or("too many closing tags")?;
            if node.name != name || stack.is_empty() {
                return Err(format!("</{name}> doesn't match <{}>", node.name));
            }
            if let Some(parent) = stack.last_mut() {
                parent.children.push(node);
            }
            rest = &r[end + 1..];
        } else {
            // A start tag: find its end outside quoted values.
            let bytes = rest.as_bytes();
            let mut quote = None;
            let mut end = None;
            for (i, &c) in bytes.iter().enumerate().skip(1) {
                match (quote, c) {
                    (Some(q), c) if c == q => quote = None,
                    (Some(_), _) => {}
                    (None, b'"') | (None, b'\'') => quote = Some(c),
                    (None, b'>') => {
                        end = Some(i);
                        break;
                    }
                    _ => {}
                }
            }
            let end = end.ok_or("a tag never ends")?;
            let mut inner = &rest[1..end];
            let empty = inner.ends_with('/');
            if empty {
                inner = &inner[..inner.len() - 1];
            }
            let node = parse_tag(inner)?;
            if empty {
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            } else {
                if stack.len() > 512 {
                    return Err("it is nested too deeply".into());
                }
                stack.push(node);
            }
            rest = &rest[end + 1..];
        }
    }
    if stack.len() != 1 {
        return Err("it ends too soon".into());
    }
    let mut doc = stack.pop().unwrap_or_default();
    doc.children.pop().ok_or_else(|| "it is empty".to_string())
}

fn parse_tag(inner: &str) -> Result<Node, String> {
    let inner = inner.trim();
    let name_end = inner
        .find(|c: char| c.is_whitespace())
        .unwrap_or(inner.len());
    let name = &inner[..name_end];
    if name.is_empty() {
        return Err("a tag has no name".into());
    }
    let mut node = Node {
        name: local(name).to_string(),
        ..Node::default()
    };
    let mut rest = inner[name_end..].trim_start();
    while !rest.is_empty() {
        let eq = rest.find('=').ok_or("an attribute has no value")?;
        let key = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let q = after.chars().next().ok_or("an attribute has no value")?;
        if q != '"' && q != '\'' {
            return Err("an attribute's value isn't quoted".into());
        }
        let close = after[1..]
            .find(q)
            .ok_or("an attribute's value never ends")?;
        node.attrs
            .push((key.to_string(), unescape(&after[1..1 + close])));
        rest = after[close + 2..].trim_start();
    }
    Ok(node)
}

// ---------- a small zip reader ----------

struct ZipEntry {
    method: u16,
    compressed: usize,
    size: usize,
    local: usize,
}

struct Zip<'a> {
    data: &'a [u8],
    entries: HashMap<String, ZipEntry>,
}

fn u16_at(d: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(d: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?))
}

impl<'a> Zip<'a> {
    fn open(data: &'a [u8]) -> Result<Zip<'a>, PptxError> {
        if data.len() < 22 || !data.starts_with(b"PK") {
            return Err(PptxError::NotPptx);
        }
        // The end-of-directory record is in the last 64 KB.
        let from = data.len().saturating_sub(22 + 65_535);
        let eocd = (from..=data.len() - 22)
            .rev()
            .find(|&i| u32_at(data, i) == Some(0x0605_4b50))
            .ok_or(PptxError::NotPptx)?;
        let count = usize::from(u16_at(data, eocd + 10).ok_or(PptxError::NotPptx)?);
        let dir = u32_at(data, eocd + 16).ok_or(PptxError::NotPptx)? as usize;
        if count > MAX_ENTRIES {
            return Err(damaged("it has too many parts"));
        }
        let mut entries = HashMap::new();
        let mut at = dir;
        for _ in 0..count {
            if u32_at(data, at) != Some(0x0201_4b50) {
                return Err(damaged("its list of parts is broken"));
            }
            let field = |o: usize| {
                u32_at(data, at + o).ok_or_else(|| damaged("its list of parts is cut short"))
            };
            let short = |o: usize| {
                u16_at(data, at + o).ok_or_else(|| damaged("its list of parts is cut short"))
            };
            let method = short(10)?;
            let compressed = field(20)? as usize;
            let size = field(24)? as usize;
            let name_len = usize::from(short(28)?);
            let extra = usize::from(short(30)?);
            let comment = usize::from(short(32)?);
            let local = field(42)? as usize;
            let name = data
                .get(at + 46..at + 46 + name_len)
                .ok_or_else(|| damaged("its list of parts is cut short"))?;
            let name = String::from_utf8_lossy(name).into_owned();
            entries.insert(
                name,
                ZipEntry {
                    method,
                    compressed,
                    size,
                    local,
                },
            );
            at += 46 + name_len + extra + comment;
        }
        Ok(Zip { data, entries })
    }

    fn has(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    /// A part's bytes; None if the file has no such part.
    fn read(&self, name: &str) -> Option<Result<Vec<u8>, PptxError>> {
        let e = self.entries.get(name)?;
        Some(self.read_entry(name, e))
    }

    fn read_entry(&self, name: &str, e: &ZipEntry) -> Result<Vec<u8>, PptxError> {
        let d = self.data;
        if u32_at(d, e.local) != Some(0x0403_4b50) {
            return Err(damaged(format!("{name} can't be found in it")));
        }
        let name_len = usize::from(u16_at(d, e.local + 26).unwrap_or(0));
        let extra = usize::from(u16_at(d, e.local + 28).unwrap_or(0));
        let start = e.local + 30 + name_len + extra;
        let raw = d
            .get(start..start.saturating_add(e.compressed))
            .ok_or_else(|| damaged(format!("{name} is cut short")))?;
        if e.size > MAX_PART {
            return Err(damaged(format!("{name} is too big")));
        }
        match e.method {
            0 => Ok(raw.to_vec()),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, MAX_PART)
                .map_err(|_| damaged(format!("{name} can't be unpacked"))),
            _ => Err(damaged(format!(
                "{name} is packed in a way the app can't read"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a zip (stored, not packed) from parts.
    fn zip(parts: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut dir = Vec::new();
        for (name, data) in parts {
            let offset = out.len() as u32;
            out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            out.extend_from_slice(&[0; 4]); // crc (not checked)
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(data);
            dir.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            dir.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            dir.extend_from_slice(&[0; 4]);
            dir.extend_from_slice(&(data.len() as u32).to_le_bytes());
            dir.extend_from_slice(&(data.len() as u32).to_le_bytes());
            dir.extend_from_slice(&(name.len() as u16).to_le_bytes());
            dir.extend_from_slice(&[0; 12]);
            dir.extend_from_slice(&offset.to_le_bytes());
            dir.extend_from_slice(name.as_bytes());
        }
        let dir_at = out.len() as u32;
        let dir_len = dir.len() as u32;
        out.extend_from_slice(&dir);
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
        out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
        out.extend_from_slice(&dir_len.to_le_bytes());
        out.extend_from_slice(&dir_at.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out
    }

    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;

    fn rels(items: &[(&str, &str)]) -> String {
        let mut s = String::from(
            r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
        );
        for (id, target) in items {
            s.push_str(&format!(
                r#"<Relationship Id="{id}" Type="x" Target="{target}"/>"#
            ));
        }
        s.push_str("</Relationships>");
        s
    }

    fn deck(slide: &str) -> Vec<u8> {
        deck_wide(slide, 12_192_000)
    }

    fn deck_wide(slide: &str, cx: u32) -> Vec<u8> {
        let presentation = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/><p:sldId id="257" r:id="rId3"/></p:sldIdLst><p:sldSz cx="{cx}" cy="6858000"/></p:presentation>"#
        );
        let master = format!(
            r#"<p:sldMaster {NS}><p:cSld><p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg><p:spTree>
              <p:sp><p:nvSpPr><p:cNvPr id="2" name="Title"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="838200" y="365125"/><a:ext cx="10515600" cy="1325563"/></a:xfrm></p:spPr></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="3" name="Body"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="838200" y="1825625"/><a:ext cx="10515600" cy="4351338"/></a:xfrm></p:spPr></p:sp>
            </p:spTree></p:cSld>
            <p:txStyles><p:titleStyle><a:lvl1pPr algn="l"><a:defRPr sz="4400"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill></a:defRPr></a:lvl1pPr></p:titleStyle>
            <p:bodyStyle><a:lvl1pPr><a:buChar char="•"/><a:defRPr sz="2800"/></a:lvl1pPr></p:bodyStyle></p:txStyles></p:sldMaster>"#
        );
        let theme = format!(
            r#"<a:theme {NS}><a:themeElements><a:clrScheme name="Office"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="44546A"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2><a:accent1><a:srgbClr val="4472C4"/></a:accent1></a:clrScheme></a:themeElements></a:theme>"#
        );
        let layout = format!(r#"<p:sldLayout {NS}><p:cSld><p:spTree/></p:cSld></p:sldLayout>"#);
        let hidden = format!(r#"<p:sld {NS} show="0"><p:cSld><p:spTree/></p:cSld></p:sld>"#);
        let parts: Vec<(String, Vec<u8>)> = vec![
            ("ppt/presentation.xml".into(), presentation.into_bytes()),
            (
                "ppt/_rels/presentation.xml.rels".into(),
                rels(&[("rId2", "slides/slide1.xml"), ("rId3", "slides/slide2.xml")]).into_bytes(),
            ),
            ("ppt/slides/slide1.xml".into(), slide.as_bytes().to_vec()),
            (
                "ppt/slides/_rels/slide1.xml.rels".into(),
                rels(&[
                    ("rId1", "../slideLayouts/slideLayout1.xml"),
                    ("rId2", "../media/image1.png"),
                    ("rId3", "../media/image2.emf"),
                ])
                .into_bytes(),
            ),
            ("ppt/slides/slide2.xml".into(), hidden.into_bytes()),
            (
                "ppt/slideLayouts/slideLayout1.xml".into(),
                layout.into_bytes(),
            ),
            (
                "ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(),
                rels(&[("rId1", "../slideMasters/slideMaster1.xml")]).into_bytes(),
            ),
            (
                "ppt/slideMasters/slideMaster1.xml".into(),
                master.into_bytes(),
            ),
            (
                "ppt/slideMasters/_rels/slideMaster1.xml.rels".into(),
                rels(&[("rId1", "../theme/theme1.xml")]).into_bytes(),
            ),
            ("ppt/theme/theme1.xml".into(), theme.into_bytes()),
            ("ppt/media/image1.png".into(), b"PNGDATA".to_vec()),
            ("ppt/media/image2.emf".into(), b"EMF".to_vec()),
        ];
        let refs: Vec<(&str, &[u8])> = parts
            .iter()
            .map(|(n, d)| (n.as_str(), d.as_slice()))
            .collect();
        zip(&refs)
    }

    fn sample_slide() -> String {
        format!(
            r#"<p:sld {NS}><p:cSld><p:spTree><p:nvGrpSpPr/><p:grpSpPr/>
            <p:sp><p:nvSpPr><p:cNvPr id="2" name="Title 1"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr/>
              <p:txBody><a:bodyPr/><a:p><a:r><a:rPr lang="en-US"/><a:t>Church &amp; Potluck</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:nvSpPr><p:cNvPr id="3" name="Content 2"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr/>
              <p:txBody><a:bodyPr/><a:p><a:r><a:rPr b="1"/><a:t>Sabbath</a:t></a:r><a:r><a:t> at 11 *sharp*</a:t></a:r></a:p>
              <a:p><a:pPr><a:buNone/></a:pPr><a:r><a:t>No bullet here</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:nvSpPr><p:cNvPr id="4" name="Box"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
              <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1219200" cy="685800"/></a:xfrm><a:prstGeom prst="ellipse"/><a:solidFill><a:srgbClr val="FF0000"><a:alpha val="50000"/></a:srgbClr></a:solidFill></p:spPr></p:sp>
            <p:pic><p:nvPicPr><p:cNvPr id="5" name="Picture"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill>
              <p:spPr><a:xfrm><a:off x="6096000" y="3429000"/><a:ext cx="6096000" cy="3429000"/></a:xfrm></p:spPr></p:pic>
            <p:pic><p:nvPicPr><p:cNvPr id="6" name="Old"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId3"/></p:blipFill>
              <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="10" cy="10"/></a:xfrm></p:spPr></p:pic>
            <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="7" name="Table"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr></p:graphicFrame>
            </p:spTree></p:cSld></p:sld>"#
        )
    }

    fn import(bytes: &[u8]) -> (ImportedDeck, Vec<String>) {
        let mut kept = Vec::new();
        let deck = read_pptx(bytes, "Guest talk", &mut |name, _| {
            kept.push(name.to_string());
            Ok(format!("freeform/pictures/{name}"))
        })
        .unwrap();
        (deck, kept)
    }

    #[test]
    fn a_slide_becomes_a_page_that_can_be_changed() {
        let (deck, kept) = import(&deck(&sample_slide()));
        assert_eq!(deck.set.title, "Guest talk");
        assert_eq!(deck.set.pages.len(), 1, "the hidden slide is left out");
        let page = &deck.set.pages[0];
        assert_eq!(
            page.background,
            PageBackground::Color {
                color: "#ffffff".into()
            }
        );
        assert_eq!(kept, vec!["image1.png"]);
        assert_eq!(
            deck.left_out,
            LeftOut {
                tables_charts_diagrams: 1,
                videos_and_sounds: 0,
                pictures: 1,
                hidden_slides: 1,
            }
        );
        assert_eq!(
            deck.left_out.describe(),
            "1 table, chart or diagram, 1 picture in a format the app can't show and 1 hidden slide"
        );

        let LayerContent::Text {
            text,
            size,
            color,
            align,
            bold,
            ..
        } = &page.layers[0].content
        else {
            panic!("the title is text: {:?}", page.layers[0]);
        };
        assert_eq!(text, "Church & Potluck");
        assert_eq!(*size, 88, "44 pt on a 13.33 in slide is 88 px on the stage");
        assert_eq!(color, "#000000");
        assert_eq!(*align, Align::Left);
        assert!(!bold);
        // The title takes the master's place: 838200 EMU across is 132 px, plus the margin.
        assert_eq!((page.layers[0].x, page.layers[0].y), (132 + 14, 58 + 7));

        let LayerContent::Text { text, size, .. } = &page.layers[1].content else {
            panic!("the body is text");
        };
        assert_eq!(text, "• **Sabbath** at 11 \\*sharp\\*\nNo bullet here");
        assert_eq!(*size, 56);

        let shape = &page.layers[2];
        assert_eq!(
            shape.content,
            LayerContent::Shape {
                shape: ShapeKind::Ellipse,
                color: "#ff0000".into()
            }
        );
        assert_eq!((shape.width, shape.height, shape.opacity), (192, 108, 50));

        let pic = &page.layers[3];
        assert_eq!(
            pic.content,
            LayerContent::Picture {
                path: "freeform/pictures/image1.png".into()
            }
        );
        assert_eq!((pic.x, pic.y, pic.width, pic.height), (960, 540, 960, 540));
        assert_eq!(page.layers.len(), 4);
    }

    #[test]
    fn a_four_by_three_slide_sits_in_the_middle() {
        let (deck, _) = import(&deck_wide(&sample_slide(), 9_144_000));
        let pic = &deck.set.pages[0].layers[3];
        // 1080 / 6858000 per EMU; the slide is 1440 wide, 240 in from the left.
        assert_eq!((pic.x, pic.width), (240 + 960, 960));
    }

    #[test]
    fn groups_place_their_shapes() {
        let slide = format!(
            r#"<p:sld {NS}><p:cSld><p:spTree>
            <p:grpSp><p:nvGrpSpPr><p:cNvPr id="2" name="G"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
              <p:grpSpPr><a:xfrm><a:off x="6096000" y="0"/><a:ext cx="6096000" cy="3429000"/><a:chOff x="0" y="0"/><a:chExt cx="12192000" cy="6858000"/></a:xfrm></p:grpSpPr>
              <p:sp><p:nvSpPr><p:cNvPr id="3" name="R"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="12192000" cy="6858000"/></a:xfrm><a:prstGeom prst="rect"/><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></p:spPr></p:sp>
            </p:grpSp></p:spTree></p:cSld></p:sld>"#
        );
        let (deck, _) = import(&deck(&slide));
        let r = &deck.set.pages[0].layers[0];
        assert_eq!((r.x, r.y, r.width, r.height), (960, 0, 960, 540));
        assert_eq!(
            r.content,
            LayerContent::Shape {
                shape: ShapeKind::Rectangle,
                color: "#4472c4".into()
            }
        );
    }

    #[test]
    fn colours_can_be_lightened_and_darkened() {
        let node = parse_xml(r#"<a:solidFill><a:srgbClr val="4472C4"><a:lumMod val="50000"/></a:srgbClr></a:solidFill>"#).unwrap();
        assert_eq!(
            color_in(&node, &Theme::default()),
            Some(("#203864".into(), 100))
        );
    }

    #[test]
    fn other_files_are_refused() {
        let none = |_: &str, _: &[u8]| -> Result<String, String> { Ok(String::new()) };
        assert!(matches!(
            read_pptx(b"not a zip", "x", &mut none.clone()),
            Err(PptxError::NotPptx)
        ));
        let docx = zip(&[("word/document.xml", b"<w:document/>")]);
        assert!(matches!(
            read_pptx(&docx, "x", &mut none.clone()),
            Err(PptxError::NotPptx)
        ));
        let broken = zip(&[("ppt/presentation.xml", b"<p:presentation><p:sldIdLst>")]);
        assert!(matches!(
            read_pptx(&broken, "x", &mut none.clone()),
            Err(PptxError::Damaged(_))
        ));
    }

    #[test]
    fn xml_reading_keeps_text_and_refuses_doctypes() {
        let n = parse_xml(r#"<?xml version="1.0"?><!-- c --><a:t x='1 &gt; 0'>A &#x2014; &#233;<![CDATA[<b>]]></a:t>"#).unwrap();
        assert_eq!(n.name, "t");
        assert_eq!(n.attr("x"), Some("1 > 0"));
        assert_eq!(n.text, "A — é<b>");
        assert!(parse_xml(r#"<!DOCTYPE x [<!ENTITY a "b">]><x/>"#).is_err());
        assert!(parse_xml("<a><b></a>").is_err());
    }
}
