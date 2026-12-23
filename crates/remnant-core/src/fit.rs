//! Fitting slide text to the screen.
//!
//! The rules from the plan (see `docs/PLAN.md`, Text sizing):
//!
//! - Text is never smaller than 30 pt, which is 40 px on the 1920 × 1080
//!   stage ([`MIN_SIZE`]). Text that does not fit at that size is split onto
//!   more slides. The one exception is a size the operator chose on purpose,
//!   which may go down to 12 pt ([`SMALLEST_CHOSEN_SIZE`]).
//! - Short text is drawn larger, up to a maximum size.
//! - A song uses one font size from start to finish: the largest size at
//!   which its longest section fits.
//! - A Bible passage splits between verses, not mid-verse, where possible.
//!
//! The engine has no fonts, so it measures text with a table of character
//! widths ([`char_width`]) taken from Liberation Sans Bold, which has the
//! same widths as Helvetica Bold and Arial Bold, plus a safety margin. The
//! sanctuary renderer double-checks the real layout and, if the real font
//! is wider than the table, shrinks the text a little (but never below
//! [`MIN_SIZE`]).

use serde::{Deserialize, Serialize};

use crate::output::SlideLine;

/// 30 pt on the 1920 × 1080 stage. No slide text may be smaller (except the
/// CCLI credit line and superscript verse numbers).
pub const MIN_SIZE: u32 = 40;

/// 12 pt: the smallest size the operator can choose on purpose, when they
/// override a size (the maintainer's choice, 2026-12-13). Text the app sizes by itself
/// never goes below [`MIN_SIZE`].
pub const SMALLEST_CHOSEN_SIZE: u32 = 16;

/// Line height as a multiple of the font size. Must match `line-height` of
/// `.slide-text` in `src/shared/slide.css`.
pub const LINE_HEIGHT: f64 = 1.25;

/// Size of a superscript verse number, as a fraction of the text size. Must
/// match `.slide-verse-number` in `src/shared/slide.css`.
pub const VERSE_NUMBER_SCALE: f64 = 0.55;

/// Widths in the table are multiplied by this, so real fonts that run a
/// little wider than Helvetica Bold still fit.
const SAFETY: f64 = 1.06;

/// The area slide text is fitted into, and the sizes allowed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextBox {
    /// Width of the text area on the 1920 × 1080 stage, in px.
    pub width: f64,
    /// Height of the text area, in px.
    pub height: f64,
    /// Smallest size allowed, in px. [`MIN_SIZE`] unless the operator chose
    /// a smaller fixed size; never below [`SMALLEST_CHOSEN_SIZE`].
    pub min_size: u32,
    /// Largest size, in px. Short text grows up to this.
    pub max_size: u32,
}

impl TextBox {
    /// The text area for hymns, songs and Bible passages: the stage less
    /// 120 px at each side, 90 px at the top and 150 px at the bottom for
    /// the reference or credit line. Must match `.slide-text` in
    /// `src/shared/slide.css`.
    pub const SLIDE: TextBox = TextBox {
        width: 1680.0,
        height: 840.0,
        min_size: MIN_SIZE,
        max_size: 96,
    };

    /// The slide text area on a screen of `shape`: 120 px in from each
    /// side, as on the 16:9 stage.
    pub fn slide_for(shape: crate::look::ScreenShape) -> TextBox {
        TextBox {
            width: (shape.stage_width() - 240) as f64,
            ..TextBox::SLIDE
        }
    }

    /// The same area with a different largest size (for the tests).
    #[cfg(test)]
    pub fn with_max(self, max_size: u32) -> TextBox {
        TextBox {
            max_size: max_size.max(self.min_size),
            ..self
        }
    }

    /// The smallest size this box allows.
    pub fn floor(&self) -> u32 {
        self.min_size.max(SMALLEST_CHOSEN_SIZE)
    }

