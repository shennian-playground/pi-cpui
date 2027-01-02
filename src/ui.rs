//! The crate's own UI primitives: one home for the repeated shapes the
//! hand-written renderers used to copy per call site (banners, chips,
//! icon buttons, ghost buttons). Geometry and colours come from the
//! pi-web source each shape was first translated from; the primitive
//! owns them so a fix lands everywhere at once. See docs/UI-SYSTEM.md.

use cpui::Ui;

use crate::icons::{self, WebIcon};
use crate::theme::{self, c};

/// Semantic tone shared by banners and chips.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Warning,
    Error,
    Success,
    Info,
    Muted,
    Dim,
    Accent,
}

impl Tone {
    pub fn color(self) -> u32 {
        match self {
            Tone::Warning => theme::AMBER(),
            Tone::Error => theme::DANGER(),
            Tone::Success => theme::SUCCESS(),
            Tone::Info | Tone::Accent => theme::ACCENT(),
            Tone::Muted => theme::MUTED(),
            Tone::Dim => theme::DIM(),
        }
    }
    fn banner_bg(self) -> u32 {
        let dark = theme::is_dark();
        match self {
            Tone::Warning => if dark { 0x2a2410 } else { 0xfdf6e0 },
            Tone::Error => if dark { 0x2a1717 } else { 0xfdf0f0 },
            Tone::Success => if dark { 0x12241c } else { 0xe7f6ef },
            _ => theme::PANEL(),
        }
    }
    fn banner_border(self) -> u32 {
        match self {
            Tone::Error => 0x8a3a3a,
            Tone::Success => 0x2f7d5c,
            other => other.color(),
        }
    }
    fn icon(self) -> WebIcon {
        match self {
            Tone::Success => WebIcon::Check,
            _ => WebIcon::Warning,
        }
    }
}

/// ModelNoticeBanner shape (ChatInput.tsx:278): flex gap 8, padding
/// 7px 10px, radius 6, 11px/1.45, icon 13. `title` bold above body
/// lines; `dismiss` adds the × at the right. Returns true when the
/// dismiss × was clicked.
pub fn banner(ui: &mut Ui<'_>, width: i32, tone: Tone, title: Option<&str>,
    body: &[String], dismiss: bool) -> bool {
    let mut dismissed = false;
    ui.row().w(width).px(10).py(7).gap(8).items_start().rounded(6)
        .bg(c(tone.banner_bg())).border(1, c(tone.banner_border()))
        .children(|ui| {
            ui.row().mt(1).children(|ui| {
                icons::draw(ui, tone.icon(), crate::components::settings_ui::LIST_ACTION_ICON_SIZE as f32, c(tone.color()));
            });
            ui.column().w_fill().gap(2).children(|ui| {
                if let Some(title) = title {
                    ui.text(title).text_size(11).font_semibold()
                        .line_height(15.95).text_color(c(tone.color()));
                }
                for line in body {
                    ui.text(line).text_size(11).line_height(15.95)
                        .text_color(c(tone.color()));
                }
            });
            if dismiss {
                let (_, x) = ui.row().w(24).h(24).rounded(4).items_center()
                    .justify_center().hover(|s| s.bg(c(theme::HOVER())))
                    .children_with_response(|ui| {
                        ui.text("×").text_size(13).text_color(c(tone.color()));
                    });
                if x.clicked() { dismissed = true; }
            }
        });
    dismissed
}

/// BadgeRun chip shape (DebugPanel): h16 px4 radius 3, 10px bold mono,
/// outlined in the tone, or filled accent with dark text when `filled`.
pub fn chip(ui: &mut Ui<'_>, label: &str, tone: Tone, filled: bool) {
    if filled {
        ui.row().h(16).px(4).rounded(3).border(1, c(theme::ACCENT()))
            .bg(c(theme::ACCENT())).items_center().children(|ui| {
                ui.text(label).text_size(10).font_bold().mono()
                    .text_color(c(theme::BG()));
            });
    } else {
        ui.row().h(16).px(4).rounded(3).border(1, c(tone.color()))
            .items_center().children(|ui| {
                ui.text(label).text_size(10).font_bold().mono()
                    .text_color(c(tone.color()));
            });
    }
}

/// Square ghost icon button: hover bg, pointer cursor, centred icon,
/// optional tooltip. Returns true when clicked.
pub fn icon_button(ui: &mut Ui<'_>, icon: WebIcon, size: i32, radius: i32,
    icon_size: f32, color: u32, hover_bg: u32, tooltip: Option<&str>) -> bool {
    let (_, resp) = ui.row().w(size).h(size).rounded(radius).items_center()
        .justify_center().hover(|s| s.bg(c(hover_bg)))
        .children_with_response(|ui| {
            icons::draw(ui, icon, icon_size, c(color));
        });
    ptr(ui, &resp);
    if let Some(tip) = tooltip { ui.tooltip(&resp, tip); }
    resp.clicked()
}

