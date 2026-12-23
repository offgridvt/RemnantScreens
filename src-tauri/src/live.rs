//! What is live on the sanctuary screen: building slides for an item, Go
//! live, Next and Previous, Black and Clear text. Every change goes through
//! [`publish`], which sends the new content to the sanctuary window. Nothing
//! else changes the sanctuary screen.

use remnant_core::announcement_list::{self, AnnouncementList};
use remnant_core::announcements;
use remnant_core::ccli::{credit_line, UsageLog};
use remnant_core::fit::TextBox;
use remnant_core::freeform;
use remnant_core::freeform::FreeformSet;
use remnant_core::items::ItemRef;
use remnant_core::live::Step;
use remnant_core::look::{AnnouncementStyle, ContentKind, CreditPlacement, TextStyle};
use remnant_core::media::{self, deck_slides, media_slides};
use remnant_core::output::{OutputContent, SlideStyle};
use remnant_core::schedule::{EntryOptions, ScheduleEntry};
use remnant_core::sermon;
use remnant_core::slides::{default_slide_from, passage_slides, song_slides_titled, Presentation};
use remnant_core::writings;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::output_window::{LIVE_CHANGED, SANCTUARY, SCREEN_SHAPE, SHOW, STUDIO};
use crate::state::{AppState, Inner, Src};

/// A library path as a full path on this computer, for the renderer.
fn full_path(src: &Src, relative: Option<&str>) -> Option<String> {
    let library = src.library.as_ref()?;
    let path = library.resolve(relative?)?;
    Some(path.to_string_lossy().into_owned())
}

/// Builds the slides for an item, with the background and transition for
/// its kind of content, or the schedule entry's own if it has them.
pub fn build_presentation(
    src: &Src,
    item: &ItemRef,
    options: Option<&EntryOptions>,
) -> Result<Presentation, String> {
    let kind = item.content_kind();
    let look = &src.look;
    let text_style = options
        .and_then(|o| o.text_style.as_ref())
        .unwrap_or_else(|| look.text_styles.for_kind(kind));
    let background = options
        .and_then(|o| o.background.as_deref())
        .or_else(|| look.background_for(kind));
    let mut presentation = build_slides(src, item, text_style, background)?;
    if kind != ContentKind::Announcements {
        // Announcement slides may each have their own style, set already.
        let mut words = text_look(src, text_style);
        if kind == ContentKind::Bible && look.red_letters.on {
            words.red_color = look.red_letters.safe_color();
        }
        presentation.set_text_look(&words);
    }
    if matches!(item, ItemRef::Hymn { .. }) {
        match look.hymn_number.spot() {
            Some(spot) => presentation.set_corner_spot(spot),
            None => presentation.clear_corner(),
        }
    }
    if kind == ContentKind::Bible {
        presentation.set_footer_spot(look.bible_reference);
    }
    if kind == ContentKind::Writings {
        presentation.set_footer_spot(look.writing_reference);
    }
    // The season's photo is faded as Settings says; a part's own
    // background is shown as it is.
    let own_background = options.is_some_and(|o| o.background.is_some());
    let style = SlideStyle {
        background: full_path(src, background),
        transition: options
            .and_then(|o| o.transition)
            .unwrap_or_else(|| look.transitions.for_kind(kind)),
        tone: if kind == ContentKind::DefaultSlide && !own_background {
            look.default_slide.tone()
        } else {
            None
        },
    };
    presentation.set_style(&style);
    if let Some(song) = song_of(src, item) {
        let hidden = options.is_some_and(|o| o.hide_credit);
        let placement = if hidden {
            CreditPlacement::Off
        } else {
            look.credit_placement
        };
        let license = src
            .library
            .as_ref()
            .and_then(|l| l.church_settings().ok())
            .map(|c| c.ccli_license_number)
            .unwrap_or_default();
        presentation.set_credit(credit_line(&song.credits, &license), placement);
    }
    // A version from API.Bible carries its copyright line, placed as
    // Settings says (0.10.0).
    if let ItemRef::Passage {
        reference,
        bible: Some(bible),
    } = item
    {
        if let Ok(shown) = crate::bible::passage_for(src, reference, Some(bible), false) {
            let placement = if options.is_some_and(|o| o.hide_credit) {
                CreditPlacement::Off
            } else {
                look.bible_credit_placement
            };
            presentation.set_credit(shown.copyright, placement);
        }
    }
    Ok(presentation)
}

