//! Chat minimap rail + hover preview panel (ChatMinimap.tsx).
//!
//! Unlocked: hovering the rail opens the turn preview panel (number,
//! tool badge, user preview, assistant outline); leaving hides it
//! after ~250ms. Locked (persisted): hover never opens it. The lock
//! toggle sits at the rail bottom.

use cpui::Ui;

use crate::theme::{self, c};

pub const MINIMAP_MIN_WINDOW_WIDTH: f32 = 960.0;
pub const MINIMAP_PADDING_Y: f32 = 12.0;
pub const MINIMAP_GAP: f32 = 18.0;
pub const MINIMAP_DOT_COUNT: usize = 14;
pub const MINIMAP_DOT_SIZE: f32 = 6.0;
pub const MINIMAP_LOCK_SIZE: f32 = super::mobile_minimap::MOBILE_MINIMAP_ICON_SIZE;

pub fn minimap_visible(window_width: f32) -> bool {
    window_width >= MINIMAP_MIN_WINDOW_WIDTH
}

pub struct TurnPreview {
    pub user: String,
    pub assistant: String,
    pub tools: usize,
}

pub enum MinimapAction {
    Jump(usize),
    Earlier,
    Close,
}

fn clip(s: &str, n: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s
    }
}

pub fn minimap(
    ui: &mut Ui<'_>,
    turns: &[TurnPreview],
    turns_before: usize,
    locked: &mut bool,
    active: Option<usize>,
) -> Option<MinimapAction> {
    if !minimap_visible(ui.window_size().0) || (turns.is_empty() && turns_before == 0) {
        return None;
    }
    thread_local! {
        static HIDE_AT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
        static FRAME: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
        static SHOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    let frame = FRAME.with(|f| {
        let v = f.get() + 1;
        f.set(v);
        v
    });
    let mut action = None;
    let mut rail_hovered = false;
    let mut panel_hovered = false;
    let show = SHOW.with(|s| s.get()) && !*locked;
    // Absolute rail at the chat's right edge (ChatWindow #2088),
    // not a flex column: content keeps its width and pads for it.
    ui.stack().absolute().right(0).top(0).w(theme::MINIMAP_W).h_fill().children(|ui| {
        let (_, rail_resp) = ui
            .column()
            .w(theme::MINIMAP_W)
            .h_fill()
            .pt(12)
            .pb(6)
            .items_center()
            .bg(c(theme::PANEL()))
            .border_l(1, c(theme::BORDER()))
            .children_with_response(|ui| {
                // layoutNodes: usable = h - 12 - 48 (bottom padding
                // 36+12 for the lock); gap = min(50, usable/(n-1)).
                let height = ui.window_size().1 as i32 - 37;
                let usable = (height - super::chat_minimap::MINIMAP_PADDING as i32
                    - super::chat_minimap::MINIMAP_BOTTOM_PADDING as i32).max(0);
                let max_gap = super::chat_minimap::MAX_NODE_GAP as i32;
                let gap = if turns.len() > 1 {
                    (usable / (turns.len() as i32 - 1)).clamp(2, max_gap)
                } else {
                    max_gap
                };
                // Nearest node to pointer (ChatMinimap findNearestNode):
                // scale 1.25 on hover; press-drag scrubs (jump nearest).
                let nearest = ui.pointer().and_then(|(px, py)| {
                    let vw = ui.window_size().0;
                    if px < vw - theme::MINIMAP_W as f32 - 4.0 { return None; }
                    let rel = py - 37.0 - 12.0;
                    let idx = ((rel + gap as f32 / 2.0) / gap as f32).floor() as i32;
                    if idx >= 0 && (idx as usize) < turns.len() { Some(idx as usize) } else { None }
                });
                if turns_before > 0 {
                    // Dashed rail segment: earlier turns not loaded.
                    for _ in 0..3 {
                        ui.column().w(1).h(4).bg(c(theme::BORDER())).children(|_| {});
                        ui.column().w(1).h(3).children(|_| {});
                    }
                }
                for turn in 0..turns.len() {
                    let is_nearest = nearest == Some(turn);
                    let is_active = active == Some(turn);
                    let sz = if is_nearest { 10 } else { 8 };
                    // node_paint: idle rgba(128,128,128,.16)/.58, active
                    // rgba(128,128,128,.42)/.95 over panel #242424.
                    let (bg, border) = if is_active {
                        (0x4b4b4bu32, 0x7b7b7bu32)
                    } else {
                        (0x333333u32, 0x595959u32)
                    };
                    let (_, resp) = ui
                        .column()
                        .w(sz)
                        .h(sz)
                        .rounded(2)
                        .bg(c(bg))
                        .border(1, c(border))
                        .children_with_response(|_| {});
                    crate::ui::ptr(ui, &resp);
                    if resp.clicked() || (resp.pressed() && is_nearest) {
                        action = Some(MinimapAction::Jump(turn));
                    }
                    if turn + 1 < turns.len() {
                        ui.column()
                            .w(1)
                            .h((gap - 8).max(1))
                            .bg(c(theme::BORDER()))
                            .children(|_| {});
                    }
                }
                ui.spacer();
                let (_, lock_resp) = ui
                    .column()
                    .w(30)
                    .h(30)
                    .items_center()
                    .children_with_response(|ui| {
                        crate::icons::draw(
                            ui,
                            if *locked { crate::icons::WebIcon::Lock } else { crate::icons::WebIcon::Unlock },
                            MINIMAP_LOCK_SIZE as f32,
                            c(if *locked { theme::AMBER() } else { theme::DIM() }),
                        );
                    });
                crate::ui::ptr(ui, &lock_resp);
                if lock_resp.clicked() {
                    *locked = !*locked;
                    if *locked {
                        SHOW.with(|s| s.set(false));
                    }
                }
            });
        rail_hovered = rail_resp.hovered()
            || ui.pointer().is_some_and(|(px, py)| {
                let r = rail_resp.rect();
                px >= r.x && px <= r.x + r.w && py >= r.y && py <= r.y + r.h
            });
        if show {
            let win_h = ui.window_size().1 as i32;
            let rows = turns.len() + usize::from(turns_before > 0);
            let (_, panel_resp) = ui
                .column()
                .absolute()
                .left(-320)
                .top(0)
                .w(320)
                .h(win_h - 37)
                .bg(c(theme::BG()))
                .border_l(1, c(theme::BORDER()))
                .shadow(26, 0, cpui::Color::hex(0x000000).alpha(0.07))
                .children_with_response(|ui| {
                    let clicked = std::cell::RefCell::new(None);
                    ui.list(rows)
                        .w(320)
                        .estimated_row_height(76)
                        .h(win_h - 37)
                        .row_key(|row| row)
                        .show(|ui, row| {
                            if turns_before > 0 && row == 0 {
                                let (_, resp) = ui
                                    .row()
                                    .w(320)
                                    .h(30)
                                    .items_center()
                                    .children_with_response(|ui| {
                                        ui.spacer();
                                        ui.text(format!(
                                            "更早的 {turns_before} 轮还没加载，点击加载"
                                        ))
                                        .text_size(11)
                                        .text_color(c(theme::DIM()));
                                        ui.spacer();
                                    });
                                crate::ui::ptr(ui, &resp);
                                if resp.clicked() {
                                    *clicked.borrow_mut() = Some(MinimapAction::Earlier);
                                }
                                ui.separator();
                                return;
                            }
                            let idx = row - usize::from(turns_before > 0);
                            let Some(turn) = turns.get(idx) else { return };
                            // .turn grid 34px 1fr; .number mono 10px dim
                            // centered, .toolBadge pill; .user 14px/500
                            // lh18 padding 7px 10px 7px 40px clamp 4;
                            // .assistant border-top, A mono 10px/600 dim,
                            // .paragraph 14px muted lh18 padding 4/10/4/40.
                            let (_, resp) = ui
                                .row()
                                .w(320)
                                .items_start()
                                .children_with_response(|ui| {
                                    ui.column()
                                        .w(34)
                                        .h(32)
                                        .layout_priority(10.0)
                                        .items_center()
                                        .justify_center()
                                        .gap(1)
                                        .children(|ui| {
                                            ui.text(format!("{:02}", turns_before + idx + 1))
                                                .text_size(10)
                                                .mono()
                                                .truncate()
                                                .text_color(c(theme::DIM()));
                                            if turn.tools > 0 {
                                                ui.column()
                                                    .rounded(999)
                                                    .px(3)
                                                    .bg(c(theme::TOOL_BG()))
                                                    .items_center()
                                                    .children(|ui| {
                                                        ui.text(if turn.tools > 99 {
                                                            "99+".to_string()
                                                        } else {
                                                            format!("{}", turn.tools)
                                                        })
                                                        .text_size(9)
                                                        .mono()
                                                        .text_color(c(theme::MUTED()));
                                                    });
                                            }
                                        });
                                    ui.column().w_fill().children(|ui| {
                                        ui.column()
                                            .w_fill()
                                            .pt(7)
                                            .pb(7)
                                            .pl(6)
                                            .pr(10)
                                            .children(|ui| {
                                                ui.text(clip(&turn.user, 76))
                                                    .text_size(14)
                                                    .font_medium()
                                                    .line_height(18)
                                                    .text_color(c(theme::TEXT()));
                                            });
                                        if !turn.assistant.is_empty() {
                                            ui.separator();
                                            ui.stack().w_fill().children(|ui| {
                                                // .assistantJump absolute
                                                // left -29 (in the number
                                                // column), w24 h26.
                                                ui.column()
                                                    .absolute()
                                                    .left(-29)
                                                    .top(0)
                                                    .w(24)
                                                    .h(26)
                                                    .items_center()
                                                    .justify_center()
                                                    .children(|ui| {
                                                        ui.text("A")
                                                            .text_size(10)
                                                            .mono()
                                                            .font_semibold()
                                                            .text_color(c(theme::DIM()));
                                                    });
                                                ui.column().w_fill().children(|ui| {
                                                    // .heading/.paragraph:
                                                    // h1 14/600 py7, h2
                                                    // 12/500 py5 pl+10, h3
                                                    // 11/400 muted pl+20,
                                                    // p 14 muted py4 nowrap.
                                                    for (level, text) in outline_lines(&turn.assistant) {
                                                        let (size, pad_y, pad_l, color) = match level {
                                                            1 => (14, 7, 6, theme::TEXT()),
                                                            2 => (12, 5, 16, theme::TEXT()),
                                                            3 => (11, 4, 26, theme::MUTED()),
                                                            _ => (14, 4, 6, theme::MUTED()),
                                                        };
                                                        ui.column()
                                                            .w_fill()
                                                            .pt(pad_y)
                                                            .pb(pad_y)
                                                            .pl(pad_l)
                                                            .pr(10)
                                                            .children(|ui| {
                                                                let mut t = ui
                                                                    .text(clip(&text, 60))
                                                                    .text_size(size)
                                                                    .line_height(18)
                                                                    .truncate()
                                                                    .text_color(c(color));
                                                                if level == 1 {
                                                                    t = t.font_semibold();
                                                                }
                                                                let _ = t;
                                                            });
                                                    }
                                                });
                                            });
                                        }
                                    });
                                });
                            crate::ui::ptr(ui, &resp);
                            if resp.clicked() {
                                *clicked.borrow_mut() = Some(MinimapAction::Jump(idx));
                            }
                            ui.separator();
                        });
                    if let Some(a) = clicked.into_inner() {
                        action = Some(a);
                    }
                });
            panel_hovered = panel_resp.hovered()
                || ui.pointer().is_some_and(|(px, py)| {
                    let r = panel_resp.rect();
                    px >= r.x && px <= r.x + r.w && py >= r.y && py <= r.y + r.h
                });
        }
    });
    // Hover state: open on rail/panel hover, hide ~250ms after leaving.
    if !*locked && (rail_hovered || panel_hovered) {
        SHOW.with(|s| s.set(true));
        HIDE_AT.with(|h| h.set(frame + 15));
    } else if SHOW.with(|s| s.get()) && frame >= HIDE_AT.with(|h| h.get()) {
        SHOW.with(|s| s.set(false));
    }
    if SHOW.with(|s| s.get()) != show {
        ui.request_repaint();
    }
    action
}


/// AssistantOutline (ChatMinimap.tsx remarkPreviewOutline): top-level
/// h1-h3 headings only; with none, the first paragraph. Returns
/// (level, text); level 0 = paragraph.
fn outline_lines(markdown: &str) -> Vec<(u8, String)> {
    let mut headings = Vec::new();
    let mut para = String::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        let t = line.trim();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let level = if t.starts_with("### ") {
            3
        } else if t.starts_with("## ") {
            2
        } else if t.starts_with("# ") {
            1
        } else {
            0
        };
        if level > 0 {
            headings.push((level, strip_md(t[level as usize + 1..].trim())));
        } else if para.is_empty() && !t.is_empty() && !t.starts_with(['>', '-', '*', '|']) {
            para = strip_md(t);
        }
    }
    if !headings.is_empty() {
        headings
    } else if para.is_empty() {
        Vec::new()
    } else {
        vec![(0, para)]
    }
}

