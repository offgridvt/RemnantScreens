//! Schedules (the order of service for one week) and templates (the usual
//! order, copied for each new week). Files live in the library's
//! `schedules/` and `templates/` folders; see docs/FILE-FORMATS.md.
//!
//! The open schedule is saved after every change, written atomically, so a
//! crash or a power cut never loses more than the last edit.

use std::path::PathBuf;

use remnant_core::items::ItemRef;
use remnant_core::library::Library;
use remnant_core::schedule::{
    self as sched, list, new_id, starter_template, unused_path, EntryOptions, Schedule,
    ScheduleSummary,
};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::live::{build_presentation, refresh_studio};
use crate::state::{AppState, Inner};
use crate::sync::{self, SyncCheck};
use remnant_core::sync::OpenMarker;

/// The schedule or template open in the studio window.
pub struct OpenSchedule {
    /// File name inside `schedules/` or `templates/`.
    pub file: String,
    /// True when it is a template, not a week's schedule.
    pub template: bool,
    pub schedule: Schedule,
    /// Another computer's marker found when it opened. Kept for as long as
    /// it stays open here, because this computer's marker replaces it.
    pub also_open: Option<OpenMarker>,
}

impl OpenSchedule {
    pub fn path(&self, library: &Library) -> PathBuf {
        if self.template {
            library.templates_dir().join(&self.file)
        } else {
            library.schedules_dir().join(&self.file)
        }
    }
}

