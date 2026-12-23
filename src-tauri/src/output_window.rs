//! The sanctuary output window and the display watcher.
//!
//! Hard rules (see AGENTS.md):
//! - The output window only ever appears on the chosen sanctuary display.
//!   If that display is unplugged, the window is hidden (never moved onto
//!   the studio screen), and it comes back when the display returns.
//! - The output window never takes keyboard focus, has no title bar, menus
//!   or cursor, and shows only what the operator sent.
//! - The studio window is never made full screen.

use std::time::Duration;

use remnant_core::displays::{find_saved, DisplayInfo};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::state::AppState;

pub const SANCTUARY: &str = "sanctuary";
pub const STUDIO: &str = "studio";

/// Event sent to the studio window when displays are plugged or unplugged,
/// or the output window is shown or hidden.
pub const DISPLAYS_CHANGED: &str = "displays-changed";
/// Event sent to the output window with new content to show.
pub const SHOW: &str = "output-show";
/// Event sent to the output window with the screen's shape, before each
/// change (0.10.0).
pub const SCREEN_SHAPE: &str = "screen-shape";
/// Event sent to the studio window whenever what is live changes.
pub const LIVE_CHANGED: &str = "live-changed";
/// Event sent to both windows to play, pause or restart the live video or
/// change its volume.
pub const MEDIA_CONTROL: &str = "media-control";

/// Lists the connected displays.
pub fn list_displays(app: &AppHandle) -> Vec<DisplayInfo> {
    let primary = app.primary_monitor().ok().flatten();
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| DisplayInfo {
            name: m.name().cloned(),
            x: m.position().x,
            y: m.position().y,
            width: m.size().width,
            height: m.size().height,
            scale_factor: m.scale_factor(),
            is_primary: primary
                .as_ref()
                .is_some_and(|p| p.position() == m.position() && p.size() == m.size()),
        })
        .collect()
}

/// True if the studio window is on `display`.
pub fn studio_is_on(app: &AppHandle, display: &DisplayInfo) -> bool {
    app.get_webview_window(STUDIO)
        .and_then(|w| w.current_monitor().ok().flatten())
        .is_some_and(|m| {
            m.position().x == display.x
                && m.position().y == display.y
                && m.size().width == display.width
                && m.size().height == display.height
        })
}

fn get_or_create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(SANCTUARY) {
        return Ok(w);
    }
    WebviewWindowBuilder::new(app, SANCTUARY, WebviewUrl::App("output.html".into()))
        .title("RemnantScreens Sanctuary Output")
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

/// Puts the output window on `display`, covering all of it, and shows it.
pub fn place_and_show(
    app: &AppHandle,
    window: &WebviewWindow,
    display: &DisplayInfo,
) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        // A plain borderless window that covers the display, raised above
        // the menu bar and Dock, avoids macOS's own full-screen mode, which
        // would make a new Space and can black out the studio screen when
        // "Displays have separate Spaces" is off.
        //
        // The frame is set in one step with the screen's own frame. Setting
        // the position and then the size does not work on macOS: resizing
        // keeps the window's bottom edge where it was, so the window grows
        // upwards and ends up partly above the display (seen with a second
        // display in testing).
        let target = remnant_core::displays::points_rect(display);
        macos::fill_display(window, target)?;
        macos::raise_above_menu_bar(window)?;
        window.show()?;
        // Showing can move a window; place it again to be sure.
        macos::fill_display(window, target)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        window.set_position(tauri::PhysicalPosition::new(display.x, display.y))?;
        window.set_size(tauri::PhysicalSize::new(display.width, display.height))?;
        window.show()?;
        let center = tauri::PhysicalPosition::new(
            display.x as f64 + display.width as f64 / 2.0,
            display.y as f64 + display.height as f64 / 2.0,
        );
        window.set_fullscreen_on_monitor(center)?;
    }
    // Keep the keyboard with the operator.
    if let Some(studio) = app.get_webview_window(STUDIO) {
        let _ = studio.set_focus();
    }
    Ok(())
}