pub fn scope_tag(ui: &mut Ui<'_>, label: &str, project: bool) {
    let (bg, fg) = if project {
        (0x2b2c3d, 0x5659c8)
    } else {
        (0x262626, theme::DIM())
    };
    ui.row().px(5).py(1).rounded(3).bg(c(bg)).children(|ui| {
        ui.text(label).text_size(10).text_color(c(fg));
    });
}

pub fn status_dot(ui: &mut Ui<'_>, active: bool) {
    ui.row().w(7).h(7).rounded(4)
        .bg(c(if active { theme::ACCENT() } else { theme::DIM() }))
        .children(|_| {});
}


/// Previous-frame hover key: CPUI hover Style has no text color, so
/// color-only hovers (web: tab/button/close MUTED->TEXT) read last
/// frame's hovered element. One frame lag, invisible in practice.
static HOVER_KEY: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub fn hover_is(key: &str) -> bool {
    HOVER_KEY.lock().map(|g| g.as_deref() == Some(key)).unwrap_or(false)
}
pub fn set_hover(key: &str, hovered: bool) {
    if let Ok(mut g) = HOVER_KEY.lock() {
        if hovered { *g = Some(key.to_string()); }
        else if g.as_deref() == Some(key) { *g = None; }
    }
}

/// Web cursor:pointer on every clickable (probe 2026-12-27: tabs,
/// sidebar items, switches, buttons, theme tiles, language rows...).
pub fn ptr(ui: &mut Ui<'_>, resp: &cpui::Response) {
    if resp.hovered() { ui.set_cursor(cpui::CursorIcon::Pointer); }
}
pub fn txt(ui: &mut Ui<'_>, resp: &cpui::Response) {
    if resp.hovered() { ui.set_cursor(cpui::CursorIcon::Text); }
}
/// Clickable switch; returns true when clicked this frame.
pub fn toggle_switch(ui: &mut Ui<'_>, on: bool) -> bool {
    let (_, resp) = ui.stack().w(32).h(18).children_with_response(|ui| {
        if on { checked_switch(ui); } else { unchecked_switch(ui); }
    });
    set_hover("switch", resp.hovered());
    ptr(ui, &resp); resp.clicked()
}

pub fn unchecked_switch(ui: &mut Ui<'_>) {
    ui.stack().w(32).h(18).children(|ui| {
        // Web .config-switch:hover border BORDER->MUTED (probe 2026-12-27).
        // No .hover() here: a hover-styled child swallows the parent
        // stack's click (headless test: switch stuck after first toggle).
        let border = if hover_is("switch") { theme::MUTED() } else { theme::BORDER() };
        ui.row().w(32).h(18).rounded(9)
            .border(1, c(border)).bg(c(theme::SELECTED())).children(|_| {});
        ui.row().absolute().left(3).top(3).w(12).h(12)
            .rounded(6).bg(c(theme::MUTED())).children(|_| {});
    });
}

pub fn checked_switch(ui: &mut Ui<'_>) {
    ui.stack().w(32).h(18).children(|ui| {
        ui.row().w(32).h(18).rounded(9)
            .border(1, c(theme::ACCENT())).bg(c(theme::ACCENT())).children(|_| {});
        ui.row().absolute().left(17).top(3).w(12).h(12)
            .rounded(6).bg(c(theme::BG())).children(|_| {});
    });
}


pub fn checkbox_row(ui: &mut Ui<'_>, label: &str, checked: bool) -> bool {
    let (_, resp) = ui.row().gap(6).min_h(18).items_center().children_with_response(|ui| {
        // Native input[type=checkbox] with accent-color: var(--accent):
        // checked fill is the theme accent (light blue #a4c2f4 in dark),
        // with a dark check mark; 13x13 box, label 12px/1.5.
        ui.row().w(13).h(13).rounded(2)
            .border(1, c(if checked { theme::ACCENT() } else { theme::BORDER() }))
            .bg(c(if checked { theme::ACCENT() } else { theme::BG() }))
            .items_center().justify_center()
            .children(|ui| {
                if checked {
                    crate::icons::draw(ui, crate::icons::WebIcon::Check, 9.0, c(theme::BG()));
                }
            });
        ui.text(label).text_size(12).line_height(18).text_color(c(theme::MUTED()));
    });
    ptr(ui, &resp); resp.clicked()
}