    /// The largest allowed size for which `ok` is true, or `None` if it is
    /// false even at the smallest. `ok` must be true for every size below
    /// one it is true for, as fitting text is: bigger text never takes less
    /// room. So the sizes are halved down to the answer, a handful of tries
    /// instead of one per size.
    fn largest_size(&self, ok: impl Fn(u32) -> bool) -> Option<u32> {
        let min = self.floor();
        let max = self.max_size.max(min);
        // Most short sections fit at the largest size: one try.
        if ok(max) {
            return Some(max);
        }
        if !ok(min) {
            return None;
        }
        // ok(lo) is true and ok(hi + 1) is false.
        let (mut lo, mut hi) = (min, max - 1);
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            if ok(mid) {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        Some(lo)
    }
}

/// Width of one character at a font size of 1000, from Liberation Sans Bold
/// (the same widths as Helvetica Bold and Arial Bold). Characters not in the
/// table get a generous width.
pub fn char_width(c: char) -> u32 {
    match c {
        ' ' => 277,
        '!' | '(' | ')' | '-' | ':' | ';' | '[' | ']' | '`' => 333,
        '"' => 474,
        '#' | '$' | '_' | '0'..='9' | 'J' => 556,
        '%' | 'm' => 889,
        '&' | 'A' | 'B' | 'C' | 'D' | 'H' | 'K' | 'N' | 'R' | 'U' => 722,
        '\'' => 237,
        '*' | 'r' => 389,
        '+' | '<' | '=' | '>' | '^' | '~' => 583,
        ',' | '.' | '/' | '\\' | 'I' | 'i' | 'j' | 'l' => 277,
        '?' | 'F' | 'L' | 'T' | 'Z' => 610,
        '@' => 975,
        'E' | 'P' | 'S' | 'V' | 'X' | 'Y' => 666,
        'G' | 'O' | 'Q' => 777,
        'M' => 833,
        'W' => 943,
        'a' | 'c' | 'e' | 'k' | 's' | 'v' | 'x' | 'y' => 556,
        'b' | 'd' | 'g' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' => 610,
        'f' | 't' => 333,
        'w' => 777,
        'z' => 500,
        '{' | '}' => 389,
        '|' => 279,
        '’' | '‘' | '‚' => 277,
        '“' | '”' | '„' => 500,
        '–' | '«' | '»' => 556,
        '—' | '…' => 1000,
        '•' => 350,
        '·' => 333,
        '\u{a0}' => 277,
        'à'..='æ' | 'è'..='ë' | 'ç' => 556,
        'ì'..='ï' => 277,
        'ñ'..='ö' | 'ù'..='ü' => 610,
        'À'..='Æ' | 'Ç' | 'Ì'..='Ï' | 'Ñ' | 'Ù'..='Ü' => 722,
        'È'..='Ë' => 666,
        'Ò'..='Ö' => 777,
        _ if c.is_whitespace() => 277,
        _ if c.is_ascii_control() => 0,
        crate::output::RED_MARK => 0,
        // Unknown characters: wider than most letters, to be safe.
        _ => 800,
    }
}

/// Width of `text` in px at font size `size`.
pub fn text_width(text: &str, size: f64) -> f64 {
    let units: u32 = text.chars().map(char_width).sum();
    units as f64 * size / 1000.0 * SAFETY
}

/// How many lines `text` takes when wrapped to `width` at `size`, with
/// `indent` px already used on the first line (for a verse number).
/// Words are wrapped at spaces; a word wider than the whole line is broken
/// between letters, as a browser does with `overflow-wrap: anywhere`.
pub fn wrapped_line_count(text: &str, size: f64, width: f64, indent: f64) -> usize {
    let space = text_width(" ", size);
    let mut lines = 1;
    let mut used = indent;
    for word in text.split_whitespace() {
        let w = text_width(word, size);
        let needed = if used > 0.0 { used + space + w } else { w };
        if needed <= width {
            used = needed;
            continue;
        }
        if used > 0.0 {
            lines += 1;
        }
        if w <= width {
            used = w;
        } else {
            // Break the long word letter by letter.
            let mut rest = 0.0;
            for c in word.chars() {
                let cw = text_width(&c.to_string(), size);
                if rest + cw > width && rest > 0.0 {
                    lines += 1;
                    rest = 0.0;
                }
                rest += cw;
            }
            used = rest;
        }
    }
    lines
}

/// Width of a superscript verse number and the gap after it.
fn verse_number_width(verse: Option<&str>, size: f64) -> f64 {
    match verse {
        Some(n) => {
            let small = size * VERSE_NUMBER_SCALE;
            text_width(n, small) + 0.2 * size
        }
        None => 0.0,
    }
}

/// Height in px of some slide lines at `size`, each wrapped to the box width.
pub fn block_height(lines: &[SlideLine], size: u32, area: &TextBox) -> f64 {
    let size = size as f64;
    let count: usize = lines
        .iter()
        .map(|l| {
            let indent = verse_number_width(l.verse.as_deref(), size);
            wrapped_line_count(&l.text, size, area.width, indent)
        })
        .sum();
    count as f64 * size * LINE_HEIGHT
}

/// Whether `lines` fit in the box at `size`.
pub fn fits(lines: &[SlideLine], size: u32, area: &TextBox) -> bool {
    block_height(lines, size, area) <= area.height
}

/// The largest allowed size at which `lines` fit, or `None` if they do not
/// fit even at the smallest size.
pub fn largest_fitting_size(lines: &[SlideLine], area: &TextBox) -> Option<u32> {
    area.largest_size(|s| fits(lines, s, area))
}

/// The largest allowed size at which every group fits. Groups that do not
/// fit at the smallest size are ignored here (they should have been split).
pub fn common_size(groups: &[Vec<SlideLine>], area: &TextBox) -> u32 {
    area.largest_size(|s| groups.iter().all(|g| fits(g, s, area)))
        .unwrap_or(area.floor())
}

/// The largest allowed size at which every group fits in its own box (all
/// boxes share their smallest and largest sizes with the first). Used when
/// one slide of a song has less room, such as the first slide under the
/// song's name.
pub fn common_size_in(groups: &[(&[SlideLine], &TextBox)]) -> u32 {
    let Some((_, first)) = groups.first() else {
        return MIN_SIZE;
    };
    first
        .largest_size(|s| groups.iter().all(|(g, area)| fits(g, s, area)))
        .unwrap_or(first.floor())
}

/// Largest size for a heading, such as a hymn's name, in px.
pub const HEADING_MAX: u32 = 72;
/// Space between a heading and the words under it, in px.
pub const HEADING_GAP: u32 = 24;

/// The size and height of a heading line above the words: the largest
/// size from [`HEADING_MAX`] down to 30 pt at which it fits on one line,
/// or 30 pt over more lines for a very long name. Returns (size, space),
/// where space is the height it takes, gap included.
pub fn heading_size(text: &str, area: &TextBox) -> (u32, u32) {
    let size = (MIN_SIZE..=HEADING_MAX)
        .rev()
        .find(|&s| wrapped_line_count(text, s as f64, area.width, 0.0) <= 1)
        .unwrap_or(MIN_SIZE);
    let lines = wrapped_line_count(text, size as f64, area.width, 0.0).max(1);
    let height = (lines as f64 * size as f64 * LINE_HEIGHT).ceil() as u32;
    (size, height + HEADING_GAP)
}

/// Splits song lines into pieces that each fit at the smallest size. A piece
/// that fits is kept whole; one that doesn't is halved (between lines, the
/// first half getting the extra line) until each fits. A single line that is
/// too long even on its own is kept as it is.
pub fn split_to_fit(lines: &[SlideLine], area: &TextBox) -> Vec<Vec<SlideLine>> {
    if lines.len() <= 1 || fits(lines, area.floor(), area) {
        return vec![lines.to_vec()];
    }
    let mid = lines.len().div_ceil(2);
    let mut out = split_to_fit(&lines[..mid], area);
    out.extend(split_to_fit(&lines[mid..], area));
    out
}

/// Splits the text of one long Bible verse into pieces that each fit at the
/// smallest size, breaking after the end of a sentence or clause where
/// possible and otherwise between words. The verse number stays on the
/// first piece.
pub fn split_long_verse(line: &SlideLine, area: &TextBox) -> Vec<SlideLine> {
    let min = area.floor();
    if fits(std::slice::from_ref(line), min, area) {
        return vec![line.clone()];
    }
    let words: Vec<&str> = line.text.split_whitespace().collect();
    let mut pieces = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let verse = if pieces.is_empty() {
            line.verse.clone()
        } else {
            None
        };
        let piece = |end: usize| SlideLine {
            verse: verse.clone(),
            text: words[start..end].join(" "),
        };
        // The most words that fit (at least one). More words never take
        // less room, so the count is found by doubling and then halving,
        // rather than by measuring the piece again for each word added.
        let ok = |end: usize| fits(&[piece(end)], min, area);
        let mut end = start + 1;
        let mut step = 1;
        while end < words.len() && ok((end + step).min(words.len())) {
            end = (end + step).min(words.len());
            step *= 2;
        }
        // ok(end) holds (or end is start + 1), and the first size tried
        // after it, end + step or every word, did not.
        let mut hi = (end + step).min(words.len()) - 1;
        while end < hi {
            let mid = end + (hi - end).div_ceil(2);
            if ok(mid) {
                end = mid;
            } else {
                hi = mid - 1;
            }
        }
        // Prefer to end at punctuation, if that keeps at least half the words.
        if end < words.len() {
            let floor = start + (end - start).div_ceil(2);
            if let Some(p) = (floor..=end)
                .rev()
                .find(|&i| words[i - 1].ends_with(['.', ';', ':', '?', '!', ',']))
            {
                end = p;
            }
        }
        pieces.push(piece(end));
        start = end;
    }
    pieces
}

