//! Mirrors pi-web lib/panel-layout.ts: breakpoints and elastic widths.

use cpui::Ui;

use crate::app::Shell;
use crate::theme;

/// Responsive breakpoints, pi-web style: full / compact / mobile.
/// Elastic: sidebar and content widths derive from the window width.
pub struct Layout {
    pub width: f32,
    pub mobile: bool,
    pub compact: bool,
    pub sidebar_w: i32,
    pub content_w: i32,
    pub minimap: bool,
}

pub fn layout(ui: &Ui<'_>, shell: &Shell) -> Layout {
    // pi-web lib/panel-layout.ts, verbatim constants:
    // MOBILE_MAX_WIDTH 640, SPLIT_PANEL_MIN_WIDTH 960,
    // SIDEBAR 260 default / 180 min / 480 max,
    // chat min width 320 compact / 420 desktop.
    let width = ui.window_size().0;
    let mobile = width <= 640.0;
    let compact = width < 960.0;
    let sidebar_w = if mobile {
        // Mobile sidebar is a sheet over the chat, capped at 480.
        if shell.sidebar_open_mobile { (width as i32 - 40).min(480).max(260) } else { 0 }
    } else if !shell.sidebar_open {
        0
    } else {
        let chat_min = if compact { 320 } else { 420 };
        theme::SIDEBAR_W.min(width as i32 - chat_min).clamp(180, 480)
    };
    let minimap = !compact;
    let avail = width as i32 - sidebar_w - if minimap { theme::MINIMAP_W } else { 0 } - 32;
    let content_w = theme::CONTENT_W.min(avail).max(280);
    Layout { width, mobile, compact, sidebar_w, content_w, minimap }
}