/// settings.css .config-button small/default (h28 px10 fs11 / h32 px14 fs12),
/// radius 5, 1px border. secondary / danger / primary variants.
pub fn config_button(ui: &mut Ui<'_>, label: &str, kind: u8, small: bool, min_w: i32) -> bool {
    let (h, px, fs) = if small { (28, 10, 11) } else { (32, 14, 12) };
    let (border, bg, fg) = match kind {
        1 => (0x642929u32, 0x271d1d, theme::DANGER()),
        2 => (theme::ACCENT(), theme::ACCENT(), 0x182234),
        _ => (theme::BORDER(), theme::PANEL(),
              if hover_is(label) { theme::TEXT() } else { theme::MUTED() }),
    };
    let row = ui
        .row()
        .h(h)
        .px(px)
        .rounded(5)
        .border(1, c(border))
        .bg(c(bg))
        .items_center()
        .justify_center()
        .hover(|s| if kind == 1 {
            // Web danger hover: bg alpha .06->.12, border .35->.5 over PANEL.
            s.bg(c(theme::DANGER_BG())).border(1, c(theme::DANGER_BG_HOVER()))
        } else {
            s.bg(c(if kind == 2 { 0x1d4ed8 } else { theme::HOVER() }))
        });
    let row = if min_w > 0 { row.min_w(min_w) } else { row };
    let (_, resp) = row.children_with_response(|ui| {
        if kind == 2 {
            ui.text(label).text_size(fs).font_semibold().text_color(c(fg));
        } else {
            ui.text(label).text_size(fs).text_color(c(fg));
        }
    });
    set_hover(label, resp.hovered());
    ptr(ui, &resp);
    resp.clicked()
}


/// Dropdown/context menu item (SidebarMenu shape): h28 px8 radius 6,
/// hover bg, 12px label; danger labels in DANGER, checked shows a
/// leading check in the icon gutter. Returns true when clicked.
pub fn menu_row(ui: &mut Ui<'_>, label: &str, danger: bool, checked: bool) -> bool {
    menu_row_icon(ui, None, label, danger, checked, false)
}

/// SidebarMenu item: h28 px8, icon gutter 14px (checked accent / danger
/// colors), gap 8, radius 5; disabled 0.45 opacity. `.sidebar-menu-item`.
pub fn menu_row_icon(
    ui: &mut Ui<'_>,
    icon: Option<WebIcon>,
    label: &str,
    danger: bool,
    checked: bool,
    disabled: bool,
) -> bool {
    menu_row_icon_ext(ui, icon, label, None, danger, checked, disabled, None, false)
}

/// SidebarMenu item with the right-hand shortcut hint (`.sidebar-menu-shortcut`,
/// 10.5px mono dim) and an optional disabled reason (`.sidebar-menu-note`,
/// 11px dim, shown in place of the shortcut).
pub fn menu_row_icon_ext(
    ui: &mut Ui<'_>,
    icon: Option<WebIcon>,
    label: &str,
    shortcut: Option<&str>,
    danger: bool,
    checked: bool,
    disabled: bool,
    disabled_reason: Option<&str>,
    highlight: bool,
) -> bool {
    menu_entry_row(
        ui,
        icon,
        label,
        shortcut,
        danger,
        if checked { Some(true) } else { None },
        disabled,
        disabled_reason,
        highlight,
        None,
    )
}

/// One `.sidebar-menu-item` row (components/SidebarMenu.tsx MenuItemButton):
/// h28 px8 gap8 radius5; 14px leading slot (a choice's check / empty slot, or
/// the item icon); 12px label; right-hand note (disabled reason, 11px dim) or
/// shortcut (10px mono dim). `checked`: `Some(true)` a checked choice (accent
/// check), `Some(false)` an unchecked choice (empty slot), `None` an action
/// (icon slot). `level`: an outline entry — indents by `level * 12px` in place
/// of the icon slot (`.sidebar-menu-item.is-leveled`). `highlight`: the
/// keyboard-active row takes the hover background.
#[allow(clippy::too_many_arguments)]
pub fn menu_entry_row(
    ui: &mut Ui<'_>,
    icon: Option<WebIcon>,
    label: &str,
    shortcut: Option<&str>,
    danger: bool,
    checked: Option<bool>,
    disabled: bool,
    disabled_reason: Option<&str>,
    highlight: bool,
    level: Option<u8>,
) -> bool {
    let text_color = c(if danger { theme::DANGER() } else { theme::TEXT() });
    let icon_color = c(if danger { theme::DANGER() } else { theme::MUTED() });
    let mut row = ui.row().w_fill().h(28).px(8).gap(8).items_center().rounded(5)
        .opacity(if disabled { 0.45 } else { 1.0 })
        .hover(|s| if disabled { s } else if danger { s.bg(cpui::Color::hex(theme::DANGER()).alpha(0.08)) } else { s.bg(c(theme::HOVER())) });
    if highlight && !disabled {
        row = row.bg(if danger { cpui::Color::hex(theme::DANGER()).alpha(0.08) } else { c(theme::HOVER()) });
    }
    if let Some(level) = level {
        // `.sidebar-menu-item.is-leveled`: padding-inline-start 8 + level*12.
        row = row.pl(8 + level as i32 * 12);
    }
    let (_, resp) = row
        .children_with_response(|ui| {
            if level.is_none() {
                match checked {
                    Some(true) => {
                        ui.row().w(14).h(14).items_center().justify_center().children(|ui| {
                            let color = c(if danger { theme::DANGER() } else { theme::ACCENT() });
                            icons::draw(ui, WebIcon::Check, 13.0, color);
                        });
                    }
                    Some(false) => {
                        ui.column().w(14).h(14).children(|_| {});
                    }
                    None => {
                        if let Some(icon) = icon {
                            ui.row().w(14).h(14).items_center().justify_center().children(|ui| {
                                icons::draw(ui, icon, 14.0, icon_color);
                            });
                        } else if disabled {
                            ui.column().w(14).h(14).children(|_| {});
                        }
                    }
                }
            }
            ui.text(label).text_size(12).truncate().text_color(text_color);
            ui.spacer();
            if let Some(reason) = disabled_reason {
                ui.text(reason).text_size(11).truncate().text_color(c(theme::DIM()));
            } else if let Some(shortcut) = shortcut {
                ui.text(shortcut).text_size(10).mono().text_color(c(theme::DIM()));
            }
        });
    ptr(ui, &resp);
    if disabled { false } else { resp.clicked() }
}