/// Groups Bible verses onto slides. Verses are added to a slide while the
/// slide still fits at `preferred` size; a verse too long to share a slide
/// gets its own, and a verse too long even for a slide of its own at the
/// smallest size is split by [`split_long_verse`].
pub fn group_verses(lines: &[SlideLine], preferred: u32, area: &TextBox) -> Vec<Vec<SlideLine>> {
    let preferred = preferred.clamp(area.floor(), area.max_size);
    let mut pages: Vec<Vec<SlideLine>> = Vec::new();
    let mut current: Vec<SlideLine> = Vec::new();
    for line in lines {
        let mut candidate = current.clone();
        candidate.push(line.clone());
        if fits(&candidate, preferred, area) {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            pages.push(std::mem::take(&mut current));
        }
        if fits(std::slice::from_ref(line), preferred, area) {
            current.push(line.clone());
        } else {
            for piece in split_long_verse(line, area) {
                pages.push(vec![piece]);
            }
        }
    }
    if !current.is_empty() {
        pages.push(current);
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(texts: &[&str]) -> Vec<SlideLine> {
        texts.iter().map(|t| SlideLine::plain(*t)).collect()
    }

    #[test]
    fn widths_scale_with_size() {
        let w40 = text_width("Holy, holy, holy", 40.0);
        let w80 = text_width("Holy, holy, holy", 80.0);
        assert!((w80 - 2.0 * w40).abs() < 1e-9);
        assert!(text_width("W", 100.0) > text_width("i", 100.0));
    }

    #[test]
    fn short_line_is_one_line() {
        assert_eq!(wrapped_line_count("Amazing grace", 60.0, 1680.0, 0.0), 1);
        assert_eq!(wrapped_line_count("", 60.0, 1680.0, 0.0), 1);
    }

    #[test]
    fn long_line_wraps() {
        let text = "word ".repeat(80);
        let n = wrapped_line_count(&text, 60.0, 1680.0, 0.0);
        assert!(n > 3, "{n}");
        // Bigger text needs more lines.
        assert!(wrapped_line_count(&text, 90.0, 1680.0, 0.0) > n);
    }

    #[test]
    fn very_long_word_breaks() {
        let word = "a".repeat(200);
        assert!(wrapped_line_count(&word, 60.0, 1680.0, 0.0) >= 2);
    }

    #[test]
    fn short_text_grows_to_the_maximum() {
        let size = largest_fitting_size(&lines(&["Amen"]), &TextBox::SLIDE).unwrap();
        assert_eq!(size, TextBox::SLIDE.max_size);
    }

    #[test]
    fn largest_size_is_the_largest_that_fits() {
        let l = lines(&["Holy, holy, holy! Lord God Almighty!"; 7]);
        let s = largest_fitting_size(&l, &TextBox::SLIDE).unwrap();
        assert!(fits(&l, s, &TextBox::SLIDE));
        if s < TextBox::SLIDE.max_size {
            assert!(!fits(&l, s + 1, &TextBox::SLIDE));
        }
        assert!(s >= MIN_SIZE);
    }

    /// Made-up words of many lengths, the same every run.
    fn made_up_text(seed: u64, words: usize) -> String {
        let mut x = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut out = Vec::new();
        for _ in 0..words {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let len = 1 + (x >> 33) as usize % 14;
            let word: String = (0..len)
                .map(|i| (b'a' + ((x >> (i % 30)) % 26) as u8) as char)
                .collect();
            out.push(if (x >> 7).is_multiple_of(9) {
                format!("{word}.")
            } else {
                word
            });
        }
        out.join(" ")
    }

    #[test]
    fn halving_finds_the_same_size_as_trying_every_size() {
        for seed in 0..60u64 {
            let words = 1 + (seed as usize * 7) % 90;
            let lines = vec![SlideLine {
                verse: (seed % 2 == 0).then(|| (seed % 40).to_string()),
                text: made_up_text(seed, words),
            }];
            for area in [
                TextBox::SLIDE,
                TextBox {
                    max_size: 200,
                    ..TextBox::SLIDE
                },
                TextBox {
                    width: 700.0,
                    height: 400.0,
                    ..TextBox::SLIDE
                },
            ] {
                let every = (area.floor()..=area.max_size.max(area.floor()))
                    .rev()
                    .find(|&s| fits(&lines, s, &area));
                assert_eq!(largest_fitting_size(&lines, &area), every, "seed {seed}");
            }
        }
    }

    #[test]
    fn long_verses_split_the_same_as_adding_a_word_at_a_time() {
        // The way pieces were found before: one word more each time.
        fn one_at_a_time(line: &SlideLine, area: &TextBox) -> Vec<SlideLine> {
            let min = area.floor();
            if fits(std::slice::from_ref(line), min, area) {
                return vec![line.clone()];
            }
            let words: Vec<&str> = line.text.split_whitespace().collect();
            let mut pieces = Vec::new();
            let mut start = 0;
            while start < words.len() {
                let verse = if pieces.is_empty() {
                    line.verse.clone()
                } else {
                    None
                };
                let piece = |end: usize| SlideLine {
                    verse: verse.clone(),
                    text: words[start..end].join(" "),
                };
                let mut end = start + 1;
                while end < words.len() && fits(&[piece(end + 1)], min, area) {
                    end += 1;
                }
                if end < words.len() {
                    let floor = start + (end - start).div_ceil(2);
                    if let Some(p) = (floor..=end)
                        .rev()
                        .find(|&i| words[i - 1].ends_with(['.', ';', ':', '?', '!', ',']))
                    {
                        end = p;
                    }
                }
                pieces.push(piece(end));
                start = end;
            }
            pieces
        }
        for seed in 0..12u64 {
            let line = SlideLine {
                verse: Some("16".into()),
                text: made_up_text(seed, 150 + seed as usize * 40),
            };
            for area in [
                TextBox::SLIDE,
                TextBox {
                    width: 600.0,
                    height: 300.0,
                    ..TextBox::SLIDE
                },
            ] {
                assert_eq!(
                    split_long_verse(&line, &area),
                    one_at_a_time(&line, &area),
                    "seed {seed}"
                );
            }
        }
        // A word too long for a slide on its own is still a piece of its own.
        let line = SlideLine {
            verse: None,
            text: format!("short {} short", "x".repeat(3000)),
        };
        let pieces = split_long_verse(&line, &TextBox::SLIDE);
        assert_eq!(pieces, one_at_a_time(&line, &TextBox::SLIDE));
    }

    #[test]
    fn too_much_text_does_not_fit_at_minimum() {
        let l = lines(&["Early in the morning our song shall rise to Thee"; 30]);
        assert_eq!(largest_fitting_size(&l, &TextBox::SLIDE), None);
        let pieces = split_to_fit(&l, &TextBox::SLIDE);
        assert!(pieces.len() >= 2);
        for p in &pieces {
            assert!(fits(p, MIN_SIZE, &TextBox::SLIDE));
        }
        // Nothing lost, order kept.
        assert_eq!(pieces.concat(), l);
    }

    #[test]
    fn common_size_fits_every_group() {
        let groups = vec![
            lines(&["Short"]),
            lines(&["A much longer line of text here"; 6]),
        ];
        let s = common_size(&groups, &TextBox::SLIDE);
        assert!(groups.iter().all(|g| fits(g, s, &TextBox::SLIDE)));
        assert_eq!(
            s,
            largest_fitting_size(&groups[1], &TextBox::SLIDE).unwrap()
        );
    }

    #[test]
    fn verse_number_takes_room() {
        let with = SlideLine {
            verse: Some("119".into()),
            text: "x".into(),
        };
        let without = SlideLine::plain("x");
        let area = TextBox {
            width: 100.0,
            ..TextBox::SLIDE
        };
        assert!(block_height(&[with], 60, &area) > block_height(&[without], 60, &area));
    }

    #[test]
    fn long_verse_splits_at_punctuation_and_keeps_its_number_first() {
        let text =
            "And it came to pass, when the people heard the sound of the trumpet. ".repeat(30);
        let line = SlideLine {
            verse: Some("5".into()),
            text: text.trim().into(),
        };
        let pieces = split_long_verse(&line, &TextBox::SLIDE);
        assert!(pieces.len() >= 2);
        assert_eq!(pieces[0].verse.as_deref(), Some("5"));
        assert!(pieces[1..].iter().all(|p| p.verse.is_none()));
        for p in &pieces {
            assert!(fits(std::slice::from_ref(p), MIN_SIZE, &TextBox::SLIDE));
        }
        assert!(pieces[0].text.ends_with('.') || pieces[0].text.ends_with(','));
        let joined: Vec<String> = pieces.iter().map(|p| p.text.clone()).collect();
        assert_eq!(joined.join(" "), line.text);
    }

    #[test]
    fn verses_are_grouped_without_splitting() {
        let verses: Vec<SlideLine> = (1..=20)
            .map(|n| SlideLine {
                verse: Some(n.to_string()),
                text: "The LORD is my shepherd; I shall not want, and he leadeth me beside the still waters.".into(),
            })
            .collect();
        let pages = group_verses(&verses, 64, &TextBox::SLIDE);
        assert!(pages.len() > 1);
        assert_eq!(pages.concat(), verses);
        for p in &pages {
            assert!(fits(p, 64, &TextBox::SLIDE));
        }
    }
}
