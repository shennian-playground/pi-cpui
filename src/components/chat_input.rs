//! Translated from pi-web components/ChatInput.tsx.
//!
//! The composer: the draft, the tool preset, the thinking level, the model and
//! the run's controls, the slash and argument palettes, and the banners above
//! it. Below are the parts that are not DOM: the presets, the stray-click
//! guard, the stacking rule, the image-input check and the palette geometry.
//!
//! state, the paste and image handling, the draft store), `QueuedMessageRow`,
//! `ModelNoticeBanner`, `MissingCwdBanner` and the palette components, all of
//! which need a DOM. `composer` below is this crate's own drawing, not the
//! source's composer.
//! Numbers from source: composer radius 14, padding desktop
//! "10px 10px 10px 14px" / mobile "6px 6px 6px 12px", gap 8,
//! streaming border rgba(234,179,8,0.4), controlSize mobile 44 /
//! desktop 32, run labels hidden at container <= 480
//! (app/globals.css .chat-composer-row).

use cpui::Ui;

use crate::app::Shell;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::composer_menus::show_completion_menu;
use crate::lib::composer_slash_commands::{
    build_slash_command_layout, builtin_slash_commands, filter_slash_commands,
    submits_slash_command_on_enter, SlashCommandLayoutGroup, SlashCommandPaletteItem,
    SlashCommandSource,
};
use crate::lib::panel_layout::layout;
use crate::theme::{self, c};

/// Translated from ChatInput.tsx stacksComposerLayout: whether the
/// composer stacks its draft above its buttons. Quote mode
/// (`compact`) stacks; a phone stacks while streaming.
pub fn stacks_composer_layout(compact: bool, is_mobile: bool, is_streaming: bool) -> bool {
    compact || (is_mobile && is_streaming)
}

/// ModelSelector panel (pi-web ModelSelector.tsx): panel above the anchor,
/// gap 6, radius 8, border, bg; scope row (已限定|全部 + Tab) only while
/// enabledModels narrows the list; filter (scope or options > 8) padding
/// 6px 8px with a mono 11px autofocus input; rows grouped by provider
/// (header 6px 12px 4px, 10px/600 dim uppercase when >1 group),
/// SelectorRow padding 7px 12px, gap 8, 12px, active bg-selected +
/// accent check, label = model name (no provider prefix), star gutter
/// 36px: filled star on the saved default (settings.json
/// defaultProvider/defaultModel), outline star saves it (and selects).
/// Escape and outside mousedown close and clear the filter.

/// Lose focus = close: four transparent strips around a dropdown panel
/// (web outside mousedown; a full backdrop would swallow panel clicks).
fn menu_outside_clicked(ui: &mut Ui<'_>, left: i32, top: i32, w: i32, h: i32) -> bool {
    let mut outside = false;
    for (l, t, sw, sh) in [
        (-3000, -3000, 6000, 3000 + top),
        (-3000, top + h, 6000, 3000),
        (-3000, top, 3000 + left, h),
        (left + w, top, 3000, h),
    ] {
        let (_, strip) = ui.column().absolute().left(l).top(t).w(sw).h(sh)
            .children_with_response(|_| {});
        if strip.clicked() { outside = true; }
    }
    outside
}