/// Menu container: p4 radius 8 border bg (the SidebarMenu surface in flow,
/// for callers that do not float it). Same `surface_style` as every popup.
pub fn menu_panel(ui: &mut Ui<'_>, body: impl FnOnce(&mut Ui<'_>)) {
    ui.column().style(surface_style(MenuShadow::Down))
        .w(crate::components::sidebar_menu::DEFAULT_MENU_WIDTH as i32)
        .p(4).children(body);
}

/// How a floating menu surface casts its shadow: the web's three popup
/// shadows differ only in direction and blur:
/// - `Down`   `0 6px 20px rgba(0,0,0,.10)`  (sidebar menus, project/worktree pickers)
/// - `Up`     `0 -6px 20px rgba(0,0,0,.12)` (composer palettes: slash, history)
/// - `UpSoft` `0 -4px 16px rgba(0,0,0,.10)` (thinking, tool, model menus)
/// - `DownSoft` `0 4px 16px rgba(0,0,0,.10)` (model menu above/below)
/// - `None`   no shadow (flat surfaces)
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuShadow {
    Down,
    Up,
    UpSoft,
    DownSoft,
    None,
}

impl MenuShadow {
    fn params(self) -> Option<(i32, i32, f32)> {
        match self {
            MenuShadow::Down => Some((20, 6, 0.10)),
            MenuShadow::Up => Some((20, -6, 0.12)),
            MenuShadow::UpSoft => Some((16, -4, 0.10)),
            MenuShadow::DownSoft => Some((16, 4, 0.10)),
            MenuShadow::None => None,
        }
    }
}

/// The one floating-surface shape for every popup menu in the app: radius 8,
/// 1px border, `--bg` fill, and the shadow chosen by `shadow`. A `Style`
/// builder: `ui.column().style(ui::surface_style(MenuShadow::Down)).w(208)`.
/// Layout (position, size, padding) stays the caller's; nothing else
/// restates border/radius/bg/shadow.
pub fn surface_style(shadow: MenuShadow) -> cpui::Style {
    let s = cpui::Style::column()
        .rounded(8)
        .border(1, c(theme::BORDER()))
        .bg(c(theme::BG()));
    match shadow.params() {
        Some((blur, y, alpha)) => s.shadow(blur, y, cpui::Color::hex(0x000000).alpha(alpha)),
        None => s,
    }
}

