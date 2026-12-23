//! The speaker view (0.10.0): what the person speaking sees. It shows the
//! slide on the screen now, the next slide, a plain clock and a message bar
//! that only the speaker sees, sent from the studio window. On a phone or
//! tablet it is the remote control's speaker layout (signed in with the
//! remote's PIN, see `remote.rs`); here it is also a window on a third
//! display, off until turned on in Settings → Speaker view. Whether the
//! next slide shows and the clock's kind are set here for both.

use remnant_core::displays::{find_saved, DisplayInfo, SavedDisplay};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::output_window::{self, LIVE_CHANGED, STUDIO};
use crate::state::AppState;

pub const SPEAKER: &str = "speaker";
/// Event sent to the speaker window with the operator's message.
pub const SPEAKER_MESSAGE: &str = "speaker-message";
/// The longest message, in characters.
const MAX_MESSAGE: usize = 280;

/// The speaker view's settings, kept with this computer's settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SpeakerSettings {
    /// Show the speaker view on a third display.
    pub screen_on: bool,
    /// Which display (never the sanctuary display or the studio's).
    pub display: Option<SavedDisplay>,
    /// Show the next slide under the current one.
    pub show_next: bool,
    /// A 24-hour clock rather than AM and PM.
    pub clock_24h: bool,
}

impl Default for SpeakerSettings {
    fn default() -> Self {
        SpeakerSettings {
            screen_on: false,
            display: None,
            show_next: true,
            clock_24h: false,
        }
    }
}

/// What the speaker window shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerView {
    pub live: crate::live::LiveView,
    pub message: String,
    pub show_next: bool,
    pub clock_24h: bool,
    /// The screen's shape, for drawing the slides.
    pub shape: remnant_core::look::ScreenShape,
}

pub fn speaker_view(inner: &crate::state::Inner) -> SpeakerView {
    SpeakerView {
        live: crate::live::live_view(inner),
        message: inner.speaker_message.clone(),
        show_next: inner.computer.speaker.show_next,
        clock_24h: inner.computer.speaker.clock_24h,
        shape: inner.schedule_src().look.screen_shape,
    }
}

/// The speaker window asks for this when it loads.
#[tauri::command]
pub async fn get_speaker_view(state: State<'_, AppState>) -> Result<SpeakerView, String> {
    Ok(speaker_view(&state.lock()))
}

/// What Settings → Speaker view shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerInfo {
    pub settings: SpeakerSettings,
    /// Whether the speaker window is showing now.
    pub showing: bool,
    /// Whether the remote control is on, so a phone or tablet can show the
    /// speaker layout.
    pub remote_on: bool,
}

fn info(app: &AppHandle, settings: &SpeakerSettings) -> SpeakerInfo {
    let remote_on = app.state::<AppState>().lock().computer.remote.on;
    SpeakerInfo {
        settings: settings.clone(),
        showing: is_showing(app),
        remote_on,
    }
}

#[tauri::command]
pub async fn get_speaker(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SpeakerInfo, String> {
    let settings = state.lock().computer.speaker.clone();
    Ok(info(&app, &settings))
}

/// Saves Settings → Speaker view and opens, moves or closes the window to
/// match.
#[tauri::command]
pub async fn set_speaker(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: SpeakerSettings,
) -> Result<SpeakerInfo, String> {
    {
        let mut inner = state.lock();
        if settings.screen_on && settings.display.is_none() {
            return Err("Choose the display for the speaker view first.".into());
        }
        if let (Some(speaker), Some(sanctuary)) =
            (&settings.display, &inner.computer.sanctuary_display)
        {
            if speaker == sanctuary {
                return Err(
                    "That display is the sanctuary display. The speaker view needs a display of its own."
                        .into(),
                );
            }
        }
        inner.computer.speaker = settings.clone();
        // The remote's speaker layout follows the next-slide and clock
        // settings at once.
        crate::live::refresh_studio(&app, &inner);
        state.save_computer_settings(&inner)?;
    }
    if !settings.screen_on {
        close_window(&app);
    }
    let _ = app.emit_to(STUDIO, output_window::DISPLAYS_CHANGED, ());
    Ok(info(&app, &settings))
}

/// Sends a message to the speaker (an empty one takes it away).
#[tauri::command]
pub async fn set_speaker_message(
    app: AppHandle,
    state: State<'_, AppState>,
    message: String,
) -> Result<(), String> {
    let message: String = message.trim().chars().take(MAX_MESSAGE).collect();
    {
        let mut inner = state.lock();
        inner.speaker_message = message.clone();
        crate::live::refresh_studio(&app, &inner);
    }
    let _ = app.emit_to(SPEAKER, SPEAKER_MESSAGE, &message);
    Ok(())
}

// ---------- the speaker window ----------

fn get_or_create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(SPEAKER) {
        return Ok(w);
    }
    WebviewWindowBuilder::new(app, SPEAKER, WebviewUrl::App("speaker.html".into()))
        .title("RemnantScreens Speaker View")
        .decorations(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .closable(false)
        .focused(false)
        .focusable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .background_color(tauri::window::Color(0, 0, 0, 255))
        .build()
}

fn close_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(SPEAKER) {
        let _ = w.destroy();
    }
    app.state::<AppState>().lock().speaker_placed_on = None;
}

fn is_showing(app: &AppHandle) -> bool {
    app.get_webview_window(SPEAKER)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
}

/// One pass of the display watcher for the speaker window: shown on its
/// display while that display is connected and is neither the sanctuary
/// display nor the studio's; hidden otherwise.
pub fn check(app: &AppHandle, displays: &[DisplayInfo]) -> bool {
    let state = app.state::<AppState>();
    let (on, saved, sanctuary, placed_on) = {
        let inner = state.lock();
        (
            inner.computer.speaker.screen_on,
            inner.computer.speaker.display.clone(),
            inner.computer.sanctuary_display.clone(),
            inner.speaker_placed_on.clone(),
        )
    };
    if !on {
        if app.get_webview_window(SPEAKER).is_some() {
            close_window(app);
            return true;
        }
        return false;
    }
    let sanctuary_index = sanctuary.as_ref().and_then(|s| find_saved(s, displays));
    let target = saved
        .as_ref()
        .and_then(|s| find_saved(s, displays))
        .filter(|i| Some(*i) != sanctuary_index)
        .map(|i| displays[i].clone())
        .filter(|d| displays.len() > 2 && !output_window::studio_is_on(app, d));
    match (target, app.get_webview_window(SPEAKER)) {
        (None, Some(window)) => {
            if window.is_visible().unwrap_or(false) {
                let _ = window.hide();
                state.lock().speaker_placed_on = None;
                return true;
            }
            false
        }
        (Some(display), window) => {
            let needs_place = placed_on.as_ref() != Some(&display)
                || !window
                    .as_ref()
                    .is_some_and(|w| w.is_visible().unwrap_or(false));
            if needs_place {
                if let Ok(window) = window.map_or_else(|| get_or_create(app), Ok) {
                    if output_window::place_and_show(app, &window, &display).is_ok() {
                        state.lock().speaker_placed_on = Some(display);
                        return true;
                    }
                }
            }
            false
        }
        (None, None) => false,
    }
}

/// Sends what is live to the speaker window (called with every change).
pub fn publish(app: &AppHandle, view: &crate::live::LiveView) {
    if app.get_webview_window(SPEAKER).is_some() {
        let _ = app.emit_to(SPEAKER, LIVE_CHANGED, view);
    }
}
