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
    let text_color = c(if danger { theme::DANGER() } else { theme::TEXT() });
    let icon_color = c(if danger { theme::DANGER() } else if checked { theme::ACCENT() } else { theme::MUTED() });
    let (_, resp) = ui.row().h(28).px(8).gap(8).items_center().rounded(5)
        .opacity(if disabled { 0.45 } else { 1.0 })
        .hover(|s| if disabled { s } else if danger { s.bg(cpui::Color::hex(theme::DANGER()).alpha(0.08)) } else { s.bg(c(theme::HOVER())) })
        .children_with_response(|ui| {
            if checked {
                ui.row().w(14).h(14).items_center().justify_center().children(|ui| {
                    icons::draw(ui, WebIcon::Check, 13.0, c(theme::ACCENT()));
                });
            } else if let Some(icon) = icon {
                ui.row().w(14).h(14).items_center().justify_center().children(|ui| {
                    icons::draw(ui, icon, 14.0, icon_color);
                });
            } else if disabled || icon.is_some() {
                ui.column().w(14).h(14).children(|_| {});
            }
            ui.text(label).text_size(12).truncate().text_color(text_color);
        });
    ptr(ui, &resp);
    if disabled { false } else { resp.clicked() }
}

/// Menu container: p4 radius 8 border bg (project/session menus).
pub fn menu_panel(ui: &mut Ui<'_>, body: impl FnOnce(&mut Ui<'_>)) {
    // DEFAULT_MENU_WIDTH (sidebar_menu translation).
    ui.column().w(crate::components::sidebar_menu::DEFAULT_MENU_WIDTH as i32)
        .p(4).rounded(8).border(1, c(theme::BORDER()))
        .bg(c(theme::BG())).children(body);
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
            ui.column().absolute().left(0)
                .top(if up { -menu_h - 4 } else { 38 })
                .w(width).h(menu_h).p(4).rounded(7)
                .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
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