/// Floating SidebarMenu surface (`.sidebar-menu`): width, p4, radius 8,
/// 1px border, bg, web shadow `0 6px 20px rgba(0,0,0,.10)`. One surface for
/// every sidebar popup so widths/paddings/shadows cannot drift per menu.
pub fn sidebar_menu_surface(
    ui: &mut Ui<'_>,
    left: f32,
    top: f32,
    width: f32,
    body: impl FnOnce(&mut Ui<'_>),
) {
    ui.overlay(cpui::Place::At(left, top))
        .style(surface_style(MenuShadow::Down))
        .w(width as i32)
        .p(4)
        .children(body);
}

/// One separator of a SidebarMenu (`.sidebar-menu-separator`: h1 my4 mx2).
pub fn menu_separator(ui: &mut Ui<'_>) {
    ui.column().w_fill().h(1).mx(2).my(4).bg(c(theme::BORDER())).children(|_| {});
}

/// Render a `lib/sidebar_menus.rs` entry list inside a floating surface;
/// returns the clicked item id. Shared by every sidebar menu (archive menus,
/// project group menu, row menu, upload menu) so the rendering is one code
/// path.
pub fn sidebar_menu_entries(
    ui: &mut Ui<'_>,
    items: &[crate::lib::sidebar_menus::SidebarMenuEntry],
    active: Option<usize>,
) -> Option<String> {
    let mut action: Option<String> = None;
    for (index, entry) in items.iter().enumerate() {
        if entry.entry_type == "separator" {
            menu_separator(ui);
            continue;
        }
        let icon = entry.icon.and_then(crate::components::sidebar_menu::menu_icon_web);
        let highlighted = active
            .and_then(|a| items.get(a))
            .map(|a| a.id == entry.id)
            .unwrap_or(active == Some(index));
        if menu_entry_row(
            ui,
            icon,
            &entry.label,
            entry.shortcut,
            entry.danger,
            entry.checked,
            entry.disabled,
            entry.disabled_reason.as_deref(),
            highlighted,
            entry.level,
        ) {
            action = Some(entry.id.clone());
        }
    }
    action
}

/// The menu's filter field (`.sidebar-menu-filter`: sticky top, p4, bottom
/// border, input h28 px8 radius5 border) above an item list that has
/// `sidebar_menu_has_filter` choices. Returns the list to draw through
/// `sidebar_menu_entries` (filtered when a query is typed) and the query's
/// empty state. This is the same field/empty pair the web `SidebarMenuSurface`
/// draws before its list.
pub fn sidebar_menu_filter(
    ui: &mut Ui<'_>,
    items: &[crate::lib::sidebar_menus::SidebarMenuEntry],
    query: &mut String,
    placeholder: &str,
    empty_label: &str,
) -> Vec<crate::lib::sidebar_menus::SidebarMenuEntry> {
    use crate::lib::sidebar_menus::{entries_have_filter, filter_has_no_choices, filter_menu_entries};
    if !entries_have_filter(items, None) {
        return items.to_vec();
    }
    // `.sidebar-menu-filter`: full menu width (it negates the menu's 4px),
    // p4, bottom border, and a 28px input inside (px8, radius 5, border).
    ui.column().w_fill().pt(4).pb(4).border_b(1, c(theme::BORDER())).children(|ui| {
        ui.row().w_fill().h(28).px(8).items_center().rounded(5)
            .border(1, c(theme::BORDER())).bg(c(theme::BG()))
            .children(|ui| {
                ui.text_input(query).unframed().w_fill()
                    .placeholder(placeholder);
            });
    });
    let shown = filter_menu_entries(items, query);
    if filter_has_no_choices(items, query) {
        ui.row().w_fill().px(8).py(6).children(|ui| {
            ui.text(empty_label).text_size(12).text_color(c(theme::DIM()));
        });
    }
    shown
}

/// Height of a floating menu surface for `items` (p4 + 28 per item + 9 per
/// separator), used to place `sidebar_menu_surface` with `place_sidebar_menu`.
pub fn sidebar_menu_height(items: &[crate::lib::sidebar_menus::SidebarMenuEntry]) -> f32 {
    let mut h = 8.0f32;
    for entry in items {
        h += if entry.entry_type == "separator" { 9.0 } else { 28.0 };
    }
    h
}

/// Field/section text shapes (settings.css config-field/section).
pub fn field_label(ui: &mut Ui<'_>, label: &str) {
    ui.text(label).text_size(11).line_height(14.85).font_medium()
        .text_color(c(theme::MUTED()));
}

pub fn field_box(ui: &mut Ui<'_>, h: i32, mono: bool, text: &str) {
    let (_, resp) = ui.row().w_fill().h(h).px(10).items_center().rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
        .children_with_response(|ui| {
            if mono {
                ui.text(text).text_size(12).mono().truncate().text_color(c(theme::DIM()));
            } else {
                ui.text(text).text_size(12).truncate().text_color(c(theme::DIM()));
            }
        });
    txt(ui, &resp);
}

pub fn group_label(ui: &mut Ui<'_>, label: &str) {
    ui.row().w_fill().h(21).px(8).items_center().gap(6).children(|ui| {
        ui.text(label).text_size(10).font_semibold().text_color(c(theme::DIM()));
    });
}

pub fn section_title(ui: &mut Ui<'_>, title: &str) {
    ui.row().w_fill().h(19).mb(5).items_center().children(|ui| {
        ui.text(title).text_size(13).font_bold().line_height(19.5)
            .text_color(c(theme::TEXT()));
    });
}

pub fn section_desc(ui: &mut Ui<'_>, text: &str) {
    ui.column().w_fill().mb(12).children(|ui| {
        ui.text(text).text_size(11).line_height(16.5).text_color(c(theme::DIM()));
    });
}

/// Dropdown select action: the box toggled, or an option was picked.
pub enum SelectAction {
    None,
    Toggle,
    Pick(usize),
}

/// Dropdown select: closed box matches the web native <select>
/// inputStyle (AgentsConfig/ModelsConfig): h34, padding 0 9, border
/// 1, radius 5, bg --bg, text --text 12px. The option list is
/// self-drawn (web's is system-drawn): absolute, rows h30, chosen
/// SELECTED, hover HOVER, opening down or up. State with caller.
pub fn select(ui: &mut Ui<'_>, width: i32, options: &[&str], cur: usize,
    open: bool, up: bool) -> SelectAction {
    select_disabled(ui, width, options, cur, open, up, false)
}

/// Disabled state per web disabledInputStyle: bg --bg-panel, text
/// --text-dim, no pointer, no toggle.
pub fn select_disabled(ui: &mut Ui<'_>, width: i32, options: &[&str], cur: usize,
    open: bool, up: bool, disabled: bool) -> SelectAction {
    let mut action = SelectAction::None;
    ui.stack().w(width).h(34).children(|ui| {
        let (_, resp) = ui.row().w(width).h(34).px(9).rounded(5)
            .border(1, c(theme::BORDER()))
            .bg(c(if disabled { theme::PANEL() } else { theme::BG() }))
            .items_center().justify_between()
            .children_with_response(|ui| {
                ui.text(options[cur]).text_size(12).truncate()
                    .text_color(c(if disabled { theme::DIM() } else { theme::TEXT() }));
                icons::draw(ui, WebIcon::ChevronDown, 12.0, c(theme::DIM()));
            });
        if !disabled {
            ptr(ui, &resp);
            if resp.clicked() { action = SelectAction::Toggle; }
        }
        if open && !disabled {
            let menu_h = options.len() as i32 * 30 + 8;
            ui.column().style(surface_style(MenuShadow::Down))
                .absolute().left(0)
                .top(if up { -menu_h - 4 } else { 38 })
                .w(width).h(menu_h).p(4)
                .children(|ui| {
                    for (i, opt) in options.iter().enumerate() {
                        let row = ui.row().w(width - 8).h(30).px(8)
                            .items_center().rounded(5);
                        let row = if i == cur { row.bg(c(theme::SELECTED())) }
                            else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                        let (_, r) = row.children_with_response(|ui| {
                            ui.text(*opt).text_size(12).truncate()
                                .text_color(c(theme::TEXT()));
                        });
                        ptr(ui, &r);
                        if r.clicked() { action = SelectAction::Pick(i); }
                    }
                });
        }
    });
    action
}

/// Scrollable mono pre block (PairedResult / details JSON shape):
/// scroll max_h, inner column px10 py8 border radius 6 bg, 12px mono
/// lines, empty lines kept as a space so height holds.
pub fn pre_scroll(ui: &mut Ui<'_>, max_h: i32, text: &str, color: u32) {
    ui.scroll().w_fill().max_h(max_h).children(|ui| {
        ui.column().w_fill().px(10).py(8).border(1, c(theme::BORDER()))
            .rounded(6).bg(c(theme::BG())).children(|ui| {
                for line in text.lines() {
                    ui.text(if line.is_empty() { " ".to_string() } else { line.to_string() })
                        .mono().text_size(12).text_color(c(color));
                }
            });
    });
}

/// Hover tooltip (global overlay, white-on-black, mouse-anchored via
/// vendor popup). Single entry so call sites never style their own.
pub fn tooltip(ui: &mut Ui<'_>, resp: &cpui::Response, text: impl std::fmt::Display) {
    ui.tooltip(resp, text);
}

/// Single-line text field box (web inputStyle): h, px9, radius 5,
/// border, --bg, unframed input filling the box.
pub fn text_field(ui: &mut Ui<'_>, val: &mut String, h: i32, mono: bool) {
    ui.row().w_fill().h(h).px(10).items_center().rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::BG()))
        .children(|ui| {
            let inp = ui.text_input(val).unframed().w_fill().small();
            if mono { inp.mono(); }
        });
}

