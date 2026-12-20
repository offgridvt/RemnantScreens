//! The studio window opens at the size it had when the app last closed
//! (0.7.0). The size belongs to this computer (its screen), so it is kept in
//! `computer-settings.json`, never in the library. Only the size is kept,
//! not where the window was. It is saved a second after each resize and
//! again when the window closes or the app quits.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalSize, Manager, WebviewWindow};

use crate::state::AppState;

/// The smallest the studio window can be (as in `tauri.conf.json`).
const MIN: (u32, u32) = (820, 560);

/// A window's inner size in logical (screen) points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

/// Sets the studio window to the size saved on this computer, if any, made
/// to fit the screen it opens on, and centers it there.
pub fn restore(app: &AppHandle, studio: &WebviewWindow) {
    let Some(saved) = app.state::<AppState>().lock().computer.studio_size else {
        return;
    };
    let (mut width, mut height) = (saved.width.max(MIN.0), saved.height.max(MIN.1));
    if let Ok(Some(monitor)) = studio.current_monitor() {
        let screen = monitor.size().to_logical::<f64>(monitor.scale_factor());
        width = width.min(screen.width as u32).max(MIN.0);
        height = height.min(screen.height as u32).max(MIN.1);
    }
    let _ = studio.set_size(LogicalSize::new(width as f64, height as f64));
    let _ = studio.center();
}

/// Counts the studio window's resizes, so only the last of a drag is saved.
static RESIZES: AtomicU64 = AtomicU64::new(0);
/// Whether a thread is already waiting for the resizing to stop.
static WAITING: AtomicBool = AtomicBool::new(false);

/// Called each time the studio window is resized: saves the size once the
/// resizing has stopped for a second, so it is kept however the app later
/// closes. One thread waits for a whole drag, however many resizes it has.
pub fn resized(app: &AppHandle) {
    RESIZES.fetch_add(1, Ordering::SeqCst);
    if WAITING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("window-size".into())
        .spawn(move || loop {
            let seen = RESIZES.load(Ordering::SeqCst);
            std::thread::sleep(Duration::from_secs(1));
            if RESIZES.load(Ordering::SeqCst) != seen {
                continue;
            }
            WAITING.store(false, Ordering::SeqCst);
            // A resize that came just as this thread was finishing found it
            // still waiting; keep waiting for it, unless a new thread has.
            if RESIZES.load(Ordering::SeqCst) != seen && !WAITING.swap(true, Ordering::SeqCst) {
                continue;
            }
            remember(&app);
            break;
        });
    if spawned.is_err() {
        WAITING.store(false, Ordering::SeqCst);
    }
}

/// Keeps the studio window's size on this computer, for the next start.
/// Called after a resize, when the studio window is closed and as the app
/// quits. A minimized or full-screen window keeps the size saved before.
pub fn remember(app: &AppHandle) {
    let Some(studio) = app.get_webview_window(crate::output_window::STUDIO) else {
        return;
    };
    if studio.is_minimized().unwrap_or(true) || studio.is_fullscreen().unwrap_or(false) {
        return;
    }
    let (Ok(size), Ok(scale)) = (studio.inner_size(), studio.scale_factor()) else {
        return;
    };
    let logical = size.to_logical::<f64>(scale);
    if logical.width < 1.0 || logical.height < 1.0 {
        return;
    }
    let size = WindowSize {
        width: logical.width.round() as u32,
        height: logical.height.round() as u32,
    };
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let mut inner = state.lock();
    if inner.computer.studio_size == Some(size) {
        return;
    }
    inner.computer.studio_size = Some(size);
    if let Err(e) = state.save_computer_settings(&inner) {
        crate::log::info(&format!("window size: not saved ({e})"));
    }
}
