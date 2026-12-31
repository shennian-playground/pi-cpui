//! Design tokens from pi-web globals.css, both themes exact values.
//! Light: :root/[data-theme=light]; Dark: html.dark/[data-theme=dark].
//! Switchable at runtime (PI_CPUI_THEME=light|dark, default dark).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use cpui::Color;

pub fn c(hex: u32) -> Color {
    Color::hex(hex)
}

static DARK: AtomicBool = AtomicBool::new(true);

pub fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
    THEME.store(if dark { 5 } else { 0 }, Ordering::Relaxed);
}

static THEME: AtomicUsize = AtomicUsize::new(5);

/// Named themes from globals.css data-theme blocks, in settings order:
/// light mist lilac sand rose / dark pine dusk ember slate /
/// contrast-light contrast-dark zenburn. Columns: bg panel hover selected
/// border text muted dim accent user-bg tool-bg.
static PALETTES: [[u32; 11]; 13] = [
    [0xffffff, 0xf5f5f5, 0xeeeeee, 0xe8e8e8, 0xe0e0e0, 0x1a1a1a, 0x515c6b, 0x5e6673, 0x245bce, 0xf7f8fa, 0xf9fafb], // light
    [0xf4f8f7, 0xe9f0ee, 0xe0eae7, 0xd7e4df, 0xafc4ba, 0x202e2b, 0x455f56, 0x52685f, 0x1e6559, 0xe0efeb, 0xecf3f0], // mist
    [0xf8f6fc, 0xefebf6, 0xe8e2f2, 0xe0d8ed, 0xc4b8d8, 0x2b2635, 0x574d68, 0x625873, 0x6a43a8, 0xece4f7, 0xf3eff9], // lilac
    [0xfaf6ee, 0xf1ebdf, 0xebe3d4, 0xe4dac8, 0xcdbfa6, 0x2e2a22, 0x5c5243, 0x665b4b, 0x7a4f10, 0xf2e8d5, 0xf5efe4], // sand
    [0xfcf7f8, 0xf3edef, 0xeee3e7, 0xe8dce1, 0xcdb5bf, 0x34282e, 0x65505a, 0x705b65, 0x914360, 0xf3e4eb, 0xf7eef2], // rose
    [0x1a1a1a, 0x242424, 0x2e2e2e, 0x383838, 0x454545, 0xe8e8e8, 0xb7b7b7, 0xa4a4a4, 0xa4c2f4, 0x292929, 0x222222], // dark
    [0x19201f, 0x212b28, 0x2b3632, 0x35433c, 0x4a5f52, 0xe6ede8, 0xc3d0c6, 0xafc2b5, 0xacccb7, 0x25382f, 0x222d29], // pine
    [0x1e1a24, 0x26212e, 0x302a39, 0x3a3345, 0x54496a, 0xebe6f0, 0xc9c0d4, 0xb5abc3, 0xcdb4f0, 0x2e2638, 0x241f2b], // dusk
    [0x1f1a16, 0x28211c, 0x322a23, 0x3d332b, 0x5a4a3d, 0xede4da, 0xcfc0b0, 0xbba996, 0xe8b27a, 0x33291f, 0x251f1a], // ember
    [0x161b26, 0x1d2331, 0x262d3d, 0x2f3749, 0x435069, 0xe3e8f2, 0xbcc5d6, 0xa7b1c5, 0x8ccfe0, 0x232c3f, 0x1b2130], // slate
    [0xffffff, 0xf3f3f3, 0xe6e6e6, 0xd9d9d9, 0x5c5c5c, 0x000000, 0x1f1f1f, 0x2e2e2e, 0x0034a0, 0xeaf0ff, 0xf7f7f7], // contrast-light
    [0x000000, 0x0f0f0f, 0x1f1f1f, 0x2e2e2e, 0xa3a3a3, 0xffffff, 0xebebeb, 0xd6d6d6, 0xffd60a, 0x1a1a1a, 0x0d0d0d], // contrast-dark
    [0x3f3f3f, 0x383838, 0x474747, 0x4f4f4f, 0x6f6f6f, 0xdcdccc, 0xcfcfbf, 0xc6c6b6, 0xf0dfaf, 0x4a4a42, 0x3a3a3a], // zenburn
];

pub fn set_theme(name: &str) {
    let idx = match name {
        "浅色" => 0, "雾青" => 1, "丁香" => 2, "暖沙" => 3, "蔷薇" => 4,
        "松夜" => 6, "暮紫" => 7, "余烬" => 8, "岩蓝" => 9,
        "高对比浅色" => 10, "高对比深色" => 11, "Zenburn" => 12,
        _ => 5,
    };
    THEME.store(idx, Ordering::Relaxed);
    DARK.store(matches!(idx, 5..=9 | 11 | 12), Ordering::Relaxed);
}