/// Opens (or re-places) the output window on the saved sanctuary display.
/// Returns an error message the studio window can show.
pub fn open(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let saved = state
        .lock()
        .computer
        .sanctuary_display
        .clone()
        .ok_or("Choose the sanctuary display in Setup first.")?;
    let displays = list_displays(app);
    let display = find_saved(&saved, &displays)
        .map(|i| displays[i].clone())
        .ok_or("The sanctuary display is not connected.")?;
    if displays.len() == 1 {
        return Err(
            "Only one display is connected. The sanctuary output needs its own display, \
             so it is not opened on the studio screen."
                .into(),
        );
    }
    if studio_is_on(app, &display) {
        return Err(
            "The studio window is on the display chosen for the sanctuary. Move the studio \
             window to the other display, or choose a different sanctuary display in Setup."
                .into(),
        );
    }
    let window = get_or_create(app).map_err(|e| e.to_string())?;
    place_and_show(app, &window, &display).map_err(|e| e.to_string())?;
    {
        let mut inner = state.lock();
        inner.output_wanted = true;
        inner.placed_on = Some(display);
    }
    let _ = app.emit_to(STUDIO, DISPLAYS_CHANGED, ());
    Ok(())
}

/// Closes the output window. The operator asked for this, so it stays
/// closed when displays change.
pub fn close(app: &AppHandle) {
    let state = app.state::<AppState>();
    {
        let mut inner = state.lock();
        inner.output_wanted = false;
        inner.placed_on = None;
    }
    if let Some(w) = app.get_webview_window(SANCTUARY) {
        let _ = w.destroy();
    }
    let _ = app.emit_to(STUDIO, DISPLAYS_CHANGED, ());
}

/// True if the output window exists and is visible.
pub fn is_showing(app: &AppHandle) -> bool {
    app.get_webview_window(SANCTUARY)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
}

/// One pass of the display watcher: hides the output if its display went
/// away, and puts it back when the display returns.
fn check(app: &AppHandle) {
    let displays = list_displays(app);
    let state = app.state::<AppState>();
    let (changed, wanted, saved, placed_on) = {
        let mut inner = state.lock();
        let changed = inner.last_displays != displays;
        inner.last_displays = displays.clone();
        (
            changed,
            inner.output_wanted,
            inner.computer.sanctuary_display.clone(),
            inner.placed_on.clone(),
        )
    };
    let mut notify = changed;
    if wanted {
        let target = saved
            .as_ref()
            .and_then(|s| find_saved(s, &displays))
            .map(|i| displays[i].clone())
            // Never cover the studio window's display.
            .filter(|d| displays.len() > 1 && !studio_is_on(app, d));
        match (target, app.get_webview_window(SANCTUARY)) {
            (None, Some(window)) => {
                if window.is_visible().unwrap_or(false) {
                    let _ = window.hide();
                    state.lock().placed_on = None;
                    notify = true;
                }
            }
            (Some(display), window) => {
                let needs_place = placed_on.as_ref() != Some(&display)
                    || !window
                        .as_ref()
                        .is_some_and(|w| w.is_visible().unwrap_or(false));
                if needs_place {
                    if let Ok(window) = window.map_or_else(|| get_or_create(app), Ok) {
                        if place_and_show(app, &window, &display).is_ok() {
                            state.lock().placed_on = Some(display);
                            notify = true;
                        }
                    }
                }
            }
            (None, None) => {}
        }
    }
    notify |= crate::speaker::check(app, &displays);
    if notify {
        let _ = app.emit_to(STUDIO, DISPLAYS_CHANGED, ());
    }
}

/// Starts the background display watcher (checks about once a second).
pub fn start_watcher(app: AppHandle) {
    std::thread::Builder::new()
        .name("display-watcher".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_millis(1200));
            check(&app);
        })
        .expect("start display watcher");
}

#[cfg(target_os = "macos")]
pub mod macos {
    use objc2::encode::{Encode, Encoding};
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{class, msg_send};
    use remnant_core::displays::{closest_screen, to_bottom_left_origin, Rect};
    use tauri::WebviewWindow;