/// How the studio window shows one schedule entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryView {
    pub id: String,
    /// What the item is, e.g. "73 Holy, Holy, Holy" or "Psalm 23".
    pub description: Option<String>,
    /// Why the item can't be shown, e.g. a hymn missing from the hymnal.
    pub problem: Option<String>,
    /// Its first slide, for the small picture beside it.
    pub thumbnail: Option<remnant_core::output::OutputContent>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleView {
    pub file: String,
    pub template: bool,
    pub schedule: Schedule,
    pub entries: Vec<EntryView>,
    /// Missing or not-downloaded files, and another computer with it open.
    pub sync: SyncCheck,
    /// The pack it came from, when a pack is open.
    pub pack: Option<crate::packs::PackView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleList {
    pub schedules: Vec<ScheduleSummary>,
    pub templates: Vec<ScheduleSummary>,
    pub open: Option<ScheduleView>,
}

/// What an entry is, why it can't be shown, and its first slide.
type Described = (
    Option<String>,
    Option<String>,
    Option<remnant_core::output::OutputContent>,
);

fn describe(inner: &Inner, item: &ItemRef, options: &EntryOptions) -> Described {
    let built = build_presentation(&inner.schedule_src(), item, Some(options));
    let first =
        |p: &remnant_core::slides::Presentation| p.slides.first().map(|s| s.content.clone());
    match (item, built) {
        (ItemRef::DefaultSlide, p) => (
            Some("Default slide".into()),
            None,
            p.ok().as_ref().and_then(first),
        ),
        // "Offering: Local Church Budget", not just the slide's heading.
        (ItemRef::Offering { .. } | ItemRef::SpecialMusic { .. }, Ok(p)) => {
            (Some(item.describe()), None, first(&p))
        }
        // A Bible version whose text isn't kept yet shows the KJV for now.
        (
            ItemRef::Passage {
                bible: Some(bible), ..
            },
            Ok(p),
        ) if crate::bible::notice_for(&inner.schedule_src(), item).is_some() => {
            let abbreviation = inner
                .schedule_library()
                .and_then(|l| remnant_core::bible::api::BibleSettings::load(l.root()).ok())
                .map(|s| s.abbreviation(Some(bible)))
                .unwrap_or_else(|| "version".into());
            let thumb = first(&p);
            (
                Some(format!("{} · {abbreviation} text not saved yet", p.title)),
                None,
                thumb,
            )
        }
        (_, Ok(p)) if p.slides.is_empty() => {
            (Some(format!("{} (nothing typed yet)", p.title)), None, None)
        }
        (_, Ok(p)) => {
            let thumb = first(&p);
            (Some(p.title), None, thumb)
        }
        (_, Err(e)) => (None, Some(e), None),
    }
}

pub fn view(inner: &Inner) -> Option<ScheduleView> {
    let open = inner.schedule.as_ref()?;
    let entries = open
        .schedule
        .entries
        .iter()
        .map(|e| {
            let (description, problem, thumbnail) = match &e.item {
                Some(item) => describe(inner, item, &e.options),
                None => (None, None, None),
            };
            EntryView {
                id: e.id.clone(),
                description,
                problem,
                thumbnail,
            }
        })
        .collect();
    Some(ScheduleView {
        file: open.file.clone(),
        template: open.template,
        schedule: open.schedule.clone(),
        entries,
        sync: sync::check(inner),
        pack: crate::packs::view(inner),
    })
}

/// Stops a change to the library's schedules while a pack is open, since
/// the order of service shown is the pack's.
fn no_pack(inner: &Inner) -> Result<(), String> {
    match inner.pack {
        Some(_) => Err("Close the pack first.".into()),
        None => Ok(()),
    }
}

fn library(inner: &Inner) -> Result<&Library, String> {
    inner
        .library
        .as_ref()
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Lists the library's schedules and templates. A library with no templates
/// gets the starter template, so the first schedule has something to start
/// from.
#[tauri::command]
pub async fn list_schedules(state: State<'_, AppState>) -> Result<ScheduleList, String> {
    let inner = state.lock();
    let library = library(&inner)?;
    let templates_dir = library.templates_dir();
    if list(&templates_dir, true).is_empty() {
        let t = starter_template();
        let path = unused_path(&templates_dir, &t.file_name(true));
        t.save(&path).map_err(|e| e.to_string())?;
    }
    Ok(ScheduleList {
        schedules: list(&library.schedules_dir(), false),
        templates: list(&templates_dir, true),
        open: view(&inner),
    })
}

/// Makes a new week's schedule from a template (or empty, with no template)
/// and opens it.
#[tauri::command]
pub async fn new_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    template: Option<String>,
    date: String,
    title: Option<String>,
) -> Result<ScheduleView, String> {
    let mut inner = state.lock();
    no_pack(&inner)?;
    let library = library(&inner)?;
    let mut schedule = match &template {
        Some(file) => {
            // Only a plain template file name inside the templates folder,
            // never a path elsewhere.
            let path =
                sched::template_path(&library.templates_dir(), file).map_err(|e| e.to_string())?;
            let t = Schedule::load(&path).map_err(|e| e.to_string())?;
            Schedule::from_template(&t, file, &date)
        }
        None => Schedule::new("Sabbath", date.as_str()),
    };
    if let Some(title) = title.filter(|t| !t.trim().is_empty()) {
        schedule.title = title.trim().to_string();
    }
    let path = unused_path(&library.schedules_dir(), &schedule.file_name(false));
    schedule.save(&path).map_err(|e| e.to_string())?;
    sync::release(&inner);
    inner.schedule = Some(OpenSchedule {
        file: file_name(&path),
        template: false,
        schedule,
        also_open: None,
    });
    sync::mark_open(&inner);
    refresh_studio(&app, &inner);
    // Its Bible passages in other versions are fetched now if needed.
    crate::bible::wake();
    view(&inner).ok_or_else(|| "The schedule did not open.".into())
}

/// The schedules and templates that use `item`, for the warning before it
/// is deleted.
#[tauri::command]
pub async fn item_uses(state: State<'_, AppState>, item: ItemRef) -> Result<Vec<String>, String> {
    let inner = state.lock();
    let library = library(&inner)?;
    Ok(remnant_core::schedule::uses_of(
        &library.schedules_dir(),
        &library.templates_dir(),
        &item,
    ))
}

/// Opens a schedule or a template for editing.
#[tauri::command]
pub async fn open_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
    template: bool,
) -> Result<ScheduleView, String> {
    let mut inner = state.lock();
    no_pack(&inner)?;
    let library = library(&inner)?;
    let dir = if template {
        library.templates_dir()
    } else {
        library.schedules_dir()
    };
    // Only a plain file name inside the folder, never a path elsewhere.
    if file.contains('/') || file.contains('\\') || file.starts_with('.') {
        return Err("That is not a schedule file.".into());
    }
    let schedule = Schedule::load(&dir.join(&file)).map_err(|e| e.to_string())?;
    sync::release(&inner);
    // Read the other computer's marker before leaving ours, which replaces it.
    let also_open = sync::other_computer(&inner, &dir.join(&file));
    inner.schedule = Some(OpenSchedule {
        file,
        template,
        schedule,
        also_open,
    });
    sync::mark_open(&inner);
    refresh_studio(&app, &inner);
    // Its Bible passages in other versions are fetched now if needed.
    crate::bible::wake();
    view(&inner).ok_or_else(|| "The schedule did not open.".into())
}