fn model_panel(shell: &mut Shell, ui: &mut Ui<'_>, anchor_w: i32, mobile: bool) {
    use crate::components::model_selector::{
        filter_model_options, group_model_options, ModelSelectorOption,
    };
    if ui.key_pressed(cpui::Key::Escape) {
        shell.model_menu_open = false;
        shell.model_filter.clear();
        return;
    }
    // Settings: project .pi/settings.json wins over global, per key.
    let agent = crate::agent_dir();
    let read_settings = |path: &str| -> Option<serde_json::Value> {
        crate::file_cache::cached_read(path)
            .and_then(|text| serde_json::from_str(&text).ok())
    };
    let global = read_settings(&format!("{agent}/settings.json"));
    let project = read_settings(&format!("{}/.pi/settings.json", shell.files_cwd()));
    let setting = |key: &str| -> Option<serde_json::Value> {
        project.as_ref().and_then(|v| v.get(key)).cloned()
            .or_else(|| global.as_ref().and_then(|v| v.get(key)).cloned())
    };
    let default_ref = match (setting("defaultProvider"), setting("defaultModel")) {
        (Some(serde_json::Value::String(p)), Some(serde_json::Value::String(m))) => Some((p, m)),
        _ => None,
    };
    let patterns: Vec<String> = match setting("enabledModels") {
        Some(serde_json::Value::Array(items)) => items.iter()
            .filter_map(|i| i.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    };
    let all_options: Vec<ModelSelectorOption> = shell.models.iter()
        .map(|(p, id)| ModelSelectorOption::new(p, id, id)).collect();
    let glob_match = |pattern: &str, text: &str| -> bool {
        let pat = match pattern.rsplit_once(':') {
            Some((head, pin)) if !pin.is_empty() && pin.chars().all(|ch| ch.is_ascii_alphabetic()) => head,
            _ => pattern,
        };
        let opts = glob::MatchOptions { case_sensitive: true, require_literal_separator: true, require_literal_leading_dot: false };
        match glob::Pattern::new(pat) {
            Ok(p) => p.matches_with(text, opts),
            Err(_) => pat == text,
        }
    };
    let scoped: Vec<ModelSelectorOption> = if patterns.is_empty() {
        Vec::new()
    } else {
        all_options.iter().filter(|o| patterns.iter().any(|pat| {
            glob_match(pat, &format!("{}/{}", o.provider, o.model_id))
                || glob_match(pat, &o.model_id)
        })).cloned().collect()
    };
    let scope_active = !scoped.is_empty() && scoped.len() < all_options.len();
    if scope_active && ui.key_pressed(cpui::Key::Tab) {
        shell.model_show_all = !shell.model_show_all;
    }
    let options = if scope_active && !shell.model_show_all { &scoped } else { &all_options };
    let filtered = filter_model_options(options, &shell.model_filter);
    let groups = group_model_options(&filtered);
    let show_filter = scope_active || options.len() > 8;
    let longest = all_options.iter().map(|o| o.name.chars().count()).max().unwrap_or(0) as i32;
    let panel_w = if mobile { anchor_w } else { (longest * 7 + 88).clamp(anchor_w.max(260), 460) };
    let header_h = if groups.len() > 1 { 24 } else { 0 };
    let rows: i32 = groups.iter().map(|g| g.options.len() as i32).sum();
    let content_h = if rows == 0 { 37 } else { groups.len() as i32 * header_h + rows * 30 };
    let scope_h = if scope_active { 28 } else { 0 };
    let filter_h = if show_filter { 39 } else { 0 };
    let vh = ui.window_size().1 as i32;
    let panel_h = scope_h + filter_h + content_h.min((vh * 6 / 10 - scope_h - filter_h).max(120));
    let mut pick: Option<(String, String)> = None;
    let mut scope_pick: Option<bool> = None;
    let mut save_default: Option<(String, String)> = None;
    // Outside mousedown closes: four transparent strips around the panel
    // (a full backdrop would swallow clicks on the panel itself).
    let mut outside = false;
    for (l, t, w, h) in [
        (-3000, -3000, 6000, 3000 - panel_h - 6),
        (-3000, -6, 6000, 3000),
        (-3000, -panel_h - 6, 3000, panel_h),
        (panel_w, -panel_h - 6, 3000, panel_h),
    ] {
        let (_, strip) = ui.column().absolute().left(l).top(t).w(w).h(h)
            .children_with_response(|_| {});
        if strip.clicked() { outside = true; }
    }
    if outside {
        shell.model_menu_open = false;
        shell.model_filter.clear();
        return;
    }
    ui.column().style(crate::ui::surface_style(crate::ui::MenuShadow::UpSoft))
        .absolute().left(0).top(-panel_h - 6).w(panel_w).h(panel_h)
        .children(|ui| {
            if scope_active {
                let (_, scope_resp) = ui.row().w_fill().px(8).pt(6).gap(4).items_center()
                    .children_with_response(|ui| {
                    for (label, all) in [("已限定", false), ("全部", true)] {
                        let active = shell.model_show_all == all;
                        let btn = ui.row().h(22).px(7).items_center().rounded(4)
                            .bg(c(if active { theme::HOVER() } else { theme::BG() }));
                        let btn = if active { btn.border(1, c(theme::BORDER())) } else { btn };
                        let (_, resp) = btn.children_with_response(|ui| {
                            ui.text(label).text_size(11)
                                .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                        });
                        crate::ui::ptr(ui, &resp);
                        if resp.clicked() { scope_pick = Some(all); }
                    }
                    if !mobile {
                        ui.spacer();
                        ui.text("Tab").text_size(10).mono().text_color(c(theme::DIM()));
                    }
                    });
                if scope_resp.clicked() && scope_pick.is_none() {
                    // Nested scope buttons lose to the row; pointer x decides
                    // (已限定 ~54px + gap, then 全部).
                    let rect = scope_resp.rect();
                    if let Some((x, _)) = ui.pointer() {
                        if x < rect.x + 70.0 { scope_pick = Some(x >= rect.x + 62.0); }
                    }
                }
            }
            if show_filter {
                ui.row().w_fill().px(8).py(6).children(|ui| {
                    ui.row().w_fill().h(27).px(8).items_center().rounded(5)
                        .border(1, c(theme::BORDER())).bg(c(theme::BG()))
                        .children(|ui| {
                            ui.text_input(&mut shell.model_filter).unframed().w_fill()
                                .mono().autofocus().placeholder("筛选模型…");
                        });
                });
                ui.separator();
            }
            if rows == 0 {
                ui.row().px(12).py(8).children(|ui| {
                    ui.text(if shell.model_filter.trim().is_empty() {
                        "没有可用模型"
                    } else { "没有匹配的模型" })
                        .text_size(12).text_color(c(theme::DIM()));
                });
            } else {
                ui.scroll().w_fill().h_fill().children(|ui| {
                    for (gi, group) in groups.iter().enumerate() {
                        if groups.len() > 1 {
                            if gi > 0 { ui.separator(); }
                            ui.row().px(12).pt(6).pb(4).children(|ui| {
                                ui.text(group.provider_name.to_uppercase())
                                    .text_size(10).font_bold()
                                    .text_color(c(theme::DIM()));
                            });
                        }
                        for option in &group.options {
                            let active = option.name == shell.model_label
                                || format!("{}/{}", option.provider, option.model_id) == shell.model_label;
                            let is_default = default_ref.as_ref().is_some_and(|(p, m)| {
                                *p == option.provider && *m == option.model_id
                            });
                            // Star only inside the scope (web: PUT refuses others).
                            let can_star = !scope_active || shell.model_show_all == false
                                || scoped.iter().any(|o| o.provider == option.provider && o.model_id == option.model_id);
                            let row = ui.row().w_fill().h(30).pl(12).pr(6).gap(8).items_center();
                            let row = if active { row.bg(c(theme::SELECTED())) }
                                      else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                            let mut star_resp = None;
                            let (_, resp) = row.children_with_response(|ui| {
                                ui.row().w(10).justify_center().children(|ui| {
                                    if active {
crate::icons::draw(ui, crate::icons::WebIcon::Check, 10.0, c(theme::ACCENT()));
                                    }
                                });
                                {
                                    let label = ui.text(option.name.clone()).text_size(12)
                                        .truncate()
                                        .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                                    if active { label.font_bold(); }
                                }
                                ui.spacer();
                                if can_star {
                                    let star = ui.row().w(24).h(24).items_center().justify_center().rounded(6);
                                    let star = if is_default { star } else {
                                        star.hover(|s| s.bg(c(theme::HOVER())))
                                    };
                                    let show_star = is_default || shell.model_row_hover == option.model_id;
                                    let (_, sresp) = star.children_with_response(|ui| {
                                        if show_star {
crate::icons::draw(ui, if is_default { crate::icons::WebIcon::StarFilled } else { crate::icons::WebIcon::Star }, if is_default { super::selector_row::SELECTOR_STAR_FILLED_SIZE as f32 } else { super::selector_row::SELECTOR_STAR_OUTLINE_SIZE as f32 }, c(if is_default { theme::DIM() } else { theme::MUTED() }));
                                        }
                                    });
                                    star_resp = Some(sresp);
                                }
                            });
                            if let Some(sresp) = &star_resp {
                                crate::ui::ptr(ui, sresp);
                            }
                            crate::ui::ptr(ui, &resp);
                            if resp.hovered() && shell.model_row_hover != option.model_id {
                                shell.model_row_hover = option.model_id.clone();
                                ui.request_repaint();
                            }
                            let star_clicked = star_resp.as_ref().is_some_and(|r| r.clicked());
                            if resp.clicked() || star_clicked {
                                // Nested star response loses to the row; the
                                // 36px star gutter decides by pointer x.
                                let rect = resp.rect();
                                let in_gutter = star_clicked || (can_star && ui.pointer()
                                    .is_some_and(|(x, _)| x >= rect.x + rect.w - 36.0));
                                if in_gutter && !is_default {
                                    save_default = Some((option.provider.clone(), option.model_id.clone()));
                                } else if !in_gutter {
                                    pick = Some((option.provider.clone(), option.model_id.clone()));
                                }
                            }
                        }
                    }
                });
            }
        });
    if scope_active {
        // Scope hit areas as absolute overlays (nested row buttons inside
        // the panel column do not receive clicks).
        for (l, w, all) in [(8, 54, false), (66, 36, true)] {
            let (_, hit) = ui.column().absolute().left(l).top(-panel_h - 6).w(w).h(28)
                .bg(cpui::Color::hex(0x000000).alpha(0.01))
                .children_with_response(|_| {});
            if hit.clicked() { scope_pick = Some(all); }
        }
    }
    if let Some(all) = scope_pick { shell.model_show_all = all; }
    if let Some((provider, id)) = save_default {
        // shadowingProjectKeys: project .pi/settings.json wins over
        // global; web refuses with 409 naming the file.
        let proj_path = format!("{}/.pi/settings.json", shell.files_cwd());
        let shadowed: Vec<&str> = std::fs::read_to_string(&proj_path).ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .map(|v| ["defaultProvider", "defaultModel"].into_iter().filter(|k| v.get(k).is_some()).collect())
            .unwrap_or_default();
        if !shadowed.is_empty() {
            shell.file_notice = format!("{proj_path} 已为本项目设置 {}，全局默认不会在此生效。", shadowed.join(", "));
            shell.model_menu_open = false;
            shell.model_filter.clear();
            shell.set_model(&provider, &id);
        } else {
        // writeDefaultPreferences: global settings.json defaultProvider/defaultModel.
        let path = format!("{agent}/settings.json");
        let mut root = std::fs::read_to_string(&path).ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .unwrap_or_else(|| serde_json::json!({}));
        if let Some(obj) = root.as_object_mut() {
            obj.insert("defaultProvider".into(), provider.clone().into());
            obj.insert("defaultModel".into(), id.clone().into());
            if let Ok(text) = serde_json::to_string_pretty(&root) {
                let _ = std::fs::write(&path, format!("{text}\n"));
            }
        }
        shell.model_menu_open = false;
        shell.model_filter.clear();
        shell.set_model(&provider, &id);
        }
    } else if let Some((provider, id)) = pick {
        shell.model_menu_open = false;
        shell.model_filter.clear();
        shell.set_model(&provider, &id);
    }
}

fn slash_desc(command: &SlashCommandPaletteItem) -> String {
    let tr = |key: &str| -> String {
        crate::lib::lib_i18n_messages_zh_cn::message(key)
            .unwrap_or(key).to_string()
    };
    crate::lib::composer_slash_commands::get_slash_description(command, &tr)
}

fn slash_grid_cols(box_w: i32) -> usize {
    let avail = (box_w - 22).max(1);
    (((avail + 8) / (220 + 8)).max(1)) as usize
}

fn slash_card_w(box_w: i32, cols: usize) -> i32 {
    let avail = (box_w - 22).max(1);
    ((avail - (cols as i32 - 1) * 8) / cols as i32).max(40)
}

fn slash_desc_lines(text: &str, inner_w: i32) -> i32 {
    if text.is_empty() { return 0; }
    let limit = inner_w.max(1) as f32;
    let mut width = 0.0f32;
    let mut lines = 1;
    for ch in text.chars() {
        let cw = if ch.is_ascii() { 6.1 } else { 11.0 };
        if width > 0.0 && width + cw > limit {
            lines += 1;
            width = cw;
        } else {
            width += cw;
        }
    }
    lines
}

fn slash_card_h(command: &SlashCommandPaletteItem, card_w: i32) -> i32 {
    let lines = slash_desc_lines(&slash_desc(command), card_w - 22).min(2);
    let h = 18.0 + 19.5 + if lines > 0 { 4.0 + lines as f32 * 14.85 } else { 0.0 };
    h.max(58.0).ceil() as i32
}

/// The composer's slash palette (ChatInput.tsx slashMenuOpen): absolutely
/// above the composer box, width of the box, radius 8, border, bg, shadow
/// `0 -6px 20px rgba(0,0,0,0.12)`, maxHeight `min(72.8vh, 598px)`.
/// Header `padding: 8px 10px` with count label left and mono Tab / Enter
/// right; body padding 10, sections per source with sticky-style uppercase
/// 10px group label, `repeat(auto-fit, minmax(220px, 1fr))` grid gap 8, cards
/// min-height 58, padding 8px 10px, radius 7, gap 4, mono 13px `/name` and
/// 11px/1.35 clamped-2 description.
fn draw_slash_palette(
    shell: &mut Shell,
    ui: &mut Ui<'_>,
    box_w: i32,
    composer_h: i32,
    query: &str,
    groups: &[SlashCommandLayoutGroup],
    commands: &[SlashCommandPaletteItem],
    loading: bool,
    displayed: &[SlashCommandPaletteItem],
) {
    let header_h = 34;
    let vh = ui.window_size().1 as f64;
    let max_h = ((vh * 0.728).floor() as i32).min(598).max(80);
    let cols = slash_grid_cols(box_w);
    let card_w = slash_card_w(box_w, cols);
    let grid_w = (box_w - 22).max(1);
    let mut body_total = 20i32; // padding 10 top/bottom
    if groups.is_empty() {
        if !loading {
            body_total += 24;
        }
    } else {
        for group in groups {
            let rows: Vec<&[crate::lib::composer_slash_commands::SlashCommandLayoutItem]> =
                group.items.chunks(cols).collect();
            let mut rows_h = 0;
            for (ri, row) in rows.iter().enumerate() {
                let row_h = row.iter()
                    .map(|item| slash_card_h(&item.command, card_w))
                    .max().unwrap_or(58);
                rows_h += row_h + if ri > 0 { 8 } else { 0 };
            }
            // group header 4+15+6 = 25, section marginBottom 12
            body_total += 25 + rows_h + 12;
        }
    }
    let shell_h = (header_h + body_total).min(max_h);
    let body_h = (shell_h - header_h - 2).max(0);
    let (_, shell_resp) = ui.column()
        .style(crate::ui::surface_style(crate::ui::MenuShadow::Up))
        .absolute().left(0).bottom(composer_h + 8)
        .w(box_w).h(shell_h)
        .children_with_response(|ui| {
            let n = commands.len();
            let count_label = if n == 1 {
                if query.is_empty() { "1 个命令".to_string() } else { "1 个匹配项".to_string() }
            } else if query.is_empty() {
                format!("{n} 个命令")
            } else {
                format!("{n} 个匹配项")
            };
            let header_left = if loading {
                "正在加载命令...".to_string()
            } else {
                format!("斜杠命令 · {count_label}")
            };
            ui.row().w(box_w - 2).h(33).px(10).gap(8).items_center()
                .justify_between().children(|ui| {
                    ui.text(&header_left).text_size(11).line_height(16.5)
                        .text_color(c(theme::DIM()));
                    ui.text("Tab / Enter").text_size(11).mono().line_height(16.5)
                        .text_color(c(theme::DIM()));
                });
            ui.row().w(box_w - 2).h(1).bg(c(theme::BORDER())).children(|_| {});
            ui.scroll().w(box_w - 2).h(body_h).children(|ui| {
                ui.column().w(box_w - 2).p(10).children(|ui| {
                    if groups.is_empty() {
                        if !loading {
                            ui.row().w(grid_w).px(2).pt(2).pb(4).children(|ui| {
                                ui.text("未找到扩展、提示词或技能命令").text_size(12)
                                    .line_height(18).text_color(c(theme::DIM()));
                            });
                        }
                        return;
                    }
                    for group in groups {
                        ui.column().w(grid_w).gap(0).children(|ui| {
                            ui.row().w(grid_w).pt(4).pb(6).gap(8).items_center()
                                .justify_between().children(|ui| {
                                    let label = match group.source {
                                        SlashCommandSource::Builtin => "内置",
                                        SlashCommandSource::Extension => "扩展",
                                        SlashCommandSource::Prompt => "提示词",
                                        SlashCommandSource::Skill => "技能",
                                    };
                                    ui.text(label).text_size(10).font_semibold()
                                        .line_height(15).text_color(c(theme::DIM()));
                                    ui.text(&group.items.len().to_string()).text_size(10)
                                        .mono().line_height(15).text_color(c(theme::DIM()));
                                });
                            let rows: Vec<&[crate::lib::composer_slash_commands::SlashCommandLayoutItem]> =
                                group.items.chunks(cols).collect();
                            for (ri, row) in rows.iter().enumerate() {
                                let row_h = row.iter()
                                    .map(|item| slash_card_h(&item.command, card_w))
                                    .max().unwrap_or(58);
                                ui.row().w(grid_w).mt(if ri == 0 { 0 } else { 8 })
                                    .gap(8).items_stretch().children(|ui| {
                                        for item in row.iter() {
                                            let cmd = &item.command;
                                            let active = item.index == shell.slash_active;
                                            let bd = c(if active { theme::ACCENT() } else { theme::BORDER() });
                                            let bg = c(if active { theme::SELECTED() } else { theme::PANEL() });
                                            let (_, card) = ui.column()
                                                .w(card_w).min_h(row_h)
                                                .px(10).py(8).gap(4).items_start()
                                                .rounded(7).border(1, bd).bg(bg)
                                                .children_with_response(|ui| {
                                                    ui.text(format!("/{}", cmd.name))
                                                        .w(card_w - 22)
                                                        .text_size(13).mono().line_height(19.5)
                                                        .text_color(c(theme::TEXT()));
                                                    let desc = slash_desc(cmd);
                                                    if !desc.is_empty() {
                                                        ui.text(&desc).w(card_w - 22)
                                                            .text_size(11).line_height(14.85)
                                                            .line_clamp(2)
                                                            .text_color(c(theme::DIM()));
                                                    }
                                                });
                                            crate::ui::ptr(ui, &card);
                                            if card.hovered() && !active {
                                                shell.slash_active = item.index;
                                                ui.request_repaint();
                                            }
                                            if card.clicked() {
                                                shell.input = format!("/{} ", cmd.name);
                                                shell.slash_requested = false;
                                                shell.slash_loading = false;
                                                shell.slash_active = 0;
                                                shell.slash_last_query.clear();
                                                shell.slash_dismissed = false;
                                                ui.request_repaint();
                                            }
                                        }
                                    });
                            }
                            ui.row().w(grid_w).h(12).children(|_| {});
                        });
                    }
                });
            });
        });
    crate::geom::record("slash_palette", shell_resp.rect());
    let _ = displayed;
}


/// enabledModels diagnostics (lib/model-scope.ts): patterns matching
/// no available model, with the suppressible-glob filter.
fn model_scope_warnings(shell: &Shell) -> Vec<String> {
    let agent = crate::agent_dir();
    let read = |path: String| -> Option<serde_json::Value> {
        crate::file_cache::cached_read(&path)
            .and_then(|text| serde_json::from_str(&text).ok())
    };
    let global = read(format!("{agent}/settings.json"));
    let project = read(format!("{}/.pi/settings.json", shell.files_cwd()));
    let patterns: Vec<String> = project.as_ref().and_then(|v| v.get("enabledModels"))
        .or_else(|| global.as_ref().and_then(|v| v.get("enabledModels")))
        .and_then(|v| v.as_array())
        .map(|items| items.iter().filter_map(|i| i.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    if patterns.is_empty() || shell.models.is_empty() { return Vec::new(); }
    let matches = |pattern: &str| -> bool {
        let pat = match pattern.rsplit_once(':') {
            Some((head, pin)) if ["off", "minimal", "low", "medium", "high", "xhigh", "max"].contains(&pin) => head,
            _ => pattern,
        };
        let opts = glob::MatchOptions { case_sensitive: true, require_literal_separator: true, require_literal_leading_dot: false };
        shell.models.iter().any(|(provider, id)| {
            let full = format!("{provider}/{id}");
            match glob::Pattern::new(pat) {
                Ok(p) => p.matches_with(&full, opts) || p.matches_with(id, opts),
                Err(_) => pat == full || pat == id,
            }
        })
    };
    let any_match = patterns.iter().any(|p| matches(p));
    patterns.iter().filter(|pattern| {
        if matches(pattern) { return false; }
        let has_glob = pattern.contains(['*', '?', '[']);
        if !has_glob { return true; }
        if !any_match { return true; }
        // suppressible unless colon suffix is not a thinking level
        match pattern.rfind(':') {
            None => false,
            Some(i) => !["off", "minimal", "low", "medium", "high", "xhigh", "max"]
                .contains(&&pattern[i + 1..]),
        }
    }).map(|pattern| format!("enabledModels 模式 \"{pattern}\" 未匹配到任何模型"))
        .collect()
}

pub const NEW_SESSION_PICKER_HOME: fn(&str) -> super::new_session_context_bar::PickerProps = super::new_session_context_bar::picker_props;
pub fn composer(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    let streaming = shell.streaming();
    let stacked = stacks_composer_layout(false, lay.mobile, streaming);
    // @container (max-width:480px) hides only the run labels;
    // the send label always shows.
    let labels = lay.content_w > 480;
    let send_label = true;
    let _ = send_label;
    let _ = stacked;
    // ChatInput shell: padding 0 16 8; paddingRight 52 + scrollbar 11 on
    // desktop (web measured 63). In CPUI the minimap is a flex column (36)
    // at >=960 with turns, which web keeps absolute; subtract it from the
    // right padding so the inner box still lands web's x=337 at 1280.
    let turns = shell
        .messages
        .iter()
        .filter(|m| m.role == crate::model::Role::User)
        .count();
    let minimap_col = crate::components::minimap::minimap_visible(lay.width) && turns > 0;
    // ChatInput shell paddingRight = 52 + --chat-scrollbar; the transcript's
    // scrollbar gutter (10) exists only when a transcript is shown.
    let transcript_shown = !shell.messages.is_empty();
    let scrollbar = if transcript_shown { 10 } else { 0 };
    // ChatInput: paddingRight = (isMobile ? 16 : 52) + chat-scrollbar.
    // Mobile with a transcript: 16 + 10 = 26.
    let inner = (lay.width as i32 - lay.sidebar_w
        - if lay.mobile { 16 + scrollbar } else { 16 + 52 + scrollbar }).max(280);
    // Empty new session (no transcript): the composer spans the same inner
    // box as the hero, min(820, chatW - 16 - 52); once a transcript exists it
    // follows the column (chat-width setting, minimap/scrollbar room).
    let box_w = if transcript_shown { lay.content_w.min(inner) } else { inner.min(820) };
    let pr = if lay.mobile { 16 + scrollbar } else { 52 + scrollbar - if minimap_col { 36 } else { 0 } };
    // Slash palette state: query from the draft, commands = builtins +
    // get_commands entries, filtered/grouped by the translated pure helpers.
    let slash_q = slash_query(&shell.input, false, false);
    if let Some(q) = &slash_q {
        if shell.slash_last_query != *q {
            shell.slash_last_query = q.clone();
            shell.slash_active = 0;
            shell.slash_dismissed = false;
        }
        shell.ensure_slash_commands();
    } else {
        shell.slash_requested = false;
        shell.slash_loading = false;
        shell.slash_active = 0;
        shell.slash_dismissed = false;
        shell.slash_last_query.clear();
    }
    let slash_commands: Vec<SlashCommandPaletteItem> = if let Some(q) = slash_q.as_deref() {
        let builtin: Vec<SlashCommandPaletteItem> = builtin_slash_commands()
            .into_iter()
            .filter(|cmd| !streaming || cmd.available_while_streaming)
            .collect();
        let mut all = builtin;
        all.extend(shell.agent_commands.iter().cloned());
        let tr = |key: &str| -> String {
            crate::lib::lib_i18n_messages_zh_cn::message(key)
                .unwrap_or(key).to_string()
        };
        filter_slash_commands(&all, q, &tr)
    } else { Vec::new() };
    let slash_layout = if let Some(q) = slash_q.as_deref() {
        build_slash_command_layout(&slash_commands, &std::collections::HashMap::new(), q)
    } else {
        build_slash_command_layout(&[], &std::collections::HashMap::new(), "")
    };
    let slash_open = slash_q.is_some() && !shell.slash_dismissed
        && shell.extension_ui.is_empty()
        && show_completion_menu(slash_q.as_deref(), slash_commands.len(), shell.slash_loading);
    if slash_open {
        let len = slash_commands.len();
        if len > 0 {
            let active = shell.slash_active.min(len - 1);
            shell.slash_active = active;
            if ui.take_key(cpui::Key::Down) {
                shell.slash_active = (active + 1) % len;
            }
            if ui.take_key(cpui::Key::Up) {
                shell.slash_active = (active + len - 1) % len;
            }
            if ui.take_key(cpui::Key::Left) {
                shell.slash_active = active.saturating_sub(1);
            }
            if ui.take_key(cpui::Key::Right) {
                shell.slash_active = (active + 1).min(len - 1);
            }
            let tab = ui.take_key(cpui::Key::Tab);
            let enter = ui.take_key(cpui::Key::Enter);
            if tab || enter {
                let cmd = &slash_commands[shell.slash_active.min(len - 1)];
                let send_now = enter && !tab
                    && submits_slash_command_on_enter(&shell.input, cmd, streaming);
                if send_now {
                    shell.enqueue();
                } else {
                    shell.input = format!("/{} ", cmd.name);
                }
                shell.slash_requested = false;
                shell.slash_loading = false;
                shell.slash_active = 0;
                shell.slash_last_query.clear();
                ui.request_repaint();
            }
        }
        if ui.take_key(cpui::Key::Escape) {
            shell.slash_dismissed = true;
        }
    }
    let (_, composer_resp) = ui.row().w_fill().justify_center().pl(16).pr(pr).pt(0).pb(8).children_with_response(|ui| {
        // web: composer_row bottom 752, controls y760 h32 (gap 8).
        ui.column().w(box_w).gap(if lay.mobile { 4 } else { 8 }).children(|ui| {
            // compactResult banner (ChatInput.tsx:1997, green, 6s) +
            // compactError banner (:2010, red mono, dismissible).
            if let Some((text, at)) = shell.compact_result.clone() {
                if at.elapsed().as_secs() >= 6 {
                    shell.compact_result = None;
                } else {
                    crate::ui::banner(ui, box_w, crate::ui::Tone::Success,
                        None, std::slice::from_ref(&text), false);
                }
            }
            // ModelScopeWarningBanner via ui::banner.
            {
                let warnings = model_scope_warnings(shell);
                if !warnings.is_empty() {
                    crate::ui::banner(ui, box_w, crate::ui::Tone::Warning,
                        Some("模型范围警告"), &warnings, false);
                }
            }
            if let Some(retry) = shell.retry_info() {
                // Retry banner (ChatInput.tsx: retryInfo): warning-tinted strip
                // "Retrying (attempt/max) — error".
                crate::ui::banner(ui, box_w, crate::ui::Tone::Warning, None,
                    &[format!("重试中（{}/{}）{}", retry.attempt, retry.max_attempts,
                        if retry.error_message.is_empty() { String::new() } else { format!(" — {}", retry.error_message) })],
                    false);
            }
            if !shell.local_steer.is_empty() || !shell.local_followup.is_empty() {
                // Queued steering / follow-up messages (ChatInput.tsx
                // QueuedMessages): panel border 1 radius 6 bg-panel, header
                // "N queued" mono 10 dim, rows: kind pill (steer accent
                // border/text, follow-up border/dim) + text 12px muted.
                let steer = shell.local_steer.clone();
                let followup = shell.local_followup.clone();
                let total = steer.len() + followup.len();
                let max_h = ((ui.window_size().1 as i32 / 4).min(180)).max(72);
                ui.column().w_fill().mb(8).rounded(6).border(1, c(theme::BORDER()))
                    .bg(c(theme::PANEL())).py(5).children(|ui| {
                        ui.row().w_fill().px(8).pt(2).pb(4).gap(8).items_center()
                            .justify_between().children(|ui| {
                                ui.text(format!("排队 {total} 条")).mono().text_size(10)
                                    .text_color(c(theme::DIM()));
                                // onRecallQueue: clear_queue, texts back to the composer.
                                if crate::ui::config_button(ui, "召回", 0, true, 60) {
                                    shell.recall_queue();
                                }
                            });
                        ui.column().w_fill().max_h(max_h).gap(0).children(|ui| {
                            for (kind, text) in steer.iter().map(|t| ("steer", t)).chain(followup.iter().map(|t| ("follow-up", t))) {
                                let is_steer = kind == "steer";
                                let pill_color = if is_steer { c(theme::ACCENT()) } else { c(theme::DIM()) };
                                let pill_border = if is_steer { c(theme::ACCENT()).alpha(0.45) } else { c(theme::BORDER()) };
                                ui.row().w_fill().px(10).py(3).gap(8).items_center().children(|ui| {
                                    ui.row().px(7).py(1).rounded(999.0)
                                        .border(1, pill_border)
                                        .children(|ui| {
                                            ui.text(kind).mono().text_size(10).text_color(pill_color);
                                        });
                                    ui.text(text).text_size(12).truncate().text_color(c(theme::MUTED()));
                                });
                            }
                        });
                    });
            }
            if !shell.attached_refs.is_empty() {
                // Session reference chips (ChatInput attachedReferences):
                // title + remove ×; converted to `[title](#session:id)` tokens
                // at send (withSessionReferences).
                let refs = shell.attached_refs.clone();
                let mut remove_ref: Option<usize> = None;
                ui.row().w(box_w).gap(6).mb(6).children(|ui| {
                    for (i, r) in refs.iter().enumerate() {
                        let title = crate::lib::session_reference_target::reference_title(r);
                        let (_, chip) = ui.row().h(26).px(8).gap(4).items_center().rounded(5)
                            .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
                            .children_with_response(|ui| {
                                ui.text(title).text_size(11).truncate().text_color(c(theme::MUTED()));
                                let (_, x) = ui.row().w(16).h(16).items_center().justify_center()
                                    .children_with_response(|ui| {
                                        ui.text("×").text_size(11).text_color(c(theme::DIM()));
                                    });
                                if x.clicked() { remove_ref = Some(i); }
                            });
                        crate::ui::ptr(ui, &chip);
                    }
                });
                if let Some(i) = remove_ref { shell.attached_refs.remove(i); }
            }
            if let Some(err) = shell.model_error.clone() {
                // ModelErrorBanner: the model catalog's error, error-tinted.
                crate::ui::banner(ui, box_w, crate::ui::Tone::Error, Some("模型列表加载失败"), &[err], false);
            }
            if let Some(cwd) = shell.missing_cwd.clone() {
                // MissingCwdBanner: error banner with the missing folder; the
                // fork button opens the directory picker to fork into.
                crate::ui::banner(ui, box_w, crate::ui::Tone::Error,
                    Some("找不到项目文件夹"),
                    &[format!("{cwd} 已不存在。如果项目已移动或重命名，请在新位置新建会话。")],
                    false);
                if crate::ui::config_button(ui, "分叉到其他文件夹…", 0, true, 150) {
                    shell.open_dir_picker();
                }
            }
            if !shell.attached_images.is_empty() {
                // Image warning (#584): attached images but the selected model is
                // known not to accept image input; unknown models stay silent.
                let supported = {
                    let current = if shell.model_provider.is_empty() || shell.model_id.is_empty() {
                        None
                    } else {
                        Some((shell.model_provider.as_str(), shell.model_id.as_str()))
                    };
                    match current {
                        None => true,
                        Some((p, id)) => match shell.model_inputs.get(&(p.to_string(), id.to_string())) {
                            Some(inputs) => inputs.iter().any(|m| m == "image"),
                            None => true,
                        },
                    }
                };
                if !supported {
                    let body = image_not_supported_body(Some(&shell.model_id), Some(&shell.model_id));
                    crate::ui::banner(ui, box_w, crate::ui::Tone::Warning, Some("图片输入不受支持"), &[body], false);
                }
            }
            if !shell.attached_images.is_empty() {
                // Image previews (ChatInput.tsx:2076): 56x56 cover, radius 6,
                // border, remove x 16 circle at top -4 right -4.
                let imgs = shell.attached_images.clone();
                let mut remove_idx: Option<usize> = None;
                ui.row().w(box_w).gap(6).mb(6).children(|ui| {
                    for (i, (path, _mime)) in imgs.iter().enumerate() {
                        let (_, resp) = ui.stack().w(60).h(60).children_with_response(|ui| {
                            ui.row().absolute().left(0).top(4).w(56).h(56).rounded(6)
                                .border(1, c(theme::BORDER())).children(|ui| {
                                    if let Some(bmp) = attach_bitmap(path) {
                                        ui.image(bmp).size(56, 56).response();
                                    }
                                });
                            let (_, x) = ui.row().absolute().left(44).top(0).w(16).h(16).rounded(8)
                                .bg(c(theme::PANEL())).border(1, c(theme::BORDER()))
                                .items_center().justify_center()
                                .children_with_response(|ui| {
                                    ui.text("×").text_size(10).text_color(c(theme::MUTED()));
                                });
                            if x.clicked() { remove_idx = Some(i); }
                        });
                        let _ = resp;
                    }
                });
                if let Some(i) = remove_idx { shell.attached_images.remove(i); }
            }
            if let Some(err) = shell.notice_error.clone() {
                if crate::ui::banner(ui, box_w, crate::ui::Tone::Error,
                    None, std::slice::from_ref(&err), true) {
                    shell.notice_error = None;
                }
            }
            if let Some(err) = shell.compact_error.clone() {
                if crate::ui::banner(ui, box_w, crate::ui::Tone::Error,
                    None, std::slice::from_ref(&err), true) {
                    shell.compact_error = None;
                }
            }
            if let Some(request) = shell.extension_ui.first().cloned() {
                ui.column().gap(6).children(|ui| {
                    ui.text(&request.title).text_size(13).font_bold();
                    ui.row().gap(6).children(|ui| {
                        if request.method == "confirm" {
                            let __r = ui.button("确认").outline().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                shell.answer_extension_ui(Some(""));
                            }
                        } else {
                            for option in &request.options {
                                let __r = ui.button(option).outline().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                    let value = option.clone();
                                    shell.answer_extension_ui(Some(&value));
                                }
                            }
                            if request.options.is_empty()
                                && { let __r = ui.button("提交输入框内容").outline().response(); crate::ui::ptr(ui, &__r); __r.clicked() }
                            {
                                let value = shell.input.clone();
                                shell.input.clear();
                                shell.answer_extension_ui(Some(&value));
                            }
                        }
                        let __r = ui.button("取消").ghost().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                            shell.answer_extension_ui(None);
                        }
                    });
                });
            }
            // Web: padding 10+10 + border 2 + row content. Idle send button is
            // 34 (padding 7px 14px, 12/13px text) → 56. Streaming run buttons:
            // 36 with labels, 28 without → 58 or 50. Mobile 6+6+36+2 = 50.
            let composer_h = if lay.mobile { 50 } else if streaming {
                if labels { 58 } else { 50 }
            } else { 56 };
            // Menus above the composer anchor on its drawn height when it has
            // grown with the textarea.
            let composer_anchor_h = shell.composer_box_h.max(composer_h);
            // Input history (ChatInput.tsx historyMenu): Up on empty
            // input opens, Up/Down move, Enter applies, Esc closes.
            // pi-web ChatWindow: history = user texts from session
            // messages, deduped, latest 50, chronological.
            let history_items: Vec<String> = {
                let mut seen = std::collections::HashSet::new();
                let mut h: Vec<String> = Vec::new();
                for m in shell.messages.iter().rev() {
                    if m.role != crate::model::Role::User { continue; }
                    let t = m.text.trim().to_string();
                    if t.is_empty() || !seen.insert(t.clone()) { continue; }
                    h.push(t);
                    if h.len() >= 50 { break; }
                }
                h.reverse();
                h
            };
            if !shell.history_open && shell.input.is_empty() && !history_items.is_empty()
                && ui.take_key(cpui::Key::Up) {
                shell.history_open = true;
                shell.history_index = history_items.len() - 1;
            }
            if shell.history_open {
                if ui.take_key(cpui::Key::Up) {
                    shell.history_index = shell.history_index.saturating_sub(1);
                }
                if ui.take_key(cpui::Key::Down) {
                    shell.history_index = (shell.history_index + 1).min(history_items.len().saturating_sub(1));
                }
                if ui.take_key(cpui::Key::Escape) {
                    shell.history_open = false;
                }
                if ui.pointer_pressed() {
                    if let Some((px, py)) = ui.pointer() {
                        let vh = ui.window_size().1 as f32;
                        if py < vh - 320.0 { shell.history_open = false; }
                        let _ = px;
                    }
                }
                if ui.take_key(cpui::Key::Enter) {
                    if let Some(t) = history_items.get(shell.history_index).cloned() {
                        shell.input = t;
                    }
                    shell.history_open = false;
                }
            }
            // Composer box (ChatInput.tsx): row, gap 8, padding
            // 10px 10px 10px 14px, radius 14, bg var(--bg), border
            // 70% border (amber while streaming); textarea flexes,
            // the send key sits at the row's end, bottom-aligned.
            let has_text = !shell.input.trim().is_empty();
            // The box grows with its textarea (web autoGrowTextarea up to
            // COMPOSER_MAX_HEIGHT); a single line keeps composer_h.
            let (_, box_resp) = ui.stack().w(box_w).min_h(composer_h).children_with_response(|ui| {
            let (_, box_resp) = ui.row()
                .w(box_w)
                .min_h(composer_h)
                .pl(if lay.mobile { 12 } else { 14 })
                .pr(if lay.mobile { 6 } else { 10 })
                .py(if lay.mobile { 6 } else { 10 })
                .gap(8)
                .items_center()
                .border(1, c(if streaming { theme::AMBER() } else if theme::is_dark() { 0x383838 } else { 0xe9e9e9 }))
                .rounded(14)
                .bg(c(theme::BG()))
                .children_with_response(|ui| {
                    ui.key("composer", |ui| {
                    ui.textarea(&mut shell.input)
                        .placeholder(if streaming {
                            "立即引导 / 排队后续消息..."
                        } else {
                            "消息…输入 / 使用命令，输入 @ 查找文件"
                        })
                        .multiline(1)
                        .max_rows(10)
                        .w_fill()
                        .unframed();
                    });
                    // Send key setting: Enter, or Ctrl/Cmd+Enter
                    // (plain Enter then inserts a newline).
                    let ctrl_enter = shell.cfg.selected.get("发送按键") == Some(&1);
                    if shell.input.ends_with('\n')
                        && !ui.preedit_active()
                        && (!ctrl_enter || ui.command_held())
                    {
                        shell.input.pop();
                        if streaming { shell.steer(); } else { shell.enqueue(); }
                    }
                    if !streaming {
                        // Send: padding 7x14, radius 8, no border, bg accent
                        // when the draft has text else bg-panel, 13/600,
                        // accent-contrast / text-dim (ChatInput.tsx:2684).
                        let fg = if has_text { 0x182234 } else { theme::DIM() };
                        let bg = if has_text { theme::ACCENT() } else { theme::PANEL() };
                        let send_row = if lay.mobile {
                            ui.row().w(36).h(36).gap(0)
                        } else {
                            ui.row().h(34).px(14).gap(6)
                        };
                        let (_, send) = send_row
                            .rounded(8).bg(c(bg)).items_center().justify_center()
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::Send, 14.0, c(fg));
                                if !lay.mobile {
                                    ui.text("发送").text_size(13).font_bold().text_color(c(fg));
                                }
                            });
                        crate::ui::tooltip(ui, &send, "发送");
                        crate::ui::ptr(ui, &send); if send.clicked() {
                            shell.enqueue();
                        }
                    } else {
                        // Run buttons: source SVG icons, no built-ins.
                        let run_btn = |ui: &mut Ui<'_>, label: &str, icon: crate::icons::WebIcon, danger: bool| -> bool {
                            let col = if danger { theme::DANGER() } else { theme::TEXT() };
                            let (_, resp) = ui.row().h(if labels { 36 } else { 28 }).px(12).gap(if labels { 6 } else { 0 }).items_center().justify_center()
                                .rounded(8).border(1, c(theme::BORDER()))
                                .hover(|s| s.bg(c(theme::HOVER())))
                                .children_with_response(|ui| {
                                    crate::icons::draw(ui, icon, 14.0, c(col));
                                    if labels {
                                        ui.text(label).text_size(13).text_color(c(col));
                                    }
                                });
                            crate::ui::ptr(ui, &resp);
                            resp.clicked()
                        };
                        if run_btn(ui, "引导", crate::icons::WebIcon::ArrowRight, false) {
                            shell.steer();
                        }
                        if run_btn(ui, "后续消息", crate::icons::WebIcon::ArrowUp, false) {
                            shell.enqueue();
                        }
                        if run_btn(ui, "停止", crate::icons::WebIcon::StopSquare, true) {
                            shell.stop();
                        }
                    }
                });
            if slash_open {
                let slash_loading = shell.slash_loading;
                draw_slash_palette(shell, ui, box_w, composer_anchor_h,
                    slash_q.as_deref().unwrap_or(""), &slash_layout.groups,
                    &slash_commands, slash_loading, &slash_layout.commands);
            }
            if shell.history_open {
                let items = history_items.clone();
                let active = shell.history_index;
                let mut picked: Option<usize> = None;
                ui.column().style(crate::ui::surface_style(crate::ui::MenuShadow::Up))
                    .absolute().left(0).bottom(composer_anchor_h + 8).w(box_w).max_h(320)
                    .children(|ui| {
                        ui.row().px(12).py(4).children(|ui| {
                            ui.text("◷").text_size(13).text_color(c(theme::MUTED()));
                        });
                        ui.scroll().max_h(280).children(|ui| {
                        for (i, item) in items.iter().enumerate() {
                            let (_, r) = ui.row().w(box_w - 12).ml(6).px(8).py(6).gap(10)
                                .rounded(6)
                                .bg(c(if i == active { theme::SELECTED() } else { theme::PANEL() }))
                                .children_with_response(|ui| {
                                    ui.text(&format!("{}", i + 1)).text_size(12)
                                        .text_color(c(theme::MUTED()));
                                    ui.text(&item.replace(char::from(10), " ")).text_size(14).w(box_w - 60).truncate();
                                });
                            if r.clicked() { picked = Some(i); }
                            if r.hovered() { shell.history_index = i; }
                        }
                        });
                    });
                if let Some(i) = picked {
                    shell.input = items[i].clone();
                    shell.history_open = false;
                }
            }
            box_resp
            });
            crate::geom::record("composer_row", box_resp.rect());
            // The composer's drawn height (it grows with the textarea): the
            // palettes above it anchor on it, one frame behind.
            shell.composer_box_h = box_resp.rect().h as i32;
            if let Some(paths) = ui.file_dialog_result("attach-images").map(|p| p.to_vec()) {
                // processImageFiles: image/* only, <=10MB, max 10 total.
                for path in &paths {
                    if shell.attached_images.len() >= 10 { break; }
                    let p = path.to_string_lossy().to_lowercase();
                    let mime = if p.ends_with(".png") { "image/png" }
                        else if p.ends_with(".jpg") || p.ends_with(".jpeg") { "image/jpeg" }
                        else if p.ends_with(".gif") { "image/gif" }
                        else if p.ends_with(".webp") { "image/webp" }
                        else { continue };
                    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                    if size > 10 * 1024 * 1024 { continue; }
                    shell.attached_images.push((path.to_string_lossy().into_owned(), mime.to_string()));
                }
            }
            // Bottom bar (ChatInput.tsx:2715): marginTop 8 (4 mobile), gap 6,
            // h32 desktop / h44 mobile. Mobile: attach 44 + model selector
            // (flex) + More controls 68x44; desktop full cluster.
            if lay.mobile && !shell.mobile_controls_open {
                let (_, c_resp) = ui.row().w_fill().gap(6).items_center().h(44).children_with_response(|ui| {
                    let (_, attach) = ui.row().w(44).h(44).rounded(9)
                        .items_center().justify_center()
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::Attach, 18.0, c(theme::MUTED()));
                        });
                    crate::ui::tooltip(ui, &attach, "附加文件");
                    crate::ui::ptr(ui, &attach); if attach.clicked() {
                        ui.show_file_dialog("attach-images", cpui::FileDialog::open_files());
                    }
                    let model_label = if shell.model_label.is_empty() {
                        "agentline/muse-spark-1.3".to_string()
                    } else {
                        shell.model_label.clone()
                    };
                    ui.stack().w_fill().children(|ui| {
                        let (_, model_btn) = ui.row().w_fill().h(44).px(10).gap(6).rounded(9)
                            .items_center()
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::Chip, 11.0, c(theme::MUTED()));
                                ui.text(&model_label).text_size(13).truncate().text_color(c(theme::MUTED()));
                                crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
                            });
                        crate::ui::tooltip(ui, &model_btn, "更换模型");
                        crate::ui::ptr(ui, &model_btn); if model_btn.clicked() {
                            shell.model_menu_open = !shell.model_menu_open;
                            if !shell.model_menu_open { shell.model_filter.clear(); }
                        }
                        if shell.model_menu_open {
                            let anchor_w = model_btn.rect().w as i32;
                            model_panel(shell, ui, anchor_w, true);
                        }
                    });
                    let (_, more) = ui.row().w(68).h(44).px(10).py(8).rounded(9)
                        .items_center().justify_center()
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 17.0, c(theme::MUTED()));
                        });
                    crate::ui::tooltip(ui, &more, "更多控件"); if more.clicked() { shell.mobile_controls_open = true; }
                });
                crate::geom::record("controls", c_resp.rect());
            } else {
            let (_, controls_resp) = ui.row().w_fill().gap(6).items_center().h(if lay.mobile { 44 } else { 32 }).children_with_response(|ui| {
                ui.row().gap(2).items_center().children(|ui| {
                    if crate::ui::icon_button(ui, crate::icons::WebIcon::Attach, 32, 9, 15.0,
                        theme::MUTED(), theme::HOVER(), Some("附加文件")) {
                        ui.show_file_dialog("attach-images", cpui::FileDialog::open_files());
                    }
                    let model_label = if shell.model_label.is_empty() {
                        "agentline/muse-spark-1.3".to_string()
                    } else {
                        shell.model_label.clone()
                    };
                    // ModelSelector maxWidth 220: cut with an ellipsis.
                    let model_label = if model_label.chars().count() > 30 {
                        format!("{}…", model_label.chars().take(29).collect::<String>())
                    } else {
                        model_label
                    };
                    ui.stack().children(|ui| {
                        let (_, model_btn) = ui.row().h(32).px(12).gap(6).rounded(9)
                            .items_center()
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::Chip, 11.0, c(theme::MUTED()));
                                ui.text(&model_label).text_size(12).letter_spacing(-0.2).truncate().text_color(c(theme::MUTED()));
                                crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
                            });
                        crate::ui::tooltip(ui, &model_btn, "更换模型");
                        crate::ui::ptr(ui, &model_btn); if model_btn.clicked() {
                            shell.model_menu_open = !shell.model_menu_open;
                            if !shell.model_menu_open { shell.model_filter.clear(); }
                        }
                        if shell.model_menu_open {
                            let anchor_w = model_btn.rect().w as i32;
                            model_panel(shell, ui, anchor_w, false);
                        }
                    });
                });
                ui.spacer();
                ui.row().gap(2).items_center().children(|ui| {
                    let think_label = if shell.thinking_level.is_empty() {
                        "off".to_string()
                    } else {
                        shell.thinking_level.clone()
                    };
                    // Stack wraps button+panel so right(0) is the button's
                    // right edge (web: right:0 on the relative wrapper),
                    // not the whole controls row's.
                    ui.stack().children(|ui| {
                    let (_, think_btn) = ui.row().h(32).px(12).gap(5).rounded(9)
                        .items_center()
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::Lightbulb, 11.0, c(theme::MUTED()));
                            ui.text(&think_label).text_size(12).letter_spacing(-0.2).truncate().text_color(c(theme::MUTED()));
                        });
                    crate::ui::ptr(ui, &think_btn);
                    crate::ui::tooltip(ui, &think_btn, format!("更改推理强度：{think_label}"));
                    if think_btn.clicked() { shell.thinking_menu_open = !shell.thinking_menu_open; shell.thinking_menu_just_opened = shell.thinking_menu_open; shell.tool_menu_open = false; }
                    if shell.thinking_menu_open && ui.key_pressed(cpui::Key::Escape) { shell.thinking_menu_open = false; }
                    if shell.thinking_menu_open {
                        // ChatInput.tsx thinking dropdown + SelectorRow.tsx:
                        // content width (minWidth 180, not fixed wide), bottom
                        // calc(100% + 6px) = 38, radius 8, shadow
                        // 0 -4px 16px rgba(0,0,0,0.10); rows padding
                        // 7px 36px 7px 12px (36px star gutter), gap 8, 12px,
                        // active 600 on --bg-selected (hover does not cover it),
                        // desc 11px --text-dim, check 10px --accent.
                        let agent = crate::agent_dir();
                        let read_level = |path: &str| -> Option<String> {
                            std::fs::read_to_string(path).ok()
                                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                                .and_then(|v| v.get("defaultThinkingLevel")
                                    .and_then(|x| x.as_str()).map(str::to_string))
                        };
                        let project_level = read_level(
                            &format!("{}/.pi/settings.json", shell.files_cwd()));
                        let saved_default = project_level.clone()
                            .or_else(|| read_level(&format!("{agent}/settings.json")));

                        // availableThinkingLevels (getSupportedThinkingLevels):
                        // reasoning=false -> [off]; map nulls excluded;
                        // xhigh/max only when the map defines them non-null.
                        let available: Option<Vec<&str>> = (|| {
                            let text = std::fs::read_to_string(format!("{agent}/models.json")).ok()?;
                            let root: serde_json::Value = serde_json::from_str(&text).ok()?;
                            let models = root.get("providers")?.get(&shell.model_provider)?.get("models")?.as_array()?;
                            let m = models.iter().find(|m| m.get("id").and_then(|v| v.as_str()) == Some(shell.model_id.as_str()))?;
                            if m.get("reasoning").and_then(|v| v.as_bool()) == Some(false) {
                                return Some(vec!["off"]);
                            }
                            let map = m.get("thinkingLevelMap");
                            let mut out = Vec::new();
                            for lvl in ["off", "minimal", "low", "medium", "high", "xhigh", "max"] {
                                let mapped = map.and_then(|mp| mp.get(lvl));
                                let ok = match mapped {
                                    Some(serde_json::Value::Null) => false,
                                    Some(_) => true,
                                    None => lvl != "xhigh" && lvl != "max",
                                };
                                if ok { out.push(lvl); }
                            }
                            Some(out)
                        })();
                        let rows = 1 + available.as_ref().map_or(7, |a| a.len()) as i32;
                        let mut save_default: Option<&str> = None;
                        let mut pick: Option<&str> = None;
                        if shell.thinking_menu_just_opened {
                            shell.thinking_menu_just_opened = false;
                        } else if menu_outside_clicked(ui, think_btn.rect().w as i32 - 210, -(rows * 30 + 6), 210, rows * 30) {
                            shell.thinking_menu_open = false;
                        }
                        ui.column().style(crate::ui::surface_style(crate::ui::MenuShadow::UpSoft))
                            .absolute().right(0).bottom(38).w(210)
                            .children(|ui| {
                                for (level, desc) in [("auto","使用 pi 默认设置"),("off","关闭推理"),("minimal","最低限度推理"),("low","低强度推理"),("medium","中等强度推理"),("high","高强度推理"),("xhigh","极高强度推理"),("max","最大强度推理")] {
                                    if level != "auto" { if let Some(a) = &available { if !a.contains(&level) { continue; } } }
                                    let active = shell.thinking_level == level;
                                    let is_default = saved_default.as_deref() == Some(level);
                                    let row = ui.row().w_fill().h(30).pl(12).pr(6).gap(8).items_center();
                                    let row = if active { row.bg(c(theme::SELECTED())) }
                                              else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                                    let mut star_resp = None;
                                    let (_, resp) = row.children_with_response(|ui| {
                                        ui.row().w(10).justify_center().children(|ui| {
                                            if active { crate::icons::draw(ui, crate::icons::WebIcon::Check, 10.0, c(theme::ACCENT())); }
                                        });
                                        // LEVEL_COLORS dot (models_config translation).
                                        if let Some(hex) = crate::components::models_config::level_color(level) {
                                            let col = if hex.starts_with('#') {
                                                u32::from_str_radix(&hex[1..], 16).unwrap_or(theme::DIM())
                                            } else { theme::DIM() };
                                            ui.row().w(7).h(7).rounded(4).bg(c(col)).children(|_| {});
                                        }
                                        {
                                            let label = ui.text(level).text_size(12)
                                                .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                                            if active { label.font_bold(); }
                                        }
                                        ui.spacer();
                                        ui.text(desc).text_size(11).text_color(c(theme::DIM()));
                                        if level == "auto" {
                                            // Gutter kept on every row so descs line up.
                                            ui.row().w(24).h(24).children(|_| {});
                                        } else {
                                            // SelectorRow star: 24x24 at right 6;
                                            // default filled 10px dim always shown,
                                            // save button (outline 12px) on row hover.
                                            let show = is_default
                                                || shell.thinking_menu_hover == level;
                                            let star = ui.row().w(24).h(24).items_center()
                                                .justify_center().rounded(6);
                                            let star = if is_default || !show { star } else {
                                                star.bg(c(theme::HOVER()))
                                                    .border(1, c(theme::BORDER()))
                                                    .hover(|s| s.bg(c(theme::SELECTED())))
                                            };
                                            let (_, sresp) = star.children_with_response(|ui| {
                                                if show {
crate::icons::draw(ui, if is_default { crate::icons::WebIcon::StarFilled } else { crate::icons::WebIcon::Star }, if is_default { super::selector_row::SELECTOR_STAR_FILLED_SIZE as f32 } else { super::selector_row::SELECTOR_STAR_OUTLINE_SIZE as f32 }, c(if is_default { theme::DIM() } else { theme::MUTED() }));
                                                }
                                            });
                                            star_resp = Some(sresp);
                                        }
                                    });
                                    if resp.hovered() && shell.thinking_menu_hover != level {
                                        shell.thinking_menu_hover = level.to_string();
                                        ui.request_repaint();
                                    }
                                    if let Some(sresp) = &star_resp {
                                        crate::ui::ptr(ui, sresp);
                                        crate::ui::tooltip(ui, sresp, if is_default {
                                            "新会话默认推理级别"
                                        } else {
                                            "使用并设为新会话默认推理级别"
                                        });
                                    }
                                    crate::ui::ptr(ui, &resp);
                                    let star_clicked = star_resp.as_ref()
                                        .is_some_and(|r| r.clicked());
                                    if resp.clicked() || star_clicked {
                                        // Nested star loses to the row; the 36px
                                        // gutter decides by pointer x (model panel).
                                        let rect = resp.rect();
                                        let in_gutter = level != "auto" && (star_clicked || ui.pointer()
                                            .is_some_and(|(x, _)| x >= rect.x + rect.w - 36.0));
                                        if in_gutter {
                                            if !is_default { save_default = Some(level); }
                                        } else {
                                            pick = Some(level);
                                        }
                                    }
                                }
                            });
                        if let Some(level) = save_default {
                            // writeDefaultPreferences: global settings.json
                            // defaultThinkingLevel, and use it now. A project
                            // value shadows the global one (web refuses), so
                            // only write when the project does not pin it.
                            if project_level.is_some() {
                                shell.file_notice = format!("{}/.pi/settings.json 已为本项目设置 defaultThinkingLevel，全局默认不会在此生效。", shell.files_cwd());
                            }
                            if project_level.is_none() {
                                let path = format!("{agent}/settings.json");
                                let mut root = std::fs::read_to_string(&path).ok()
                                    .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                                    .unwrap_or_else(|| serde_json::json!({}));
                                if let Some(obj) = root.as_object_mut() {
                                    obj.insert("defaultThinkingLevel".into(), level.into());
                                    if let Ok(text) = serde_json::to_string_pretty(&root) {
                                        let _ = std::fs::write(&path, format!("{text}\n"));
                                    }
                                }
                            }
                            shell.thinking_menu_open = false;
                            shell.set_thinking(level);
                        } else if let Some(level) = pick {
                            shell.thinking_menu_open = false;
                            shell.set_thinking(level);
                        }
                    }
                    });
                    // ChatInput:2971 wrench 11 + configured; :3055 shrink 11 + 压缩.
                    ui.stack().children(|ui| {
                    let (_, preset_btn) = ui.row().h(32).px(12).gap(5).rounded(9)
                        .items_center()
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::Wrench, 11.0, c(theme::MUTED()));
                            ui.text(&shell.tool_preset.clone()).text_size(12).letter_spacing(-0.2).truncate().text_color(c(theme::MUTED()));
                        });
                    crate::ui::ptr(ui, &preset_btn);
                    crate::ui::tooltip(ui, &preset_btn, format!("更改工具预设：{}", shell.tool_preset));
                    if preset_btn.clicked() { shell.tool_menu_open = !shell.tool_menu_open; shell.tool_menu_just_opened = shell.tool_menu_open; shell.thinking_menu_open = false; }
                    if shell.tool_menu_open && ui.key_pressed(cpui::Key::Escape) { shell.tool_menu_open = false; }
                    if shell.tool_menu_open {
                        // ChatInput.tsx tool dropdown: content width
                        // (minWidth 120), bottom calc(100% + 6px) = 38,
                        // radius 8, shadow 0 -4px 16px rgba(0,0,0,0.10);
                        // rows padding 7px 12px, gap 8, 12px, active 600 on
                        // --bg-selected (hover only on inactive rows), desc
                        // 11px --text-dim, check 10px --accent.
                        if shell.tool_menu_just_opened {
                            shell.tool_menu_just_opened = false;
                        } else if menu_outside_clicked(ui, preset_btn.rect().w as i32 - 198, -156, 198, 150) {
                            shell.tool_menu_open = false;
                        }
                        ui.column().style(crate::ui::surface_style(crate::ui::MenuShadow::UpSoft))
                            .absolute().right(0).bottom(38).w(198)
                            .children(|ui| {
                                for (preset, desc) in [("configured","取自设置"),("chat-only","仅聊天"),("read-only","4 个只读内置工具"),("default","4 个内置工具"),("full","全部内置工具")] {
                                    let active = shell.tool_preset == preset;
                                    let row = ui.row().w_fill().h(30).px(12).gap(8).items_center();
                                    let row = if active { row.bg(c(theme::SELECTED())) }
                                              else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                                    let (_, resp) = row.children_with_response(|ui| {
                                        ui.row().w(10).justify_center().children(|ui| {
                                            if active { crate::icons::draw(ui, crate::icons::WebIcon::Check, 10.0, c(theme::ACCENT())); }
                                        });
                                        {
                                            let label = ui.text(preset).text_size(12)
                                                .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                                            if active { label.font_bold(); }
                                        }
                                        ui.spacer();
                                        ui.text(desc).text_size(11).text_color(c(theme::DIM()));
                                    });
                                    crate::ui::ptr(ui, &resp);
                                    if resp.clicked() { shell.tool_menu_open = false; shell.set_tool_preset(preset); }
                                }
                            });
                    }
                    });
                    // ChatInput.tsx:3085: shown when (!isStreaming ||
                    // isCompacting); compacting = red stop button.
                    if !streaming || shell.is_compacting {
                        let compacting = shell.is_compacting;
                        let mut btn = ui.row().h(32).px(12).gap(5).rounded(9).items_center();
                        if compacting { btn = btn.bg(c(if theme::is_dark() { 0x2a1717 } else { 0xfdf0f0 })); }
                        else { btn = btn.hover(|s| s.bg(c(theme::HOVER()))); }
                        let (_, compact_btn) = btn.children_with_response(|ui| {
                            if compacting {
                                ui.row().w(6).h(6).rounded(1).bg(c(theme::STATUS_ERR())).children(|_| {});
                                ui.text("正在压缩…").text_size(12).letter_spacing(-0.2).truncate().text_color(c(theme::STATUS_ERR()));
                            } else {
                                crate::icons::draw(ui, crate::icons::WebIcon::Shrink, 11.0, c(theme::MUTED()));
                                ui.text("压缩").text_size(12).letter_spacing(-0.2).truncate().text_color(c(theme::MUTED()));
                            }
                        });
                        crate::ui::tooltip(ui, &compact_btn, if compacting { "停止压缩" } else { "压缩上下文" });
                        crate::ui::ptr(ui, &compact_btn); if compact_btn.clicked() {
                            if compacting { shell.abort_compaction(); } else { shell.compact(); }
                        }
                    }
                    if streaming {
                        // ChatInput bottom bar: red stop while streaming.
                        let (_, stop_btn) = ui.row().h(32).px(12).gap(5).rounded(9)
                            .items_center().border(1, c(theme::DANGER()))
                            .bg(c(if theme::is_dark() { 0x2a1717 } else { 0xfdf0f0 }))
                            .children_with_response(|ui| {
                                ui.row().w(6).h(6).rounded(1).bg(c(theme::STATUS_ERR())).children(|_| {});
                                ui.text("停止").text_size(12).font_bold().text_color(c(theme::DANGER()));
                            });
                        crate::ui::ptr(ui, &stop_btn);
                        if stop_btn.clicked() { shell.stop(); }
                    }
                    if crate::ui::icon_button(ui,
                        if shell.sound_on { crate::icons::WebIcon::Volume }
                        else { crate::icons::WebIcon::VolumeOff },
                        32, 9, 12.0,
                        if shell.sound_on { theme::MUTED() } else { theme::DIM() },
                        theme::HOVER(),
                        Some(if shell.sound_on { "关闭完成提示音" } else { "开启完成提示音" })) {
                        shell.sound_on = !shell.sound_on;
                        shell.cfg.values.insert("sound-enabled", if shell.sound_on { 1.0 } else { 0.0 });
                        shell.cfg.save();
                    }
                    if lay.mobile {
                        if crate::ui::icon_button(ui, crate::icons::WebIcon::ChevronDown,
                            32, 9, 14.0, theme::MUTED(), theme::HOVER(), Some("收起控件")) {
                            shell.mobile_controls_open = false;
                        }
                    }
                });
            });
            crate::geom::record("controls", controls_resp.rect());
            }
        });
    });
    crate::geom::record("composer_shell", composer_resp.rect());
}

