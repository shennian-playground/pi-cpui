//! Design tokens from pi-web globals.css, both themes exact values.
//! Light: :root/[data-theme=light]; Dark: html.dark/[data-theme=dark].
//! Switchable at runtime (PI_CPUI_THEME=light|dark, default dark).

use std::sync::atomic::{AtomicBool, Ordering};

use cpui::Color;

pub fn c(hex: u32) -> Color {
    Color::hex(hex)
}

static DARK: AtomicBool = AtomicBool::new(true);

pub fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}
pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}
pub fn toggle() {
    DARK.store(!is_dark(), Ordering::Relaxed);
}


/// System dark preference: GNOME color-scheme, KDE kdeglobals, GTK_THEME.
/// Default dark when undetectable (matches prior behaviour).
pub fn system_dark() -> bool {
    if let Ok(out) = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
    {
        let s = String::from_utf8_lossy(&out.stdout);
        if s.contains("prefer-dark") { return true; }
        if s.contains("prefer-light") { return false; }
    }
    if let Ok(home) = std::env::var("HOME") {
        if let Ok(text) = std::fs::read_to_string(format!("{home}/.config/kdeglobals")) {
            let lower = text.to_lowercase();
            if lower.contains("dark") { return true; }
        }
    }
    if let Ok(t) = std::env::var("GTK_THEME") {
        return t.to_lowercase().contains("dark");
    }
    true
}

macro_rules! token {
    ($name:ident, $light:expr, $dark:expr) => {
        #[allow(non_snake_case)]
        pub fn $name() -> u32 {
            if is_dark() { $dark } else { $light }
        }
    };
}

token!(BG, 0xffffff, 0x1a1a1a);
token!(PANEL, 0xf5f5f5, 0x242424);
token!(HOVER, 0xeeeeee, 0x2e2e2e);
token!(SELECTED, 0xe8e8e8, 0x383838);
token!(BORDER, 0xe0e0e0, 0x454545);
token!(TEXT, 0x1a1a1a, 0xe8e8e8);
token!(MUTED, 0x515c6b, 0xb7b7b7);
token!(DIM, 0x5e6673, 0xa4a4a4);
token!(ACCENT, 0x245bce, 0xa4c2f4);
token!(USER_BG, 0xf7f8fa, 0x292929);
token!(TOOL_BG, 0xf9fafb, 0x222222);
token!(TOOL_BORDER, 0xbbf7d0, 0x2e4a38);
token!(SUCCESS, 0x166534, 0x4ade80);
token!(DANGER, 0xb71c1c, 0xff8a8a);
token!(AMBER, 0x9a4a00, 0xfbbf24);

/// pi-web: --top-bar-height 36px (desktop).
pub const TOP_BAR_H: i32 = 36;
/// pi-web SIDEBAR_DEFAULT_WIDTH 260.
pub const SIDEBAR_W: i32 = 260;
/// pi-web: --chat-content-max-width 820px.
pub const CONTENT_W: i32 = 820;
/// pi-web ChatMinimap column.
pub const MINIMAP_W: i32 = 36;
