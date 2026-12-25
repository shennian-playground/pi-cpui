//! Design tokens from pi-web globals.css light theme, exact values
//! (:root/[data-theme=light] block, user runs light).

use cpui::Color;

pub fn c(hex: u32) -> Color {
    Color::hex(hex)
}

pub const BG: u32 = 0xffffff;
pub const PANEL: u32 = 0xf5f5f5;
pub const HOVER: u32 = 0xeeeeee;
pub const SELECTED: u32 = 0xe8e8e8;
pub const BORDER: u32 = 0xe0e0e0;
pub const TEXT: u32 = 0x1a1a1a;
pub const MUTED: u32 = 0x515c6b;
pub const DIM: u32 = 0x5e6673;
pub const ACCENT: u32 = 0x245bce;
pub const USER_BG: u32 = 0xf7f8fa;
pub const TOOL_BG: u32 = 0xf9fafb;
pub const TOOL_BORDER: u32 = 0xbbf7d0;
pub const SUCCESS: u32 = 0x166534;
pub const DANGER: u32 = 0xb71c1c;
pub const AMBER: u32 = 0x9a4a00;

/// pi-web: --top-bar-height 36px (desktop).
pub const TOP_BAR_H: i32 = 36;
/// pi-web SIDEBAR_DEFAULT_WIDTH 260 (screenshot wider = user-dragged).
pub const SIDEBAR_W: i32 = 260;
/// pi-web: --chat-content-max-width 820px.
pub const CONTENT_W: i32 = 820;
/// pi-web ChatMinimap column.
pub const MINIMAP_W: i32 = 36;