#[cfg(test)]
mod tests {
    use super::stacks_composer_layout;

    #[test]
    fn stacking_rule() {
        assert!(stacks_composer_layout(true, false, false));
        assert!(stacks_composer_layout(false, true, true));
        assert!(!stacks_composer_layout(false, true, false));
        assert!(!stacks_composer_layout(false, false, true));
    }
}

// ---------------------------------------------------------------------------
// The translated parts of pi-web components/ChatInput.tsx.

/// The tool presets the picker offers; "configured" sends no override, so the
/// session follows settings.json's `defaultTools`.
pub const TOOL_PRESETS: [&str; 5] = ["configured", "chat-only", "read-only", "default", "full"];

/// `TOOL_PRESET_MAP`: the value each preset sends.
pub fn tool_preset_value(preset: &str) -> Option<&'static str> {
    Some(match preset {
        "configured" => "configured",
        "chat-only" => "none",
        "read-only" => "read-only",
        "default" => "default",
        "full" => "full",
        _ => return None,
    })
}

/// The preset a stored value came from, if any.
pub fn tool_preset_of(value: &str) -> Option<&'static str> {
    TOOL_PRESETS.iter().copied().find(|preset| tool_preset_value(preset) == Some(value))
}

/// The thinking levels the picker offers.
pub const THINKING_LEVELS: [&str; 8] = ["auto", "off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// `THINKING_LEVEL_DESC_KEYS`.
pub fn thinking_level_desc_key(level: &str) -> Option<&'static str> {
    Some(match level {
        "auto" => "chat.thinkingUseDefault",
        "off" => "chat.thinkingOff",
        "minimal" => "chat.thinkingMinimal",
        "low" => "chat.thinkingLow",
        "medium" => "chat.thinkingMedium",
        "high" => "chat.thinkingHigh",
        "xhigh" => "chat.thinkingXhigh",
        "max" => "chat.thinkingMax",
        _ => return None,
    })
}

