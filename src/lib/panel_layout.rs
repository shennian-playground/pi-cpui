//! Translated from pi-web lib/panel-layout.ts, function by function: the eight
//! exported constants (`MOBILE_MAX_WIDTH = 640`, `SPLIT_PANEL_MIN_WIDTH = 960`,
//! `SIDEBAR_DEFAULT_WIDTH = 260`, `SIDEBAR_MIN_WIDTH = 180`,
//! `SIDEBAR_MAX_WIDTH = 480`, `RIGHT_PANEL_FALLBACK_WIDTH = 560`,
//! `RIGHT_PANEL_MIN_WIDTH = 300`, `RIGHT_PANEL_MAX_WIDTH = 1200`) and the two
//! private chat minimums (`COMPACT_CHAT_MIN_WIDTH = 320`,
//! `DESKTOP_CHAT_MIN_WIDTH = 420`), `clampPanelWidth` (a non-finite width
//! reads as `minWidth`; `effectiveMax = Math.max(minWidth, maxWidth)`; then
//! `Math.round` **after** the clamp), `getDefaultRightPanelWidth`
//! (`clampPanelWidth(viewportWidth * 0.42, 360, 640)`),
//! `getSidebarMaxWidth` (a mobile viewport returns `SIDEBAR_MAX_WIDTH`
//! outright; otherwise `compact = viewportWidth < 960`, the chat minimum is 320
//! compact / 420 desktop, the right panel counts only when `!compact &&
//! rightPanelOpen`, and the answer is `min(480, viewportWidth - chatWidth -
//! visibleRightPanelWidth)` — `Math.min` needs no lower clamp because the
//! result may legitimately go under the sidebar's minimum and the caller's
//! clamp handles it) and `getRightPanelMaxWidth` (below 960 the answer is
//! `RIGHT_PANEL_MAX_WIDTH`; otherwise `min(1200, viewportWidth -
//! DESKTOP_CHAT_MIN_WIDTH - visibleSidebarWidth)`).
//!
//! sizes are in components/ (other lines).

pub const MODULE: &str = "lib/panel-layout.ts";

pub const MOBILE_MAX_WIDTH: f64 = 640.0;
pub const SPLIT_PANEL_MIN_WIDTH: f64 = 960.0;
pub const SIDEBAR_DEFAULT_WIDTH: f64 = 260.0;
pub const SIDEBAR_MIN_WIDTH: f64 = 180.0;
pub const SIDEBAR_MAX_WIDTH: f64 = 480.0;
pub const RIGHT_PANEL_FALLBACK_WIDTH: f64 = 560.0;
pub const RIGHT_PANEL_MIN_WIDTH: f64 = 300.0;
pub const RIGHT_PANEL_MAX_WIDTH: f64 = 1200.0;
/// The two private chat minimums.
pub const COMPACT_CHAT_MIN_WIDTH: f64 = 320.0;
pub const DESKTOP_CHAT_MIN_WIDTH: f64 = 420.0;
/// The fallback right panel's bounds and share.
pub const RIGHT_PANEL_DEFAULT_MIN: f64 = 360.0;
pub const RIGHT_PANEL_DEFAULT_MAX: f64 = 640.0;
pub const RIGHT_PANEL_DEFAULT_SHARE: f64 = 0.42;

/// `clampPanelWidth(width, minWidth, maxWidth)`.
pub fn clamp_panel_width(width: f64, min_width: f64, max_width: f64) -> f64 {
    let finite_width = if width.is_finite() { width } else { min_width };
    let effective_max = min_width.max(max_width);
    finite_width.max(min_width).min(effective_max).round()
}

/// `getDefaultRightPanelWidth(viewportWidth)`.
pub fn get_default_right_panel_width(viewport_width: f64) -> f64 {
    clamp_panel_width(
        viewport_width * RIGHT_PANEL_DEFAULT_SHARE,
        RIGHT_PANEL_DEFAULT_MIN,
        RIGHT_PANEL_DEFAULT_MAX,
    )
}

/// `getSidebarMaxWidth({ viewportWidth, rightPanelOpen, rightPanelWidth })`.
pub fn get_sidebar_max_width(viewport_width: f64, right_panel_open: bool, right_panel_width: f64) -> f64 {
    if viewport_width < SPLIT_PANEL_MIN_WIDTH {
        return SIDEBAR_MAX_WIDTH;
    }
    let compact = viewport_width < SPLIT_PANEL_MIN_WIDTH;
    let chat_width = if compact {
        COMPACT_CHAT_MIN_WIDTH
    } else {
        DESKTOP_CHAT_MIN_WIDTH
    };
    let visible_right_panel_width = if !compact && right_panel_open {
        right_panel_width
    } else {
        0.0
    };
    SIDEBAR_MAX_WIDTH.min(viewport_width - chat_width - visible_right_panel_width)
}

