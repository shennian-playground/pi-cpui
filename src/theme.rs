//! Design tokens from pi-web globals.css dark theme, exact values
//! (html.dark block).

use cpui::Color;

pub fn c(hex: u32) -> Color {
    Color::hex(hex)
}

pub const BG: u32 = 0x1a1a1a;
pub const PANEL: u32 = 0x242424;
pub const HOVER: u32 = 0x2e2e2e;
pub const SELECTED: u32 = 0x383838;
pub const BORDER: u32 = 0x454545;
pub const TEXT: u32 = 0xe8e8e8;
pub const MUTED: u32 = 0xb7b7b7;
pub const DIM: u32 = 0xa4a4a4;
pub const ACCENT: u32 = 0xa4c2f4;
pub const USER_BG: u32 = 0x292929;
pub const TOOL_BG: u32 = 0x222222;
pub const TOOL_BORDER: u32 = 0x23402e;
pub const SUCCESS: u32 = 0x4ade80;
pub const DANGER: u32 = 0xff8a8a;
pub const AMBER: u32 = 0xfbbf24;

/// pi-web: --top-bar-height 36px (desktop).
pub const TOP_BAR_H: i32 = 36;
/// pi-web SIDEBAR_DEFAULT_WIDTH 260 (screenshot wider = user-dragged).
pub const SIDEBAR_W: i32 = 260;
/// pi-web: --chat-content-max-width 820px.
pub const CONTENT_W: i32 = 820;
/// pi-web ChatMinimap column.
pub const MINIMAP_W: i32 = 36;