/// How long after a run ends a pointer click on Stop's place is ignored.
pub const RUN_END_CLICK_GUARD_MS: i64 = 600;

/// When a run ends, Compact (and the tools button) take the place Stop held in
/// the controls row, so the second click of a double click on Stop, or a click
/// aimed at Stop just as the run ends, lands on them. Such a pointer click is
/// ignored; a keyboard one (Enter/Space, `detail` 0) never is.
pub fn is_run_end_stray_click(detail: u32, ms_since_run_end: i64) -> bool {
    detail > 0 && ms_since_run_end < RUN_END_CLICK_GUARD_MS
}

/// Whether the selected model is known to accept image input (#584). Unknown
/// modality info never blocks the user.
pub fn model_supports_image_input(model: Option<(&str, &str)>, model_list: &[(&str, &str, &str, Option<&[&str]>)]) -> bool {
    let Some((provider, model_id)) = model else {
        return true;
    };
    let entry = model_list
        .iter()
        .find(|(entry_provider, id, _, _)| *entry_provider == provider && *id == model_id);
    match entry {
        Some((_, _, _, Some(input))) => input.contains(&"image"),
        _ => true,
    }
}

/// The scope warning's title: singular for one pattern, plural for several.
pub fn model_scope_warning_title(count: usize) -> Option<&'static str> {
    match count {
        0 => None,
        1 => Some("chat.modelScopeWarning"),
        _ => Some("chat.modelScopeWarnings"),
    }
}

/// A queued message's kind, as its row's pill says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuedMessageKind {
    Steer,
    FollowUp,
}

impl QueuedMessageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            QueuedMessageKind::Steer => "steer",
            QueuedMessageKind::FollowUp => "follow-up",
        }
    }

    /// The pill's border and color are the accent's for a steer, the border's
    /// for a follow-up.
    pub fn uses_accent(self) -> bool {
        self == QueuedMessageKind::Steer
    }
}

/// `paletteShellStyle`: the slash and argument-completion palettes' shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteShellStyle {
    pub left: f64,
    pub right: f64,
    /// `calc(100% + 8px)` above the composer.
    pub bottom_offset: f64,
    pub z_index: u32,
    pub border_radius: f64,
    pub shadow: &'static str,
}

pub fn palette_shell_style() -> PaletteShellStyle {
    PaletteShellStyle {
        left: 0.0,
        right: 0.0,
        bottom_offset: 8.0,
        z_index: 120,
        border_radius: 8.0,
        shadow: "0 -6px 20px rgba(0,0,0,0.12)",
    }
}

/// `paletteHeaderStyle`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteHeaderStyle {
    pub padding: &'static str,
    pub gap: f64,
    pub font_size: f64,
}

pub fn palette_header_style() -> PaletteHeaderStyle {
    PaletteHeaderStyle { padding: "8px 10px", gap: 8.0, font_size: 11.0 }
}

/// `paletteCardStyle`: a row of the palette, in the accent when it is the one
/// the arrows are on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteCardStyle {
    pub padding: &'static str,
    pub border_radius: f64,
    pub gap: f64,
    pub border: &'static str,
    pub background: &'static str,
    pub shadow: &'static str,
}

pub fn palette_card_style(active: bool) -> PaletteCardStyle {
    if active {
        PaletteCardStyle {
            padding: "8px 10px",
            border_radius: 7.0,
            gap: 4.0,
            border: "var(--accent)",
            background: "var(--bg-selected)",
            shadow: "0 0 0 1px color-mix(in srgb, var(--accent) 28%, transparent)",
        }
    } else {
        PaletteCardStyle {
            padding: "8px 10px",
            border_radius: 7.0,
            gap: 4.0,
            border: "var(--border)",
            background: "var(--bg-panel)",
            shadow: "none",
        }
    }
}

#[cfg(test)]
mod translated_tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    #[test]
    fn presets_and_thinking_levels() {
        assert_eq!(TOOL_PRESETS.len(), 5);
        assert_eq!(tool_preset_value("configured"), Some("configured"));
        assert_eq!(tool_preset_value("chat-only"), Some("none"));
        assert_eq!(tool_preset_value("read-only"), Some("read-only"));
        assert_eq!(tool_preset_value("nope"), None);
        assert_eq!(tool_preset_of("none"), Some("chat-only"));
        assert_eq!(tool_preset_of("configured"), Some("configured"));
        assert_eq!(tool_preset_of("everything"), None);

        assert_eq!(THINKING_LEVELS.len(), 8);
        assert_eq!(THINKING_LEVELS[0], "auto");
        assert_eq!(THINKING_LEVELS[7], "max");
        assert_eq!(message(thinking_level_desc_key("auto").unwrap()), Some("Use pi default"));
        assert_eq!(message(thinking_level_desc_key("off").unwrap()), Some("Reasoning off"));
        assert_eq!(message(thinking_level_desc_key("xhigh").unwrap()), Some("Extra-high reasoning"));
        assert_eq!(thinking_level_desc_key("nope"), None);
    }

    #[test]
    fn the_stray_click_guard() {
        assert_eq!(RUN_END_CLICK_GUARD_MS, 600);
        assert!(is_run_end_stray_click(1, 0));
        assert!(is_run_end_stray_click(1, 599));
        assert!(!is_run_end_stray_click(1, 600));
        // A keyboard activation never counts.
        assert!(!is_run_end_stray_click(0, 0));
    }

    #[test]
    fn image_input_is_only_blocked_when_known_unsupported() {
        let list = [("anthropic", "claude", "Claude", Some(&["text", "image"][..])), ("local", "tiny", "Tiny", Some(&["text"][..]))];
        assert!(model_supports_image_input(None, &list));
        assert!(model_supports_image_input(Some(("anthropic", "claude")), &list));
        assert!(!model_supports_image_input(Some(("local", "tiny")), &list));
        // An unknown model, or one with no modality info, never blocks.
        assert!(model_supports_image_input(Some(("other", "m")), &list));
        let unknown = [("local", "mystery", "Mystery", None)];
        assert!(model_supports_image_input(Some(("local", "mystery")), &unknown));

        assert_eq!(model_scope_warning_title(0), None);
        assert_eq!(model_scope_warning_title(1), Some("chat.modelScopeWarning"));
        assert_eq!(model_scope_warning_title(3), Some("chat.modelScopeWarnings"));
        assert_eq!(message("chat.modelScopeWarning"), Some("Model scope warning"));
        assert_eq!(message("chat.modelError"), Some("Model error"));
    }

    #[test]
    fn queued_rows_and_the_palette() {
        assert_eq!(QueuedMessageKind::Steer.as_str(), "steer");
        assert_eq!(QueuedMessageKind::FollowUp.as_str(), "follow-up");
        assert!(QueuedMessageKind::Steer.uses_accent());
        assert!(!QueuedMessageKind::FollowUp.uses_accent());

        let shell = palette_shell_style();
        assert_eq!(shell.z_index, 120);
        assert_eq!(shell.bottom_offset, 8.0);
        assert_eq!(shell.border_radius, 8.0);
        let header = palette_header_style();
        assert_eq!(header.padding, "8px 10px");
        assert_eq!(header.font_size, 11.0);
        let active = palette_card_style(true);
        assert_eq!(active.border, "var(--accent)");
        assert_eq!(active.background, "var(--bg-selected)");
        let idle = palette_card_style(false);
        assert_eq!(idle.border, "var(--border)");
        assert_eq!(idle.shadow, "none");
        assert_eq!(idle.border_radius, 7.0);
    }
}

// ---------------------------------------------------------------------------
// The composer's attachments, textarea, menus and keys.