/// The song behind an item, if it is a hymn or song.
fn song_of<'a>(src: &'a Src<'a>, item: &ItemRef) -> Option<&'a remnant_core::song::Song> {
    match item {
        ItemRef::Hymn { number } => src.hymnal.get(*number),
        ItemRef::Song { file } => src.songbook.get(file),
        _ => None,
    }
}

/// Notes in the CCLI usage log that a song went live today. Songs without a
/// CCLI song number are not noted, and a song counts once a day. The log is
/// read and written on a thread of its own, so Next never waits for it, and
/// a failure here never stops the song from showing.
fn record_usage(inner: &Inner, src: &Src, item: &ItemRef) {
    let (Some(library), Some(song)) = (inner.library.as_ref(), song_of(src, item)) else {
        return;
    };
    if song.credits.ccli_song_number.is_none() {
        return;
    }
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let path = library.ccli_usage_path();
    let (title, number, credits) = (song.title.clone(), song.number, song.credits.clone());
    let _ = std::thread::Builder::new()
        .name("ccli-usage".into())
        .spawn(move || {
            if let Err(e) = UsageLog::note(&path, &today, &title, number, &credits) {
                crate::log::warn(&format!("could not note CCLI usage: {e}"));
            }
        });
}

/// The church name from Settings, for the default slide's heading.
fn church_name(src: &Src) -> String {
    src.library
        .as_ref()
        .and_then(|l| l.church_settings().ok())
        .map(|c| c.church_name)
        .unwrap_or_default()
}

/// The default slide, for freeform and announcement pages built on it.
pub fn default_slide_fill(src: &Src) -> freeform::DefaultSlideFill {
    src.look.default_slide_fill(&church_name(src))
}

/// A text style for the renderer, with the font file as a full path.
fn text_look(src: &Src, style: &TextStyle) -> remnant_core::output::TextLook {
    style.text_look(|p| full_path(src, Some(p)))
}