/// `getRightPanelMaxWidth({ viewportWidth, sidebarOpen, sidebarWidth })`.
pub fn get_right_panel_max_width(viewport_width: f64, sidebar_open: bool, sidebar_width: f64) -> f64 {
    if viewport_width < SPLIT_PANEL_MIN_WIDTH {
        return RIGHT_PANEL_MAX_WIDTH;
    }
    let visible_sidebar_width = if sidebar_open { sidebar_width } else { 0.0 };
    RIGHT_PANEL_MAX_WIDTH.min(viewport_width - DESKTOP_CHAT_MIN_WIDTH - visible_sidebar_width)
}

use cpui::Ui;
use crate::app::Shell;
use crate::theme;

/// CPUI adapter: resolved layout for the current window width.
pub struct Layout {
    pub width: f32,
    pub mobile: bool,
    pub compact: bool,
    pub sidebar_w: i32,
    /// Desktop flex-sibling right panel width (0 when closed,
    /// expanded, or below 960 where it overlays).
    pub right_w: i32,
    pub content_w: i32,
    pub minimap: bool,
}

/// Desktop sidebar width at a viewport: the saved/dragged width
/// clamped 180..480 and by the web max, and never so wide the chat
/// is squeezed under 320 (the row would flex-shrink the sidebar
/// itself instead, squashing its rows at narrow windows).
pub fn sidebar_width_for(viewport_width: f64, saved: Option<f64>) -> i32 {
    let room = (viewport_width - 320.0).max(SIDEBAR_MIN_WIDTH);
    clamp_panel_width(
        saved.unwrap_or(SIDEBAR_DEFAULT_WIDTH),
        SIDEBAR_MIN_WIDTH,
        get_sidebar_max_width(viewport_width, false, 0.0).min(room),
    ) as i32
}