/// `MAX_ATTACHED_IMAGES` (lib/image-attachments.ts): one draft's images.
pub const MAX_ATTACHED_IMAGES: usize = 10;
/// `MAX_ATTACHED_IMAGE_BYTES`: 10 MB per image.
pub const MAX_ATTACHED_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
/// `AT_RESULT_LIMIT` (lib/file-fuzzy.ts): the rows the @ menu shows.
pub const AT_RESULT_LIMIT: usize = 20;
/// `HASH_RESULT_LIMIT` (lib/session-fuzzy.ts).
pub const HASH_RESULT_LIMIT: usize = 20;
/// `COMPOSER_MAX_HEIGHT` (lib/composer-textarea.ts): the composer grows to a
/// fifth of the viewport, and never below 200px.
pub const COMPOSER_MAX_HEIGHT: &str = "max(200px, calc(var(--app-viewport-height, 100dvh) * 0.3))";

/// A file offered to the composer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedFile {
    pub mime: String,
    pub size: u64,
}

/// `processImageFiles`' filter: a compact composer takes no attachments, and
/// only images within the size cap, up to the slots still free (counting the
/// reads in flight), are read.
pub fn acceptable_image_files(files: &[AttachedFile], attached: usize, pending: usize, compact: bool) -> Vec<usize> {
    if compact {
        return Vec::new();
    }
    let remaining = MAX_ATTACHED_IMAGES.saturating_sub(attached).saturating_sub(pending);
    files
        .iter()
        .enumerate()
        .filter(|(_, file)| file.mime.starts_with("image/") && file.size <= MAX_ATTACHED_IMAGE_BYTES)
        .map(|(index, _)| index)
        .take(remaining)
        .collect()
}

/// `setAttachedImages`' acceptance step: reads that finished while the slots
/// filled up are dropped (and their previews revoked).
pub fn accepted_new_images(current: usize, new_images: usize) -> usize {
    new_images.min(MAX_ATTACHED_IMAGES.saturating_sub(current))
}

/// `resizeTextarea`: an empty draft resets the height so the placeholder fits;
/// a draft is fitted to the cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextareaResize {
    /// `height: auto; overflow-y: hidden`.
    Reset,
    /// `autoGrowTextarea`, which keeps the scrollbar once the text is clipped.
    Fit,
}

pub fn textarea_resize(has_value: bool) -> TextareaResize {
    if has_value {
        TextareaResize::Fit
    } else {
        TextareaResize::Reset
    }
}

/// A row's rectangle, for the slash menu's arrow-key geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// `getNextSlashIndex`: left/right step by one; up/down pick the nearest row
/// above (below) the active one, scoring the vertical gap a thousand times
/// over the horizontal one so a row in the next column never wins. A row less
/// than 4px away in the chosen direction is not a candidate. With no geometry
/// the index simply steps.
pub fn next_slash_index(direction: &str, rects: &[RowRect], active: usize) -> usize {
    let last = rects.len().saturating_sub(1);
    if rects.is_empty() {
        return 0;
    }
    match direction {
        "left" => return active.saturating_sub(1),
        "right" => return (active + 1).min(last),
        _ => {}
    }
    let down = direction == "down";
    let step = |active: usize| if down { (active + 1).min(last) } else { active.saturating_sub(1) };
    let Some(current) = rects.get(active) else {
        return step(active);
    };
    let current_x = current.left + current.width / 2.0;
    let current_y = current.top + current.height / 2.0;
    let mut best: Option<(usize, f64)> = None;
    for (index, rect) in rects.iter().enumerate() {
        if index == active {
            continue;
        }
        let candidate_y = rect.top + rect.height / 2.0;
        let vertical = candidate_y - current_y;
        if if down { vertical <= 4.0 } else { vertical >= -4.0 } {
            continue;
        }
        let candidate_x = rect.left + rect.width / 2.0;
        let score = vertical.abs() * 1000.0 + (candidate_x - current_x).abs();
        if best.map(|(_, best_score)| score < best_score).unwrap_or(true) {
            best = Some((index, score));
        }
    }
    best.map(|(index, _)| index).unwrap_or_else(|| step(active))
}

/// `atTokenKey`/`hashTokenKey`: a token's identity, so the menu reopens when
/// the token moves, gains quotes or changes text, and not on every keystroke.
pub fn at_token_key(start: usize, quoted: bool, query: &str) -> String {
    format!("{}:{}:{}", start, if quoted { 1 } else { 0 }, query)
}

pub fn hash_token_key(start: usize, query: &str) -> String {
    format!("{}:{}", start, query)
}

/// `showCompletionMenu` (lib/composer-menus.ts): a bare `/` or `#` may show an
/// empty catalogue; once a query is typed, a settled miss is ordinary draft
/// text and the menu closes.
pub fn completion_menu_shown(query: Option<&str>, count: usize, loading: bool) -> bool {
    match query {
        None => false,
        Some("") => true,
        Some(_) => loading || count > 0,
    }
}

/// `needsServerSearch`: only a truncated client index needs the server to rank
/// a query, and never for a path query (the index holds this cwd only).
pub fn needs_server_search(at_path_query: Option<&str>, at_query_text: Option<&str>, index_truncated: bool, index_is_cwd: bool) -> bool {
    at_path_query.is_none()
        && at_query_text.map(|text| !text.is_empty()).unwrap_or(false)
        && index_truncated
        && index_is_cwd
}

/// `atMatchCountCapped`: a listing's own answer counts every match; only the
/// server's cap makes the count a lower bound.
pub fn at_match_count_capped(at_path_query: Option<&str>, listing_truncated: bool) -> bool {
    at_path_query.is_some() && listing_truncated
}

/// `composerKeyAction`'s actions, as `handleKeyDown` dispatches them. `Native`
/// keeps the browser's own behaviour (and still lets Tab nest a list item).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposerAction {
    Native,
    Prevent,
    DismissArgumentCompletion,
    SelectArgumentCompletion(usize),
    ApplyArgumentCompletion(usize),
    SelectHistory(usize),
    CloseHistory,
    ApplyHistory(usize),
    OpenHistory,
    MoveSlash(&'static str),
    CloseSlash,
    ApplySlash,
    SendSlash,
    SelectAt(usize),
    CloseAt,
    ApplyAt(usize),
    SelectHash(usize),
    CloseHash,
    ApplyHash(usize),
    Abort,
    Queue(QueuedMessageKind),
    Send,
}

impl ComposerAction {
    /// Every action but `native` calls `preventDefault`.
    pub fn prevents_default(&self) -> bool {
        *self != ComposerAction::Native
    }
}

/// The actions a key can produce, for the dispatch table's completeness.
pub fn composer_actions() -> Vec<ComposerAction> {
    vec![
        ComposerAction::Native,
        ComposerAction::Prevent,
        ComposerAction::DismissArgumentCompletion,
        ComposerAction::SelectArgumentCompletion(0),
        ComposerAction::ApplyArgumentCompletion(0),
        ComposerAction::SelectHistory(0),
        ComposerAction::CloseHistory,
        ComposerAction::ApplyHistory(0),
        ComposerAction::OpenHistory,
        ComposerAction::MoveSlash("down"),
        ComposerAction::CloseSlash,
        ComposerAction::ApplySlash,
        ComposerAction::SendSlash,
        ComposerAction::SelectAt(0),
        ComposerAction::CloseAt,
        ComposerAction::ApplyAt(0),
        ComposerAction::SelectHash(0),
        ComposerAction::CloseHash,
        ComposerAction::ApplyHash(0),
        ComposerAction::Abort,
        ComposerAction::Queue(QueuedMessageKind::Steer),
        ComposerAction::Queue(QueuedMessageKind::FollowUp),
        ComposerAction::Send,
    ]
}

#[cfg(test)]
mod composer_tests {
    use super::*;

    #[test]
    fn image_attachments_follow_the_caps() {
        assert_eq!(MAX_ATTACHED_IMAGES, 10);
        assert_eq!(MAX_ATTACHED_IMAGE_BYTES, 10_485_760);
        let files = vec![
            AttachedFile { mime: "image/png".into(), size: 1_000 },
            AttachedFile { mime: "text/plain".into(), size: 10 },
            AttachedFile { mime: "image/jpeg".into(), size: MAX_ATTACHED_IMAGE_BYTES + 1 },
            AttachedFile { mime: "image/webp".into(), size: 2_000 },
        ];
        // Only the images within the cap, in order.
        assert_eq!(acceptable_image_files(&files, 0, 0, false), vec![0, 3]);
        // A compact composer takes none.
        assert!(acceptable_image_files(&files, 0, 0, true).is_empty());
        // Slots already used, and reads in flight, are not offered again.
        assert_eq!(acceptable_image_files(&files, 9, 0, false), vec![0]);
        assert!(acceptable_image_files(&files, 10, 0, false).is_empty());
        assert_eq!(acceptable_image_files(&files, 0, 1, false), vec![0, 3]);
        // Finished reads that no longer fit are dropped.
        assert_eq!(accepted_new_images(0, 3), 3);
        assert_eq!(accepted_new_images(9, 3), 1);
        assert_eq!(accepted_new_images(10, 3), 0);
    }

    #[test]
    fn the_textarea_resets_when_empty() {
        assert_eq!(textarea_resize(false), TextareaResize::Reset);
        assert_eq!(textarea_resize(true), TextareaResize::Fit);
        assert_eq!(COMPOSER_MAX_HEIGHT, "max(200px, calc(var(--app-viewport-height, 100dvh) * 0.3))");
    }

    #[test]
    fn slash_arrows_step_without_geometry() {
        assert_eq!(next_slash_index("down", &[], 0), 0);
        assert_eq!(next_slash_index("left", &[], 3), 0);
        // Left and right step by one and clamp.
        assert_eq!(next_slash_index("left", &[], 3), 0);
    }

    #[test]
    fn slash_arrows_pick_the_nearest_row() {
        // Three rows stacked; the middle one is active.
        let rects = [
            RowRect { left: 0.0, top: 0.0, width: 100.0, height: 20.0 },
            RowRect { left: 0.0, top: 24.0, width: 100.0, height: 20.0 },
            RowRect { left: 0.0, top: 48.0, width: 100.0, height: 20.0 },
        ];
        assert_eq!(next_slash_index("down", &rects, 1), 2);
        assert_eq!(next_slash_index("up", &rects, 1), 0);
        assert_eq!(next_slash_index("left", &rects, 2), 1);
        assert_eq!(next_slash_index("right", &rects, 0), 1);
        // The last row's down steps nowhere, and the first row's up likewise.
        assert_eq!(next_slash_index("down", &rects, 2), 2);
        assert_eq!(next_slash_index("up", &rects, 0), 0);
        // A row less than 4px below the active one is not a candidate: the
        // fallback step wins.
        let tight = [
            RowRect { left: 0.0, top: 0.0, width: 100.0, height: 20.0 },
            RowRect { left: 0.0, top: 22.0, width: 100.0, height: 20.0 },
        ];
        assert_eq!(next_slash_index("down", &tight, 0), 1);
        // A wider vertical gap beats a nearer column.
        let columns = [
            RowRect { left: 0.0, top: 0.0, width: 100.0, height: 20.0 },
            RowRect { left: 0.0, top: 100.0, width: 100.0, height: 20.0 },
            RowRect { left: 0.0, top: 4.0, width: 100.0, height: 20.0 },
        ];
        assert_eq!(next_slash_index("down", &columns, 0), 1);
    }

    #[test]
    fn token_keys_and_menu_visibility() {
        assert_eq!(at_token_key(3, false, "src"), "3:0:src");
        assert_eq!(at_token_key(0, true, "a b"), "0:1:a b");
        assert_eq!(hash_token_key(7, "fix"), "7:fix");
        // A bare token shows the catalogue; a settled miss closes the menu.
        assert!(!completion_menu_shown(None, 5, false));
        assert!(completion_menu_shown(Some(""), 0, false));
        assert!(completion_menu_shown(Some("src"), 0, true));
        assert!(completion_menu_shown(Some("src"), 2, false));
        assert!(!completion_menu_shown(Some("src"), 0, false));
    }

    #[test]
    fn the_index_search_rules() {
        assert!(needs_server_search(None, Some("src"), true, true));
        assert!(!needs_server_search(None, Some("src"), false, true));
        // A path query never reads the truncated index.
        assert!(!needs_server_search(Some("../x"), Some("../x"), true, true));
        // Another cwd's index is not this composer's.
        assert!(!needs_server_search(None, Some("src"), true, false));
        assert!(!needs_server_search(None, Some(""), true, true));
        assert!(!needs_server_search(None, None, true, true));

        assert!(at_match_count_capped(Some("../"), true));
        assert!(!at_match_count_capped(Some("../"), false));
        assert!(!at_match_count_capped(None, true));
        assert_eq!(AT_RESULT_LIMIT, 20);
        assert_eq!(HASH_RESULT_LIMIT, 20);
    }

    #[test]
    fn every_key_action_dispatches() {
        let actions = composer_actions();
        assert_eq!(actions.len(), 23);
        assert_eq!(actions.iter().filter(|action| !action.prevents_default()).count(), 1);
        assert!(!ComposerAction::Native.prevents_default());
        assert!(ComposerAction::Send.prevents_default());
        assert!(ComposerAction::Queue(QueuedMessageKind::FollowUp).prevents_default());
        // The two queue actions differ.
        assert_ne!(actions[20], actions[21]);
        assert_eq!(actions[20], ComposerAction::Queue(QueuedMessageKind::Steer));
    }
}

// ---------------------------------------------------------------------------
// The slash palette's query and the send gate.

/// `slashQuery`: the draft starts with a slash and has no space yet, so the
/// slash palette filters on what follows it. `/Users/` from the @ menu keeps
/// its slash while that menu goes on inside the token. A compact composer has
/// no palette.
pub fn slash_query(value: &str, compact: bool, at_folder_active: bool) -> Option<String> {
    if compact || at_folder_active {
        return None;
    }
    let rest = value.strip_prefix('/')?;
    if rest.contains(|character: char| character.is_whitespace()) {
        return None;
    }
    Some(rest.to_lowercase())
}

/// `slashCommandCountLabel`: one command reads "1 command", several
/// "{count} commands", and a query switches to matches.
pub fn slash_command_count(count: usize, has_query: bool) -> Option<(String, Option<usize>)> {
    match (count, has_query) {
        (1, false) => Some(("chat.command".to_string(), None)),
        (1, true) => Some(("chat.match".to_string(), None)),
        (_, false) => Some(("chat.commands".to_string(), Some(count))),
        (_, true) => Some(("chat.matches".to_string(), Some(count))),
    }
}

/// `slashCommandCountLabel`'s text.
pub fn slash_command_count_label(count: usize, has_query: bool) -> Option<String> {
    let (key, params) = slash_command_count(count, has_query)?;
    let template = message(&key)?;
    Some(match params {
        Some(count) => crate::lib::lib_i18n_format::interpolate_message(template, &[("count", &count.to_string())]),
        None => template.to_string(),
    })
}

/// `canQueueStreamingMessage`: a message can be queued while a run is going
/// when it carries text, an image or a session reference.
pub fn can_queue_streaming_message(has_text: bool, images: usize, references: usize) -> bool {
    has_text || images > 0 || references > 0
}

/// `showImageUnsupportedWarning`: warn when images are attached but the
/// selected model is known not to accept image input, including a resolved
/// default. Unknown models stay silent, and a dismissed warning stays away
/// until the images are gone.
pub fn show_image_unsupported_warning(images: usize, model_supports_images: bool, dismissed: bool) -> bool {
    images > 0 && !model_supports_images && !dismissed
}

#[cfg(test)]
mod slash_tests {
    use super::*;

    #[test]
    fn the_slash_query() {
        assert_eq!(slash_query("/mod", false, false), Some("mod".to_string()));
        assert_eq!(slash_query("/MOD", false, false), Some("mod".to_string()));
        assert_eq!(slash_query("/", false, false), Some(String::new()));
        // A space ends the command name.
        assert_eq!(slash_query("/model gpt", false, false), None);
        // Ordinary draft text.
        assert_eq!(slash_query("hello", false, false), None);
        assert_eq!(slash_query("", false, false), None);
        // `/Users/` is an @ folder token: no palette, and no palette in a
        // compact composer.
        assert_eq!(slash_query("/Users/", false, true), None);
        assert_eq!(slash_query("/mod", true, false), None);
    }

    #[test]
    fn the_slash_count_label() {
        assert_eq!(slash_command_count(1, false), Some(("chat.command".to_string(), None)));
        assert_eq!(slash_command_count(1, true), Some(("chat.match".to_string(), None)));
        assert_eq!(slash_command_count(4, false), Some(("chat.commands".to_string(), Some(4))));
        assert_eq!(slash_command_count(0, true), Some(("chat.matches".to_string(), Some(0))));
        assert_eq!(slash_command_count_label(1, false).as_deref(), Some("1 command"));
        assert_eq!(slash_command_count_label(1, true).as_deref(), Some("1 match"));
        assert_eq!(slash_command_count_label(3, false).as_deref(), Some("3 commands"));
        assert_eq!(slash_command_count_label(3, true).as_deref(), Some("3 matches"));
    }

    #[test]
    fn the_queue_and_image_gate() {
        assert!(!can_queue_streaming_message(false, 0, 0));
        assert!(can_queue_streaming_message(true, 0, 0));
        assert!(can_queue_streaming_message(false, 1, 0));
        assert!(can_queue_streaming_message(false, 0, 1));

        assert!(!show_image_unsupported_warning(0, false, false));
        assert!(show_image_unsupported_warning(1, false, false));
        assert!(!show_image_unsupported_warning(1, true, false));
        assert!(!show_image_unsupported_warning(1, false, true));
    }
}

// ---------------------------------------------------------------------------
// The argument completion's requests.

/// The delay before asking for argument completions.
pub const ARGUMENT_COMPLETION_DELAY_MS: u64 = 100;

/// Whether a keystroke should ask for argument completions: a handler, a
/// draft, no extension UI, no composition, a selection at rest, and a caret
/// inside a slash command an extension completes. A suppressed snapshot asks
/// again only once the text moves on.
pub fn argument_completion_should_request(input: &ArgumentCompletionInput) -> bool {
    if !input.has_handler || !input.has_draft_key || input.extension_ui_open || input.composing || !input.has_textarea {
        return false;
    }
    if input.snapshot_suppressed || !input.selection_collapsed {
        return false;
    }
    input.target_command_completable
}

/// What a keystroke knows when it decides to ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArgumentCompletionInput {
    pub has_handler: bool,
    pub has_draft_key: bool,
    pub extension_ui_open: bool,
    pub composing: bool,
    pub has_textarea: bool,
    pub snapshot_suppressed: bool,
    pub selection_collapsed: bool,
    pub target_command_completable: bool,
}

/// `ownsArgumentCompletionRequest`: the answer belongs to the request still in
/// flight, so a later request's answer never shows under an older snapshot.
pub fn owns_argument_completion_request(request_id: u64, current_request_id: u64, controller_is_current: bool) -> bool {
    request_id == current_request_id && controller_is_current
}

/// Whether an answer may be shown: it is its request's, nothing was aborted,
/// no composition started, and the text and caret are still the ones asked
/// about.
pub fn argument_completion_accepts(is_current_request: bool, aborted: bool, composing: bool, result_snapshot_is_current: bool) -> bool {
    is_current_request && !aborted && !composing && result_snapshot_is_current
}

/// `applyArgumentCompletion`: only a completion whose snapshot still matches
/// the caret's own text, with the caret at rest, is applied.
pub fn argument_completion_applicable(stored_snapshot: Option<&str>, snapshot: &str, collapsed: bool, has_target: bool) -> bool {
    stored_snapshot == Some(snapshot) && collapsed && has_target
}

