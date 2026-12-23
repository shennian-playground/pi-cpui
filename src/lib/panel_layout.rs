//! Translated from pi-web lib/panel-layout.ts, function by function.
//! The `layout` adapter at the bottom is the only CPUI-specific part:
//! it feeds the translated functions with the window width.

use cpui::Ui;

use crate::app::Shell;
use crate::theme;

pub const MOBILE_MAX_WIDTH: f32 = 640.0;
pub const SPLIT_PANEL_MIN_WIDTH: f32 = 960.0;

pub const SIDEBAR_DEFAULT_WIDTH: f32 = 260.0;
pub const SIDEBAR_MIN_WIDTH: f32 = 180.0;
pub const SIDEBAR_MAX_WIDTH: f32 = 480.0;

pub const RIGHT_PANEL_FALLBACK_WIDTH: f32 = 560.0;
pub const RIGHT_PANEL_MIN_WIDTH: f32 = 300.0;
pub const RIGHT_PANEL_MAX_WIDTH: f32 = 1200.0;

const COMPACT_CHAT_MIN_WIDTH: f32 = 320.0;
const DESKTOP_CHAT_MIN_WIDTH: f32 = 420.0;

pub fn clamp_panel_width(width: f32, min_width: f32, max_width: f32) -> f32 {
    let finite_width = if width.is_finite() { width } else { min_width };
    let effective_max = min_width.max(max_width);
    min_width.max(effective_max.min(finite_width)).round()
}

pub fn get_default_right_panel_width(viewport_width: f32) -> f32 {
    clamp_panel_width(viewport_width * 0.42, 360.0, 640.0)
}

pub fn get_sidebar_max_width(
    viewport_width: f32,
    right_panel_open: bool,
    right_panel_width: f32,
) -> f32 {
    if viewport_width <= MOBILE_MAX_WIDTH {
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

pub fn get_right_panel_max_width(
    viewport_width: f32,
    sidebar_open: bool,
    sidebar_width: f32,
) -> f32 {
    if viewport_width < SPLIT_PANEL_MIN_WIDTH {
        return RIGHT_PANEL_MAX_WIDTH;
    }
    let visible_sidebar_width = if sidebar_open { sidebar_width } else { 0.0 };
    RIGHT_PANEL_MAX_WIDTH
        .min(viewport_width - DESKTOP_CHAT_MIN_WIDTH - visible_sidebar_width)
}

/// CPUI adapter: resolved layout for the current window width.
pub struct Layout {
    pub width: f32,
    pub mobile: bool,
    pub compact: bool,
    pub sidebar_w: i32,
    pub content_w: i32,
    pub minimap: bool,
}

pub fn layout(ui: &Ui<'_>, shell: &Shell) -> Layout {
    let width = ui.window_size().0;
    let mobile = width <= MOBILE_MAX_WIDTH;
    let compact = width < SPLIT_PANEL_MIN_WIDTH;
    let sidebar_w = if mobile {
        // Mobile sidebar is a sheet over the chat, capped at 480.
        if shell.sidebar_open_mobile {
            ((width as i32 - 40).min(SIDEBAR_MAX_WIDTH as i32)).max(SIDEBAR_DEFAULT_WIDTH as i32)
        } else {
            0
        }
    } else if !shell.sidebar_open {
        0
    } else {
        clamp_panel_width(
            SIDEBAR_DEFAULT_WIDTH,
            SIDEBAR_MIN_WIDTH,
            get_sidebar_max_width(width, false, 0.0),
        ) as i32
    };
    let minimap = !compact;
    let avail = width as i32 - sidebar_w - if minimap { theme::MINIMAP_W } else { 0 } - 32;
    let content_w = theme::CONTENT_W.min(avail).max(280);
    Layout {
        width,
        mobile,
        compact,
        sidebar_w,
        content_w,
        minimap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_matches_source() {
        assert_eq!(clamp_panel_width(100.0, 180.0, 480.0), 180.0);
        assert_eq!(clamp_panel_width(999.0, 180.0, 480.0), 480.0);
        assert_eq!(clamp_panel_width(f32::NAN, 180.0, 480.0), 180.0);
        assert_eq!(clamp_panel_width(260.4, 180.0, 480.0), 260.0);
    }

    #[test]
    fn default_right_panel_width() {
        assert_eq!(get_default_right_panel_width(1280.0), 538.0);
        assert_eq!(get_default_right_panel_width(800.0), 360.0);
        assert_eq!(get_default_right_panel_width(2000.0), 640.0);
    }

    #[test]
    fn sidebar_max_width() {
        assert_eq!(get_sidebar_max_width(640.0, false, 0.0), 480.0);
        assert_eq!(get_sidebar_max_width(800.0, false, 0.0), 480.0);
        assert_eq!(get_sidebar_max_width(1280.0, true, 560.0), 300.0);
    }
}