/// Opens a week's schedule again as the app starts, after it closed by
/// surprise (see `recovery`). False when it can't be opened.
pub fn reopen(inner: &mut Inner, file: &str) -> bool {
    if inner.pack.is_some() || file.contains('/') || file.contains('\\') || file.starts_with('.') {
        return false;
    }
    let Some(library) = inner.library.as_ref() else {
        return false;
    };
    let path = library.schedules_dir().join(file);
    let Ok(schedule) = Schedule::load(&path) else {
        return false;
    };
    let also_open = sync::other_computer(inner, &path);
    inner.schedule = Some(OpenSchedule {
        file: file.to_string(),
        template: false,
        schedule,
        also_open,
    });
    sync::mark_open(inner);
    crate::bible::wake();
    true
}

/// Saves the open schedule after an edit in the studio window. Entries
/// without an id get one.
#[tauri::command]
pub async fn save_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    schedule: Schedule,
) -> Result<ScheduleView, String> {
    let mut inner = state.lock();
    let library = inner
        .schedule_library()
        .ok_or("Choose a library folder first.")?
        .clone();
    let Some(open) = inner.schedule.as_mut() else {
        return Err("No schedule is open.".into());
    };
    let mut schedule = schedule;
    for e in &mut schedule.entries {
        if e.id.is_empty() {
            e.id = new_id();
        }
    }
    schedule
        .save(&open.path(&library))
        .map_err(|e| e.to_string())?;
    let before = std::mem::replace(&mut open.schedule, schedule);
    let file = open.file.clone();
    if inner.pack.is_some() {
        crate::packs::schedule_changed(&mut inner, &before, &file);
    }
    refresh_studio(&app, &inner);
    // Its Bible passages in other versions are fetched now if needed.
    crate::bible::wake();
    view(&inner).ok_or_else(|| "The schedule did not open.".into())
}

/// Saves the open schedule's order as a new template.
#[tauri::command]
pub async fn save_as_template(
    state: State<'_, AppState>,
    title: String,
) -> Result<ScheduleSummary, String> {
    let inner = state.lock();
    no_pack(&inner)?;
    let library = library(&inner)?;
    let open = inner
        .schedule
        .as_ref()
        .ok_or_else(|| "No schedule is open.".to_string())?;
    let title = title.trim();
    if title.is_empty() {
        return Err("Give the template a name.".into());
    }
    let template = open.schedule.as_template(title);
    let path = unused_path(&library.templates_dir(), &template.file_name(true));
    template.save(&path).map_err(|e| e.to_string())?;
    Ok(ScheduleSummary {
        file: file_name(&path),
        title: template.title,
        date: String::new(),
    })
}

