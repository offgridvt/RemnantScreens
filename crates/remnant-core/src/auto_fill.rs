//! Auto fill (0.7.0): filling a week's schedule from the church's bulletin
//! sheet.
//!
//! The church keeps its bulletin in a spreadsheet (usually a Google Sheet
//! shared as "anyone with the link can view"). Its first tab is laid out on
//! its side: row 1 holds the service dates (from column C on, a new column
//! for each week), column A names each row ("Opening Song #", "Sermon
//! Title", "Announcement #1"…) and column B is help for whoever fills it in.
//! Settings → Auto-compile keeps the sheet's link and a mapping from row
//! names to schedule parts, in the library (`settings/auto-fill.json`) so
//! every computer sharing the library uses the same.
//!
//! This module reads the sheet's CSV, finds the column for a schedule's
//! date and works out what Auto fill would change ([`plan`]). The app
//! fetches the CSV and the studio asks before replacing anything already
//! filled in.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::announcement_list::Announcement;
use crate::freeform::plain_to_rich;
use crate::items::ItemRef;
use crate::library::{read_json, write_json, LibraryError};
use crate::schedule::Schedule;

/// The settings file, relative to the library.
pub const SETTINGS_FILE: &str = "settings/auto-fill.json";

/// What a row of the sheet fills.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FillKind {
    /// Not used; also any word this version doesn't know (a file edited by
    /// hand, or saved by a newer version).
    #[default]
    Nothing,
    /// One announcement ("Label: words"; the label is made bold).
    Announcement,
    /// A hymn number for a part.
    Hymn,
    /// A Bible reference for a part.
    Passage,
    /// The sermon title, on a sermon part.
    SermonTitle,
    /// The speaker's name, on a sermon part.
    SermonSpeaker,
    /// What the offering is for ("Local Church Budget"), on an offering
    /// part (0.8.0).
    Offering,
    /// Who sings or plays the special music, on a special music part
    /// (0.8.0).
    SpecialMusic,
}

impl<'de> Deserialize<'de> for FillKind {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Option::<String>::deserialize(d)?.as_deref() {
            Some("announcement") => FillKind::Announcement,
            Some("hymn") => FillKind::Hymn,
            Some("passage") => FillKind::Passage,
            Some("sermonTitle") => FillKind::SermonTitle,
            Some("sermonSpeaker") => FillKind::SermonSpeaker,
            Some("offering") => FillKind::Offering,
            Some("specialMusic") => FillKind::SpecialMusic,
            _ => FillKind::Nothing,
        })
    }
}

impl FillKind {
    /// Whether this kind fills a named schedule part.
    pub fn needs_part(self) -> bool {
        matches!(
            self,
            FillKind::Hymn
                | FillKind::Passage
                | FillKind::SermonTitle
                | FillKind::SermonSpeaker
                | FillKind::Offering
                | FillKind::SpecialMusic
        )
    }

    /// The part these rows fill when none is named, and the one Auto fill
    /// adds when a schedule has no such part.
    pub fn usual_part(self) -> &'static str {
        match self {
            FillKind::Offering => OFFERING_PART,
            FillKind::SpecialMusic => SPECIAL_MUSIC_PART,
            _ => "",
        }
    }
}

/// The schedule part an offering fills, unless Settings names another.
pub const OFFERING_PART: &str = "Offering";
/// The schedule part special music fills, unless Settings names another.
pub const SPECIAL_MUSIC_PART: &str = "Special music";

/// One row of the sheet and what it fills.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RowMapping {
    /// The row's name in column A, as the sheet has it.
    pub row: String,
    pub fill: FillKind,
    /// The schedule part's name ("Opening hymn"), for kinds that fill one.
    #[serde(
        skip_serializing_if = "String::is_empty",
        deserialize_with = "text_or_null"
    )]
    pub part: String,
}

/// Text that may be written as `null` in a file edited by hand.
fn text_or_null<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

/// `settings/auto-fill.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoFillSettings {
    /// Shows Auto fill on each week's schedule.
    pub on: bool,
    /// The sheet's link, as the operator pasted it.
    #[serde(deserialize_with = "text_or_null")]
    pub sheet: String,
    /// The tab to read, by its name; empty is the tab the link opens on
    /// (the first tab if it names none).
    #[serde(
        skip_serializing_if = "String::is_empty",
        deserialize_with = "text_or_null"
    )]
    pub tab: String,
    /// What each row fills. Rows not listed are not used.
    pub mappings: Vec<RowMapping>,
    /// Which newer suggestions the mappings have had (see
    /// [`AutoFillSettings::load`]): 1 is 0.8.0's offering and special
    /// music rows. Missing in older files.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub suggested: u32,
}

impl Default for AutoFillSettings {
    /// Off, with no sheet; new settings have every suggestion already.
    fn default() -> Self {
        AutoFillSettings {
            on: false,
            sheet: String::new(),
            tab: String::new(),
            mappings: Vec::new(),
            suggested: SUGGESTED,
        }
    }
}

/// The newest [`AutoFillSettings::suggested`].
pub const SUGGESTED: u32 = 1;

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl AutoFillSettings {
    /// Reads the settings from the library at `root`; the default (off) when
    /// there are none.
    ///
    /// Settings saved before 0.8.0 list the offering and special music rows
    /// as Not used, because nothing could use them then; those rows get
    /// their suggestion once, as a row read from the sheet now would. A row
    /// set back to Not used afterwards stays so.
    pub fn load(root: &Path) -> Result<AutoFillSettings, LibraryError> {
        let mut s: AutoFillSettings = read_json(&root.join(SETTINGS_FILE))?.unwrap_or_default();
        s.take_new_suggestions();
        Ok(s)
    }

    /// Gives rows marked Not used the suggestions added since the settings
    /// were saved (see [`AutoFillSettings::load`]).
    pub fn take_new_suggestions(&mut self) {
        if self.suggested >= SUGGESTED {
            return;
        }
        for m in &mut self.mappings {
            if m.fill != FillKind::Nothing {
                continue;
            }
            let s = suggest(&m.row);
            if matches!(s.fill, FillKind::Offering | FillKind::SpecialMusic) {
                m.fill = s.fill;
                m.part = s.part;
            }
        }
        self.suggested = SUGGESTED;
    }

    pub fn save(&self, root: &Path) -> Result<(), LibraryError> {
        let mut s = self.clone();
        s.sheet = s.sheet.trim().to_string();
        s.tab = s.tab.trim().to_string();
        s.mappings.retain(|m| !m.row.trim().is_empty());
        write_json(&root.join(SETTINGS_FILE), &s)
    }

    /// The mapping for a row, matched without minding case or spaces.
    pub fn mapping(&self, row: &str) -> Option<&RowMapping> {
        let key = label_key(row);
        self.mappings.iter().find(|m| label_key(&m.row) == key)
    }
}