#[cfg(test)]
mod argument_tests {
    use super::*;

    #[test]
    fn when_to_ask_for_arguments() {
        let ready = ArgumentCompletionInput {
            has_handler: true,
            has_draft_key: true,
            extension_ui_open: false,
            composing: false,
            has_textarea: true,
            snapshot_suppressed: false,
            selection_collapsed: true,
            target_command_completable: true,
        };
        assert!(argument_completion_should_request(&ready));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { has_handler: false, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { has_draft_key: false, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { extension_ui_open: true, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { composing: true, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { has_textarea: false, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { snapshot_suppressed: true, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { selection_collapsed: false, ..ready }));
        assert!(!argument_completion_should_request(&ArgumentCompletionInput { target_command_completable: false, ..ready }));
    }

    #[test]
    fn whose_answer_shows() {
        assert!(owns_argument_completion_request(3, 3, true));
        assert!(!owns_argument_completion_request(2, 3, true));
        assert!(!owns_argument_completion_request(3, 3, false));

        assert!(argument_completion_accepts(true, false, false, true));
        assert!(!argument_completion_accepts(false, false, false, true));
        assert!(!argument_completion_accepts(true, true, false, true));
        assert!(!argument_completion_accepts(true, false, true, true));
        assert!(!argument_completion_accepts(true, false, false, false));

        assert!(argument_completion_applicable(Some("s"), "s", true, true));
        assert!(!argument_completion_applicable(None, "s", true, true));
        assert!(!argument_completion_applicable(Some("s"), "t", true, true));
        assert!(!argument_completion_applicable(Some("s"), "s", false, true));
        assert!(!argument_completion_applicable(Some("s"), "s", true, false));
        assert_eq!(ARGUMENT_COMPLETION_DELAY_MS, 100);
    }
}

// ---------------------------------------------------------------------------
// The composer's token menus (`useTokenMenu`).

/// A menu that follows a token in the draft (`/command`, `@file`,
/// `#session`): it opens whenever the token appears or changes, Esc closes it
/// until the token changes again, and a new token selects its first row. The
/// menu is derived from the token in the same render, so it never shows a
/// frame behind the draft; the selection stays within the rows there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenMenuState {
    /// The token this state is for; any other token starts afresh.
    pub key: Option<String>,
    pub open: bool,
    pub index: usize,
}

impl TokenMenuState {
    /// `freshState`: a token opens the menu on its first row; no token leaves
    /// it closed.
    pub fn fresh(key: Option<&str>) -> Self {
        TokenMenuState { key: key.map(str::to_string), open: key.is_some(), index: 0 }
    }

    /// The state after a render with this token and this many rows: a changed
    /// token starts afresh, and fewer rows than the selection move it to the
    /// last one. The move is kept, so rows that come back later leave the
    /// selection where it is.
    pub fn with_token(&self, token_key: Option<&str>, item_count: usize) -> Self {
        let mut state = if self.key.as_deref() == token_key { self.clone() } else { TokenMenuState::fresh(token_key) };
        let last = item_count.saturating_sub(1);
        if state.index > last {
            state.index = last;
        }
        state
    }

    pub fn select(&mut self, index: usize) {
        self.index = index;
    }

    /// Closes the menu until the token changes.
    pub fn close(&mut self) {
        self.open = false;
    }
}

#[cfg(test)]
mod token_menu_tests {
    use super::*;

    #[test]
    fn a_token_opens_and_closes() {
        let closed = TokenMenuState::fresh(None);
        assert!(!closed.open);
        let open = TokenMenuState::fresh(Some("0:0:src"));
        assert!(open.open);
        assert_eq!(open.index, 0);
    }

    #[test]
    fn a_changed_token_starts_afresh() {
        let mut state = TokenMenuState::fresh(Some("a"));
        state.select(2);
        state.close();
        assert!(!state.open);
        // The same token keeps the closed menu and the selection.
        let same = state.with_token(Some("a"), 5);
        assert!(!same.open);
        assert_eq!(same.index, 2);
        // Another token reopens on its first row.
        let other = state.with_token(Some("b"), 5);
        assert!(other.open);
        assert_eq!(other.index, 0);
        // No token: closed.
        let none = state.with_token(None, 5);
        assert!(!none.open);
    }

    #[test]
    fn the_selection_stays_within_the_rows() {
        let mut state = TokenMenuState::fresh(Some("a"));
        state.select(4);
        // Fewer rows than the selection: the last one.
        let fewer = state.with_token(Some("a"), 2);
        assert_eq!(fewer.index, 1);
        // No rows at all: 0.
        let none = state.with_token(Some("a"), 0);
        assert_eq!(none.index, 0);
        // The move is kept, so rows coming back leave it alone.
        let back = fewer.with_token(Some("a"), 9);
        assert_eq!(back.index, 1);
        // Selecting past the rows is clamped on the next render.
        let mut beyond = TokenMenuState::fresh(Some("a"));
        beyond.select(7);
        assert_eq!(beyond.with_token(Some("a"), 3).index, 2);
    }
}

// ---------------------------------------------------------------------------
// What the send button and the send key do (lib/composer-send.ts, whose rules
// the composer only passes the draft to).

/// `offersBuiltinSlashCommandWhileStreaming`: a built-in command that still
/// applies while a run is going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendDecision {
    /// Nothing to send: no text, no image, no reference.
    Nothing,
    /// A built-in command, which may hold the draft.
    Builtin,
    /// A `!` command with no image runs beside the run.
    BesideRun,
    /// Anything else while a run is going waits in the queue.
    Queue,
    /// A message is sent.
    Send,
}

/// `sendDraft`'s decision, once the built-in command has declined.
pub fn send_decision(message: &str, images: usize, references: usize, is_streaming: bool) -> SendDecision {
    let text = message.trim();
    if text.is_empty() && images == 0 && references == 0 {
        return SendDecision::Nothing;
    }
    if !is_streaming {
        return SendDecision::Send;
    }
    if text.starts_with('!') && images == 0 {
        SendDecision::BesideRun
    } else {
        SendDecision::Queue
    }
}

/// `sendDraft` clears the draft only when something leaves it: not for
/// nothing, and not for a message that only queued (the queue keeps its own
/// copy).
pub fn send_clears_draft(decision: SendDecision) -> bool {
    matches!(decision, SendDecision::Send | SendDecision::BesideRun)
}

#[cfg(test)]
mod send_tests {
    use super::*;

    #[test]
    fn what_the_send_button_does() {
        assert_eq!(send_decision("", 0, 0, false), SendDecision::Nothing);
        assert_eq!(send_decision("   ", 0, 0, false), SendDecision::Nothing);
        assert_eq!(send_decision("", 1, 0, false), SendDecision::Send);
        assert_eq!(send_decision("", 0, 1, false), SendDecision::Send);
        assert_eq!(send_decision("hi", 0, 0, false), SendDecision::Send);
    }

    #[test]
    fn the_streaming_rules() {
        // While a run is going, a bare `!` command runs beside it.
        assert_eq!(send_decision("!ls", 0, 0, true), SendDecision::BesideRun);
        // With an image, even a `!` message queues.
        assert_eq!(send_decision("!ls", 1, 0, true), SendDecision::Queue);
        // Anything else queues too.
        assert_eq!(send_decision("hi", 0, 0, true), SendDecision::Queue);
        // Nothing is still nothing.
        assert_eq!(send_decision("", 0, 0, true), SendDecision::Nothing);

        assert!(send_clears_draft(SendDecision::Send));
        assert!(send_clears_draft(SendDecision::BesideRun));
        assert!(!send_clears_draft(SendDecision::Queue));
        assert!(!send_clears_draft(SendDecision::Nothing));
        assert!(!send_clears_draft(SendDecision::Builtin));
    }
}

// ---------------------------------------------------------------------------
// Applying a menu's row to the draft.

/// `applyHashCompletion`: the `#query` leaves the draft and the chip takes its
/// place. The text goes by state rather than by typing, because a native edit
/// there raced the controlled value (the text came back on the next render).
pub fn hash_completion_text(value: &str, start: usize, caret: usize) -> (String, usize) {
    let start = start.min(value.len());
    let caret = caret.max(start).min(value.len());
    let next = format!("{}{}", &value[..start], &value[caret..]);
    (next, start)
}

/// A session reference's title: its name, else its first message, else its id.
pub fn session_reference_title(name: &str, first_message: &str, id: &str) -> String {
    if !name.is_empty() {
        name.to_string()
    } else if !first_message.is_empty() {
        first_message.to_string()
    } else {
        id.to_string()
    }
}

/// `applySlashCommand`: the draft becomes the command and a space, with the
/// caret after it.
pub fn slash_command_text(name: &str) -> String {
    format!("/{} ", name)
}

/// `applyHistoryInput`: an earlier input replaces the draft and every menu
/// closes; the caret goes to the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryApply {
    pub close_history: bool,
    pub close_at: bool,
    pub close_hash: bool,
    /// The history's selection starts again at the first row.
    pub reset_history_index: bool,
    /// The caret after applying.
    pub caret: usize,
}

pub fn history_apply(text: &str) -> HistoryApply {
    HistoryApply {
        close_history: true,
        close_at: true,
        close_hash: true,
        reset_history_index: true,
        caret: text.chars().count(),
    }
}

/// `sendToSideChat`: the draft goes to the side chat only with text, no
/// images and a side chat to send it to.
pub fn side_chat_send_allowed(has_text: bool, images: usize, has_side_chat: bool) -> bool {
    has_text && images == 0 && has_side_chat
}

/// `applyAtCompletion`: completing inside a quoted token replaces the closing
/// quote too, since the insertion brings its own.
pub fn at_completion_replace_end(caret: usize, quoted: bool, value_at_caret: Option<char>) -> usize {
    if quoted && value_at_caret == Some('"') {
        caret + 1
    } else {
        caret
    }
}

#[cfg(test)]
mod apply_tests {
    use super::*;

    #[test]
    fn a_session_chip_replaces_its_query() {
        let value = "look at #fix and this";
        let (next, caret) = hash_completion_text(value, 8, 12);
        assert_eq!(next, "look at  and this");
        assert_eq!(caret, 8);
        // A caret past the end is clamped, and so is a start past it.
        assert_eq!(hash_completion_text("ab #x", 100, 100).0, "ab #x");
        assert_eq!(hash_completion_text("#x", 0, 2), (String::new(), 0));

        assert_eq!(session_reference_title("Name", "first", "id"), "Name");
        assert_eq!(session_reference_title("", "first", "id"), "first");
        assert_eq!(session_reference_title("", "", "id"), "id");
    }

    #[test]
    fn a_command_and_an_earlier_input() {
        assert_eq!(slash_command_text("model"), "/model ");
        assert_eq!(slash_command_text(""), "/ ");

        let apply = history_apply("hello");
        assert!(apply.close_history && apply.close_at && apply.close_hash);
        assert!(apply.reset_history_index);
        assert_eq!(apply.caret, 5);

        assert!(!side_chat_send_allowed(false, 0, true));
        assert!(!side_chat_send_allowed(true, 1, true));
        assert!(!side_chat_send_allowed(true, 0, false));
        assert!(side_chat_send_allowed(true, 0, true));
    }

    #[test]
    fn a_quoted_at_token_takes_its_quote() {
        assert_eq!(at_completion_replace_end(4, true, Some('"')), 5);
        assert_eq!(at_completion_replace_end(4, true, Some('x')), 4);
        assert_eq!(at_completion_replace_end(4, false, Some('"')), 4);
        assert_eq!(at_completion_replace_end(4, true, None), 4);
    }
}

// ---------------------------------------------------------------------------
// The draft store (lib/composer-draft.ts, as this component keeps it).

/// The drafts `clearInput` drops: the current one, and the one the composer
/// still held before a key change, so a cleared draft never comes back when
/// the key returns.
pub fn drafts_cleared_by_clear_input(draft_key: Option<&str>, held_key: Option<&str>) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    if let Some(key) = draft_key {
        keys.push(key.to_string());
    }
    if let Some(held) = held_key {
        if Some(held) != draft_key {
            keys.push(held.to_string());
        }
    }
    keys
}

/// The draft a composer key shows when it is opened.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StoredDraft {
    pub value: String,
    pub images: Vec<String>,
    pub references: Vec<String>,
}

/// `clearInput`'s other work: the argument completion is invalidated (a new
/// request number, nothing in flight), both menus close, and the textarea's
/// height resets so the placeholder fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearInputState {
    pub close_at: bool,
    pub close_hash: bool,
    pub close_history: bool,
    pub reset_textarea_height: bool,
}

pub fn clear_input_state() -> ClearInputState {
    ClearInputState { close_at: true, close_hash: true, close_history: true, reset_textarea_height: true }
}

/// A key change: the draft held under the old key is saved, and the new key's
/// draft is loaded (empty when there is none). The old value comes from the
/// ref, since the effect that saves on every edit has not run for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftSwitch {
    /// The key whose draft is saved first.
    pub save_previous: Option<String>,
    /// The key whose draft is loaded.
    pub load: Option<String>,
    pub draft: StoredDraft,
    /// The argument completion is invalidated on every key change.
    pub invalidate_argument_completion: bool,
    pub close_at: bool,
    pub close_hash: bool,
    pub close_history: bool,
}

pub fn draft_switch(previous_key: Option<&str>, draft_key: Option<&str>, loaded: Option<StoredDraft>) -> Option<DraftSwitch> {
    if previous_key == draft_key {
        return None;
    }
    Some(DraftSwitch {
        save_previous: previous_key.map(str::to_string),
        load: draft_key.map(str::to_string),
        draft: loaded.unwrap_or_default(),
        invalidate_argument_completion: true,
        close_at: true,
        close_hash: true,
        close_history: true,
    })
}

/// Whether an edit is written back to the store: only while the composer still
/// holds the key it reads, so a stale effect never overwrites the draft now
/// showing.
pub fn draft_saves_while_held(draft_key: Option<&str>, held_key: Option<&str>) -> bool {
    match (draft_key, held_key) {
        (Some(key), Some(held)) => key == held,
        _ => false,
    }
}

#[cfg(test)]
mod draft_tests {
    use super::*;

    #[test]
    fn clearing_drops_both_drafts() {
        assert_eq!(drafts_cleared_by_clear_input(Some("s1"), Some("s1")), vec!["s1".to_string()]);
        assert_eq!(drafts_cleared_by_clear_input(Some("s2"), Some("s1")), vec!["s2".to_string(), "s1".to_string()]);
        assert_eq!(drafts_cleared_by_clear_input(None, Some("s1")), vec!["s1".to_string()]);
        assert!(drafts_cleared_by_clear_input(None, None).is_empty());

        let state = clear_input_state();
        assert!(state.close_at && state.close_hash && state.close_history && state.reset_textarea_height);
    }

    #[test]
    fn a_key_change_saves_and_loads() {
        // The same key changes nothing.
        assert_eq!(draft_switch(Some("s1"), Some("s1"), None), None);
        assert_eq!(draft_switch(None, None, None), None);

        let opened = draft_switch(None, Some("s1"), Some(StoredDraft { value: "hello".into(), ..StoredDraft::default() })).unwrap();
        assert_eq!(opened.save_previous, None);
        assert_eq!(opened.load.as_deref(), Some("s1"));
        assert_eq!(opened.draft.value, "hello");
        assert!(opened.invalidate_argument_completion);

        let switched = draft_switch(Some("s1"), Some("s2"), None).unwrap();
        assert_eq!(switched.save_previous.as_deref(), Some("s1"));
        assert_eq!(switched.load.as_deref(), Some("s2"));
        // A key with no stored draft starts empty.
        assert_eq!(switched.draft, StoredDraft::default());

        // Closing the composer loads nothing and saves what it held.
        let closed = draft_switch(Some("s1"), None, None).unwrap();
        assert_eq!(closed.save_previous.as_deref(), Some("s1"));
        assert_eq!(closed.load, None);
    }

    #[test]
    fn edits_go_back_only_while_the_key_is_held() {
        assert!(draft_saves_while_held(Some("s1"), Some("s1")));
        assert!(!draft_saves_while_held(Some("s2"), Some("s1")));
        assert!(!draft_saves_while_held(Some("s1"), None));
        assert!(!draft_saves_while_held(None, Some("s1")));
    }
}

// ---------------------------------------------------------------------------
// Pasting, picking files and the built-in command's lock
// (lib/composer-paste.ts, lib/composer-images.ts, lib/composer-send.ts).

/// `pasteIntoComposer`'s first decision: a clipboard with images attaches them
/// (a compact composer does not), anything else falls through to text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteRoute {
    /// `preventDefault`, read the image files, attach them.
    AttachImages,
    /// No image to take: the browser's own insertion, with the text fallback
    /// behind it.
    Text,
}

pub fn paste_route(compact: bool, has_image_items: bool) -> PasteRoute {
    if !compact && has_image_items {
        PasteRoute::AttachImages
    } else {
        PasteRoute::Text
    }
}

/// The text fallback after a paste: a dictation tool that pastes and then
/// restores the clipboard can write it during this event, and Chrome then
/// drops its own insertion. When no input followed the paste, the text the
/// event delivered is inserted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastedTextFallback {
    /// Where the insertion replaces.
    pub start: usize,
    pub end: usize,
    pub text: String,
}

pub fn pasted_text_fallback(has_text: bool, start: usize, end: usize, text: &str) -> Option<PastedTextFallback> {
    if !has_text {
        return None;
    }
    Some(PastedTextFallback { start, end, text: text.to_string() })
}

/// The fallback fires only while it is still the pending paste, and only when
/// nothing prevented the default (which would mean the browser did insert).
pub fn pasted_text_fallback_runs(is_pending: bool, default_prevented: bool, textarea_connected: bool) -> bool {
    is_pending && !default_prevented && textarea_connected
}

/// The HTML half: rich text's links become Markdown. `occurrence` counts how
/// many times the label appears before the link, so each link is replaced in
/// its own place.
pub fn pasted_link_occurrence(label: &str, text_before_link: &str) -> usize {
    if label.is_empty() {
        0
    } else {
        text_before_link.matches(label).count()
    }
}

/// Whether the HTML half runs at all: it needs both the HTML and the text.
pub fn paste_has_links(has_html: bool, has_text: bool) -> bool {
    has_html && has_text
}

/// `attachPickedFiles`: an `onAttachFiles` handler takes the whole file list
/// (any kind of file); otherwise only images are read. The input is cleared
/// either way, so the same file can be picked again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickedFilesRoute {
    /// `onAttachFiles(files)`.
    Attach,
    /// `processImageFiles(files)`.
    Images,
}

pub fn picked_files_route(has_attach_handler: bool) -> PickedFilesRoute {
    if has_attach_handler {
        PickedFilesRoute::Attach
    } else {
        PickedFilesRoute::Images
    }
}

/// `runLockedBuiltinCommand`'s first check: a built-in command runs only
/// without images, with a leading slash and a handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinCommandDecision {
    /// Not a built-in command: the draft is sent as a message.
    NotBuiltin,
    /// Another one still runs, so this one is reported as handled.
    AlreadyRunning,
    /// Run it, the composer locked until it settles.
    Run,
}

