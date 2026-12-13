//! Choosing the sanctuary display, and finding it again later.
//!
//! The operator picks which display is the sanctuary output. The choice is
//! saved on this computer only (the home computer and the church computer
//! have different screens). When the app starts, or a display is plugged
//! back in, the saved choice is matched against the displays that are
//! connected now.

use serde::{Deserialize, Serialize};

/// A connected display, as the operating system reports it. Position and
/// size are in physical pixels on the shared desktop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    /// The display's name (e.g. "LG HDR 4K"), if the system gives one.
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    /// True for the display that holds the menu bar / taskbar.
    pub is_primary: bool,
}

/// The saved sanctuary display choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDisplay {
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl From<&DisplayInfo> for SavedDisplay {
    fn from(d: &DisplayInfo) -> Self {
        SavedDisplay {
            name: d.name.clone(),
            x: d.x,
            y: d.y,
            width: d.width,
            height: d.height,
        }
    }
}

/// Finds the saved display among the connected ones.
///
/// Tries, in order: same name, position and size; same name and size; same
/// name; same position and size. A rule only counts if exactly one display
/// fits it, so two identical projectors are never confused.
pub fn find_saved(saved: &SavedDisplay, displays: &[DisplayInfo]) -> Option<usize> {
    let same_name = |d: &DisplayInfo| saved.name.is_some() && d.name == saved.name;
    let same_pos = |d: &DisplayInfo| d.x == saved.x && d.y == saved.y;
    let same_size = |d: &DisplayInfo| d.width == saved.width && d.height == saved.height;
    let rules: [&dyn Fn(&DisplayInfo) -> bool; 4] = [
        &|d| same_name(d) && same_pos(d) && same_size(d),
        &|d| same_name(d) && same_size(d),
        &|d| same_name(d),
        &|d| same_pos(d) && same_size(d),
    ];
    for rule in rules {
        let hits: Vec<usize> = displays
            .iter()
            .enumerate()
            .filter(|(_, d)| rule(d))
            .map(|(i, _)| i)
            .collect();
        if hits.len() == 1 {
            return Some(hits[0]);
        }
    }
    None
}

/// A display to suggest when nothing is saved yet: the only display that is
/// not the primary one. With one display, or three or more, the operator
/// has to choose.
pub fn suggest(displays: &[DisplayInfo]) -> Option<usize> {
    let others: Vec<usize> = displays
        .iter()
        .enumerate()
        .filter(|(_, d)| !d.is_primary)
        .map(|(i, _)| i)
        .collect();
    (displays.len() == 2 && others.len() == 1).then(|| others[0])
}

/// A label for the display list, e.g. "LG HDR 4K (1920 × 1080)".
pub fn describe(d: &DisplayInfo, index: usize) -> String {
    let name = d
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("Display {}", index + 1));
    let main = if d.is_primary { ", main display" } else { "" };
    format!("{name} ({} × {}{main})", d.width, d.height)
}

/// A rectangle in points (macOS "logical" units). `y` grows downwards unless
/// a function says otherwise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    /// How far apart two rectangles are, adding up the differences of all
    /// four edges. Zero means they are the same rectangle.
    pub fn distance(&self, other: &Rect) -> f64 {
        (self.x - other.x).abs()
            + (self.y - other.y).abs()
            + (self.width - other.width).abs()
            + (self.height - other.height).abs()
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}x{} at ({}, {})",
            self.width, self.height, self.x, self.y
        )
    }
}

/// The display's area in points, with the origin at the top left of the
/// main display and `y` growing downwards. The physical position and size
/// are divided by the display's own scale factor, which is how the system
/// reports them (a Retina iPad at 2732 x 2048 pixels is 1366 x 1024 points).
pub fn points_rect(display: &DisplayInfo) -> Rect {
    let s = if display.scale_factor > 0.0 {
        display.scale_factor
    } else {
        1.0
    };
    Rect {
        x: display.x as f64 / s,
        y: display.y as f64 / s,
        width: display.width as f64 / s,
        height: display.height as f64 / s,
    }
}

/// Converts a top-left-origin rectangle into macOS's screen coordinates,
/// whose origin is the bottom left of the main display with `y` growing
/// upwards. `main_height` is the main display's height in points.
pub fn to_bottom_left_origin(rect: Rect, main_height: f64) -> Rect {
    Rect {
        y: main_height - (rect.y + rect.height),
        ..rect
    }
}