fn pal(col: usize) -> u32 {
    PALETTES[THEME.load(Ordering::Relaxed).min(12)][col]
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

#[allow(non_snake_case)] pub fn BG() -> u32 { pal(0) }
#[allow(non_snake_case)] pub fn PANEL() -> u32 { pal(1) }
#[allow(non_snake_case)] pub fn HOVER() -> u32 { pal(2) }
#[allow(non_snake_case)] pub fn SELECTED() -> u32 { pal(3) }
#[allow(non_snake_case)] pub fn BORDER() -> u32 { pal(4) }
#[allow(non_snake_case)] pub fn TEXT() -> u32 { pal(5) }
#[allow(non_snake_case)] pub fn MUTED() -> u32 { pal(6) }
#[allow(non_snake_case)] pub fn DIM() -> u32 { pal(7) }
#[allow(non_snake_case)] pub fn ACCENT() -> u32 { pal(8) }
#[allow(non_snake_case)] pub fn USER_BG() -> u32 { pal(9) }
#[allow(non_snake_case)] pub fn TOOL_BG() -> u32 { pal(10) }
token!(TOOL_BORDER, 0xbbf7d0, 0x2e4a38);
token!(SUCCESS, 0x166534, 0x4ade80);
token!(DANGER, 0xb71c1c, 0xff8a8a);
token!(AMBER, 0x9a4a00, 0xfbbf24);
token!(DANGER_BG, 0xfee2e2, 0x7f1d1d);
token!(DANGER_BG_HOVER, 0xfecaca, 0x8a3a3a);
token!(ON_DANGER, 0xffffff, 0xffffff);
token!(STATUS_OK, 0x16a34a, 0x22c55e);
token!(STATUS_ERR, 0xdc2626, 0xef4444);
token!(ON_ACCENT, 0xffffff, 0x182234);

/// pi-web: --top-bar-height 36px (desktop).
pub const TOP_BAR_H: i32 = 36;
/// pi-web SIDEBAR_DEFAULT_WIDTH 260.
pub const SIDEBAR_W: i32 = 260;
/// pi-web: --chat-content-max-width 820px.
pub const CONTENT_W: i32 = 820;
/// pi-web ChatMinimap column.
pub const MINIMAP_W: i32 = crate::components::chat_minimap::MINIMAP_WIDTH as i32;

static CHAT_FONT_OFFSET: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// --chat-font-size-offset: chat content size minus 14 (globals.css).
pub fn set_chat_font_offset(px: i32) {
    CHAT_FONT_OFFSET.store(px, std::sync::atomic::Ordering::Relaxed);
}

pub fn chat_font_offset() -> i32 {
    CHAT_FONT_OFFSET.load(std::sync::atomic::Ordering::Relaxed)
}


/// env(safe-area-inset-*) equivalent: phone notch / home indicator
/// insets. Desktop windows report none; PI_CPUI_SAFE_AREA="t,r,b,l"
/// overrides for device testing.
pub fn safe_insets() -> (i32, i32, i32, i32) {
    static CACHE: std::sync::OnceLock<(i32, i32, i32, i32)> = std::sync::OnceLock::new();
    *CACHE.get_or_init(|| {
        let raw = std::env::var("PI_CPUI_SAFE_AREA").unwrap_or_default();
        let mut it = raw.split(',').map(|v| v.trim().parse::<i32>().unwrap_or(0).max(0));
        (it.next().unwrap_or(0), it.next().unwrap_or(0),
         it.next().unwrap_or(0), it.next().unwrap_or(0))
    })
}

/// cpui's own native widgets (text inputs, selects, switches, tooltips) follow
/// the same palette as the pi-web tokens above: built fresh each frame and
/// applied with `ui.set_theme` so a theme switch (settings or system) recolours
/// both layers together.
pub fn cpui_theme() -> cpui::Theme {
    let mut t = if is_dark() { cpui::Theme::dark() } else { cpui::Theme::light() };
    t.background = c(BG());
    t.foreground = c(TEXT());
    t.surface = c(PANEL());
    t.muted = c(HOVER());
    // Web placeholders are currentColor at 50% (::placeholder default in
    // Chromium with color inherit), not --text-muted.
    t.muted_foreground = c(TEXT()).alpha(0.5);
    t.border = c(BORDER());
    t.border_strong = c(SELECTED());
    t.accent = c(ACCENT());
    t.accent_hover = c(ACCENT());
    t.accent_active = c(ACCENT());
    t.accent_foreground = c(BG());
    t.secondary = c(PANEL());
    t.secondary_foreground = c(TEXT());
    t.danger = c(DANGER());
    t.success = c(STATUS_OK());
    t.warning = c(AMBER());
    // Web tooltips are the browser's own: black plate, white text.
    t.tooltip = Color::hex(0x000000);
    t.tooltip_foreground = Color::hex(0xffffff);
    t.selection = c(ACCENT()).alpha(0.38);
    t.scrim = Color::hex(0x000000).alpha(0.38);
    t
}