/// `background` is the usual background for the item (the schedule entry's
/// own, if it has one); announcement pages that use the usual background
/// take it.
fn build_slides(
    src: &Src,
    item: &ItemRef,
    style: &TextStyle,
    background: Option<&str>,
) -> Result<Presentation, String> {
    let area = style.text_box(TextBox::slide_for(src.look.screen_shape));
    let title = src.look.song_title;
    match item {
        ItemRef::DefaultSlide => {
            let base = src.look.default_slide.base(&church_name(src));
            Ok(default_slide_from(&base, &|p| full_path(src, Some(p))))
        }
        // On the default slide, laid out by its own format (0.8.0).
        ItemRef::Offering { .. } | ItemRef::SpecialMusic { .. } => {
            let (heading, line) = item.titled_words().unwrap_or_default();
            let format = item
                .titled_look(src.look)
                .ok_or("This part has no slide format.")?;
            let resolve = |relative: &str| {
                src.library.as_ref().and_then(|library| {
                    library
                        .resolve(relative)
                        .filter(|p| p.exists())
                        .map(|p| p.to_string_lossy().into_owned())
                })
            };
            // A part with its own background shows it in place of the format's.
            let own = background
                .filter(|b| Some(*b) != src.look.background_for(ContentKind::DefaultSlide));
            Ok(sermon::titled_slides(
                src.look,
                format,
                heading,
                line,
                own,
                &default_slide_fill(src),
                &resolve,
            ))
        }
        ItemRef::Hymn { number } => {
            let song = src
                .hymnal
                .get(*number)
                .ok_or_else(|| format!("There is no hymn {number} in the hymnal."))?;
            Ok(song_slides_titled(song, &area, title))
        }
        ItemRef::Passage { reference, bible } => {
            // The built-in KJV, or the version's text kept in the library
            // (the KJV, with a notice, when it isn't kept or is too old).
            let shown = crate::bible::passage_for(
                src,
                reference,
                bible.as_deref(),
                src.look.red_letters.on,
            )?;
            Ok(passage_slides(&shown.passage, &area))
        }
        ItemRef::Song { file } => {
            let song = src.songbook.get(file).ok_or_else(|| {
                format!("The song file \"{file}\" is not in the library's songs folder.")
            })?;
            Ok(song_slides_titled(song, &area, title))
        }
        ItemRef::Announcements => {
            let library = src
                .library
                .as_ref()
                .ok_or("Choose a library folder first.")?;
            let resolve = |relative: &str| {
                library
                    .resolve(relative)
                    .filter(|p| p.exists())
                    .map(|p| p.to_string_lossy().into_owned())
            };
            let mut slides = match src.look.announcement_look.style {
                AnnouncementStyle::Pages => {
                    let set = load_announcements(src)?;
                    announcements::page_slides(&set, background, &default_slide_fill(src), &resolve)
                }
                AnnouncementStyle::List => {
                    let list = load_announcement_list(src)?;
                    announcement_list::list_slides(
                        &list,
                        &src.look.announcement_look,
                        background,
                        &resolve,
                    )
                }
            };
            fill_youtube_players(&mut slides);
            Ok(slides)
        }
        ItemRef::Sermon { title, speaker } => {
            let library = src
                .library
                .as_ref()
                .ok_or("Choose a library folder first.")?;
            let template = sermon::load_template(library.root()).map_err(|e| e.to_string())?;
            let resolve = |relative: &str| {
                library
                    .resolve(relative)
                    .filter(|p| p.exists())
                    .map(|p| p.to_string_lossy().into_owned())
            };
            // A part with its own background shows it in place of the template's.
            let own =
                background.filter(|b| Some(*b) != src.look.background_for(ContentKind::Sermon));
            Ok(sermon::sermon_slides(
                src.look,
                template.as_ref(),
                title,
                speaker,
                own,
                &default_slide_fill(src),
                &resolve,
            ))
        }
        ItemRef::Media { path } => {
            let full = media_file(src, path)?;
            if media::is_youtube_file(&full) {
                let link = media::read_youtube(&full)?;
                let mut slides = media::youtube_slides(&item.describe(), &link);
                fill_youtube_players(&mut slides);
                return Ok(slides);
            }
            let kind = media::file_kind(&full)
                .ok_or_else(|| format!("{path} is not a picture or video the app can show."))?;
            Ok(media_slides(
                &item.describe(),
                &full.to_string_lossy(),
                kind,
            ))
        }
        ItemRef::Deck { path } => {
            let dir = media_file(src, path)?;
            let pages: Vec<String> = media::deck_pages(&dir)
                .map_err(|e| e.to_string())?
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            if pages.is_empty() {
                return Err(format!("The slides in {path} have no pages."));
            }
            Ok(deck_slides(&item.describe(), &pages))
        }
        ItemRef::Freeform { file } => {
            let library = src
                .library
                .as_ref()
                .ok_or("Choose a library folder first.")?;
            let path =
                freeform::set_path(&library.freeform_dir(), file).map_err(|e| e.to_string())?;
            let mut set = freeform::FreeformSet::load(&path).map_err(|e| e.to_string())?;
            if set.uses_default_slide() {
                set.use_default_slide(&default_slide_fill(src));
            }
            if set.pages.is_empty() {
                return Err(format!("The freeform slides {} have no pages.", set.title));
            }
            // A picture that isn't on this computer is left off the slide.
            let resolve = |relative: &str| {
                library
                    .resolve(relative)
                    .filter(|p| p.exists())
                    .map(|p| p.to_string_lossy().into_owned())
            };
            let mut slides = freeform::freeform_slides(&set, &resolve);
            fill_youtube_players(&mut slides);
            Ok(slides)
        }
        ItemRef::Writing { file } => {
            let library = src
                .library
                .as_ref()
                .ok_or("Choose a library folder first.")?;
            let path =
                writings::writing_path(&library.writings_dir(), file).map_err(|e| e.to_string())?;
            let writing = writings::Writing::load(&path).map_err(|e| e.to_string())?;
            Ok(writings::writing_slides(&writing, &area))
        }
    }
}