/// Multiline text area box: pl10 pt8 pr9 pb9, radius 5, border, --bg.
pub fn text_area(ui: &mut Ui<'_>, val: &mut String, h: i32) {
    ui.row().w_fill().h(h).pl(11).pt(9).pr(10).pb(10).rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::BG())).items_start()
        .children(|ui| { ui.text_input(val).unframed().w_fill().multiline(10).small(); });
}

/// Settings sidebar row: h30 px8 gap8 radius 5, selected SELECTED bg
/// bold, hover HOVER, optional status dot. Explicit width (w_fill
/// shrink-wraps inside the scroll column).
pub fn sidebar_item(ui: &mut Ui<'_>, inner_w: i32, label: &str, dot: Option<bool>, muted: bool, selected: bool) -> bool {
    // Explicit width: w_fill shrink-wraps inside the scroll column
    // (selected bg measured ~120px instead of 227 in headless test).
    let row = ui.row().w(inner_w).h(30).px(8).gap(8).items_center().rounded(5);
    let row = if selected { row.bg(c(theme::SELECTED())) } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
    let (_, resp) = row.children_with_response(|ui| {
        if let Some(active) = dot {
            status_dot(ui, active);
        }
        let col = if muted { theme::DIM() } else { theme::TEXT() };
        if selected {
            ui.text(label).text_size(12).font_bold().truncate().text_color(c(col));
        } else {
            ui.text(label).text_size(12).truncate().text_color(c(col));
        }
    });
    crate::geom::record_first("cfg_sidebar_item", resp.rect());
    ptr(ui, &resp); resp.clicked()
}

