//! Design tokens from pi-web globals.css dark theme, darkened to match
//! the target screenshot (docs/目标界面.md).

use cpui::Color;

pub fn c(hex: u32) -> Color {
    Color::hex(hex)
}

pub const BG: u32 = 0x161616;
pub const PANEL: u32 = 0x1e1e1e;
pub const HOVER: u32 = 0x2a2a2a;
pub const SELECTED: u32 = 0x333333;
pub const BORDER: u32 = 0x333333;
pub const TEXT: u32 = 0xe8e8e8;
pub const MUTED: u32 = 0xb7b7b7;
pub const DIM: u32 = 0x8a8a8a;
pub const ACCENT: u32 = 0xa4c2f4;
pub const USER_BG: u32 = 0x292929;
pub const TOOL_BG: u32 = 0x16241b;
pub const TOOL_BORDER: u32 = 0x23402e;
pub const SUCCESS: u32 = 0x4ade80;
pub const DANGER: u32 = 0xff8a8a;
pub const AMBER: u32 = 0xeab308;

/// pi-web: --top-bar-height 36px (desktop).
pub const TOP_BAR_H: i32 = 36;
/// pi-web SIDEBAR_DEFAULT_WIDTH 260 (screenshot wider = user-dragged).
pub const SIDEBAR_W: i32 = 260;
/// pi-web: --chat-content-max-width 820px.
pub const CONTENT_W: i32 = 820;
/// pi-web ChatMinimap column.
pub const MINIMAP_W: i32 = 36;