/// YouTube plays from the app's own player page (see youtube.rs), so each
/// YouTube layer gets that page's address on this computer.
fn fill_youtube_players(slides: &mut Presentation) {
    for slide in &mut slides.slides {
        if let OutputContent::Freeform { page, .. } = &mut slide.content {
            for layer in &mut page.layers {
                if let freeform::LayerContent::Youtube {
                    video_id,
                    start,
                    player,
                    ..
                } = &mut layer.content
                {
                    *player = crate::youtube::player_url(video_id, *start).unwrap_or_default();
                }
            }
        }
    }
}

/// Whether the file an item needs (a song, freeform slides, a picture,
/// video or guest slides) is gone from the library.
fn item_missing(src: &Src, item: &ItemRef) -> bool {
    match item {
        ItemRef::Hymn { .. } | ItemRef::Song { .. } => song_of(src, item).is_none(),
        ItemRef::Media { path } | ItemRef::Deck { path } => media_file(src, path).is_err(),
        ItemRef::Freeform { file } => src.library.as_ref().is_none_or(|library| {
            freeform::set_path(&library.freeform_dir(), file).map_or(true, |p| !p.exists())
        }),
        ItemRef::Writing { file } => src.library.as_ref().is_none_or(|library| {
            writings::writing_path(&library.writings_dir(), file).map_or(true, |p| !p.exists())
        }),
        ItemRef::DefaultSlide
        | ItemRef::Passage { .. }
        | ItemRef::Announcements
        | ItemRef::Sermon { .. }
        | ItemRef::Offering { .. }
        | ItemRef::SpecialMusic { .. } => false,
    }
}

/// A picture, video or slide folder in the library, as a full path, if it
/// is there.
fn media_file(src: &Src, relative: &str) -> Result<std::path::PathBuf, String> {
    let library = src
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?;
    let path = library
        .resolve(relative)
        .ok_or_else(|| format!("{relative} is not a path inside the library."))?;
    if !path.exists() {
        return Err(format!(
            "{relative} is not in the library. It may have been moved, or not be downloaded on this computer yet."
        ));
    }
    Ok(path)
}

/// The announcement pages, read from the library each time so an edit on
/// the other computer is seen. The first time, the typed slides of the
/// older announcements file become pages.
pub fn load_announcements(src: &Src) -> Result<FreeformSet, String> {
    let library = src
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?;
    announcements::load_pages(
        &library.announcements_dir(),
        &src.look.text_styles.announcements,
    )
    .map_err(|e| e.to_string())
}

/// The new-style announcements, read from the library each time so an edit
/// on the other computer is seen. With none saved yet, they start from the
/// announcement pages.
pub fn load_announcement_list(src: &Src) -> Result<AnnouncementList, String> {
    let library = src
        .library
        .as_ref()
        .ok_or("Choose a library folder first.")?;
    announcement_list::load_list(
        &library.announcements_dir(),
        &src.look.text_styles.announcements,
    )
    .map_err(|e| e.to_string())
}

/// True when there are no announcements to show, in the style Settings
/// chose.
fn announcements_empty(src: &Src) -> bool {
    match src.look.announcement_look.style {
        AnnouncementStyle::Pages => load_announcements(src)
            .map(|a| a.pages.is_empty())
            .unwrap_or(true),
        AnnouncementStyle::List => load_announcement_list(src)
            .map(|a| a.is_empty())
            .unwrap_or(true),
    }
}