pub fn layout(ui: &Ui<'_>, shell: &Shell) -> Layout {
    let width = ui.window_size().0;
    let width_f64 = width as f64;
    let mobile = width_f64 <= MOBILE_MAX_WIDTH;
    let compact = width_f64 < SPLIT_PANEL_MIN_WIDTH;
    let sidebar_w = if mobile {
        if shell.sidebar_open_mobile {
            // globals.css max-width:640px drawer: 280px, max 85vw.
            280.min((width * 0.85) as i32)
        } else {
            0
        }
    } else if !shell.sidebar_open {
        0
    } else {
        sidebar_width_for(width_f64, shell.sidebar_width)
    };
    // ChatWindow: minimap room kept while it hides (desktop always),
    // composer 52px = 16 + 36 rail.
    let minimap = !mobile;
    // Web transcript/composer inner: minimap room 36 + scrollbar gutter 10
    // + side padding 32 (ChatWindow.tsx scrollbar-subtle [scrollbar-gutter:stable]).
    // Right panel (AppShell rightPanel) is a fixed-width flex sibling:
    // the chat column shrinks by its width when open.
    // Expanded (fixed inset 0) and compact/mobile (<960, fixed overlay)
    // panels float over the chat: they take no layout width.
    let right_w = if !shell.right_panel_open || shell.right_panel_expanded || width < 960.0 {
        0
    } else {
        let max_w = get_right_panel_max_width(width_f64, shell.sidebar_open, sidebar_w as f64);
        let want = shell.right_panel_width
            .unwrap_or_else(|| get_default_right_panel_width(width_f64));
        want.clamp(300.0, max_w.max(300.0)) as i32
    };
    let avail = width as i32 - if mobile { 0 } else { sidebar_w } - right_w
        - if minimap { theme::MINIMAP_W + 10 } else { 0 }
        - 32;
    // Settings 聊天内容宽度 slider (cfg chat-width pct, web range
    // 820..2000) drives the column; unset keeps the web 820 default.
    let want = shell.cfg.values.get("chat-width")
        .map(|pct| (820.0 + pct.clamp(0.0, 1.0) * 1180.0) as i32)
        .unwrap_or(theme::CONTENT_W);
    let content_w = want.min(avail).max(280);
    Layout { width, mobile, compact, sidebar_w, right_w, content_w, minimap }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(MOBILE_MAX_WIDTH, 640.0);
        assert_eq!(SPLIT_PANEL_MIN_WIDTH, 960.0);
        assert_eq!(SIDEBAR_DEFAULT_WIDTH, 260.0);
        assert_eq!(SIDEBAR_MIN_WIDTH, 180.0);
        assert_eq!(SIDEBAR_MAX_WIDTH, 480.0);
        assert_eq!(RIGHT_PANEL_FALLBACK_WIDTH, 560.0);
        assert_eq!(RIGHT_PANEL_MIN_WIDTH, 300.0);
        assert_eq!(RIGHT_PANEL_MAX_WIDTH, 1200.0);
        assert_eq!(COMPACT_CHAT_MIN_WIDTH, 320.0);
        assert_eq!(DESKTOP_CHAT_MIN_WIDTH, 420.0);
    }

    #[test]
    fn clamping_rounds_after_the_bounds() {
        assert_eq!(clamp_panel_width(300.6, 180.0, 480.0), 301.0);
        assert_eq!(clamp_panel_width(100.0, 180.0, 480.0), 180.0);
        assert_eq!(clamp_panel_width(900.0, 180.0, 480.0), 480.0);
        // A non-finite width reads as the minimum.
        assert_eq!(clamp_panel_width(f64::NAN, 180.0, 480.0), 180.0);
        // A max below the min is ignored, not swapped.
        assert_eq!(clamp_panel_width(300.0, 180.0, 100.0), 180.0);
        // A fractional min rounds up with the rest.
        assert_eq!(clamp_panel_width(10.0, 180.4, 400.0), 180.0);
    }

    #[test]
    fn sidebar_width_never_squeezes_the_chat() {
        // Dragged to the max, then the window narrows: the sidebar
        // yields so the chat keeps its 320 minimum.
        assert_eq!(sidebar_width_for(1280.0, Some(480.0)), 480);
        assert_eq!(sidebar_width_for(800.0, Some(480.0)), 480);
        assert_eq!(sidebar_width_for(700.0, Some(480.0)), 380);
        assert_eq!(sidebar_width_for(641.0, Some(480.0)), 321);
        assert_eq!(sidebar_width_for(500.0, Some(480.0)), 180);
        // Corrupt saved widths land inside the bounds.
        assert_eq!(sidebar_width_for(1280.0, Some(2000.0)), 480);
        assert_eq!(sidebar_width_for(1280.0, Some(-50.0)), 180);
        assert_eq!(sidebar_width_for(1280.0, Some(f64::NAN)), 180);
        assert_eq!(sidebar_width_for(1280.0, None), 260);
    }

    #[test]
    fn the_default_right_panel_follows_the_viewport() {
        assert_eq!(get_default_right_panel_width(800.0), 360.0);
        assert_eq!(get_default_right_panel_width(1200.0), 504.0);
        assert_eq!(get_default_right_panel_width(2000.0), 640.0);
    }

    #[test]
    fn the_sidebar_max_width_matches_source() {
        // A phone keeps the absolute maximum.
        assert_eq!(get_sidebar_max_width(390.0, true, 400.0), 480.0);
        // Compact (below 960): the chat minimum is 320 and the right panel is
        // not counted.
        assert_eq!(get_sidebar_max_width(800.0, true, 400.0), 480.0);
        assert_eq!(get_sidebar_max_width(700.0, true, 400.0), 480.0);
        // A desktop viewport with the right panel open subtracts both.
        assert_eq!(get_sidebar_max_width(1200.0, true, 400.0), 380.0);
        // With the right panel closed.
        assert_eq!(get_sidebar_max_width(1200.0, false, 400.0), 480.0);
        // A narrow desktop viewport can go below the sidebar's own minimum.
        assert_eq!(get_sidebar_max_width(961.0, true, 500.0), 41.0);
    }

    #[test]
    fn the_right_panel_max_width_matches_source() {
        // Below the split threshold: the absolute maximum.
        assert_eq!(get_right_panel_max_width(959.0, true, 260.0), 1200.0);
        assert_eq!(get_right_panel_max_width(960.0, true, 260.0), 280.0);
        // With the sidebar closed.
        assert_eq!(get_right_panel_max_width(1200.0, false, 260.0), 780.0);
        // A wide viewport reaches the cap.
        assert_eq!(get_right_panel_max_width(2400.0, true, 260.0), 1200.0);
    }
}