/// Copies a template under a new name.
#[tauri::command]
pub async fn duplicate_template(
    state: State<'_, AppState>,
    file: String,
    title: String,
) -> Result<ScheduleSummary, String> {
    let inner = state.lock();
    let dir = library(&inner)?.templates_dir();
    sched::duplicate_template(&dir, &file, &title).map_err(|e| e.to_string())
}

/// Gives a template a new name (and a file name to match). If it is open,
/// it stays open under its new name.
#[tauri::command]
pub async fn rename_template(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
    title: String,
) -> Result<ScheduleSummary, String> {
    let mut inner = state.lock();
    let dir = library(&inner)?.templates_dir();
    let is_open = inner.pack.is_none()
        && inner
            .schedule
            .as_ref()
            .is_some_and(|o| o.template && o.file == file);
    if is_open {
        // Our open marker is named after the file, so take it away first.
        sync::release(&inner);
    }
    let result = sched::rename_template(&dir, &file, &title).map_err(|e| e.to_string());
    if is_open {
        if let (Ok(renamed), Some(open)) = (&result, inner.schedule.as_mut()) {
            open.file = renamed.file.clone();
            open.schedule.title = renamed.title.clone();
        }
        sync::mark_open(&inner);
        refresh_studio(&app, &inner);
    }
    result
}

/// Gives a saved schedule a new name (and a file name to match); its date
/// and parts stay the same. If it is open here, it stays open under its new
/// name. One open on another computer isn't renamed, as that computer would
/// go on saving it under the old name.
#[tauri::command]
pub async fn rename_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
    title: String,
) -> Result<ScheduleSummary, String> {
    let mut inner = state.lock();
    let dir = library(&inner)?.schedules_dir();
    // Only a plain schedule file name inside the schedules folder, checked
    // before anything is read from the path.
    let path = sched::schedule_path(&dir, &file).map_err(|e| e.to_string())?;
    if let Some(other) = sync::other_computer(&inner, &path) {
        return Err(format!(
            "This schedule is open on {} (since {}). Close it there first, then rename it.",
            other.computer_name, other.opened_at
        ));
    }
    let is_open = inner.pack.is_none()
        && inner
            .schedule
            .as_ref()
            .is_some_and(|o| !o.template && o.file == file);
    if is_open {
        // Our open marker is named after the file, so take it away first.
        sync::release(&inner);
    }
    let result = sched::rename_schedule(&dir, &file, &title).map_err(|e| e.to_string());
    if is_open {
        if let (Ok(renamed), Some(open)) = (&result, inner.schedule.as_mut()) {
            open.file = renamed.file.clone();
            open.schedule.title = renamed.title.clone();
        }
        sync::mark_open(&inner);
        refresh_studio(&app, &inner);
    }
    result
}

/// Deletes a template. Schedules already made from it are kept. If it is
/// open, it is closed first.
#[tauri::command]
pub async fn delete_template(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
) -> Result<(), String> {
    let mut inner = state.lock();
    let dir = library(&inner)?.templates_dir();
    if inner.pack.is_none()
        && inner
            .schedule
            .as_ref()
            .is_some_and(|o| o.template && o.file == file)
    {
        sync::release(&inner);
        inner.schedule = None;
        refresh_studio(&app, &inner);
    }
    sched::delete_template(&dir, &file).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    file: String,
) -> Result<(), String> {
    let mut inner = state.lock();
    let dir = library(&inner)?.schedules_dir();
    if inner.pack.is_none()
        && inner
            .schedule
            .as_ref()
            .is_some_and(|o| !o.template && o.file == file)
    {
        sync::release(&inner);
        inner.schedule = None;
        refresh_studio(&app, &inner);
    }
    sched::delete_schedule(&dir, &file).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn close_schedule(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let mut inner = state.lock();
    no_pack(&inner)?;
    sync::release(&inner);
    inner.schedule = None;
    refresh_studio(&app, &inner);
    Ok(())
}

#[tauri::command]
pub async fn get_schedule(state: State<'_, AppState>) -> Result<Option<ScheduleView>, String> {
    Ok(view(&state.lock()))
}