/// An item's slides for the studio, with a notice when a Bible version's
/// text couldn't be used and the KJV is shown instead.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationView {
    #[serde(flatten)]
    pub presentation: Presentation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
}

/// The slides of an item, for the studio window to list and preview.
#[tauri::command]
pub async fn get_presentation(
    state: State<'_, AppState>,
    item: ItemRef,
    schedule_entry: Option<String>,
) -> Result<PresentationView, String> {
    let inner = state.lock();
    let options = entry_options(&inner, schedule_entry.as_deref());
    let src = source_for(&inner, &item, schedule_entry.as_deref());
    Ok(PresentationView {
        presentation: build_presentation(&src, &item, options.as_ref())?,
        notice: crate::bible::notice_for(&src, &item),
    })
}

/// Whether an item is read from the open schedule's source (the open pack,
/// if there is one) rather than the library. A part of the open schedule
/// comes from the pack; an item picked in a tab comes from the library. The
/// default slide always belongs to the service, so with a pack open the
/// Default slide button, the D key and the remote show the pack's, as
/// Background only does.
fn from_schedule(item: &ItemRef, schedule_entry: Option<&str>) -> bool {
    schedule_entry.is_some() || matches!(item, ItemRef::DefaultSlide)
}

/// Where an item's content comes from (see [`from_schedule`]).
fn source_for<'a>(inner: &'a Inner, item: &ItemRef, schedule_entry: Option<&str>) -> Src<'a> {
    if from_schedule(item, schedule_entry) {
        inner.schedule_src()
    } else {
        inner.library_src()
    }
}

/// The options of an entry of the open schedule, by id.
fn entry_options(inner: &Inner, id: Option<&str>) -> Option<EntryOptions> {
    let id = id?;
    inner
        .schedule
        .as_ref()?
        .schedule
        .entries
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.options.clone())
}

/// What the next press of Next would show.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextView {
    pub label: String,
    pub content: OutputContent,
}

/// Everything about the live state the studio window shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveView {
    /// What the sanctuary screen shows (after Black and Clear).
    pub content: OutputContent,
    pub item: Option<ItemRef>,
    pub title: Option<String>,
    pub slide: usize,
    pub slide_count: usize,
    pub slide_label: Option<String>,
    /// The id of the schedule entry the live item came from.
    pub schedule_entry: Option<String>,
    pub black: bool,
    pub clear: bool,
    pub next: Option<NextView>,
    /// Rehearsal mode: nothing goes to the sanctuary screen (0.10.0).
    pub rehearsal: bool,
    /// The message the speaker sees now (speaker view, 0.10.0).
    pub speaker_message: String,
    /// The screen's shape, for drawing the previews.
    pub shape: remnant_core::look::ScreenShape,
}

/// The open schedule's entries, for Next and Previous. Announcements with
/// nothing typed count as empty, so Next goes past them.
pub fn schedule_entries(inner: &Inner) -> Vec<ScheduleEntry> {
    let src = inner.schedule_src();
    let mut entries = inner
        .schedule
        .as_ref()
        .map(|s| s.schedule.entries.clone())
        .unwrap_or_default();
    // A part whose song, slides or media file is gone is skipped by Next
    // and Previous rather than stopping the service with an error; the
    // order of service shows it as missing.
    for e in &mut entries {
        if e.item.as_ref().is_some_and(|item| item_missing(&src, item)) {
            e.item = None;
        }
    }
    if entries
        .iter()
        .any(|e| e.item == Some(ItemRef::Announcements))
        && announcements_empty(&src)
    {
        for e in &mut entries {
            if e.item == Some(ItemRef::Announcements) {
                e.item = None;
            }
        }
    }
    entries
}

pub fn live_view(inner: &Inner) -> LiveView {
    live_view_with(inner, &schedule_entries(inner))
}