/// Picks the screen frame that best matches `target`. Returns `None` if
/// there are no screens or the closest one is more than `tolerance` points
/// away in total, in which case `target` itself should be used.
pub fn closest_screen(target: &Rect, screens: &[Rect], tolerance: f64) -> Option<usize> {
    screens
        .iter()
        .enumerate()
        .map(|(i, r)| (i, target.distance(r)))
        .filter(|(_, d)| *d <= tolerance)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(name: &str, x: i32, w: u32, primary: bool) -> DisplayInfo {
        DisplayInfo {
            name: (!name.is_empty()).then(|| name.to_string()),
            x,
            y: 0,
            width: w,
            height: w * 9 / 16,
            scale_factor: 1.0,
            is_primary: primary,
        }
    }

    #[test]
    fn finds_exact_match() {
        let list = [
            d("Studio", 0, 2560, true),
            d("Projector", 2560, 1920, false),
        ];
        let saved = SavedDisplay::from(&list[1]);
        assert_eq!(find_saved(&saved, &list), Some(1));
    }

    #[test]
    fn finds_by_name_after_display_moves() {
        let saved = SavedDisplay::from(&d("Projector", 2560, 1920, false));
        let list = [
            d("Studio", 0, 2560, true),
            d("Projector", -1920, 1920, false),
        ];
        assert_eq!(find_saved(&saved, &list), Some(1));
    }

    #[test]
    fn identical_names_fall_back_to_position() {
        let saved = SavedDisplay::from(&d("HDMI", 1920, 1920, false));
        let list = [d("HDMI", 0, 1920, true), d("HDMI", 1920, 1920, false)];
        assert_eq!(find_saved(&saved, &list), Some(1));
    }

    #[test]
    fn missing_display_is_not_found() {
        let saved = SavedDisplay::from(&d("Projector", 2560, 1920, false));
        let list = [d("Studio", 0, 2560, true)];
        assert_eq!(find_saved(&saved, &list), None);
    }

    #[test]
    fn suggestion_only_with_exactly_two_displays() {
        assert_eq!(
            suggest(&[d("A", 0, 1920, true), d("B", 1920, 1920, false)]),
            Some(1)
        );
        assert_eq!(suggest(&[d("A", 0, 1920, true)]), None);
        assert_eq!(
            suggest(&[
                d("A", 0, 1920, true),
                d("B", 1920, 1920, false),
                d("C", 3840, 1920, false)
            ]),
            None
        );
    }

    #[test]
    fn labels() {
        assert_eq!(
            describe(&d("Projector", 0, 1920, false), 1),
            "Projector (1920 × 1080)"
        );
        assert_eq!(
            describe(&d("", 0, 1920, true), 0),
            "Display 1 (1920 × 1080, main display)"
        );
    }

    fn display(x: i32, y: i32, w: u32, h: u32, scale: f64) -> DisplayInfo {
        DisplayInfo {
            name: None,
            x,
            y,
            width: w,
            height: h,
            scale_factor: scale,
            is_primary: false,
        }
    }

    // A laptop's built-in Retina screen: 1512 x 982 points at scale 2.
    const MAIN_HEIGHT: f64 = 982.0;

    #[test]
    fn retina_ipad_to_the_right_fills_its_screen() {
        // A Retina tablet used as a second display to the right, top edges
        // level: 1366 x 1024 points.
        let ipad = display(3024, 0, 2732, 2048, 2.0);
        let r = points_rect(&ipad);
        assert_eq!(
            r,
            Rect {
                x: 1512.0,
                y: 0.0,
                width: 1366.0,
                height: 1024.0
            }
        );
        // In macOS coordinates its bottom edge is 42 points below the main
        // display's bottom edge.
        let cocoa = to_bottom_left_origin(r, MAIN_HEIGHT);
        assert_eq!(
            cocoa,
            Rect {
                x: 1512.0,
                y: -42.0,
                width: 1366.0,
                height: 1024.0
            }
        );
    }

    #[test]
    fn display_above_and_left_of_the_main_one() {
        // A 1920 x 1080 projector (scale 1) above and to the left.
        let projector = display(-1920, -1080, 1920, 1080, 1.0);
        let r = points_rect(&projector);
        assert_eq!(
            r,
            Rect {
                x: -1920.0,
                y: -1080.0,
                width: 1920.0,
                height: 1080.0
            }
        );
        let cocoa = to_bottom_left_origin(r, MAIN_HEIGHT);
        assert_eq!(cocoa.y, MAIN_HEIGHT);
        assert_eq!(cocoa.x, -1920.0);
    }

    #[test]
    fn display_below_the_main_one() {
        let tv = display(0, 1964, 3840, 2160, 2.0);
        let cocoa = to_bottom_left_origin(points_rect(&tv), MAIN_HEIGHT);
        assert_eq!(
            cocoa,
            Rect {
                x: 0.0,
                y: -1080.0,
                width: 1920.0,
                height: 1080.0
            }
        );
    }

    #[test]
    fn zero_scale_factor_is_treated_as_one() {
        let d = display(10, 20, 100, 50, 0.0);
        assert_eq!(
            points_rect(&d),
            Rect {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 50.0
            }
        );
    }

    #[test]
    fn picks_the_matching_screen_frame() {
        let target = Rect {
            x: 1512.0,
            y: -42.0,
            width: 1366.0,
            height: 1024.0,
        };
        let screens = [
            Rect {
                x: 0.0,
                y: 0.0,
                width: 1512.0,
                height: 982.0,
            },
            Rect {
                x: 1512.0,
                y: -42.0,
                width: 1366.0,
                height: 1024.0,
            },
        ];
        assert_eq!(closest_screen(&target, &screens, 4.0), Some(1));
        // Rounding of a fraction of a point still matches.
        let nearly = Rect {
            x: 1512.5,
            ..target
        };
        assert_eq!(closest_screen(&nearly, &screens, 4.0), Some(1));
        // Nothing close enough.
        let elsewhere = Rect {
            x: 5000.0,
            ..target
        };
        assert_eq!(closest_screen(&elsewhere, &screens, 4.0), None);
        assert_eq!(closest_screen(&target, &[], 4.0), None);
    }
}
