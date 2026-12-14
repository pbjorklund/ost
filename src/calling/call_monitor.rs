//! Teams' "Don't need the floating window?" suggestion (Teams 26304:
//! accessibility-settings utils 540896, the call monitor's title bar in
//! calling-app, the floating UFD 211532).
//!
//! - Each click of the call monitor's (compact view's) own Minimize button
//!   counts, while `enableCallMonitorNotShownOnMinimize` is on (ECS: on),
//!   you're not sharing and the monitor is the lightweight or horizontal
//!   gallery view (OST's compact view always is).
//! - The count is the device's `clientPreferences` (category meeting)
//!   `callMonitorMinimizeClickCount`, kept across calls and restarts.
//!   Nothing resets it.
//! - Once it reaches the threshold (`callMonitorMinimizeSuggestionThreshold`,
//!   4), the suggestion shows (a floating UFD: warning, "Don't need the
//!   floating window?", [Hide window] and a Close X) and the count becomes
//!   threshold + 1, so it never shows again. After that, clicks no longer
//!   count.

/// Teams' default `callMonitorMinimizeSuggestionThreshold`.
pub const DEFAULT_THRESHOLD: u32 = 4;

/// The threshold as ECS sets it (4 by default).
pub fn threshold() -> u32 {
    crate::api::ecs::setting("calling", "callMonitorMinimizeSuggestionThreshold")
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(DEFAULT_THRESHOLD)
}

/// Whether the suggestion is on (`enableCallMonitorNotShownOnMinimize`,
/// on in Teams' ECS).
pub fn enabled() -> bool {
    crate::api::ecs::setting("calling", "enableCallMonitorNotShownOnMinimize")
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// Whether a Minimize click counts (Teams' title bar `oi`: the flag on,
/// not sharing, a lightweight or horizontal gallery monitor).
pub fn counts(enabled: bool, sharing: bool, lightweight: bool) -> bool {
    enabled && !sharing && lightweight
}

/// One counted Minimize click (Teams' `callMonitorMinimizeClickCountUpdate`):
/// the count to keep and whether the suggestion shows now; None once the
/// count has reached the threshold (nothing changes then).
pub fn after_click(count: u32, threshold: u32) -> Option<(u32, bool)> {
    if count >= threshold {
        return None;
    }
    let next = count + 1;
    Some((next, next == threshold))
}

/// The count once the suggestion has shown (Teams'
/// `callMonitorMinimizeSuggestionHandled`): past the threshold for good.
pub fn handled(threshold: u32) -> u32 {
    threshold + 1
}

/// A rectangle on the desktop (logical pixels).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Teams' ECS for minimizing the call window when you start sharing
/// (share tray `Ya`, Teams 26334).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShareMinimize {
    /// `enableHideAllWindowsForShare`: Teams hides its windows itself.
    pub hide_all_windows: bool,
    /// `enableCallMonitorAdvancedPositioning`: minimize only when the
    /// shared screen covers the meeting window.
    pub advanced_positioning: bool,
    /// `enableStageSmartMinimizeOnWindowShare`: the same check for a window.
    pub smart_on_window: bool,
    /// `screenSharingStageMinimizeTolerance` {window, screen} (percent).
    pub tolerance_window: f64,
    pub tolerance_screen: f64,
}

impl ShareMinimize {
    pub fn from_ecs() -> Self {
        let flag = |k: &str| {
            crate::api::ecs::setting("calling", k)
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        };
        let tol = crate::api::ecs::setting("calling", "screenSharingStageMinimizeTolerance");
        let pct = |k: &str| {
            tol.as_ref()
                .and_then(|t| t.get(k))
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
        };
        Self {
            hide_all_windows: flag("enableHideAllWindowsForShare"),
            advanced_positioning: flag("enableCallMonitorAdvancedPositioning"),
            smart_on_window: flag("enableStageSmartMinimizeOnWindowShare"),
            tolerance_window: pct("window"),
            tolerance_screen: pct("screen"),
        }
    }
}