    /// `CGRect` and friends, as AppKit passes them (64-bit only).
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct CGPoint {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct CGSize {
        width: f64,
        height: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }
    // SAFETY: the layouts match CoreGraphics' structs on 64-bit macOS.
    unsafe impl Encode for CGPoint {
        const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
    }
    unsafe impl Encode for CGSize {
        const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
    }
    unsafe impl Encode for CGRect {
        const ENCODING: Encoding =
            Encoding::Struct("CGRect", &[CGPoint::ENCODING, CGSize::ENCODING]);
    }

    impl From<CGRect> for Rect {
        fn from(r: CGRect) -> Rect {
            Rect {
                x: r.origin.x,
                y: r.origin.y,
                width: r.size.width,
                height: r.size.height,
            }
        }
    }
    impl From<Rect> for CGRect {
        fn from(r: Rect) -> CGRect {
            CGRect {
                origin: CGPoint { x: r.x, y: r.y },
                size: CGSize {
                    width: r.width,
                    height: r.height,
                },
            }
        }
    }

    /// Makes the window exactly cover the display whose area (in points,
    /// top-left origin) is `target`. Uses the matching screen's own frame
    /// from AppKit when one matches, so rounding can't leave a gap.
    pub fn fill_display(window: &WebviewWindow, target: Rect) -> tauri::Result<()> {
        let ptr = window.ns_window()? as usize;
        window.run_on_main_thread(move || {
            let ns_window = ptr as *mut AnyObject;
            // SAFETY: `ns_window` is the live NSWindow of this Tauri window,
            // we are on the main thread as AppKit requires, and the messages
            // and their argument and return types match AppKit's.
            unsafe {
                let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
                let count: usize = msg_send![screens, count];
                let mut frames = Vec::with_capacity(count);
                for i in 0..count {
                    let screen: *mut AnyObject = msg_send![screens, objectAtIndex: i];
                    let frame: CGRect = msg_send![screen, frame];
                    frames.push(Rect::from(frame));
                }
                // The first screen is the main one, whose bottom-left corner
                // is the origin of macOS screen coordinates.
                let main_height = frames.first().map_or(target.height, |f| f.height);
                let wanted = to_bottom_left_origin(target, main_height);
                let frame = match closest_screen(&wanted, &frames, 4.0) {
                    Some(i) => frames[i],
                    None => wanted,
                };
                crate::log::info(&format!(
                    "sanctuary display {target} (points, top-left origin); \
                     macOS frame {wanted}; screens {frames:?}; using {frame}"
                ));
                let _: () = msg_send![ns_window, setFrame: CGRect::from(frame), display: Bool::YES];
            }
        })
    }

    /// NSMainMenuWindowLevel is 24. One above it covers the menu bar and the
    /// Dock on the sanctuary display.
    const ABOVE_MENU_BAR: isize = 25;
    // NSWindowCollectionBehavior flags.
    const CAN_JOIN_ALL_SPACES: usize = 1 << 0;
    const STATIONARY: usize = 1 << 4;
    const IGNORES_CYCLE: usize = 1 << 6;
    const FULL_SCREEN_AUXILIARY: usize = 1 << 8;

    const FULL_SCREEN_NONE: usize = 1 << 9;

    /// Stops the studio window from entering macOS full-screen mode (the
    /// green button then zooms the window instead), because the studio
    /// window must stay a normal window beside other apps.
    pub fn disallow_full_screen(window: &WebviewWindow) -> tauri::Result<()> {
        let ptr = window.ns_window()? as usize;
        window.run_on_main_thread(move || {
            let ns_window = ptr as *mut AnyObject;
            // SAFETY: as below.
            unsafe {
                let _: () = msg_send![ns_window, setCollectionBehavior: FULL_SCREEN_NONE];
            }
        })
    }

    pub fn raise_above_menu_bar(window: &WebviewWindow) -> tauri::Result<()> {
        let ptr = window.ns_window()? as usize;
        window.run_on_main_thread(move || {
            let ns_window = ptr as *mut AnyObject;
            let behavior = CAN_JOIN_ALL_SPACES | STATIONARY | IGNORES_CYCLE | FULL_SCREEN_AUXILIARY;
            // SAFETY: `ns_window` is the live NSWindow of this Tauri window,
            // and we are on the main thread as AppKit requires.
            unsafe {
                let _: () = msg_send![ns_window, setLevel: ABOVE_MENU_BAR];
                let _: () = msg_send![ns_window, setCollectionBehavior: behavior];
            }
        })
    }
}