pub fn builtin_command_decision(images: usize, message: &str, has_handler: bool, pending: bool) -> BuiltinCommandDecision {
    if images > 0 || !message.starts_with('/') || !has_handler {
        return BuiltinCommandDecision::NotBuiltin;
    }
    if pending {
        BuiltinCommandDecision::AlreadyRunning
    } else {
        BuiltinCommandDecision::Run
    }
}

/// `canClearBuiltinCommandInput`: the draft is cleared after a command that
/// worked, only while it still holds what was submitted.
pub fn can_clear_builtin_command_input(image_count: usize, message: &str, submitted_message: &str) -> bool {
    image_count == 0 && message.trim() == submitted_message
}

/// The command stays in the composer while it runs, but it was already issued:
/// a reload meanwhile must not bring it back to be run again, so the stored
/// draft is held (and written back only after).
pub fn builtin_command_holds_draft(has_draft_key: bool) -> bool {
    has_draft_key
}

/// `builtinCommandFocusEffect` while the lock holds: a pointer press
/// elsewhere cancels the focus return, so the composer does not steal focus
/// back from where the user went.
pub fn builtin_focus_restore_cancelled(pressed_target_is_textarea: bool) -> bool {
    !pressed_target_is_textarea
}

/// Once the lock lifts: the textarea that had focus gets it back — but only
/// if it is still on the page, focus fell to the page itself, and no modal is
/// open (a dialog took the focus on purpose).
pub fn builtin_focus_restore(has_textarea: bool, textarea_connected: bool, active_is_body: bool, has_modal: bool) -> bool {
    has_textarea && textarea_connected && active_is_body && !has_modal
}

#[cfg(test)]
mod paste_tests {
    use super::*;

    #[test]
    fn pasting_images_attaches_them() {
        assert_eq!(paste_route(false, true), PasteRoute::AttachImages);
        // A compact composer takes no attachments.
        assert_eq!(paste_route(true, true), PasteRoute::Text);
        assert_eq!(paste_route(false, false), PasteRoute::Text);
        assert_eq!(picked_files_route(true), PickedFilesRoute::Attach);
        assert_eq!(picked_files_route(false), PickedFilesRoute::Images);
    }

    #[test]
    fn the_pasted_text_fallback() {
        assert_eq!(pasted_text_fallback(false, 0, 0, "x"), None);
        let fallback = pasted_text_fallback(true, 3, 5, "hi").unwrap();
        assert_eq!((fallback.start, fallback.end), (3, 5));
        assert_eq!(fallback.text, "hi");
        // It runs only while pending, unprevented and connected.
        assert!(pasted_text_fallback_runs(true, false, true));
        assert!(!pasted_text_fallback_runs(false, false, true));
        assert!(!pasted_text_fallback_runs(true, true, true));
        assert!(!pasted_text_fallback_runs(true, false, false));
    }

    #[test]
    fn pasted_links_and_markdown() {
        // The second "here" is replaced, not the first.
        assert_eq!(pasted_link_occurrence("here", "here and here and "), 2);
        assert_eq!(pasted_link_occurrence("", "anything"), 0);
        assert_eq!(pasted_link_occurrence("x", "no label"), 0);
        assert!(paste_has_links(true, true));
        assert!(!paste_has_links(true, false));
        assert!(!paste_has_links(false, true));
    }

    #[test]
    fn the_builtin_command_lock() {
        assert_eq!(builtin_command_decision(0, "/model", true, false), BuiltinCommandDecision::Run);
        // Images, no slash or no handler: an ordinary message.
        assert_eq!(builtin_command_decision(1, "/model", true, false), BuiltinCommandDecision::NotBuiltin);
        assert_eq!(builtin_command_decision(0, "model", true, false), BuiltinCommandDecision::NotBuiltin);
        assert_eq!(builtin_command_decision(0, "/model", false, false), BuiltinCommandDecision::NotBuiltin);
        // One at a time.
        assert_eq!(builtin_command_decision(0, "/model", true, true), BuiltinCommandDecision::AlreadyRunning);

        assert!(can_clear_builtin_command_input(0, " /model ", "/model"));
        assert!(!can_clear_builtin_command_input(0, "/model now", "/model"));
        assert!(!can_clear_builtin_command_input(1, "/model", "/model"));
        assert!(builtin_command_holds_draft(true));
        assert!(!builtin_command_holds_draft(false));
    }

    #[test]
    fn where_focus_goes_back() {
        // A pointer press elsewhere cancels the return.
        assert!(builtin_focus_restore_cancelled(false));
        assert!(!builtin_focus_restore_cancelled(true));
        // Only a textarea still on the page, focus on the page itself, and no
        // modal open.
        assert!(builtin_focus_restore(true, true, true, false));
        assert!(!builtin_focus_restore(false, true, true, false));
        assert!(!builtin_focus_restore(true, false, true, false));
        assert!(!builtin_focus_restore(true, true, false, false));
        assert!(!builtin_focus_restore(true, true, true, true));
    }
}

// ---------------------------------------------------------------------------
// The file index's cache, the textarea observer and the palette's lazy loads.

/// The file index is cached per cwd for this long; re-opening the @ menu
/// refreshes it cheaply, and typing nothing refetches.
pub const FILE_INDEX_CACHE_MS: i64 = 10_000;

/// Whether the @ menu reads the index again.
pub fn file_index_fetch_needed(meta_cwd: Option<&str>, meta_fetched_at: Option<i64>, cwd: &str, now: i64, fetching_cwd: Option<&str>) -> bool {
    if meta_cwd == Some(cwd) {
        if let Some(fetched_at) = meta_fetched_at {
            if now - fetched_at < FILE_INDEX_CACHE_MS {
                return false;
            }
        }
    }
    // A fetch for this cwd is already out.
    fetching_cwd != Some(cwd)
}

/// A failed index read leaves any previous index in place; the next open
/// retries, so the cache entry is forgotten.
pub fn file_index_failure_clears_meta() -> bool {
    true
}

/// The textarea's observer remeasures on a width change, and also when a lower
/// cap (a shorter viewport, a phone keyboard) clipped text the last fit had
/// shown without a scrollbar.
pub fn textarea_remeasure_needed(width_changed: bool, has_value: bool, overflow_hidden: bool, scroll_height: f64, client_height: f64) -> bool {
    let clipped = has_value && overflow_hidden && scroll_height > client_height;
    width_changed || clipped
}

/// The slash palette asks for its commands once, when the token first appears;
/// a failure lets the next keystroke ask again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LazyLoad {
    pub request: bool,
    /// Whether the request stays marked as asked.
    pub keep_requested: bool,
}

pub fn slash_commands_lazy_load(has_token: bool, already_requested: bool, has_loader: bool) -> LazyLoad {
    if !has_token {
        return LazyLoad { request: false, keep_requested: false };
    }
    if already_requested || !has_loader {
        return LazyLoad { request: false, keep_requested: already_requested };
    }
    LazyLoad { request: true, keep_requested: true }
}

/// Skill dormancy is read each time the palette opens, so toggles made in the
/// skills panel show on the next open; failures degrade silently to the
/// unannotated palette.
pub fn skill_dormancy_loads(palette_open: bool, has_cwd: bool) -> bool {
    palette_open && has_cwd
}

#[cfg(test)]
mod index_cache_tests {
    use super::*;

    #[test]
    fn the_file_index_cache() {
        assert_eq!(FILE_INDEX_CACHE_MS, 10_000);
        // Fresh cache: no fetch.
        assert!(!file_index_fetch_needed(Some("/p"), Some(1_000), "/p", 5_000, None));
        // Stale cache: fetch.
        assert!(file_index_fetch_needed(Some("/p"), Some(1_000), "/p", 20_000, None));
        // Another cwd's cache: fetch.
        assert!(file_index_fetch_needed(Some("/q"), Some(1_000), "/p", 5_000, None));
        assert!(file_index_fetch_needed(None, None, "/p", 5_000, None));
        // A fetch already out for this cwd: no second one.
        assert!(!file_index_fetch_needed(None, None, "/p", 5_000, Some("/p")));
        assert!(file_index_fetch_needed(None, None, "/p", 5_000, Some("/q")));
        assert!(file_index_failure_clears_meta());
    }

    #[test]
    fn when_the_textarea_is_remeasured() {
        // A width change always remeasures.
        assert!(textarea_remeasure_needed(true, false, true, 0.0, 0.0));
        // Same width, nothing clipped: no.
        assert!(!textarea_remeasure_needed(false, true, false, 300.0, 100.0));
        // Same width, but the cap clipped text the last fit showed: yes.
        assert!(textarea_remeasure_needed(false, true, true, 300.0, 100.0));
        // An empty draft is not clipped.
        assert!(!textarea_remeasure_needed(false, false, true, 300.0, 100.0));
    }

    #[test]
    fn the_lazy_loads() {
        // The first slash token asks.
        let first = slash_commands_lazy_load(true, false, true);
        assert!(first.request && first.keep_requested);
        // Not again while the token stays.
        assert!(!slash_commands_lazy_load(true, true, true).request);
        // No token: the flag resets.
        assert!(!slash_commands_lazy_load(false, true, true).keep_requested);
        // No loader: nothing to ask.
        assert!(!slash_commands_lazy_load(true, false, false).request);

        assert!(skill_dormancy_loads(true, true));
        assert!(!skill_dormancy_loads(true, false));
        assert!(!skill_dormancy_loads(false, true));
    }
}

// ---------------------------------------------------------------------------
// The composer's session references.

/// `MAX_SESSION_REFERENCES`: the chips one draft carries.
pub const MAX_SESSION_REFERENCES: usize = 8;

/// `canAddSessionReference`: a session joins the draft's chips while there is
/// room and it is not already there.
pub fn can_add_session_reference(current: &[String], id: &str) -> bool {
    current.len() < MAX_SESSION_REFERENCES && !current.iter().any(|reference| reference == id)
}

/// The chip added, or nothing when the session is already a chip or the draft
/// is full.
pub fn add_session_reference(current: &[String], id: &str) -> Option<Vec<String>> {
    if !can_add_session_reference(current, id) {
        return None;
    }
    Some(current.iter().cloned().chain(std::iter::once(id.to_string())).collect())
}

/// `removeSessionReference`: the chip goes; the rest keep their order.
pub fn remove_session_reference(current: &[String], id: &str) -> Vec<String> {
    current.iter().filter(|reference| *reference != id).cloned().collect()
}

/// `referenceTooltip`: the project folder and when the session last changed —
/// the two facts a title alone does not tell — or the title when neither is
/// known.
pub fn reference_tooltip(project: &str, updated: &str, title: &str) -> String {
    let joined = [project, updated]
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<&str>>()
        .join(" · ");
    if joined.is_empty() {
        title.to_string()
    } else {
        joined
    }
}

/// The project part of a reference's tooltip: the last segment of its cwd.
pub fn reference_project(cwd: Option<&str>) -> String {
    match cwd {
        None => String::new(),
        Some(cwd) => crate::components::session_sidebar::project_name_of(cwd),
    }
}

#[cfg(test)]
mod reference_tests {
    use super::*;

    #[test]
    fn adding_and_removing_chips() {
        assert_eq!(MAX_SESSION_REFERENCES, 8);
        assert!(can_add_session_reference(&[], "a"));
        assert!(!can_add_session_reference(&["a".to_string()], "a"));
        let full: Vec<String> = (0..MAX_SESSION_REFERENCES).map(|index| format!("s{}", index)).collect();
        assert!(!can_add_session_reference(&full, "new"));

        assert_eq!(add_session_reference(&[], "a"), Some(vec!["a".to_string()]));
        assert_eq!(add_session_reference(&["a".to_string()], "a"), None);
        assert_eq!(add_session_reference(&full, "new"), None);

        assert_eq!(
            remove_session_reference(&["a".to_string(), "b".to_string(), "a".to_string()], "a"),
            vec!["b".to_string()]
        );
        assert!(remove_session_reference(&[], "a").is_empty());
    }

    #[test]
    fn a_chips_tooltip() {
        assert_eq!(reference_tooltip("pi-web", "5m", "My session"), "pi-web · 5m");
        assert_eq!(reference_tooltip("pi-web", "", "My session"), "pi-web");
        assert_eq!(reference_tooltip("", "5m", "My session"), "5m");
        // Neither fact: the title alone.
        assert_eq!(reference_tooltip("", "", "My session"), "My session");
    }

    #[test]
    fn the_project_part_of_a_reference() {
        assert_eq!(reference_project(Some("/home/u/pi-web")), "pi-web");
        assert_eq!(reference_project(Some("/home/u/pi-web/")), "pi-web");
        assert_eq!(reference_project(None), "");
    }
}

// ---------------------------------------------------------------------------
// The `@` and `#` queries as the textarea changes.

/// `atPathQuery`: a token naming a directory as the filesystem has it (`../`,
/// `./`, `~/`, absolute) lists that directory on demand instead of filtering
/// the project index.
pub fn at_path_query(at_query_text: Option<&str>) -> Option<&str> {
    at_query_text.filter(|text| crate::lib::at_path::is_outside_cwd_path_query(text))
}

/// The file a pick inserted, kept so the query it left behind is not reopened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedFile {
    /// The text before the inserted name.
    pub before: String,
    /// The inserted name, with the trailing space the pick added.
    pub inserted: String,
}

/// `updateAtQuery`'s decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtQueryUpdate {
    /// No cwd: no index to list.
    Clear,
    /// The text is still exactly what the pick inserted, so the query stays
    /// closed.
    KeepClosed,
    /// Compute the query from the text before the cursor, seeded with the
    /// folder just picked when there was one.
    Next { seed: Option<PickedFile> },
}

pub fn at_query_update(cwd_present: bool, picked: Option<&PickedFile>, text_before_cursor: &str) -> AtQueryUpdate {
    if !cwd_present {
        return AtQueryUpdate::Clear;
    }
    if let Some(picked) = picked {
        let expected = format!("{}{} ", picked.before, picked.inserted);
        if text_before_cursor == expected {
            return AtQueryUpdate::KeepClosed;
        }
    }
    AtQueryUpdate::Next { seed: picked.cloned() }
}

/// `updateHashQuery`: the `#` query of the text before the cursor.
pub fn update_hash_query(text_before_cursor: &str) -> Option<String> {
    crate::lib::session_fuzzy::extract_hash_query(text_before_cursor).map(|found| found.query)
}

/// Where the cursor is taken to be when the textarea has none: the end of the
/// text.
pub fn query_position(cursor: Option<usize>, text_len: usize) -> usize {
    cursor.unwrap_or(text_len)
}

#[cfg(test)]
mod query_tests {
    use super::*;

    #[test]
    fn a_pick_keeps_its_query_closed() {
        let picked = PickedFile { before: "see @src/".into(), inserted: "main.rs".into() };
        // Still exactly what the pick inserted: nothing to reopen.
        assert_eq!(at_query_update(true, Some(&picked), "see @src/main.rs "), AtQueryUpdate::KeepClosed);
        // Typed further: the query is computed again, seeded with the folder.
        assert_eq!(
            at_query_update(true, Some(&picked), "see @src/main.rs and @"),
            AtQueryUpdate::Next { seed: Some(picked.clone()) }
        );
        // No pick: computed from the text.
        assert_eq!(at_query_update(true, None, "see @src/ma"), AtQueryUpdate::Next { seed: None });
        // No cwd: no index at all.
        assert_eq!(at_query_update(false, Some(&picked), "see @src/"), AtQueryUpdate::Clear);
        assert_eq!(at_query_update(false, None, ""), AtQueryUpdate::Clear);
    }

    #[test]
    fn the_hash_query_and_the_path_query() {
        assert_eq!(update_hash_query("see #agent").as_deref(), Some("agent"));
        assert_eq!(update_hash_query("# heading"), None);
        assert_eq!(at_path_query(Some("../x")), Some("../x"));
        assert_eq!(at_path_query(Some("~/x")), Some("~/x"));
        assert_eq!(at_path_query(Some("./src")), Some("./src"));
        assert_eq!(at_path_query(Some("src")), None);
        assert_eq!(at_path_query(None), None);
        assert_eq!(query_position(None, 5), 5);
        assert_eq!(query_position(Some(2), 5), 2);
    }
}

// ---------------------------------------------------------------------------
// Sending while a run streams: `queueDraft` (lib/composer-send.ts).

/// What sending while the run streams does with the draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueuePlan {
    /// Nothing to send: no text and no images.
    Nothing,
    /// The composer's own send path (`handleSend`) — a shell command is never
    /// steered into the run as text.
    Send,
    /// The built-in handler takes it. `then_queue` is the bare `/mcp` case: it
    /// is sent as before when no built-in extension owns it.
    RunBuiltin { message: String, then_queue: bool },
    /// Queued for the run.
    Queue {
        message: String,
        /// Through `onPromptWithStreamingBehavior` (`/`-commands), rather than
        /// the steer/follow-up handler.
        via_prompt: bool,
        /// `"steer"` or `"followUp"`.
        streaming_behavior: &'static str,
        unlock_audio: bool,
    },
}

/// `queueDraft`: the order of the checks is the behaviour —
/// 1. nothing to send (no text, no images),
/// 2. `!` without images goes to the composer's send,
/// 3. a built-in that may run while streaming,
/// 4. a bare `/mcp` (the settings pane, else queued),
/// 5. otherwise queued, `/`-commands through the streaming behaviour.
pub fn queue_draft_plan(
    mode: &str,
    text: &str,
    message: &str,
    has_images: bool,
    has_builtin: bool,
    has_prompt_with_streaming: bool,
) -> QueuePlan {
    let trimmed = text.trim();
    let message = message.to_string();
    if trimmed.is_empty() && !has_images {
        return QueuePlan::Nothing;
    }
    if trimmed.starts_with('!') && !has_images {
        return QueuePlan::Send;
    }
    if !has_images
        && has_builtin
        && crate::lib::composer_slash_commands::can_run_builtin_while_streaming(&message)
    {
        return QueuePlan::RunBuiltin { message, then_queue: false };
    }
    if !has_images && has_builtin && crate::lib::mcp_command::is_bare_mcp_command(&message) {
        return QueuePlan::RunBuiltin { message, then_queue: true };
    }
    let via_prompt = message.starts_with('/') && has_prompt_with_streaming;
    QueuePlan::Queue {
        message,
        via_prompt,
        streaming_behavior: if mode == "steer" { "steer" } else { "followUp" },
        unlock_audio: true,
    }
}

/// `removeImage`: the image goes and its preview is revoked — the same list,
/// and the one removed so its URL can be released.
pub fn remove_image_at<T: Clone>(images: &[T], index: usize) -> (Vec<T>, Option<T>) {
    let mut next = images.to_vec();
    if index < next.len() {
        let removed = next.remove(index);
        (next, Some(removed))
    } else {
        (next, None)
    }
}

/// `clearImages`: every preview is revoked.
pub fn clear_images<T>(images: &[T]) -> (Vec<T>, usize) {
    (Vec::new(), images.len())
}