/// [`live_view`] with the open schedule's entries already worked out, so a
/// step doesn't read the library's files for them twice.
pub fn live_view_with(inner: &Inner, schedule: &[ScheduleEntry]) -> LiveView {
    let live = &inner.live;
    let next = match live.step_target(true, schedule) {
        Step::Slide(i) => live.item.as_ref().and_then(|l| {
            l.presentation.slides.get(i).map(|s| NextView {
                label: s.label.clone(),
                content: s.content.clone(),
            })
        }),
        Step::ScheduleItem { index, .. } => schedule[index].item.as_ref().and_then(|item| {
            let p = build_presentation(&inner.schedule_src(), item, Some(&schedule[index].options))
                .ok()?;
            let first = p.slides.into_iter().next()?;
            Some(NextView {
                label: format!("{} · {}", p.title, first.label),
                content: first.content,
            })
        }),
        Step::End => None,
    };
    let item = live.item.as_ref();
    LiveView {
        content: live.content(),
        item: item.map(|l| l.item.clone()),
        title: item.map(|l| l.presentation.title.clone()),
        slide: item.map_or(0, |l| l.slide),
        slide_count: item.map_or(0, |l| l.presentation.slides.len()),
        slide_label: item.and_then(|l| l.presentation.slides.get(l.slide).map(|s| s.label.clone())),
        schedule_entry: item.and_then(|l| l.schedule_entry.clone()),
        black: live.black,
        clear: live.clear,
        next,
        rehearsal: inner.rehearsal,
        speaker_message: inner.speaker_message.clone(),
        shape: inner.schedule_src().look.screen_shape,
    }
}

/// Sends the current live content to the sanctuary window and the studio
/// window. Called after every change, and only after an explicit operator
/// action: nothing else changes the sanctuary screen.
fn publish(app: &AppHandle, inner: &Inner) -> LiveView {
    publish_with(app, inner, &schedule_entries(inner))
}

/// [`publish`] with the open schedule's entries already worked out.
fn publish_with(app: &AppHandle, inner: &Inner, schedule: &[ScheduleEntry]) -> LiveView {
    changed();
    crate::recovery::note(inner);
    let view = live_view_with(inner, schedule);
    // In rehearsal mode the sanctuary screen keeps what it had.
    if !inner.rehearsal {
        let _ = app.emit_to(SANCTUARY, SCREEN_SHAPE, view.shape);
        let _ = app.emit_to(SANCTUARY, SHOW, &view.content);
    }
    let _ = app.emit_to(STUDIO, LIVE_CHANGED, &view);
    crate::speaker::publish(app, &view);
    view
}

/// Tells the studio window that Next may have changed (the schedule was
/// edited) without touching the sanctuary screen.
pub fn refresh_studio(app: &AppHandle, inner: &Inner) {
    changed();
    crate::recovery::note(inner);
    let view = live_view(inner);
    let _ = app.emit_to(STUDIO, LIVE_CHANGED, &view);
    crate::speaker::publish(app, &view);
}

/// Something went live: notes it in the service log, and for a Bible
/// version from API.Bible in its usage report. Neither happens in
/// rehearsal mode, when nothing reaches the sanctuary screen.
fn went_live(inner: &Inner, src: &Src, item: &ItemRef) {
    if inner.rehearsal {
        return;
    }
    crate::bible::note_shown(src, item);
    crate::features::log_live(inner);
}