fn strip_md(s: &str) -> String {
    s.replace("**", "").replace('`', "").trim().to_string()
}

#[cfg(test)]
mod minimap_depth_tests {
    use super::*;

    #[test]
    fn placeholder_is_hidden_below_960px() {
        assert!(!minimap_visible(0.0));
        assert!(!minimap_visible(959.9));
        assert!(minimap_visible(960.0));
        assert!(minimap_visible(1920.0));
    }

    #[test]
    fn placeholder_geometry_is_fixed() {
        assert_eq!(MINIMAP_DOT_COUNT, 14);
        assert_eq!(MINIMAP_DOT_SIZE, 6.0);
        assert_eq!(MINIMAP_LOCK_SIZE, 16.0);
        assert_eq!(MINIMAP_PADDING_Y, 12.0);
        assert_eq!(MINIMAP_GAP, 18.0);
    }
}

/// MobileMinimap.tsx: full-screen panel (header 44, title 目录 14/600
/// pl16, close 44) over the chat; body is the shared turns list.
/// Returns Jump(turn) / Earlier like the desktop rail.
pub fn mobile_minimap_panel(
    ui: &mut Ui<'_>,
    turns: &[TurnPreview],
    turns_before: usize,
    active: Option<usize>,
) -> Option<MinimapAction> {
    let (vw, vh) = ui.window_size();
    let mut action = None;
    ui.column().absolute().left(0).top(0).w(vw as i32).h(vh as i32)
        .bg(c(theme::BG())).children(|ui| {
            ui.row().w_fill().h(44).pl(16).items_center()
                .bg(c(theme::PANEL())).border_b(1, c(theme::BORDER()))
                .children(|ui| {
                    ui.text("目录").text_size(14).font_bold().text_color(c(theme::TEXT()));
                    ui.spacer();
                    let (_, close) = ui.row().w(44).h(44).items_center().justify_center()
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::CloseX, super::image_preview::PREVIEW_CLOSE_ICON_SIZE, c(theme::MUTED()));
                        });
                    crate::ui::tooltip(ui, &close, "关闭目录");
                    if close.clicked() {
                        action = Some(MinimapAction::Close);
                    }
                });
            let rows = turns.len() + usize::from(turns_before > 0);
            let clicked = std::cell::RefCell::new(None);
            ui.list(rows).w(vw as i32).estimated_row_height(76).h((vh as i32 - 44).max(0))
                .row_key(|row| row)
                .show(|ui, row| {
                    if turns_before > 0 && row == 0 {
                        let (_, resp) = ui.row().w_fill().h(44).items_center().justify_center()
                            .children_with_response(|ui| {
                                ui.text(format!("更早的 {turns_before} 轮还没加载，点击加载"))
                                    .text_size(11).text_color(c(theme::DIM()));
                            });
                        if resp.clicked() {
                            *clicked.borrow_mut() = Some(MinimapAction::Earlier);
                        }
                        ui.separator();
                        return;
                    }
                    let idx = row - usize::from(turns_before > 0);
                    let Some(turn) = turns.get(idx) else { return };
                    let is_active = active == Some(idx);
                    let row = ui.row().w_fill().px(16).py(8).gap(10);
                    let row = if is_active { row.bg(c(theme::SELECTED())) }
                        else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                    let (_, resp) = row
                        .children_with_response(|ui| {
                            ui.text(format!("{}", turns_before + idx + 1))
                                .text_size(10).mono()
                                .text_color(c(if is_active { theme::ACCENT() } else { theme::DIM() }));
                            ui.column().w_fill().gap(2).children(|ui| {
                                ui.text(clip(&turn.user, 80)).text_size(14)
                                    .truncate().text_color(c(theme::TEXT()));
                                if !turn.assistant.is_empty() {
                                    ui.text(clip(&turn.assistant, 100)).text_size(13)
                                        .truncate().text_color(c(theme::MUTED()));
                                }
                            });
                        });
                    if resp.clicked() {
                        *clicked.borrow_mut() = Some(MinimapAction::Jump(idx));
                    }
                    ui.separator();
                });
            if action.is_none() {
                action = clicked.into_inner();
            }
        });
    action
}