/// `handleInput`: the paste pending a tick is done with, and the textarea grows
/// to its text.
pub fn handle_input_clears_pending_paste() -> bool {
    true
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    fn plan(mode: &str, text: &str, images: bool, builtin: bool, streaming: bool) -> QueuePlan {
        queue_draft_plan(mode, text, text, images, builtin, streaming)
    }

    #[test]
    fn nothing_to_send() {
        assert_eq!(plan("steer", "", false, true, true), QueuePlan::Nothing);
        assert_eq!(plan("steer", "   ", false, true, true), QueuePlan::Nothing);
        // An image alone is something to send.
        assert!(matches!(plan("steer", "", true, true, true), QueuePlan::Queue { .. }));
    }

    #[test]
    fn a_shell_command_goes_to_send() {
        assert_eq!(plan("steer", "!ls", false, true, true), QueuePlan::Send);
        // With an image it is a normal message.
        assert!(matches!(plan("steer", "!ls", true, true, true), QueuePlan::Queue { .. }));
    }

    #[test]
    fn builtins_run_while_streaming() {
        // `/session` may run while a run streams.
        assert_eq!(
            plan("followup", "/session", false, true, true),
            QueuePlan::RunBuiltin { message: "/session".into(), then_queue: false }
        );
        // A bare `/mcp` is tried and queued when no extension owns it.
        assert_eq!(
            plan("steer", "/mcp", false, true, true),
            QueuePlan::RunBuiltin { message: "/mcp".into(), then_queue: true }
        );
        // With no built-in handler it is queued like anything else.
        assert!(matches!(plan("steer", "/mcp", false, false, true), QueuePlan::Queue { via_prompt: true, .. }));
        // An image keeps it a message.
        assert!(matches!(plan("steer", "/mcp", true, true, true), QueuePlan::Queue { .. }));
    }

    #[test]
    fn queued_for_the_run() {
        assert_eq!(
            plan("steer", "hello", false, true, true),
            QueuePlan::Queue { message: "hello".into(), via_prompt: false, streaming_behavior: "steer", unlock_audio: true }
        );
        assert_eq!(
            plan("followup", "hello", false, true, true),
            QueuePlan::Queue { message: "hello".into(), via_prompt: false, streaming_behavior: "followUp", unlock_audio: true }
        );
        // A `/`-command goes through the streaming behaviour when the handler
        // takes it.
        assert_eq!(
            plan("followup", "/compact", false, false, true),
            QueuePlan::Queue { message: "/compact".into(), via_prompt: true, streaming_behavior: "followUp", unlock_audio: true }
        );
        assert!(!matches!(plan("followup", "/compact", false, false, false), QueuePlan::Queue { via_prompt: true, .. }));
    }

    #[test]
    fn the_images() {
        let (next, removed) = remove_image_at(&["a", "b", "c"], 1);
        assert_eq!(next, vec!["a", "c"]);
        assert_eq!(removed, Some("b"));
        let (next, removed) = remove_image_at(&["a"], 5);
        assert_eq!(next, vec!["a"]);
        assert_eq!(removed, None);
        let (next, revoked) = clear_images(&["a", "b"]);
        assert!(next.is_empty());
        assert_eq!(revoked, 2);
        assert!(handle_input_clears_pending_paste());
    }
}

// ---------------------------------------------------------------------------
// The composer's smaller decisions.

/// `continueList`'s first check: only a real line break the composer can cancel
/// continues a markdown list. A keypress that inserts one arrives here, while
/// IME confirmations and sends do not.
pub fn continue_list_handles(input_type: &str, cancelable: bool, default_prevented: bool, composing: bool) -> bool {
    input_type == "insertLineBreak" && cancelable && !default_prevented && !composing
}

/// `thinkingDisplayLabel`: the level's own name from the provider's map, or the
/// level as it is; `auto` stays `auto` (nothing to name).
pub fn thinking_display_label(thinking_level: Option<&str>, thinking_level_map: Option<&[(String, String)]>) -> String {
    let resolved = match thinking_level {
        Some(level) if level != "auto" => Some(level),
        _ => None,
    };
    let level = resolved.unwrap_or("auto");
    if level == "auto" {
        return level.to_string();
    }
    match thinking_level_map {
        Some(map) => map
            .iter()
            .find(|(key, _)| key == level)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| level.to_string()),
        None => level.to_string(),
    }
}

/// `toolPresetLabel`: the preset a value came from, "Chat only" for the chat
/// preset and the id itself for the rest.
pub fn tool_preset_label(value: Option<&str>) -> String {
    let preset = value.and_then(tool_preset_of).unwrap_or("configured");
    if preset == "chat-only" {
        message("chat.chatOnly").unwrap_or("chat.chatOnly").to_string()
    } else {
        preset.to_string()
    }
}

/// `argumentSnapshot`: the draft and caret the argument completion's results
/// were asked for — whether what shows is still for where the caret is, and
/// what Escape suppresses.
pub fn argument_snapshot(draft_key: &str, value: &str, selection_start: usize, selection_end: usize) -> String {
    format!("{}\0{}\0{}\0{}", draft_key, value, selection_start, selection_end)
}

/// `isActive`: the composer is the one on screen and not hidden behind an
/// extension's panel.
pub fn composer_is_active(composer_visible: bool, extension_ui_open: bool) -> bool {
    composer_visible && !extension_ui_open
}

#[cfg(test)]
mod label_tests {
    use super::*;

    #[test]
    fn continuing_a_list() {
        assert!(continue_list_handles("insertLineBreak", true, false, false));
        assert!(!continue_list_handles("insertText", true, false, false));
        // Not cancelable, already handled, or composing: the browser's own edit.
        assert!(!continue_list_handles("insertLineBreak", false, false, false));
        assert!(!continue_list_handles("insertLineBreak", true, true, false));
        assert!(!continue_list_handles("insertLineBreak", true, false, true));
    }

    #[test]
    fn the_thinking_label() {
        let map = vec![("high".to_string(), "High".to_string())];
        assert_eq!(thinking_display_label(Some("high"), Some(&map)), "High");
        // A level the map does not name shows as it is.
        assert_eq!(thinking_display_label(Some("low"), Some(&map)), "low");
        // Auto is never named.
        assert_eq!(thinking_display_label(Some("auto"), Some(&map)), "auto");
        assert_eq!(thinking_display_label(None, Some(&map)), "auto");
        assert_eq!(thinking_display_label(Some("high"), None), "high");
    }

    #[test]
    fn the_tool_preset_label() {
        assert_eq!(tool_preset_label(Some("none")), "Chat only");
        assert_eq!(tool_preset_label(Some("read-only")), "read-only");
        // No override at all reads as the configured preset.
        assert_eq!(tool_preset_label(None), "configured");
        assert_eq!(tool_preset_label(Some("unknown")), "configured");
        assert_eq!(argument_snapshot("d1", "hi", 0, 2), "d1\0hi\00\02");
        assert!(composer_is_active(true, false));
        assert!(!composer_is_active(true, true));
        assert!(!composer_is_active(false, false));
    }
}

// ---------------------------------------------------------------------------
// The composer's notices and clearing.

/// `ModelErrorBanner`: no error, no banner.
pub fn model_error_banner_shown(error: Option<&str>) -> bool {
    error.map(|error| !error.is_empty()).unwrap_or(false)
}

/// `ModelScopeWarningBanner`: the title counts them (one warning, several
/// warnings) and the bodies are one line each.
pub fn model_scope_warning_body(warnings: &[String]) -> Option<String> {
    if warnings.is_empty() {
        return None;
    }
    Some(warnings.join("\n"))
}

/// `chat.imageNotSupportedBody`: the model's own name from the list, else the
/// id it was selected by.
pub fn image_not_supported_body(model_name: Option<&str>, model_id: Option<&str>) -> String {
    let name = model_name
        .filter(|name| !name.is_empty())
        .or_else(|| model_id.filter(|id| !id.is_empty()))
        .unwrap_or("");
    match message("chat.imageNotSupportedBody") {
        Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, &[("model", name)]),
        None => "chat.imageNotSupportedBody".to_string(),
    }
}

/// `clearInput`: everything the draft held goes — the text, the images (their
/// previews revoked), the references, the menus, and the argument completion
/// still in flight, whose answer would otherwise land in the next draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearInputPlan {
    pub clear_text: bool,
    pub revoke_images: bool,
    pub clear_references: bool,
    pub close_menus: bool,
    /// The argument completion's request counter moves on and its request is
    /// aborted, so a late answer is not applied.
    pub cancel_argument_completion: bool,
}

pub fn clear_input_plan() -> ClearInputPlan {
    ClearInputPlan {
        clear_text: true,
        revoke_images: true,
        clear_references: true,
        close_menus: true,
        cancel_argument_completion: true,
    }
}

/// `offersBuiltinSlashCommandWhileStreaming` (lib/composer-slash-commands.ts):
/// a built-in that may run then, or a bare `/mcp`, which opens Settings › MCP
/// when pi's built-in MCP extension owns it and is otherwise sent as before.
/// Translated here because this composer is its only caller.
pub fn offers_builtin_while_streaming(message: &str) -> bool {
    crate::lib::composer_slash_commands::can_run_builtin_while_streaming(message)
        || crate::lib::mcp_command::is_bare_mcp_command(message)
}

/// `sendDraft` (lib/composer-send.ts), as the steps the button and the send key
/// take:
/// 1. nothing to send (no text, no images, no references) → return,
/// 2. the audio is unlocked,
/// 3. the built-in handler is offered the message — a run only while streaming
///    when the built-in may run then; if it handles it, nothing is sent,
/// 4. while a run streams, anything but a `!` command (with no image) is
///    steered or queued elsewhere, so nothing is sent here,
/// 5. otherwise the composer is cleared and the message sent, the reference
///    chips as `[title](#session:id)` tokens at its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendDraftPlan {
    pub nothing: bool,
    pub unlock_audio: bool,
    /// The message the built-in handler is offered, if at all.
    pub builtin: Option<String>,
    /// The built-in was offered, but the send stops here: a run streams and
    /// this is not a shell command.
    pub stop: bool,
    /// Clear the composer and send this.
    pub send: Option<String>,
}

pub fn send_draft_plan(
    value: &str,
    message: &str,
    images: usize,
    references: usize,
    streaming: bool,
) -> SendDraftPlan {
    let msg = value.trim();
    if msg.is_empty() && images == 0 && references == 0 {
        return SendDraftPlan { nothing: true, unlock_audio: false, builtin: None, stop: false, send: None };
    }
    let builtin_allowed = !streaming || offers_builtin_while_streaming(msg);
    let stop = streaming && !(msg.starts_with('!') && images == 0);
    SendDraftPlan {
        nothing: false,
        unlock_audio: true,
        builtin: if builtin_allowed { Some(msg.to_string()) } else { None },
        stop,
        send: if stop { None } else { Some(message.to_string()) },
    }
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    #[test]
    fn the_notice_banners() {
        assert!(!model_error_banner_shown(None));
        assert!(!model_error_banner_shown(Some("")));
        assert!(model_error_banner_shown(Some("401")));
        assert_eq!(model_scope_warning_title(1), Some("chat.modelScopeWarning"));
        assert_eq!(model_scope_warning_title(2), Some("chat.modelScopeWarnings"));
        assert_eq!(
            model_scope_warning_body(&["first".to_string(), "second".to_string()]).as_deref(),
            Some("first\nsecond")
        );
        assert_eq!(model_scope_warning_body(&[]), None);
        assert_eq!(
            image_not_supported_body(Some("Tiny Local"), Some("tiny")),
            "The selected model (Tiny Local) does not support image input. The attached images will likely be ignored."
        );
        // An empty name falls back to the id, and neither leaves the slot empty.
        assert!(image_not_supported_body(Some(""), Some("tiny")).contains("(tiny)"));
        assert!(image_not_supported_body(None, None).contains("()"));
    }

    #[test]
    fn clearing_the_input() {
        let plan = clear_input_plan();
        assert!(plan.clear_text && plan.revoke_images && plan.clear_references && plan.close_menus);
        assert!(plan.cancel_argument_completion);
    }

    #[test]
    fn sending_a_draft() {
        // Nothing at all: no send, and the audio is not touched.
        let nothing = send_draft_plan("", "", 0, 0, false);
        assert!(nothing.nothing && !nothing.unlock_audio && nothing.builtin.is_none() && nothing.send.is_none());
        // A reference alone is something to send.
        let refs = send_draft_plan("", "", 0, 1, false);
        assert!(!refs.nothing && refs.unlock_audio);
        assert_eq!(refs.send.as_deref(), Some(""));

        // A built-in is offered first, whether or not a run streams.
        let session = send_draft_plan("/session", "/session", 0, 0, false);
        assert_eq!(session.builtin.as_deref(), Some("/session"));
        assert_eq!(session.send.as_deref(), Some("/session"));
        assert!(!session.stop);

        // While streaming only a built-in that may run then is offered; the
        // message would be queued elsewhere, so nothing is sent here.
        let streaming_builtin = send_draft_plan("/session", "/session", 0, 0, true);
        assert_eq!(streaming_builtin.builtin.as_deref(), Some("/session"));
        assert!(streaming_builtin.stop && streaming_builtin.send.is_none());
        let streaming_plain = send_draft_plan("/compact", "/compact", 0, 0, true);
        assert!(streaming_plain.builtin.is_none());
        assert!(streaming_plain.stop);

        // A `!` command runs beside the run: it is sent.
        let shell = send_draft_plan("!ls", "!ls", 0, 0, true);
        assert!(!shell.stop);
        assert_eq!(shell.send.as_deref(), Some("!ls"));
        // With an image it is a message again, and queues.
        assert!(send_draft_plan("!ls", "!ls", 1, 0, true).stop);

        // A plain message carries the chips in its text (the caller's job) and
        // is sent.
        let plain = send_draft_plan("hi", "hi [a](#session:1)", 0, 1, false);
        assert_eq!(plain.send.as_deref(), Some("hi [a](#session:1)"));
        assert!(offers_builtin_while_streaming("/session"));
        assert!(offers_builtin_while_streaming("/mcp"));
        assert!(!offers_builtin_while_streaming("hi"));
    }
}

// ---------------------------------------------------------------------------
// The two dropdowns' rows.

/// One row of the reasoning picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinkingLevelRow {
    pub level: String,
    /// The row is the one in effect: `auto` when the session follows settings,
    /// else the resolved level.
    pub active: bool,
    pub desc_key: &'static str,
    /// The provider's own name for the level, or the level itself.
    pub display_label: String,
    /// The level is named differently, so the row shows the level as well.
    pub show_original: bool,
}

/// The reasoning picker's rows: `auto` is in effect only while the session
/// follows settings; a level is in effect when it is the resolved one. A level
/// the provider names differently shows that name, and the level beside it.
pub fn thinking_level_rows(
    levels: &[&str],
    auto_selected: bool,
    resolved_level: Option<&str>,
    map: Option<&[(String, String)]>,
) -> Vec<ThinkingLevelRow> {
    levels
        .iter()
        .map(|level| {
            let active = if *level == "auto" {
                auto_selected
            } else {
                !auto_selected && resolved_level == Some(*level)
            };
            let mapped = if *level != "auto" {
                map.and_then(|map| map.iter().find(|(key, _)| key == level).map(|(_, value)| value.clone()))
            } else {
                None
            };
            let renamed = mapped.as_deref().map(|value| value != *level).unwrap_or(false);
            ThinkingLevelRow {
                level: (*level).to_string(),
                active,
                desc_key: thinking_level_desc_key(level).unwrap_or("chat.thinkingUseDefault"),
                display_label: if renamed { mapped.unwrap_or_else(|| (*level).to_string()) } else { (*level).to_string() },
                show_original: renamed,
            }
        })
        .collect()
}

/// One row of the tools picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolPresetRow {
    pub preset: &'static str,
    /// The value it sends.
    pub value: Option<&'static str>,
    pub active: bool,
    pub desc_key: &'static str,
    /// The count the description names, where it names one.
    pub desc_count: Option<usize>,
}

/// `TOOL_PRESET_ROWS`: the picker's five presets, in order, with the sentence
/// under each. Two presets send four built-in tools; the rest are named as they
/// are.
pub fn tool_preset_rows(current_value: Option<&str>) -> Vec<ToolPresetRow> {
    let current = current_value.unwrap_or("configured");
    TOOL_PRESETS
        .iter()
        .map(|preset| {
            let value = tool_preset_value(preset);
            let (desc_key, desc_count) = match *preset {
                "configured" => ("chat.configuredTools", None),
                "chat-only" => ("chat.chatOnly", None),
                "read-only" => ("chat.readOnlyTools", Some(4)),
                "default" => ("chat.builtInTools", Some(4)),
                _ => ("chat.allBuiltInTools", None),
            };
            ToolPresetRow {
                preset,
                value,
                active: value == Some(current),
                desc_key,
                desc_count,
            }
        })
        .collect()
}

/// A row's click changes nothing when it is already the one in effect.
pub fn preset_click_changes(active: bool) -> bool {
    !active
}

#[cfg(test)]
mod dropdown_rows_tests {
    use super::*;

    #[test]
    fn the_reasoning_rows() {
        let map = vec![("high".to_string(), "High effort".to_string())];
        let levels = ["auto", "low", "high"];
        // Following settings: auto is the one in effect.
        let rows = thinking_level_rows(&levels, true, Some("high"), Some(&map));
        assert!(rows[0].active);
        assert!(!rows[1].active && !rows[2].active);
        assert_eq!(rows[0].desc_key, "chat.thinkingUseDefault");
        assert_eq!(rows[2].desc_key, "chat.thinkingHigh");
        // A renamed level shows the provider's word and the level beside it.
        assert_eq!(rows[2].display_label, "High effort");
        assert!(rows[2].show_original);
        assert_eq!(rows[1].display_label, "low");
        assert!(!rows[1].show_original);

        // A resolved level: that row is in effect, auto is not.
        let rows = thinking_level_rows(&levels, false, Some("high"), None);
        assert!(!rows[0].active);
        assert!(rows[2].active);
        // Without a map nothing is renamed.
        assert_eq!(rows[2].display_label, "high");
        assert!(!rows[2].show_original);
    }

    #[test]
    fn the_tool_rows() {
        let rows = tool_preset_rows(None);
        assert_eq!(rows.len(), TOOL_PRESETS.len());
        // No override reads as the configured preset.
        assert!(rows[0].active);
        assert_eq!(rows[0].preset, "configured");
        assert_eq!(rows[0].desc_key, "chat.configuredTools");
        assert_eq!(rows[1].desc_key, "chat.chatOnly");
        assert_eq!(rows[2].desc_key, "chat.readOnlyTools");
        assert_eq!(rows[2].desc_count, Some(4));
        assert_eq!(rows[3].desc_count, Some(4));
        assert_eq!(rows[4].desc_key, "chat.allBuiltInTools");
        assert_eq!(rows[4].desc_count, None);

        // A stored value selects its own row.
        let chosen = tool_preset_rows(Some("read-only"));
        assert!(chosen[2].active);
        assert!(!chosen[0].active);
        assert!(!preset_click_changes(true));
        assert!(preset_click_changes(false));
    }
}


fn attach_bitmap(path: &str) -> Option<&'static cpui::Bitmap> {
    thread_local! {
        static CACHE: std::cell::RefCell<Vec<(String, Option<&'static cpui::Bitmap>)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(hit) = c.iter().find(|(k, _)| k == path) { return hit.1; }
        let decoded = std::fs::read(path).ok().and_then(|bytes| {
            cpui::Bitmap::from_png(&bytes).or_else(|_| cpui::Bitmap::from_jpeg(&bytes)).ok()
        }).map(|bmp| -> &'static cpui::Bitmap { Box::leak(Box::new(bmp)) });
        c.push((path.to_string(), decoded));
        decoded
    })
}