/// Counts changes to what is live or to the schedule, so the remote control
/// page can tell when it has to draw again.
static VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn changed() {
    VERSION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

/// The number of the latest change (see [`VERSION`]).
pub fn version() -> u64 {
    VERSION.load(std::sync::atomic::Ordering::SeqCst)
}

/// Puts schedule entry `id` on the screen at its first slide (the remote
/// control's order of service).
pub fn go_to_schedule_entry(
    app: AppHandle,
    state: State<'_, AppState>,
    id: &str,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    let schedule = schedule_entries(&inner);
    let index = schedule
        .iter()
        .position(|e| e.id == id)
        .ok_or("That part is no longer in the order of service.")?;
    if schedule[index].item.is_none() {
        return Err(format!(
            "\"{}\" has nothing to show.",
            schedule[index].label
        ));
    }
    go_to_entry(&mut inner, &schedule, index, false)?;
    Ok(publish_with(&app, &inner, &schedule))
}

/// Puts an item on the screen at `slide`.
#[tauri::command]
pub async fn go_live(
    app: AppHandle,
    state: State<'_, AppState>,
    item: ItemRef,
    slide: usize,
    schedule_entry: Option<String>,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    let options = entry_options(&inner, schedule_entry.as_deref());
    let src = source_for(&inner, &item, schedule_entry.as_deref());
    let presentation = build_presentation(&src, &item, options.as_ref())?;
    if presentation.slides.is_empty() {
        return Err("That item has nothing to show.".into());
    }
    record_usage(&inner, &src, &item);
    inner
        .live
        .go(item.clone(), presentation, slide, schedule_entry.clone());
    let src = source_for(&inner, &item, schedule_entry.as_deref());
    went_live(&inner, &src, &item);
    Ok(publish(&app, &inner))
}

/// Makes the default slide live, for when the app starts with a library,
/// so the sanctuary screen opens on it rather than on black. Nothing is
/// sent yet: each window asks for what is live when it loads.
pub fn start_on_default_slide(inner: &mut Inner) {
    if inner.library.is_none() {
        return;
    }
    let item = ItemRef::DefaultSlide;
    if let Ok(presentation) = build_presentation(&inner.library_src(), &item, None) {
        if !presentation.slides.is_empty() {
            inner.live.go(item, presentation, 0, None);
        }
    }
}

/// Goes to schedule entry `index` (first slide, or last when going back).
fn go_to_entry(
    inner: &mut Inner,
    schedule: &[ScheduleEntry],
    index: usize,
    last_slide: bool,
) -> Result<(), String> {
    let entry = &schedule[index];
    let Some(item) = entry.item.clone() else {
        return Ok(());
    };
    let src = inner.schedule_src();
    let presentation = build_presentation(&src, &item, Some(&entry.options))?;
    if presentation.slides.is_empty() {
        return Err(format!("\"{}\" has nothing to show.", entry.label));
    }
    let slide = if last_slide {
        presentation.slides.len().saturating_sub(1)
    } else {
        0
    };
    record_usage(inner, &src, &item);
    inner
        .live
        .go(item.clone(), presentation, slide, Some(entry.id.clone()));
    went_live(inner, &inner.schedule_src(), &item);
    Ok(())
}

/// Next (`forward`) or Previous.
#[tauri::command]
pub async fn step(
    app: AppHandle,
    state: State<'_, AppState>,
    forward: bool,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    let schedule = schedule_entries(&inner);
    match inner.live.step_target(forward, &schedule) {
        Step::Slide(i) => {
            if let Some(l) = inner.live.item.as_mut() {
                l.slide = i;
            }
            inner.live.black = false;
            inner.live.clear = false;
            inner.live.other = None;
        }
        Step::ScheduleItem { index, last_slide } => {
            go_to_entry(&mut inner, &schedule, index, last_slide)?;
        }
        Step::End => return Ok(live_view_with(&inner, &schedule)),
    }
    Ok(publish_with(&app, &inner, &schedule))
}

/// Next item (Shift+Right) or previous item (Shift+Left) in the schedule.
#[tauri::command]
pub async fn step_item(
    app: AppHandle,
    state: State<'_, AppState>,
    forward: bool,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    let schedule = schedule_entries(&inner);
    match inner.live.item_step_target(forward, &schedule) {
        Some(index) => {
            go_to_entry(&mut inner, &schedule, index, false)?;
            Ok(publish_with(&app, &inner, &schedule))
        }
        None => Ok(live_view_with(&inner, &schedule)),
    }
}

/// Jumps to verse `n` of the live song (number keys 1–9).
#[tauri::command]
pub async fn go_to_verse(
    app: AppHandle,
    state: State<'_, AppState>,
    n: u32,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    let Some(l) = inner.live.item.as_mut() else {
        return Ok(live_view(&inner));
    };
    let Some(i) = l.presentation.first_slide_of_verse(n) else {
        return Err(format!("This item has no verse {n}."));
    };
    l.slide = i;
    inner.live.black = false;
    inner.live.clear = false;
    inner.live.other = None;
    Ok(publish(&app, &inner))
}

/// Black screen and Clear text toggles, the test picture, and the default
/// slide's background with no words or logo (Esc).
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LiveControl {
    Black { on: bool },
    Clear { on: bool },
    TestPattern,
    DefaultBackground,
}

#[tauri::command]
pub async fn live_control(
    app: AppHandle,
    state: State<'_, AppState>,
    control: LiveControl,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    match control {
        LiveControl::Black { on } => inner.live.black = on,
        LiveControl::Clear { on } => inner.live.clear = on,
        LiveControl::TestPattern => inner.live.show_other(OutputContent::TestPattern),
        LiveControl::DefaultBackground => {
            // The default slide's background and transition, with its
            // heading, wording and logo taken off. The live
            // item stays, so Next carries on from where it was.
            let p = build_presentation(&inner.schedule_src(), &ItemRef::DefaultSlide, None)?;
            let content = p
                .slides
                .first()
                .map(|s| s.content.without_text())
                .unwrap_or_default();
            inner.live.show_other(content);
        }
    }
    Ok(publish(&app, &inner))
}

#[tauri::command]
pub async fn get_live_view(state: State<'_, AppState>) -> Result<LiveView, String> {
    Ok(live_view(&state.lock()))
}

/// The output window asks for this when it loads, so it shows the current
/// content even after being reopened.
#[tauri::command]
pub async fn get_live(state: State<'_, AppState>) -> Result<OutputContent, String> {
    Ok(state.lock().sanctuary_content())
}

/// Turns rehearsal mode on or off (0.10.0). On: the sanctuary screen keeps
/// what it shows, and Go live, Next and Previous show only in the studio.
/// Off: the default slide goes live, on the sanctuary screen too, so the
/// last rehearsed slide never appears there by surprise.
#[tauri::command]
pub async fn set_rehearsal(
    app: AppHandle,
    state: State<'_, AppState>,
    on: bool,
) -> Result<LiveView, String> {
    let mut inner = state.lock();
    if on == inner.rehearsal {
        return Ok(live_view(&inner));
    }
    if on {
        inner.sanctuary_held = Some(inner.live.content());
        inner.rehearsal = true;
        return Ok(publish(&app, &inner));
    }
    inner.rehearsal = false;
    inner.sanctuary_held = None;
    let item = ItemRef::DefaultSlide;
    let presentation = build_presentation(&inner.schedule_src(), &item, None)?;
    if !presentation.slides.is_empty() {
        inner.live.go(item, presentation, 0, None);
    }
    Ok(publish(&app, &inner))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_slide_comes_from_the_service() {
        // With a pack open, the service's source is the pack: the default
        // slide comes from there whether it is sent from a schedule entry,
        // the Default slide button, the D key or the remote.
        assert!(from_schedule(&ItemRef::DefaultSlide, None));
        assert!(from_schedule(&ItemRef::DefaultSlide, Some("e1")));
    }

    #[test]
    fn a_part_of_the_schedule_comes_from_the_service_and_a_tab_item_from_the_library() {
        let hymn = ItemRef::Hymn { number: 108 };
        assert!(from_schedule(&hymn, Some("e1")));
        assert!(!from_schedule(&hymn, None));
        assert!(!from_schedule(&ItemRef::Announcements, None));
    }
}