/// Whether starting to share minimizes the call window (its compact view
/// shows), as Teams' share tray does after it starts the share from a call
/// (`Ya`, any call): sharing a window does unless the smart check is on;
/// otherwise, unless Teams hides all its windows itself, when advanced
/// positioning is off, or when what's shared covers the meeting window
/// (`shouldMinimizeMeetingStage` `jC`): the overlap, as a percent of the
/// shared window's area (a window) or of the meeting window's (a screen),
/// is above 0 and at least the tolerance. With no size known for either it
/// minimizes.
pub fn minimize_on_share(
    ecs: &ShareMinimize,
    window: bool,
    shared: Option<Rect>,
    stage: Option<Rect>,
) -> bool {
    if window && !ecs.smart_on_window {
        return true;
    }
    if ecs.hide_all_windows {
        return false;
    }
    if !ecs.advanced_positioning {
        return true;
    }
    let (Some(src), Some(stage)) = (shared, stage) else {
        return true;
    };
    if src.width <= 0.0 || stage.width <= 0.0 {
        return true;
    }
    let base = if window {
        src.width * src.height
    } else {
        stage.width * stage.height
    };
    if base == 0.0 {
        return true;
    }
    let ox = ((stage.x + stage.width).min(src.x + src.width) - stage.x.max(src.x)).max(0.0);
    let oy = ((stage.y + stage.height).min(src.y + src.height) - stage.y.max(src.y)).max(0.0);
    let pct = ox * oy / base * 100.0;
    let tolerance = if window {
        ecs.tolerance_window
    } else {
        ecs.tolerance_screen
    };
    pct != 0.0 && pct >= tolerance
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn sharing_minimizes_the_call_window_as_teams_share_tray_does() {
        let off = ShareMinimize {
            hide_all_windows: false,
            advanced_positioning: false,
            smart_on_window: false,
            tolerance_window: 0.0,
            tolerance_screen: 0.0,
        };
        let r = |x, y, w, h| {
            Some(Rect {
                x,
                y,
                width: w,
                height: h,
            })
        };
        // A window always; a screen too without advanced positioning.
        assert!(minimize_on_share(
            &off,
            true,
            r(0.0, 0.0, 10.0, 10.0),
            r(500.0, 0.0, 10.0, 10.0)
        ));
        assert!(minimize_on_share(
            &off,
            false,
            r(1920.0, 0.0, 1920.0, 1080.0),
            r(0.0, 0.0, 800.0, 600.0)
        ));
        // Teams hiding all its windows: no minimize for a screen.
        let hide = ShareMinimize {
            hide_all_windows: true,
            ..off
        };
        assert!(!minimize_on_share(&hide, false, None, None));
        // Advanced positioning: only when the shared screen covers it.
        let adv = ShareMinimize {
            advanced_positioning: true,
            ..off
        };
        assert!(!minimize_on_share(
            &adv,
            false,
            r(1920.0, 0.0, 1920.0, 1080.0),
            r(0.0, 0.0, 800.0, 600.0)
        ));
        assert!(minimize_on_share(
            &adv,
            false,
            r(0.0, 0.0, 1920.0, 1080.0),
            r(100.0, 100.0, 800.0, 600.0)
        ));
        // Unknown sizes: minimize.
        assert!(minimize_on_share(
            &adv,
            false,
            None,
            r(0.0, 0.0, 800.0, 600.0)
        ));
        // A tolerance: 10 % of the meeting window must be covered.
        let tol = ShareMinimize {
            tolerance_screen: 10.0,
            ..adv
        };
        assert!(!minimize_on_share(
            &tol,
            false,
            r(0.0, 0.0, 1920.0, 1080.0),
            r(1900.0, 0.0, 800.0, 600.0)
        ));
        // The smart check for a window: its own area is the base.
        let smart = ShareMinimize {
            smart_on_window: true,
            ..adv
        };
        assert!(!minimize_on_share(
            &smart,
            true,
            r(0.0, 0.0, 100.0, 100.0),
            r(500.0, 500.0, 100.0, 100.0)
        ));
        assert!(minimize_on_share(
            &smart,
            true,
            r(0.0, 0.0, 100.0, 100.0),
            r(50.0, 50.0, 100.0, 100.0)
        ));
    }

    #[test]
    fn the_fourth_counted_click_shows_it_once() {
        let t = DEFAULT_THRESHOLD;
        let mut count = 0;
        let mut shown = Vec::new();
        for _ in 0..3 {
            let (c, show) = after_click(count, t).unwrap();
            count = c;
            shown.push(show);
        }
        assert_eq!((count, shown), (3, vec![false, false, false]));
        assert_eq!(after_click(count, t), Some((4, true)));
        // Shown: marked handled, and never again.
        count = handled(t);
        assert_eq!(count, 5);
        assert_eq!(after_click(count, t), None);
    }

    #[test]
    fn a_count_left_at_the_threshold_stays() {
        assert_eq!(after_click(4, 4), None);
        assert_eq!(after_click(0, 1), Some((1, true)));
    }

    #[test]
    fn only_lightweight_clicks_without_sharing_count() {
        assert!(counts(true, false, true));
        assert!(!counts(false, false, true));
        assert!(!counts(true, true, true));
        assert!(!counts(true, false, false));
    }

    #[test]
    fn without_ecs_calling_settings_every_share_minimizes() {
        // (Tests load no ECS calling namespace: Teams' defaults, all off.)
        let ecs = ShareMinimize::from_ecs();
        assert_eq!(
            ecs,
            ShareMinimize {
                hide_all_windows: false,
                advanced_positioning: false,
                smart_on_window: false,
                tolerance_window: 0.0,
                tolerance_screen: 0.0,
            }
        );
        assert!(minimize_on_share(&ecs, true, None, None));
        assert!(minimize_on_share(&ecs, false, None, None));
    }
}