/// Icon button with explicit stroke width (draw_sw variant).
pub fn icon_button_sw(ui: &mut Ui<'_>, icon: WebIcon, size: i32, radius: i32,
    icon_size: f32, stroke: f32, color: u32, hover_bg: u32,
    tooltip: Option<&str>) -> bool {
    let (_, resp) = ui.row().w(size).h(size).rounded(radius).items_center()
        .justify_center().hover(|s| s.bg(c(hover_bg)))
        .children_with_response(|ui| {
            icons::draw_sw(ui, icon, icon_size, c(color), stroke);
        });
    ptr(ui, &resp);
    if let Some(tip) = tooltip { ui.tooltip(&resp, tip); }
    resp.clicked()
}

/// Chrome accent-color range slider: 8px track (1px #858585 outline,
/// #3b3b3b fill, accent filled part), 16px accent thumb, h16.
/// Returns the new 0..=1 value while pressed/clicked.
pub fn slider(ui: &mut Ui<'_>, width: i32, pct: f32) -> Option<f32> {
    let (_, resp) = ui.stack().w(width).h(16).children_with_response(|ui| {
        ui.row().absolute().left(0).top(4).w(width).h(8).rounded(4)
            .border(1, c(theme::DIM())).bg(c(theme::SELECTED())).children(|_| {});
        let left = ((width as f32 - 16.0) * pct).round().max(0.0) as i32;
        let fill_w = (left + 8).clamp(2, width);
        ui.row().absolute().left(0).top(5).w(fill_w).h(6)
            .bg(c(theme::ACCENT())).children(|_| {});
        ui.row().absolute().left(left).top(0).w(16).h(16).rounded(8)
            .bg(c(theme::ACCENT())).children(|_| {});
    });
    if resp.pressed() || resp.clicked() {
        if let Some((px, _)) = ui.pointer() {
            let r = resp.rect();
            return Some(((px - r.x as f32 - 8.0) / (width as f32 - 16.0)).clamp(0.0, 1.0));
        }
    }
    None
}

/// The delete question inside a floating SidebarMenu
/// (`SidebarMenuQuestion` in components/SidebarMenu.tsx): heading, notes,
/// Delete N / Cancel buttons. Returns true when the confirm was clicked
/// (with count > 0). The cancel press is reported through the return value
/// of a `(confirm, cancel)` pair: see `menu_question_buttons`.
pub fn menu_question(
    ui: &mut Ui<'_>,
    heading: &str,
    notes: &[String],
    count: usize,
    _sheet: bool,
) -> bool {
    let (confirm, _cancel) = menu_question_buttons(ui, heading, notes, count);
    confirm
}

/// The question's two answers, read after drawing: confirm clicked, cancel
/// clicked. Used by callers that need both (the menu swaps its body).
fn menu_question_buttons(
    ui: &mut Ui<'_>,
    heading: &str,
    notes: &[String],
    count: usize,
) -> (bool, bool) {
    let mut confirm = false;
    let mut cancel = false;
    ui.column().px(4).pt(2).pb(4).children(|ui| {
        ui.row().px(4).py(2).children(|ui| {
            ui.text(heading.to_string()).text_size(11).truncate().text_color(c(theme::DIM()));
        });
        for note in notes {
            ui.row().px(4).pt(2).children(|ui| {
                ui.text(note.clone()).text_size(12).line_height(16.8).text_color(c(theme::TEXT()));
            });
        }
        ui.row().w_fill().gap(6).mt(8).children(|ui| {
            let (_, del) = ui.row().h(26).w_fill().items_center().justify_center()
                .rounded(6).border(1, theme::c(theme::DANGER()))
                .bg(cpui::Color::hex(0xef4444))
                .opacity(if count == 0 { 0.65 } else { 1.0 })
                .children_with_response(|ui| {
                    let template = crate::lib::lib_i18n_messages_zh_cn::message("sidebar.deleteCount")
                        .unwrap_or("sidebar.deleteCount");
                    let label = crate::lib::lib_i18n_format::interpolate_message(
                        template, &[("count", &count.to_string())]);
                    ui.text(label).text_size(12).font_semibold().text_color(c(theme::ON_DANGER()));
                });
            ptr(ui, &del);
            if del.clicked() && count > 0 { confirm = true; }
            let (_, cancel_btn) = ui.row().h(26).w_fill().items_center().justify_center()
                .rounded(6).border(1, c(theme::BORDER()))
                .hover(|s| s.bg(c(theme::HOVER())))
                .children_with_response(|ui| {
                    let label = crate::lib::lib_i18n_messages_zh_cn::message("sidebar.cancel")
                        .unwrap_or("取消");
                    ui.text(label).text_size(12).text_color(c(theme::MUTED()));
                });
            ptr(ui, &cancel_btn);
            if cancel_btn.clicked() { cancel = true; }
        });
    });
    (confirm, cancel)
}