fn label_key(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The address to read the sheet from as CSV. A Google Sheets link becomes
/// its CSV export, for `tab` by name when given, else the tab the link
/// names (`gid`), else the first tab as the tabs are ordered. (The first tab
/// is not always `gid=0`: that is the tab made first, which may have moved.)
/// Any other https address is read as it is, so a church can publish a CSV
/// file elsewhere.
pub fn csv_address(link: &str, tab: &str) -> Result<String, String> {
    let link = link.trim();
    let rest = link
        .strip_prefix("https://")
        .ok_or("Paste the sheet's link, starting with https://")?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if host != "docs.google.com" {
        if host.is_empty() || host.contains(['@', ' ']) {
            return Err("That isn't a web address.".into());
        }
        return Ok(link.to_string());
    }
    let id = path
        .strip_prefix("spreadsheets/d/")
        .and_then(|p| p.split(['/', '?', '#']).next())
        .filter(|id| {
            !id.is_empty()
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .ok_or("That isn't a link to a Google Sheet.")?;
    let tab = tab.trim();
    if !tab.is_empty() {
        return Ok(format!(
            "https://docs.google.com/spreadsheets/d/{id}/gviz/tq?tqx=out:csv&sheet={}",
            url_encode(tab)
        ));
    }
    let gid = path
        .split(['?', '#', '&'])
        .find_map(|part| part.strip_prefix("gid="))
        .filter(|g| !g.is_empty() && g.chars().all(|c| c.is_ascii_digit()));
    Ok(match gid {
        Some(gid) => {
            format!("https://docs.google.com/spreadsheets/d/{id}/export?format=csv&gid={gid}")
        }
        None => format!("https://docs.google.com/spreadsheets/d/{id}/export?format=csv"),
    })
}

fn url_encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Reads CSV text: commas between cells, quotes around cells that hold
/// commas, quotes or line breaks, and `""` for a quote inside them.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    cell.push('"');
                }
                '"' => quoted = false,
                _ => cell.push(c),
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            ',' => row.push(std::mem::take(&mut cell)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            _ => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// A date in a cell, as `YYYY-MM-DD`: "Sat Dec 19, 2026", "December 19,
/// 2026", "19 Dec 2026", "12/19/2026" (month first), "12/19/26" or
/// "2026-12-19". Anything else is `None`.
pub fn parse_date(cell: &str) -> Option<String> {
    let lower = cell.trim().to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let numbers: Vec<u32> = words.iter().filter_map(|w| w.parse().ok()).collect();
    let month_word = words.iter().find_map(|w| {
        (w.len() >= 3 && w.chars().all(|c| c.is_ascii_alphabetic()))
            .then(|| MONTHS.iter().position(|m| w.starts_with(m)))
            .flatten()
    });
    let (year, month, day) = match (month_word, numbers.as_slice()) {
        (Some(m), [a, b]) => {
            // "Dec 19, 2026" or "19 Dec 2026": the year is the big one.
            let (day, year) = if *a > 31 { (*b, *a) } else { (*a, *b) };
            (year, m as u32 + 1, day)
        }
        (None, [y, m, d]) if *y > 999 => (*y, *m, *d),
        (None, [m, d, y]) => (if *y < 100 { 2000 + y } else { *y }, *m, *d),
        _ => return None,
    };
    let days_in_month = match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    (1000..=9999)
        .contains(&year)
        .then_some(())
        .filter(|_| (1..=days_in_month).contains(&day))?;
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// A sheet read from CSV, with row 1 the dates and column A the row names.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    rows: Vec<Vec<String>>,
}

impl Sheet {
    pub fn from_csv(text: &str) -> Sheet {
        Sheet {
            rows: parse_csv(text),
        }
    }

    fn cell(&self, row: usize, col: usize) -> &str {
        self.rows
            .get(row)
            .and_then(|r| r.get(col))
            .map(|c| c.trim())
            .unwrap_or("")
    }

    /// The named rows (column A not empty), top to bottom, without the date
    /// row.
    pub fn labels(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for r in 1..self.rows.len() {
            let label = self.cell(r, 0);
            if !label.is_empty() && !out.iter().any(|l| label_key(l) == label_key(label)) {
                out.push(label.to_string());
            }
        }
        out
    }

    /// The rows to offer in Settings: the named rows that hold something
    /// beside their name (help text or a week's entry). A section heading
    /// such as "DIVINE SERVICE", with nothing beside it, is left out.
    pub fn rows_to_map(&self) -> Vec<String> {
        self.labels()
            .into_iter()
            .filter(|label| {
                let key = label_key(label);
                self.rows.iter().skip(1).any(|r| {
                    r.first().is_some_and(|a| label_key(a) == key)
                        && r.iter().skip(1).any(|c| !c.trim().is_empty())
                })
            })
            .collect()
    }

    /// The dates in row 1 that could be read, as `YYYY-MM-DD`, left to right.
    pub fn dates(&self) -> Vec<String> {
        (1..self.rows.first().map_or(0, Vec::len))
            .filter_map(|c| parse_date(self.cell(0, c)))
            .collect()
    }

    /// The column whose row-1 date is `date` (`YYYY-MM-DD`); the rightmost
    /// if the same date shows twice.
    pub fn column_for(&self, date: &str) -> Option<usize> {
        (1..self.rows.first().map_or(0, Vec::len))
            .rev()
            .find(|&c| parse_date(self.cell(0, c)).as_deref() == Some(date))
    }

    /// The value of the row named `label` in column `col`.
    pub fn value(&self, label: &str, col: usize) -> &str {
        let key = label_key(label);
        (1..self.rows.len())
            .find(|&r| label_key(self.cell(r, 0)) == key)
            .map_or("", |r| self.cell(r, col))
    }
}

/// What Settings suggests a row fills, from its name: the bulletin's usual
/// rows ("Opening Song #", "Scripture Reading", "Sermon Title", "Offering
/// designation", "Special Music", "Announcement #3"…) and the starter
/// template's parts.
pub fn suggest(label: &str) -> RowMapping {
    let l = label_key(label);
    let has = |w: &str| l.contains(w);
    let numbered = l.contains('#') || has("number") || has(" no");
    let (fill, part) = if has("announcement") {
        (FillKind::Announcement, "")
    } else if (has("opening") || has("first")) && (has("song") || has("hymn")) && numbered {
        (FillKind::Hymn, "Opening hymn")
    } else if (has("closing") || has("last")) && (has("song") || has("hymn")) && numbered {
        (FillKind::Hymn, "Closing hymn")
    } else if (has("scripture") || has("bible")) && !has("reader") {
        (FillKind::Passage, "Scripture reading")
    } else if has("sermon") && has("title") {
        (FillKind::SermonTitle, "Sermon")
    } else if (has("sermon") && has("speaker")) || has("preacher") {
        (FillKind::SermonSpeaker, "Sermon")
    } else if has("offering") && has("designation") {
        // Not "Offering – person" or "Lamb's Offering".
        (FillKind::Offering, OFFERING_PART)
    } else if has("special music") && !has("title") && !has("song") {
        (FillKind::SpecialMusic, SPECIAL_MUSIC_PART)
    } else {
        (FillKind::Nothing, "")
    };
    RowMapping {
        row: label.trim().to_string(),
        fill,
        part: part.to_string(),
    }
}

/// One announcement from a cell: "Potluck: bring a dish" becomes
/// "**Potluck:** bring a dish"; with no short label before a colon the
/// words are kept as they are.
pub fn announcement_text(cell: &str) -> String {
    let cell = cell.trim();
    match cell.split_once(':') {
        Some((label, rest))
            if !label.trim().is_empty()
                && label.chars().count() <= 60
                && !label.contains("://")
                && !rest.starts_with("//") =>
        {
            let rest = rest.trim();
            let bold = format!("**{}:**", plain_to_rich(label.trim()));
            if rest.is_empty() {
                bold
            } else {
                format!("{bold} {}", plain_to_rich(rest))
            }
        }
        _ => plain_to_rich(cell),
    }
}

/// A hymn number at the start of a cell ("123", "#123", "123 Holy Holy").
fn hymn_number(cell: &str) -> Option<u32> {
    let digits: String = cell
        .trim()
        .trim_start_matches(['#', ' '])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok().filter(|n| *n > 0)
}

/// What Auto fill would put in one schedule part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartChange {
    /// The schedule entry's id.
    pub entry: String,
    /// Its name, as shown in the schedule.
    pub label: String,
    /// What is there now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<ItemRef>,
    /// For a part the schedule doesn't have yet (an offering or special
    /// music, 0.8.0), where to add it: its place in the schedule once every
    /// added part is in. `entry` is then empty. Add them in this order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insert_at: Option<usize>,
    /// What would go there; `None` empties it (a hymn number that isn't in
    /// the hymnal).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemRef>,
}

/// What Auto fill would do to a schedule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FillPlan {
    /// The parts that would change, in schedule order.
    pub parts: Vec<PartChange>,
    /// The announcements from the sheet, in order, when any row is mapped
    /// to announcements and has words; `None` leaves them as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announcements: Option<Vec<Announcement>>,
    /// Things the operator should know: rows still empty in the sheet,
    /// hymn numbers not in the hymnal, parts the schedule doesn't have.
    /// (An offering or special music part the schedule doesn't have is
    /// added instead; see [`PartChange::insert_at`].)
    pub notes: Vec<String>,
}

/// The offering or special music item a row's value fills; `None` for the
/// other kinds.
fn titled_item(fill: FillKind, value: &str) -> Option<ItemRef> {
    let value = value.trim().to_string();
    match fill {
        FillKind::Offering => Some(ItemRef::Offering { designation: value }),
        FillKind::SpecialMusic => Some(ItemRef::SpecialMusic { performer: value }),
        _ => None,
    }
}

/// One place in the schedule once the new parts are in.
#[derive(Clone, Copy, PartialEq)]
enum Slot {
    /// An entry already in the schedule, by its index.
    Old(usize),
    /// A part being added, by its index in the added list.
    New(usize),
}

/// Puts the offering and special music parts the schedule lacks where the
/// first church's order of service has them: the offering after Response to
/// Prayer (or Prayer), special music just before the Scripture reading (or
/// after the offering). Failing those, before the sermon, else at the end.
/// `parts` holds the changes to parts already there, in schedule order;
/// the new ones join them, and every change is then in the new order.
fn add_parts(
    schedule: &Schedule,
    added: Vec<(FillKind, String, ItemRef)>,
    parts: &mut Vec<PartChange>,
) {
    if added.is_empty() {
        return;
    }
    let mut order: Vec<Slot> = (0..schedule.entries.len()).map(Slot::Old).collect();
    let label_of = |slot: &Slot| -> String {
        match slot {
            Slot::Old(i) => label_key(&schedule.entries[*i].label),
            Slot::New(k) => label_key(&added[*k].1),
        }
    };
    let fill_of = |slot: &Slot| -> Option<FillKind> {
        match slot {
            Slot::Old(i) => match schedule.entries[*i].item {
                Some(ItemRef::Offering { .. }) => Some(FillKind::Offering),
                _ => None,
            },
            Slot::New(k) => Some(added[*k].0),
        }
    };
    // Offerings first, so special music can follow a new one.
    let mut todo: Vec<usize> = (0..added.len()).collect();
    todo.sort_by_key(|&k| added[k].0 != FillKind::Offering);
    for k in todo {
        let find = |test: &dyn Fn(&Slot) -> bool| order.iter().position(test);
        let after = |test: &dyn Fn(&Slot) -> bool| find(test).map(|i| i + 1);
        let named = |name: &'static str| move |s: &Slot| label_of(s) == name;
        let scripture = |s: &Slot| label_of(s).contains("scripture");
        let sermon = |s: &Slot| label_of(s) == "sermon";
        let offering = |s: &Slot| {
            fill_of(s) == Some(FillKind::Offering) || label_of(s) == label_key(OFFERING_PART)
        };
        let at = if added[k].0 == FillKind::Offering {
            after(&named("response to prayer"))
                .or_else(|| after(&named("prayer")))
                .or_else(|| find(&scripture))
                .or_else(|| find(&sermon))
        } else {
            find(&scripture)
                .or_else(|| after(&offering))
                .or_else(|| find(&sermon))
        }
        .unwrap_or(order.len());
        order.insert(at, Slot::New(k));
    }
    let place = |slot: Slot| order.iter().position(|s| *s == slot).unwrap_or(order.len());
    let mut all: Vec<(usize, PartChange)> = parts
        .drain(..)
        .map(|p| {
            let i = schedule
                .entries
                .iter()
                .position(|e| e.id == p.entry)
                .map_or(usize::MAX, |i| place(Slot::Old(i)));
            (i, p)
        })
        .collect();
    for (k, (_, label, item)) in added.into_iter().enumerate() {
        let at = place(Slot::New(k));
        all.push((
            at,
            PartChange {
                entry: String::new(),
                label,
                current: None,
                insert_at: Some(at),
                item: Some(item),
            },
        ));
    }
    all.sort_by_key(|(i, _)| *i);
    parts.extend(all.into_iter().map(|(_, p)| p));
}

/// Works out what Auto fill would do to `schedule` from `sheet`. The column
/// is the one for the schedule's date. `has_hymn` says whether the hymnal
/// has a number; `passage` checks a reference and gives it as it should be
/// kept, or `None` if it can't be read.
pub fn plan(
    sheet: &Sheet,
    settings: &AutoFillSettings,
    schedule: &Schedule,
    has_hymn: &dyn Fn(u32) -> bool,
    passage: &dyn Fn(&str) -> Option<String>,
) -> Result<FillPlan, String> {
    if schedule.date.is_empty() {
        return Err("This schedule has no date, so Auto fill can't tell which week to use.".into());
    }
    let shown = crate::schedule::show_date(&schedule.date);
    let col = sheet.column_for(&schedule.date).ok_or_else(|| {
        format!("The sheet has no column for {shown}. Add the week to the sheet's first row, then try again.")
    })?;
    let mut out = FillPlan::default();
    let mut announcements: Vec<Announcement> = Vec::new();
    let mut any_announcement_row = false;
    // Sermon title and speaker are gathered per part, then put together.
    let mut sermons: Vec<(usize, Option<String>, Option<String>)> = Vec::new();
    let mut changed: Vec<(usize, Option<ItemRef>)> = Vec::new();
    // Offering and special music parts the schedule doesn't have yet.
    let mut added: Vec<(FillKind, String, ItemRef)> = Vec::new();
    let find_part = |part: &str| -> Option<usize> {
        let key = label_key(part);
        schedule
            .entries
            .iter()
            .position(|e| !key.is_empty() && label_key(&e.label) == key)
    };

    for label in sheet.labels() {
        let Some(m) = settings.mapping(&label) else {
            continue;
        };
        if m.fill == FillKind::Nothing {
            continue;
        }
        let value = sheet.value(&label, col);
        if let Some(item) = titled_item(m.fill, value) {
            // An offering or special music: filled even when the row is
            // empty (the slide then shows only its heading).
            let part = if m.part.trim().is_empty() {
                m.fill.usual_part()
            } else {
                m.part.trim()
            };
            match find_part(part) {
                Some(index) => changed.push((index, Some(item))),
                // A week with no special music gets no part for it.
                None if m.fill == FillKind::SpecialMusic && value.is_empty() => {}
                None => {
                    let key = label_key(part);
                    added.retain(|(_, p, _)| label_key(p) != key);
                    added.push((m.fill, part.to_string(), item));
                }
            }
            continue;
        }
        if m.fill == FillKind::Announcement {
            any_announcement_row = true;
            if !value.is_empty() {
                announcements.push(Announcement {
                    id: String::new(),
                    title: String::new(),
                    text: announcement_text(value),
                    picture: None,
                });
            }
            continue;
        }
        let Some(index) = find_part(&m.part) else {
            out.notes.push(format!(
                "\"{label}\" goes to a part called \"{}\", and this schedule has none.",
                m.part.trim()
            ));
            continue;
        };
        let part_name = schedule.entries[index].label.clone();
        if value.is_empty() {
            out.notes.push(format!(
                "{part_name}: \"{label}\" is empty in the sheet for {shown}."
            ));
            continue;
        }
        match m.fill {
            FillKind::Hymn => match hymn_number(value) {
                Some(n) if has_hymn(n) => changed.push((index, Some(ItemRef::Hymn { number: n }))),
                Some(n) => {
                    out.notes.push(format!(
                        "{part_name}: hymn {n} isn't in the hymnal, so the part is left empty."
                    ));
                    changed.push((index, None));
                }
                None => out.notes.push(format!(
                    "{part_name}: \"{value}\" isn't a hymn number, so the part is left as it is."
                )),
            },
            FillKind::Passage => match passage(value) {
                Some(reference) => changed.push((index, Some(ItemRef::Passage { reference }))),
                None => out.notes.push(format!(
                    "{part_name}: the app couldn't read \"{value}\" as a Bible reference, so the part is left as it is."
                )),
            },
            FillKind::SermonTitle | FillKind::SermonSpeaker => {
                let i = match sermons.iter().position(|(i, _, _)| *i == index) {
                    Some(i) => i,
                    None => {
                        sermons.push((index, None, None));
                        sermons.len() - 1
                    }
                };
                if m.fill == FillKind::SermonTitle {
                    sermons[i].1 = Some(value.to_string());
                } else {
                    sermons[i].2 = Some(value.to_string());
                }
            }
            FillKind::Nothing
            | FillKind::Announcement
            | FillKind::Offering
            | FillKind::SpecialMusic => {}
        }
    }

    for (index, title, speaker) in sermons {
        let (old_title, old_speaker) = match &schedule.entries[index].item {
            Some(ItemRef::Sermon { title, speaker }) => (title.clone(), speaker.clone()),
            _ => (String::new(), String::new()),
        };
        changed.push((
            index,
            Some(ItemRef::Sermon {
                title: title.unwrap_or(old_title),
                speaker: speaker.unwrap_or(old_speaker),
            }),
        ));
    }

    changed.sort_by_key(|(i, _)| *i);
    for (index, item) in changed {
        let entry = &schedule.entries[index];
        if entry.item == item {
            continue;
        }
        // A part filled twice (two rows to one part) keeps the later row.
        out.parts.retain(|p| p.entry != entry.id);
        out.parts.push(PartChange {
            entry: entry.id.clone(),
            label: entry.label.clone(),
            current: entry.item.clone(),
            insert_at: None,
            item,
        });
    }
    add_parts(schedule, added, &mut out.parts);
    if any_announcement_row {
        if announcements.is_empty() {
            out.notes.push(format!(
                "Announcements: the sheet has none for {shown}, so they are left as they are."
            ));
        } else {
            out.announcements = Some(announcements);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::ScheduleEntry;

    /// A made-up bulletin sheet in the usual layout.
    const SHEET: &str =
        "Item,Help,\"Sat Dec 12, 2026\",\"Sat Dec 19, 2026\",\"Sat Dec 26, 2026\"\n\
,,,,\n\
Opening Song #,Number from the hymnal,100,212,\n\
Opening Song title,Fills in by itself,Sample Hymn,Another Sample,\n\
Scripture Reading,One reference,John 3:16,Matt. 6:25-33,\n\
Scripture Reader,,A. Reader,B. Reader,\n\
Sermon Title,,Light,The Narrow Way,\n\
Sermon Speaker,,Pastor Example,Elder Sample,\n\
Closing Song #,,300,9999,\n\
Announcement #1,\"Label: text\",,\"Potluck: bring a dish, \"\"all\"\" welcome\",\n\
Announcement #2,,,Choir practice Friday at 7,\n\
Announcement #3,,,,\n";

    #[test]
    fn reads_a_settings_file_edited_by_hand() {
        // Switched off with the link taken out, a null, a missing part and a
        // kind this version doesn't know: all still read.
        let raw = r#"{
            "on": false,
            "sheet": "",
            "tab": null,
            "mappings": [
                { "row": "Opening Song #", "fill": "hymn", "part": "Opening hymn" },
                { "row": "Sermon Title", "fill": "sermonTitle" },
                { "row": "Offering", "fill": "somethingNewer", "part": null },
                { "row": "Prelude" }
            ]
        }"#;
        let s: AutoFillSettings = serde_json::from_str(raw).unwrap();
        assert!(!s.on);
        assert_eq!(s.sheet, "");
        assert_eq!(s.tab, "");
        assert_eq!(s.mappings.len(), 4);
        assert_eq!(s.mappings[0].fill, FillKind::Hymn);
        assert_eq!(s.mappings[1].part, "");
        assert_eq!(s.mappings[2].fill, FillKind::Nothing);
        assert_eq!(s.mappings[2].part, "");
        assert_eq!(s.mappings[3].fill, FillKind::Nothing);
        // Only "on" is enough.
        let s: AutoFillSettings = serde_json::from_str(r#"{ "on": true }"#).unwrap();
        assert!(s.on && s.sheet.is_empty() && s.mappings.is_empty());
    }

    fn settings() -> AutoFillSettings {
        let mut s = AutoFillSettings {
            on: true,
            sheet: "https://example.org/bulletin.csv".into(),
            ..Default::default()
        };
        for label in Sheet::from_csv(SHEET).labels() {
            s.mappings.push(suggest(&label));
        }
        s
    }

    fn schedule(date: &str) -> Schedule {
        let mut s = crate::schedule::starter_template();
        s.date = date.into();
        s
    }

    fn entry<'a>(s: &'a Schedule, label: &str) -> &'a ScheduleEntry {
        s.entries.iter().find(|e| e.label == label).unwrap()
    }

    #[test]
    fn csv_cells_with_commas_quotes_and_line_breaks() {
        let rows = parse_csv("a,\"b, c\",\"say \"\"hi\"\"\"\r\n\"two\nlines\",,end");
        assert_eq!(rows[0], ["a", "b, c", "say \"hi\""]);
        assert_eq!(rows[1], ["two\nlines", "", "end"]);
    }

    #[test]
    fn dates_in_the_usual_forms() {
        for cell in [
            "Sat Dec 19, 2026",
            "Saturday, December 19, 2026",
            "19 Dec 2026",
            "12/19/2026",
            "12/19/26",
            "2026-12-19",
        ] {
            assert_eq!(parse_date(cell).as_deref(), Some("2026-12-19"), "{cell}");
        }
        assert_eq!(parse_date("Item"), None);
        assert_eq!(parse_date("2/30/2026"), None);
        assert_eq!(parse_date("Feb 29, 2028").as_deref(), Some("2028-02-29"));
    }

    #[test]
    fn google_links_become_their_csv_export() {
        let id = "1AbC-dEf_123";
        assert_eq!(
            csv_address(
                &format!("https://docs.google.com/spreadsheets/d/{id}/edit?usp=sharing"),
                ""
            )
            .unwrap(),
            format!("https://docs.google.com/spreadsheets/d/{id}/export?format=csv")
        );
        assert_eq!(
            csv_address(
                &format!("https://docs.google.com/spreadsheets/d/{id}/edit#gid=42"),
                ""
            )
            .unwrap(),
            format!("https://docs.google.com/spreadsheets/d/{id}/export?format=csv&gid=42")
        );
        assert_eq!(
            csv_address(&format!("https://docs.google.com/spreadsheets/d/{id}/edit"), "Enter Bulletin Info").unwrap(),
            format!("https://docs.google.com/spreadsheets/d/{id}/gviz/tq?tqx=out:csv&sheet=Enter%20Bulletin%20Info")
        );
        assert_eq!(
            csv_address("https://example.org/bulletin.csv", "").unwrap(),
            "https://example.org/bulletin.csv"
        );
        assert!(csv_address("http://docs.google.com/spreadsheets/d/x", "").is_err());
        assert!(csv_address("https://docs.google.com/document/d/x", "").is_err());
    }

    #[test]
    fn rows_down_the_side_and_dates_wherever_they_start() {
        // The church's layout: names down column A, help in B, a spare
        // column, then one column per week; section headings stand alone.
        let csv = "Bulletin item,How to fill it in,,\"Sat Dec 19, 2026\",\"Sat Dec 26, 2026\"\n\
DIVINE SERVICE (11:00 am),,,,\n\
Opening Song #,Hymn number only,,224,\n\
Deacon #1,,,,\n\
ANNOUNCEMENTS,,,,\n\
Announcement #1,Label: text,,,\"Potluck: bring a dish\"\n";
        let sheet = Sheet::from_csv(csv);
        assert_eq!(sheet.dates(), ["2026-12-19", "2026-12-26"]);
        assert_eq!(sheet.rows_to_map(), ["Opening Song #", "Announcement #1"]);
        assert_eq!(sheet.column_for("2026-12-19"), Some(3));
        assert_eq!(sheet.value("Opening Song #", 3), "224");
        assert_eq!(sheet.value("Announcement #1", 4), "Potluck: bring a dish");
    }

    #[test]
    fn the_usual_rows_get_suggested_parts() {
        let s = settings();
        let fill = |row: &str| s.mapping(row).map(|m| (m.fill, m.part.as_str()));
        assert_eq!(
            fill("Opening Song #"),
            Some((FillKind::Hymn, "Opening hymn"))
        );
        assert_eq!(fill("Opening Song title"), Some((FillKind::Nothing, "")));
        assert_eq!(
            fill("Closing Song #"),
            Some((FillKind::Hymn, "Closing hymn"))
        );
        assert_eq!(
            fill("Scripture Reading"),
            Some((FillKind::Passage, "Scripture reading"))
        );
        assert_eq!(fill("Scripture Reader"), Some((FillKind::Nothing, "")));
        assert_eq!(
            fill("Sermon Title"),
            Some((FillKind::SermonTitle, "Sermon"))
        );
        assert_eq!(
            fill("Sermon Speaker"),
            Some((FillKind::SermonSpeaker, "Sermon"))
        );
        assert_eq!(fill("announcement #2"), Some((FillKind::Announcement, "")));
    }

    #[test]
    fn a_week_is_filled_from_its_own_column() {
        let sheet = Sheet::from_csv(SHEET);
        assert_eq!(sheet.dates(), ["2026-12-12", "2026-12-19", "2026-12-26"]);
        let s = schedule("2026-12-19");
        let has_hymn = |n: u32| n < 1000;
        let passage = |r: &str| {
            crate::bible::Bible::kjv()
                .lookup(r)
                .ok()
                .map(|_| r.to_string())
        };
        let p = plan(&sheet, &settings(), &s, &has_hymn, &passage).unwrap();
        let by_label = |l: &str| {
            p.parts
                .iter()
                .find(|c| c.label == l)
                .map(|c| c.item.clone())
        };
        assert_eq!(
            by_label("Opening hymn"),
            Some(Some(ItemRef::Hymn { number: 212 }))
        );
        assert_eq!(
            by_label("Scripture reading"),
            Some(Some(ItemRef::Passage {
                reference: "Matt. 6:25-33".into()
            }))
        );
        assert_eq!(
            by_label("Sermon"),
            Some(Some(ItemRef::Sermon {
                title: "The Narrow Way".into(),
                speaker: "Elder Sample".into()
            }))
        );
        // 9999 isn't in the hymnal: the empty part stays empty, with a note.
        assert_eq!(by_label("Closing hymn"), None);
        assert!(p
            .notes
            .iter()
            .any(|n| n.contains("hymn 9999 isn't in the hymnal")));
        let a = p.announcements.unwrap();
        assert_eq!(a.len(), 2, "the empty third one is left out");
        assert_eq!(a[0].text, "**Potluck:** bring a dish, \"all\" welcome");
        assert_eq!(a[1].text, "Choir practice Friday at 7");
        // In schedule order.
        let order: Vec<&str> = p.parts.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(order, ["Opening hymn", "Scripture reading", "Sermon"]);
        assert_eq!(p.parts[0].current, None);
        let _ = entry(&s, "Sermon");
    }

    #[test]
    fn half_filled_weeks_and_missing_columns_are_said_plainly() {
        let sheet = Sheet::from_csv(SHEET);
        let yes = |_: u32| true;
        let any = |r: &str| Some(r.to_string());
        let p = plan(&sheet, &settings(), &schedule("2026-12-26"), &yes, &any).unwrap();
        assert!(p.parts.is_empty());
        assert!(p.announcements.is_none());
        assert!(p
            .notes
            .iter()
            .any(|n| n.contains("\"Opening Song #\" is empty")));
        assert!(p
            .notes
            .iter()
            .any(|n| n.starts_with("Announcements: the sheet has none")));
        let e = plan(&sheet, &settings(), &schedule("2027-01-02"), &yes, &any).unwrap_err();
        assert!(e.contains("no column for 01/02/2027"), "{e}");
        assert!(plan(&sheet, &settings(), &schedule(""), &yes, &any).is_err());
    }

    #[test]
    fn a_part_already_holding_the_same_is_not_changed_and_the_sermon_keeps_the_other_half() {
        let sheet = Sheet::from_csv(SHEET);
        let mut settings = settings();
        settings
            .mappings
            .retain(|m| m.fill != FillKind::SermonSpeaker);
        let mut s = schedule("2026-12-19");
        let at = |s: &Schedule, l: &str| s.entries.iter().position(|e| e.label == l).unwrap();
        let i = at(&s, "Opening hymn");
        s.entries[i].item = Some(ItemRef::Hymn { number: 212 });
        let i = at(&s, "Sermon");
        s.entries[i].item = Some(ItemRef::Sermon {
            title: "Old".into(),
            speaker: "Kept Speaker".into(),
        });
        let yes = |_: u32| true;
        let any = |r: &str| Some(r.to_string());
        let p = plan(&sheet, &settings, &s, &yes, &any).unwrap();
        assert!(!p.parts.iter().any(|c| c.label == "Opening hymn"));
        let sermon = p.parts.iter().find(|c| c.label == "Sermon").unwrap();
        assert_eq!(
            sermon.item,
            Some(ItemRef::Sermon {
                title: "The Narrow Way".into(),
                speaker: "Kept Speaker".into()
            })
        );
        assert!(
            sermon.current.is_some(),
            "the studio asks before replacing it"
        );
    }

    #[test]
    fn a_part_the_schedule_lacks_is_noted() {
        let sheet = Sheet::from_csv(SHEET);
        let mut s = schedule("2026-12-19");
        s.entries.retain(|e| e.label != "Closing hymn");
        let yes = |_: u32| true;
        let any = |r: &str| Some(r.to_string());
        let p = plan(&sheet, &settings(), &s, &yes, &any).unwrap();
        assert!(p
            .notes
            .iter()
            .any(|n| n.contains("called \"Closing hymn\", and this schedule has none")));
    }

    /// A made-up sheet with the rows around the offering, in the first
    /// church's order.
    const OFFERING_SHEET: &str =
        "Bulletin item,How to fill it in,,\"Sat Dec 19, 2026\",\"Sat Dec 26, 2026\"\n\
DIVINE SERVICE (11:00 am),,,,\n\
Response to Prayer,\"Leave blank to use \"\"Piano\"\"\",,,\n\
Offering designation,e.g. Local Church Budget,,Local Church Budget,\n\
Offering \u{2013} person,Name of the person,,A. Deacon,B. Deacon\n\
Lamb's Offering,,,,\n\
Special Music,Name of the person or group,,The Example Trio,\n\
Scripture Reading,Reference only,,Matt. 6:25-33,John 3:16\n";

    fn offering_settings() -> AutoFillSettings {
        let mut s = AutoFillSettings {
            on: true,
            sheet: "https://example.org/bulletin.csv".into(),
            ..Default::default()
        };
        for label in Sheet::from_csv(OFFERING_SHEET).rows_to_map() {
            s.mappings.push(suggest(&label));
        }
        s
    }

    /// A schedule with the first church's parts around the offering, made
    /// before it had an Offering or Special music part.
    fn church_schedule(date: &str) -> Schedule {
        let mut s = Schedule::new("Sabbath", date);
        for (i, label) in [
            "Welcome",
            "Prayer",
            "Response to Prayer",
            "Lamb's Offering",
            "Children's Story",
            "Scripture Reading",
            "Sermon",
        ]
        .iter()
        .enumerate()
        {
            let mut e = ScheduleEntry::new(*label, None);
            e.id = format!("e{i}");
            s.entries.push(e);
        }
        s
    }

    fn any_passage(r: &str) -> Option<String> {
        Some(r.to_string())
    }

    #[test]
    fn offering_and_special_music_rows_get_suggested_parts() {
        let s = offering_settings();
        let fill = |row: &str| s.mapping(row).map(|m| (m.fill, m.part.as_str()));
        assert_eq!(
            fill("Offering designation"),
            Some((FillKind::Offering, "Offering"))
        );
        assert_eq!(
            fill("Special Music"),
            Some((FillKind::SpecialMusic, "Special music"))
        );
        assert_eq!(
            fill("Offering \u{2013} person"),
            Some((FillKind::Nothing, ""))
        );
        assert_eq!(suggest("Lamb's Offering").fill, FillKind::Nothing);
        assert_eq!(suggest("Response to Prayer").fill, FillKind::Nothing);
        assert_eq!(suggest("Special music song title").fill, FillKind::Nothing);
        // Saved and read back by name.
        let json = serde_json::to_string(&s.mappings).unwrap();
        assert!(json.contains("\"fill\":\"offering\""), "{json}");
        assert!(json.contains("\"fill\":\"specialMusic\""), "{json}");
        let back: Vec<RowMapping> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s.mappings);
    }

    #[test]
    fn settings_from_0_7_get_the_offering_and_special_music_rows_once() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(SETTINGS_FILE);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        // As 0.7 saved them after reading the sheet.
        std::fs::write(
            &path,
            r#"{ "on": true, "sheet": "https://example.org/b.csv", "mappings": [
                { "row": "Opening Song #", "fill": "hymn", "part": "Opening hymn" },
                { "row": "Offering designation", "fill": "nothing" },
                { "row": "Offering \u2013 person", "fill": "nothing" },
                { "row": "Special Music", "fill": "nothing" }
            ] }"#,
        )
        .unwrap();
        let mut s = AutoFillSettings::load(tmp.path()).unwrap();
        let fills: Vec<(FillKind, &str)> = s
            .mappings
            .iter()
            .map(|m| (m.fill, m.part.as_str()))
            .collect();
        assert_eq!(
            fills,
            [
                (FillKind::Hymn, "Opening hymn"),
                (FillKind::Offering, "Offering"),
                (FillKind::Nothing, ""),
                (FillKind::SpecialMusic, "Special music"),
            ]
        );
        assert_eq!(s.suggested, SUGGESTED);
        // Set back to Not used and saved, it stays Not used.
        s.mappings[3].fill = FillKind::Nothing;
        s.mappings[3].part.clear();
        s.save(tmp.path()).unwrap();
        let again = AutoFillSettings::load(tmp.path()).unwrap();
        assert_eq!(again.mappings[3].fill, FillKind::Nothing);
        assert_eq!(again, s);
    }

    #[test]
    fn missing_offering_and_special_music_parts_are_added_in_the_service_order() {
        let sheet = Sheet::from_csv(OFFERING_SHEET);
        let s = church_schedule("2026-12-19");
        let yes = |_: u32| true;
        let p = plan(&sheet, &offering_settings(), &s, &yes, &any_passage).unwrap();
        let got: Vec<(&str, Option<usize>, &str)> = p
            .parts
            .iter()
            .map(|c| (c.label.as_str(), c.insert_at, c.entry.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("Offering", Some(3), ""),
                ("Special music", Some(6), ""),
                ("Scripture Reading", None, "e5"),
            ]
        );
        assert_eq!(
            p.parts[0].item,
            Some(ItemRef::Offering {
                designation: "Local Church Budget".into()
            })
        );
        assert_eq!(
            p.parts[1].item,
            Some(ItemRef::SpecialMusic {
                performer: "The Example Trio".into()
            })
        );
        assert!(p.parts[0].current.is_none());
        // Adding them in order puts them where they were meant to go.
        let mut labels: Vec<&str> = s.entries.iter().map(|e| e.label.as_str()).collect();
        for c in &p.parts {
            if let Some(at) = c.insert_at {
                labels.insert(at, &c.label);
            }
        }
        assert_eq!(
            labels,
            [
                "Welcome",
                "Prayer",
                "Response to Prayer",
                "Offering",
                "Lamb's Offering",
                "Children's Story",
                "Special music",
                "Scripture Reading",
                "Sermon"
            ]
        );
    }

    #[test]
    fn an_empty_offering_shows_its_title_and_a_week_without_special_music_adds_no_part() {
        let sheet = Sheet::from_csv(OFFERING_SHEET);
        let yes = |_: u32| true;
        // Dec 26 has no designation and no special music.
        let s = church_schedule("2026-12-26");
        let p = plan(&sheet, &offering_settings(), &s, &yes, &any_passage).unwrap();
        let labels: Vec<&str> = p.parts.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, ["Offering", "Scripture Reading"]);
        assert_eq!(
            p.parts[0].item,
            Some(ItemRef::Offering {
                designation: String::new()
            })
        );
        // With the parts already in the schedule, they are filled in place;
        // the special music part gets its title alone.
        let mut s = church_schedule("2026-12-26");
        let mut offering = ScheduleEntry::new("offering", None);
        offering.id = "off".into();
        s.entries.insert(3, offering);
        let mut music = ScheduleEntry::new("Special Music", None);
        music.id = "sm".into();
        music.item = Some(ItemRef::SpecialMusic {
            performer: "Last Week's Singer".into(),
        });
        s.entries.insert(6, music);
        let p = plan(&sheet, &offering_settings(), &s, &yes, &any_passage).unwrap();
        let got: Vec<(&str, Option<usize>)> = p
            .parts
            .iter()
            .map(|c| (c.entry.as_str(), c.insert_at))
            .collect();
        assert_eq!(got, [("off", None), ("sm", None), ("e5", None)]);
        assert_eq!(
            p.parts[1].item,
            Some(ItemRef::SpecialMusic {
                performer: String::new()
            })
        );
        assert!(p.parts[1].current.is_some(), "the studio asks first");
    }

    #[test]
    fn added_parts_fit_the_starter_template_too() {
        let sheet = Sheet::from_csv(OFFERING_SHEET);
        let s = schedule("2026-12-19");
        let yes = |_: u32| true;
        let mut settings = offering_settings();
        settings.mappings.retain(|m| m.fill != FillKind::Passage);
        let p = plan(&sheet, &settings, &s, &yes, &any_passage).unwrap();
        let mut labels: Vec<String> = s.entries.iter().map(|e| e.label.clone()).collect();
        for c in &p.parts {
            labels.insert(c.insert_at.unwrap(), c.label.clone());
        }
        let at = |l: &str| labels.iter().position(|x| x == l).unwrap();
        // Special music just before the reading, the offering after prayer.
        assert_eq!(at("Special music") + 1, at("Scripture reading"));
        assert_eq!(at("Prayer") + 1, at("Offering"));
        // A schedule with none of those parts gets them at the end.
        let mut bare = Schedule::new("Sabbath", "2026-12-19");
        bare.entries.push(ScheduleEntry::new("Welcome", None));
        let p = plan(&sheet, &settings, &bare, &yes, &any_passage).unwrap();
        let at: Vec<Option<usize>> = p.parts.iter().map(|c| c.insert_at).collect();
        assert_eq!(at, [Some(1), Some(2)]);
    }

    #[test]
    fn announcement_cells_get_a_bold_label() {
        assert_eq!(
            announcement_text("Potluck: after church"),
            "**Potluck:** after church"
        );
        assert_eq!(announcement_text("No label here"), "No label here");
        assert_eq!(
            announcement_text("Sign up at https://example.org"),
            "Sign up at https://example.org"
        );
        assert_eq!(announcement_text("Note:"), "**Note:**");
        assert_eq!(announcement_text("2*3: math"), "**2\\*3:** math");
    }

    #[test]
    fn settings_round_trip_in_the_library() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            AutoFillSettings::load(tmp.path()).unwrap(),
            AutoFillSettings::default()
        );
        let s = settings();
        s.save(tmp.path()).unwrap();
        assert_eq!(AutoFillSettings::load(tmp.path()).unwrap(), s);
        let raw = std::fs::read_to_string(tmp.path().join(SETTINGS_FILE)).unwrap();
        assert!(raw.contains("\"fill\": \"sermonTitle\""), "{raw}");
    }
}