/// The question's answers as the callers see them: (confirm clicked, cancel
/// clicked). `menu_question_answers` draws the same body as `menu_question`
/// and reports both presses.
pub fn menu_question_answers(
    ui: &mut Ui<'_>,
    heading: &str,
    notes: &[String],
    count: usize,
) -> (bool, bool) {
    menu_question_buttons(ui, heading, notes, count)
}

/// Keyboard state for a floating SidebarMenu across frames: which enabled
/// item is active (highlighted) and which menu it belongs to. Cleared when
/// the menu changes (a new menu opens or the old one closes).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SidebarMenuKeys {
    pub menu_id: String,
    pub active: Option<usize>,
    /// The filter field's text (`.sidebar-menu-filter-input`): only when the
    /// menu has `sidebar_menu_has_filter` choices; letters go to the field
    /// instead of activating shortcut items.
    pub filter: String,
}

impl SidebarMenuKeys {
    /// Advance the active item for a new frame of `menu_id` with `items`:
    /// Up/Down/Home/End move among the enabled items, a typed letter
    /// activates the item whose shortcut matches, Enter activates the active
    /// one. Returns the shortcut/enter activation id, and stores the active
    /// item index for the renderer to highlight.
    pub fn update(
        &mut self,
        ui: &mut Ui<'_>,
        menu_id: &str,
        items: &[crate::lib::sidebar_menus::SidebarMenuEntry],
    ) -> Option<String> {
        if self.menu_id != menu_id {
            self.menu_id = menu_id.to_string();
            self.active = None;
            self.filter.clear();
        }
        let filtered = crate::lib::sidebar_menus::entries_have_filter(items, None);
        let shown: Vec<crate::lib::sidebar_menus::SidebarMenuEntry> = if filtered {
            crate::lib::sidebar_menus::filter_menu_entries(items, &self.filter)
        } else {
            items.to_vec()
        };
        let items: &[crate::lib::sidebar_menus::SidebarMenuEntry] = &shown;
        let enabled: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, e)| e.entry_type != "separator" && !e.disabled)
            .map(|(i, _)| i)
            .collect();
        if enabled.is_empty() {
            self.active = None;
            return None;
        }
        let pos = self
            .active
            .and_then(|a| enabled.iter().position(|&i| i == a));
        let mut next_pos = pos;
        // The menu is the top layer while open: it takes the navigation keys
        // before any focused field (the composer's text input would otherwise
        // eat Up/Down/Home/End as caret motion).
        if ui.take_key(cpui::Key::Down) {
            next_pos = Some(match pos {
                None => 0,
                Some(p) => (p + 1) % enabled.len(),
            });
        } else if ui.take_key(cpui::Key::Up) {
            next_pos = Some(match pos {
                None => enabled.len() - 1,
                Some(p) => (p + enabled.len() - 1) % enabled.len(),
            });
        } else if ui.take_key(cpui::Key::Home) {
            next_pos = Some(0);
        } else if ui.take_key(cpui::Key::End) {
            next_pos = Some(enabled.len() - 1);
        }
        if let Some(p) = next_pos {
            self.active = Some(enabled[p]);
        }
        // A typed letter: with a filter field it goes to the field (the
        // input widget owns it); otherwise it activates the item whose
        // shortcut matches (case insensitive).
        let typed = if filtered {
            None
        } else {
            ui.input().text.chars().find(|ch| !ch.is_whitespace())
        };
        if let Some(ch) = typed {
            if ch.is_ascii_alphabetic() {
                let wanted = ch.to_ascii_lowercase().to_string();
                if let Some(entry) = items.iter().find(|e| {
                    e.entry_type != "separator"
                        && !e.disabled
                        && e.shortcut.map(|s| s.to_ascii_lowercase()) == Some(wanted.clone())
                }) {
                    return Some(entry.id.clone());
                }
            }
        }
        if ui.take_key(cpui::Key::Enter) {
            if let Some(a) = self.active {
                return Some(items[a].id.clone());
            }
        }
        None
    }

    /// Whether the item at `index` is the active (keyboard-highlighted) one.
    pub fn is_active(&self, items: &[crate::lib::sidebar_menus::SidebarMenuEntry], index: usize) -> bool {
        self.active == Some(index)
    }
}
