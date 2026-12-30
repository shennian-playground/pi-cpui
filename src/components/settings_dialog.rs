//! Settings dialog (pi-web SettingsPanel + app/settings.css:1533-1760).
//! Surface 1080x84vh, header min-height 50 pad 0 52 0 18, tabs w96 gap2
//! ml22, config-sidebar w240, item h30 pad 0 8 radius5, detail pad20.
use cpui::Ui;
use crate::app::Shell;
use crate::theme::{self, c};


/// settings.css .config-button small/default (h28 px10 fs11 / h32 px14 fs12),
/// radius 5, 1px border. secondary / danger / primary variants.
pub(crate) fn config_button(ui: &mut Ui<'_>, label: &str, kind: u8, small: bool, min_w: i32) -> bool {
    let (h, px, fs) = if small { (28, 10, 11) } else { (32, 14, 12) };
    let (border, bg, fg) = match kind {
        1 => (0x642929u32, 0x271d1d, theme::DANGER()),
        2 => (theme::ACCENT(), theme::ACCENT(), 0x182234),
        _ => (theme::BORDER(), theme::PANEL(),
              if crate::components::settings_pages::hover_is(label) { theme::TEXT() } else { theme::MUTED() }),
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
            s.bg(c(0x3c2828)).border(1, c(0x893434))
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
    crate::components::settings_pages::set_hover(label, resp.hovered());
    crate::components::settings_pages::ptr(ui, &resp);
    resp.clicked()
}

/// enabledModels patterns from ~/.pi/agent/settings.json (pi-web
/// EnabledModelsBanner: enabledTotal/availableTotal over runtime models;
/// cpui's available set is the models.json providers it renders).
fn enabled_patterns(agent: &str) -> Vec<String> {
    use crate::lib::codemode_settings::SettingsValue as SV;
    let Some(text) = crate::file_cache::cached_read(&format!("{agent}/settings.json")) else {
        return Vec::new();
    };
    let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) else { return Vec::new() };
    match v.as_object().and_then(|o| o.get("enabledModels")) {
        Some(SV::Array(items)) => items.iter().filter_map(|i| match i {
            SV::String(s) => Some(s.clone()),
            _ => None,
        }).collect(),
        _ => Vec::new(),
    }
}

/// Glob match for enabledModels patterns (`cpa/**`, `provider/*`, exact
/// `provider/id`, optional `:<thinking>` pin). `*` matches any run.
fn glob_match(pattern: &str, text: &str) -> bool {
    let pat = match pattern.rsplit_once(':') {
        Some((head, pin)) if !pin.is_empty() && pin.chars().all(|ch| ch.is_ascii_alphabetic()) => head,
        _ => pattern,
    };
    // glob crate: * stays within a path segment, ** crosses; pi patterns
    // use ** for "all", so require literal separator unless ** present.
    let opts = glob::MatchOptions { case_sensitive: true, require_literal_separator: true, require_literal_leading_dot: false };
    match glob::Pattern::new(pat) {
        Ok(p) => p.matches_with(text, opts),
        Err(_) => pat == text,
    }
}

fn model_refs(agent: &str) -> Vec<String> {
    use crate::lib::codemode_settings::SettingsValue as SV;
    let mut refs = Vec::new();
    let Some(text) = crate::file_cache::cached_read(&format!("{agent}/models.json")) else {
        return refs;
    };
    let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) else { return refs };
    if let Some(SV::Object(providers)) = v.as_object().and_then(|o| o.get("providers")) {
        for (name, cfg) in providers {
            if let Some(SV::Array(items)) = cfg.as_object().and_then(|o| o.get("models")) {
                for m in items {
                    if let Some(SV::String(id)) = m.as_object().and_then(|o| o.get("id")) {
                        refs.push(format!("{name}/{id}"));
                    }
                }
            }
        }
    }
    refs
}

pub fn settings_dialog(shell: &mut Shell, ui: &mut Ui<'_>, vw: i32, vh: i32) {
    // Persist on change (web localStorage semantics): compare serialized
    // state each frame while the dialog is open, write only when it moves.
    {
        static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
        let now = shell.cfg.to_json();
        if let Ok(mut last) = LAST.lock() {
            if *last != now {
                if !last.is_empty() { shell.cfg.save(); }
                *last = now;
            }
        }
    }
    let Some(section) = shell.sidebar_panel else { return };
    if matches!(section, "模型" | "技能" | "设置" | "子代理" | "插件" | "MCP") { shell.cfg.section = section; }
    if !matches!(section, "模型" | "技能" | "设置" | "子代理" | "插件" | "MCP") { return; }
    // Source responsive rules: settings.css:1533 surface width 1080px,
    // max calc(100vw - 16px), height 84vh max calc(100dvh - 16px);
    // @media (max-width: 640px) full screen, no border/radius, backdrop bg,
    // header grid back/title/close, tabs hidden, split column.
    // Web: Escape and backdrop click both close the dialog (browser probe).
    if ui.key_pressed(cpui::Key::Escape) {
        shell.sidebar_panel = None;
        return;
    }
    let phone = vw <= 640;
    let w = if phone { vw } else { 1080.min(vw - 16) };
    let h = if phone { vh } else { (vh * 84 / 100).min(vh - 16) };
    let x = (vw - w) / 2;
    let y = (vh - h) / 2;
    let inner_w = w - if phone { 0 } else { 2 };
    // config-detail takes the remaining split width (sidebar 240 incl border).
    let detail_w = (inner_w - 240).max(100);
    ui.stack().fill().children(|ui| {
        // backdrop: rgba(0,0,0,0.38) (settings.css:1541), phone var(--bg).
        let backdrop = if phone {
            c(theme::BG())
        } else {
            cpui::Color::hex(0x000000).alpha(0.38)
        };
        let (_, bdrop) = ui.column().fill().bg(backdrop).children_with_response(|_| {});
        if bdrop.clicked() && !phone {
            shell.sidebar_panel = None;
        }
        let surface = ui.column().absolute().left(x).top(y).w(w).h(h).bg(c(theme::BG()));
        let surface = if phone {
            surface
        } else {
            surface.rounded(8).p(1).border(1, c(theme::BORDER()))
        };
        let (_, sresp) = surface.children_with_response(|ui| {
                // header: desktop has title + 6 tabs (96x50 gap2) + absolute
                // close 30x30 at top10 right14; phone has back (accent 15 +
                // chevron 20) / centered title 16 / close 44x44 fs24.
                let (_, hresp) = ui.stack().w_fill().h(50).children_with_response(|ui| {
                    if phone {
                        let section_label = if section == "设置" { "设置" } else { section };
                        ui.row().w_fill().h(50).px(4).items_center().children(|ui| {
                            let (_, back) = ui.row().h(44).pl(2).pr(6).gap(2).items_center()
                                .children_with_response(|ui| {
                                    crate::icons::draw(ui, crate::icons::WebIcon::ChevronLeft, 20.0, c(theme::ACCENT()));
                                    ui.text("设置").text_size(15).text_color(c(theme::ACCENT()));
                                });
                            let _ = back;
                            ui.column().fill().children(|_| {});
                        });
                        // title centered over full width (grid middle column).
                        ui.row().absolute().left(44).top(0).w(vw - 88).h(50)
                            .items_center().justify_center().children(|ui| {
                                ui.text(section_label).text_size(16).font_bold();
                            });
                        let (_, close) = ui.row().absolute().right(4).top(3).w(44).h(44)
                            .items_center().justify_center().rounded(5)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                ui.text("×").text_size(24).text_color(c(if crate::components::settings_pages::hover_is("close") { theme::TEXT() } else { theme::MUTED() }));
                            });
                        crate::geom::record("close", close.rect());
                        crate::components::settings_pages::set_hover("close", close.hovered());
                        crate::components::settings_pages::ptr(ui, &close);
                        if close.clicked() {
                            shell.sidebar_panel = Some("文件");
                        }
                    } else {
                        ui.row().w_fill().h(50).pl(18).pr(52).items_center().children(|ui| {
                            ui.text("设置").text_size(15).font_bold();
                            ui.column().w(22).children(|_| {});
                            let (_, tabs_resp) = ui.row().w(586).h(50).gap(2).overflow_hidden().children_with_response(|ui| {
                            for (tab, icon) in [
                                ("常规", crate::icons::WebIcon::Settings),
                                ("模型", crate::icons::WebIcon::Models),
                                ("技能", crate::icons::WebIcon::Skills),
                                ("子代理", crate::icons::WebIcon::Agents),
                                ("插件", crate::icons::WebIcon::Plugins),
                                ("MCP", crate::icons::WebIcon::Mcp),
                            ] {
                                let active = tab == section || (section == "设置" && tab == "常规");
                                // Web tab hover: color MUTED->TEXT, no bg (probe).
                                let lit = active || crate::components::settings_pages::hover_is(&format!("tab:{tab}"));
                                let (_, tab_resp) = ui.stack().w(96).h(50).children_with_response(|ui| {
                                    ui.row().w(96).h(50).gap(5).items_center().justify_center()
                                        .children(|ui| {
                                            crate::icons::draw_sw(ui, icon, 16.0,
                                                c(if lit { theme::TEXT() } else { theme::MUTED() }), 1.8);
                                            ui.text(tab).text_size(12)
                                                .text_color(c(if lit { theme::TEXT() } else { theme::MUTED() }));
                                        });
                                    if active {
                                        ui.row().absolute().left(36).top(48).w(24).h(2)
                                            .bg(c(theme::ACCENT())).children(|_| {});
                                    }
                                });
                                if tab_resp.hovered() != lit && !active { ui.request_repaint(); } crate::components::settings_pages::set_hover(&format!("tab:{tab}"), tab_resp.hovered());
                                crate::components::settings_pages::ptr(ui, &tab_resp);
                                if tab_resp.clicked() {
                                    shell.sidebar_panel = Some(match tab {
                                        "常规" => "设置",
                                        "模型" => "模型",
                                        "技能" => "技能",
                                        "子代理" => "子代理",
                                        "插件" => "插件",
                                        "MCP" => "MCP",
                                        _ => "设置",
                                    });
                                }
                            }
                            });
                            crate::geom::record("cfg_tabs", tabs_resp.rect());
                        });
                        let (_, close) = ui.row().absolute().right(14).top(10).w(30).h(30)
                            .items_center().justify_center().rounded(5)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                ui.text("×").text_size(20).text_color(c(
                                    if crate::components::settings_pages::hover_is("close") { theme::TEXT() } else { theme::MUTED() }));
                            });
                        crate::geom::record("close", close.rect());
                        crate::components::settings_pages::set_hover("close", close.hovered());
                        crate::components::settings_pages::ptr(ui, &close);
                        if close.clicked() {
                            shell.sidebar_panel = Some("文件");
                        }
                    }
                });
                crate::geom::record("header", hresp.rect());
                ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
                if section == "设置" && phone {
                    // settings-phone-home: nav list h52 pad18/16 gap14,
                    // icon20 label15 chevron16 (web probe 360).
                    ui.column().w_fill().pb(8).children(|ui| {
                        for (tab, icon) in [
                            ("常规", crate::icons::WebIcon::Settings),
                            ("模型", crate::icons::WebIcon::Models),
                            ("技能", crate::icons::WebIcon::Skills),
                            ("子代理", crate::icons::WebIcon::Agents),
                            ("插件", crate::icons::WebIcon::Plugins),
                            ("MCP", crate::icons::WebIcon::Mcp),
                        ] {
                            let (_, resp) = ui.row().w_fill().h(52).pl(18).pr(16).gap(14)
                                .items_center().hover(|s| s.bg(c(theme::HOVER())))
                                .children_with_response(|ui| {
                                    crate::icons::draw(ui, icon, 20.0, c(theme::MUTED()));
                                    ui.text(tab).text_size(15).text_color(c(theme::TEXT()));
                                    ui.spacer();
                                    crate::icons::draw(ui, crate::icons::WebIcon::ChevronRight, 16.0, c(theme::DIM()));
                                });
                            crate::components::settings_pages::ptr(ui, &resp);
                            if resp.clicked() { shell.sidebar_panel = Some(tab); }
                        }
                    });
                    return;
                } else if section == "设置" {
                    // settings-general (settings.css:1787): width 100%, padding
                    // 26px clamp(18px, 4vw, 40px) 40px; children max-width 600
                    // centered; options max 428 / 420.
                    let inner_w = w - if phone { 0 } else { 2 };
                    let pad_x = ((vw as f32 * 0.04) as i32).clamp(18, 40);
                    let col_w = 600.min(inner_w - 2 * pad_x).max(200);
                    let grid_w = 428.min(col_w);
                    let grid_inner = grid_w - 8;
                    let tile_w = ((grid_inner - 40) / 5).max(36);
                    let wide_w = ((grid_inner - 20) / 3).max(56);
                    let opt_w = 420.min(col_w);
                    ui.scroll().fill().children(|ui| {
                        ui.column().w_fill().pt(26).pb(40).px(pad_x).items_center().children(|ui| {
                            ui.column().w(col_w).gap(30).children(|ui| {
                                // 外观: theme-options grid max428 pad4 gap10 row40
                                // (settings.css:1806), tile span3=76, wide span5.
                                ui.column().children(|ui| {
                                    ui.row().w_fill().h(20).mb(5).items_center().children(|ui| {
                                        ui.text("外观").text_size(13).font_bold();
                                    });
                                    ui.column().w(grid_w).p(4).gap(10).children(|ui| {
                                        // System tile: border + light/dark chips (12x12
                                        // gap3) + name gap9, group centered (measured).
                                        let (_, sys_resp) = ui.row().w(grid_inner).h(40).rounded(9).bg(c(theme::PANEL()))
                                            .border(1, c(theme::BORDER()))
                                            .items_center().justify_center().gap(9).children_with_response(|ui| {
                                                ui.row().gap(3).children(|ui| {
                                                    ui.row().w(12).h(12).rounded(3).bg(c(0xffffff))
                                                        .border(1, c(theme::BORDER())).children(|_| {});
                                                    ui.row().w(12).h(12).rounded(3).bg(c(0x1a1a1a))
                                                        .border(1, c(theme::BORDER())).children(|_| {});
                                                });
                                                ui.text("跟随系统").text_size(12);
                                            });
                                        crate::geom::record_first("cfg_theme_option", sys_resp.rect());
                                        if sys_resp.clicked() {
                                            shell.cfg.theme_name = "跟随系统";
                                            theme::set_dark(theme::system_dark());
                                        }
                                        // tile bg/accent from globals.css data-theme blocks.
                                        for (row_idx, row) in [
                                            [("浅色", 0xffffff, 0x245bce), ("雾青", 0xf4f8f7, 0x1e6559), ("丁香", 0xf8f6fc, 0x6a43a8), ("暖沙", 0xfaf6ee, 0x7a4f10), ("蔷薇", 0xfcf7f8, 0x914360)],
                                            [("深色", 0x1a1a1a, 0xa4c2f4), ("松夜", 0x19201f, 0xacccb7), ("暮紫", 0x1e1a24, 0xcdb4f0), ("余烬", 0x1f1a16, 0xe8b27a), ("岩蓝", 0x161b26, 0x8ccfe0)],
                                        ].iter().enumerate() {
                                            ui.row().gap(10).children(|ui| {
                                                for (name, bg, accent) in row.iter() {
                                                    let (name, bg, accent) = (*name, *bg, *accent);
                                                    // Selected: accent outline 2px at 2px offset
                                                    // (measured ring x340-341 around tile x344).
                                                    let (_, tile_resp) = ui.stack().w(tile_w).h(40).children_with_response(|ui| {
                                                        ui.row().w(tile_w).h(40).rounded(9).bg(c(bg))
                                                            .border(1, c(theme::BORDER()))
                                                            .items_center().justify_center().children(|ui| {
                                                                ui.text(name).text_size(12).font_bold()
                                                                    .text_color(c(accent));
                                                            });
                                                        if name == shell.cfg.theme_name {
                                                            ui.row().absolute().left(-4).top(-4)
                                                                .w(tile_w + 8).h(48).rounded(12)
                                                                .border(2, c(theme::ACCENT()))
                                                                .children(|_| {});
                                                        }
                                                    });
                                                    if tile_resp.clicked() {
                                                        shell.cfg.theme_name = name;
                                                        theme::set_theme(name);
                                                    }
                                                }
                                            });
                                        }
                                        ui.row().gap(10).children(|ui| {
                                            for (name, bg, accent) in [("高对比浅色", 0xffffff, 0x0034a0), ("高对比深色", 0x000000, 0xffd60a), ("Zenburn", 0x3f3f3f, 0xf0dfaf)] {
                                                let (_, wresp) = ui.stack().w(wide_w).h(40).children_with_response(|ui| {
                                                    ui.row().w(wide_w).h(40).rounded(9).bg(c(bg))
                                                        .border(1, c(theme::BORDER()))
                                                        .items_center().justify_center().children(|ui| {
                                                            ui.text(name).text_size(11).font_bold()
                                                                .text_color(c(accent));
                                                        });
                                                    if name == shell.cfg.theme_name {
                                                        ui.row().absolute().left(-4).top(-4)
                                                            .w(wide_w + 8).h(48).rounded(12)
                                                            .border(2, c(theme::ACCENT()))
                                                            .children(|_| {});
                                                    }
                                                });
                                                if wresp.clicked() {
                                                    shell.cfg.theme_name = name;
                                                    theme::set_theme(name);
                                                }
                                            }
                                        });
                                    });
                                });
                                // Sections from settings.css settings-general-*:
                                // heading 13/650 mb5, desc 11 lh1.5 mb12,
                                // chat-options max420 gap12, range rows h46.
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_typography(ui, &mut shell.cfg, opt_w, phone);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_chat(ui, &mut shell.cfg, opt_w);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_prompt(ui, &mut shell.cfg, col_w, opt_w);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_sidebar(ui, &mut shell.cfg, opt_w);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_tools(ui, &mut shell.cfg);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_proxy(ui, &mut shell.cfg, opt_w);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_push(ui, &mut shell.cfg, opt_w);
                                });
                                ui.column().children(|ui| {
                                    crate::components::settings_pages::general_lang(ui, &mut shell.cfg, opt_w);
                                });
                            });
                        });
                    });
                    return;
                }
                // config-panel-header row (settings.css:52-60): h50,
                // subtitle mono 11 dim + enable-all button right.
                // 技能页无 subtitle 行 (geom: main y116 起).
                if section == "模型" {
                // enabled-models-banner (EnabledModelsBanner.tsx): shown only
                // while scoped (patterns non-empty); counts computed from
                // settings.json patterns over models.json refs, not hardcoded.
                let agent = crate::agent_dir();
                let patterns = enabled_patterns(&agent);
                let refs = model_refs(&agent);
                let enabled_n = refs.iter()
                    .filter(|r| patterns.iter().any(|p| glob_match(p, r))).count();
                if !patterns.is_empty() {
                let (_, presp) = ui.column().w_fill().h(43).children_with_response(|ui| {
                    ui.row().w_fill().h(42).pl(12).pr(12).gap(10).items_center().bg(c(theme::PANEL()))
                        .children(|ui| {
                            ui.text(&format!("~/.pi/agent/settings.json · enabledModels {}/{}", enabled_n, refs.len()))
                                .text_size(11).mono().truncate().text_color(c(theme::MUTED()));
                            ui.column().fill().children(|_| {});
                            config_button(ui, "启用全部模型", 0, true, 88);
                        });
                    ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
                });
                crate::geom::record("cfg_banner", presp.rect());
                }
                } else if section == "子代理" {
                    crate::components::settings_pages::agents_feature(ui, &mut shell.cfg);
                }
                // main split: sidebar y159 h524, footer y683 h52.
                ui.row().w_fill().h_fill().children(|ui| {
                    let (_, bresp) = ui.column().w(if phone { vw } else { 239 }).h_fill().bg(c(theme::PANEL())).children_with_response(|ui| {
                        ui.scroll().fill().children(|ui| {
                            ui.column().px(6).py(8).children(|ui| {
                                if section == "模型" {
                                    // Phone data-pane rows: 44px, 14px text.
                                    let row_h = if phone { 44 } else { 30 };
                                    let row_fs = if phone { 14 } else { 12 };
                                    // Provider groups (ModelsConfig): built-in
                                    // providers first (ProviderIcon 16 + text +
                                    // mono 10 badge), 4px/8px divider, then
                                    // custom providers (chip 11 dim + text +
                                    // badge), 30px rows, models pl26.
                                    let agent = crate::agent_dir();
                                    let mut groups: Vec<(String, Vec<(String, bool)>)> = Vec::new();
                                    if let Some(text) = crate::file_cache::cached_read(
                                        &format!("{agent}/models.json")) {
                                        use crate::lib::codemode_settings::SettingsValue as SV;
                                        if let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) {
                                            if let Some(SV::Object(providers)) =
                                                v.as_object().and_then(|o| o.get("providers")) {
                                                for (name, cfg) in providers {
                                                    let ids = match cfg.as_object()
                                                        .and_then(|o| o.get("models")) {
                                                        Some(SV::Array(items)) => items.iter()
                                                            .filter_map(|m| {
                                                                let o = m.as_object()?;
                                                                let id = match o.get("id") {
                                                                    Some(SV::String(id)) => id.clone(),
                                                                    _ => return None,
                                                                };
                                                                let reasoning = match o.get("reasoning") {
                                                                    Some(SV::Bool(b)) => *b,
                                                                    _ => false,
                                                                };
                                                                Some((id, reasoning))
                                                            }).collect(),
                                                        _ => Vec::new(),
                                                    };
                                                    groups.push((name.clone(), ids));
                                                }
                                            }
                                        }
                                    }
                                    if groups.is_empty() {
                                        for (provider, id) in &shell.models {
                                            if let Some(g) = groups.iter_mut().find(|g| &g.0 == provider) {
                                                g.1.push((id.clone(), false));
                                            } else {
                                                groups.push((provider.clone(), vec![(id.clone(), false)]));
                                            }
                                        }
                                    }
                                    // Built-in providers render only when the runtime
                                    // offers them (web getAvailable); with no built-in
                                    // auth the sidebar starts at the custom group.
                                    ui.column().gap(0).children(|ui| {
                                    let mut flat = 0usize;
                                    for (pidx, (provider, ids)) in groups.iter().enumerate() {
                                        let psel = shell.cfg.selected.get("provider").copied().unwrap_or(0) == pidx;
                                        let prow = ui.row().w(if phone { vw - 12 } else { 227 }).h(row_h).px(8).gap(8).items_center().rounded(5);
                                        let prow = if psel { prow.bg(c(theme::SELECTED())) } else { prow.hover(|s| s.bg(c(theme::HOVER()))) };
                                        let (_, presp) = prow
                                            .children_with_response(|ui| {
                                                crate::icons::draw(ui, crate::icons::WebIcon::Chip, 11.0, c(theme::DIM()));
                                                ui.text(provider).text_size(row_fs).font_bold().truncate();
                                                ui.spacer();
                                                let pats = enabled_patterns(&agent);
                                                if !pats.is_empty() {
                                                    let en = ids.iter().filter(|(id, _)| pats.is_empty()
                                                        || pats.iter().any(|p| glob_match(p, &format!("{provider}/{id}")))).count();
                                                    ui.text(&format!("{}/{}", en, ids.len()))
                                                        .text_size(10).mono().text_color(c(theme::DIM()));
                                                }
                                            });
                                        crate::geom::record_first("cfg_sidebar_item", presp.rect());
                                        crate::components::settings_pages::ptr(ui, &presp);
                                        if presp.clicked() {
                                            shell.cfg.selected.insert("provider", pidx);
                                            shell.cfg.texts.remove("model:selected");
                                        }
                                        for (id, reasoning) in ids {
                                            let idx = flat; flat += 1;
                                            let sel = shell.cfg.selected.get("模型").copied() == Some(idx);
                                            let row = ui.row().w(if phone { vw - 12 } else { 227 }).h(row_h).pl(26).pr(8).gap(8).items_center().rounded(5);
                                            let row = if sel { row.bg(c(theme::SELECTED())) }
                                                else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                                            let (_, mresp) = row.children_with_response(|ui| {
                                                    if shell.cfg.toggle("model:multi", false) {
                                                        let checked = shell.cfg.toggle(&format!("model:check:{provider}/{id}"), false);
ui.column().w(13).h(13).rounded(3)
                                                            .border(1, c(if checked { theme::ACCENT() } else { theme::DIM() }))
                                                            .bg(c(if checked { theme::ACCENT() } else { theme::PANEL() }))
                                                            .items_center().justify_center()
                                                            .children(|ui| {
                                                                if checked {
                                                                    crate::icons::draw(ui, crate::icons::WebIcon::Check, 10.0, c(theme::BG()));
                                                                }
                                                            });
                                                    }
                                                    // ConfigSidebarText: id → text-muted.
                                                    ui.text(id).text_size(row_fs).truncate()
                                                        .text_color(c(theme::MUTED()));
                                                    if *reasoning {
                                                        // reasoning badge T: fs9 pad 1/4, indigo
                                                        // rgba(99,102,241,0.12) bg / 0.8 fg over panel.
                                                        ui.spacer();
                                                        ui.row().px(4).py(1).rounded(3)
                                                            .bg(c(0x2b2c3d))
                                                            .children(|ui| {
                                                                ui.text("T").text_size(9)
                                                                    .text_color(c(0x5659c8));
                                                            });
                                                    }
                                                });
                                            crate::geom::record_first("cfg_model_row", mresp.rect());
                                            crate::components::settings_pages::ptr(ui, &mresp);
                                            if mresp.clicked() && shell.cfg.toggle("model:multi", false) {
                                                let key = format!("model:check:{provider}/{id}");
                                                shell.cfg.flip(&key, false);
                                            } else if mresp.clicked() {
                                                shell.cfg.selected.insert("模型", idx);
                                                shell.cfg.selected.insert("provider", pidx);
                                                shell.cfg.texts.insert("model:selected".into(), format!("{provider}/{id}"));
                                                shell.cfg.texts.retain(|k, _| !k.starts_with("model:sel:"));
                                                shell.cfg.toggles.retain(|k, _| !k.starts_with("model:sel:"));
                                                shell.cfg.toggles.remove("model:advanced");
                                                shell.cfg.toggles.remove("model:edit-price");
                                                shell.cfg.texts.remove("model:headers");
                                                ui.request_repaint();
                                            }
                                        }
                                        // models-sidebar-model-footer: + 模型 (flex1
                                        // pl26 pr4), sort A–Z 36x30, 选择 32x30.
                                        ui.row().h(row_h).w_fill().gap(0).items_center().children(|ui| {
                                            let (_, addresp) = ui.row().h(row_h).w_fill().pl(26).pr(4)
                                                .items_center().rounded(5)
                                                .hover(|s| s.bg(c(theme::HOVER())))
                                                .children_with_response(|ui| {
                                                    ui.text("+ 模型").text_size(row_fs).text_color(c(theme::DIM()));
                                                });
                                            crate::components::settings_pages::ptr(ui, &addresp);
                                            if addresp.clicked() {
                                                shell.cfg.notice = crate::components::settings_save::add_model(&mut shell.cfg, provider);
                                            }
                                            let (_, sortresp) = ui.row().w(if phone { 40 } else { 36 }).h(if phone { 44 } else { 30 }).items_center().justify_center().rounded(5)
                                                .hover(|s| s.bg(c(theme::HOVER())))
                                                .children_with_response(|ui| {
                                                    ui.text("A–Z").text_size(if phone { 12 } else { 10 }).text_color(c(theme::DIM()));
                                                });
                                            crate::components::settings_pages::ptr(ui, &sortresp);
                                            if sortresp.clicked() {
                                                shell.cfg.notice = crate::components::settings_save::sort_models(provider);
                                            }
                                            let multi = shell.cfg.toggle("model:multi", false);
                                            let (_, selresp) = ui.row().w(if phone { 48 } else { 32 }).h(if phone { 44 } else { 30 }).items_center().justify_center().rounded(5)
                                                .hover(|s| s.bg(c(theme::HOVER())))
                                                .children_with_response(|ui| {
                                                    ui.text(if multi { "完成" } else { "选择" }).text_size(if phone { 12 } else { 10 })
                                                        .text_color(c(if multi { theme::ACCENT() } else { theme::DIM() }));
                                                });
                                            crate::components::settings_pages::ptr(ui, &selresp);
                                            if selresp.clicked() {
                                                shell.cfg.flip("model:multi", false);
                                            }
                                        });
                                    }
                                    });
                                    if shell.cfg.toggle("model:multi", false) {
                                        let checked: Vec<(String, String)> = shell.cfg.values.iter()
                                            .filter(|(k, v)| k.starts_with("model:check:") && **v > 0.5)
                                            .filter_map(|(k, _)| k["model:check:".len()..].split_once('/')
                                                .map(|(p, i)| (p.to_string(), i.to_string())))
                                            .collect();
                                        if !checked.is_empty() {
                                            let (_, delresp) = ui.row().w_fill().h(30).px(8).items_center().rounded(5)
                                                .hover(|s| s.bg(c(theme::HOVER())))
                                                .children_with_response(|ui| {
                                                    ui.text(&format!("删除所选 {} 个模型", checked.len()))
                                                        .text_size(11).text_color(c(0xe06c6c));
                                                });
                                            crate::components::settings_pages::ptr(ui, &delresp);
                                            if delresp.clicked() {
                                                let mut by_provider: std::collections::HashMap<String, Vec<String>> = Default::default();
                                                for (prov, id) in &checked {
                                                    by_provider.entry(prov.clone()).or_default().push(id.clone());
                                                }
                                                for (prov, ids) in &by_provider {
                                                    shell.cfg.notice = crate::components::settings_save::delete_models(&mut shell.cfg, prov, ids);
                                                }
                                                shell.cfg.values.retain(|k, _| !k.starts_with("model:check:"));
                                            }
                                        }
                                    }
                                } else if crate::components::settings_pages::sidebar_for(ui, section, if phone { vw - 12 } else { 227 }, &mut shell.cfg) {
                                }
                            });
                        });
                        // config-list-action: border-top 1 + pad 9 6 + h30 button.
                        if section != "设置" {
                            let act_h = if phone { 44 } else { 30 };
                            let act_label = crate::components::settings_pages::list_action_label(section);
                            ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
                            ui.row().w_fill().px(6).py(8).children(|ui| {
                                let lit = crate::components::settings_pages::hover_is("list-action");
                                let fg = if lit { theme::MUTED() } else { theme::DIM() };
                                let (_, aresp) = ui.row().w_fill().h(act_h).px(8).gap(6)
                                    .items_center().rounded(5)
                                    .hover(|s| s.bg(c(theme::HOVER())))
                                    .children_with_response(|ui| {
                                        crate::icons::draw(ui, crate::icons::WebIcon::Plus, 13.0, c(fg));
                                        ui.text(act_label).text_size(if phone { 14 } else { 12 }).text_color(c(fg));
                                    });
                                crate::components::settings_pages::set_hover("list-action", aresp.hovered());
                                crate::components::settings_pages::ptr(ui, &aresp);
                                if aresp.clicked() {
                                    shell.cfg.notice = crate::components::settings_pages::list_action(section, &mut shell.cfg);
                                }
                            });
                        }
                    });
                    crate::geom::record("cfg_sidebar", bresp.rect());
                    if !phone {
                    ui.row().w(1).h_fill().bg(c(theme::BORDER())).children(|_| {});
                    let (_, dresp) = ui.column().w(detail_w).h_fill().children_with_response(|ui| {
                        ui.scroll().fill().children(|ui| {
                        ui.column().w(detail_w).p(20).children(|ui| {
                        if section == "模型" && shell.cfg.texts.contains_key("model:selected") {
                            model_detail(shell, ui, detail_w);
                        } else if section == "模型" {
                            // detail-stack gap16, heading gap4 (geom_scene).
                            ui.column().w_fill().gap(16).children(|ui| {
                                // config-detail-heading: header h28 + note
                                // (fs11 text-dim) in a column gap 4 → 48.5 tall
                                // (web y179..227.5), then stack gap16 → field0
                                // lands at y243.5.
                                ui.column().w_fill().gap(4).children(|ui| {
                                    ui.row().w_fill().h(28).gap(12).items_center().justify_between().children(|ui| {
                                        ui.text("PROVIDER").text_size(11).font_semibold().text_color(c(theme::DIM()));
                                        ui.row().gap(8).items_center().children(|ui| {
                                            // config-switch: 32x18 radius9 border accent,
                                            // knob 12x12 left16+1 top2+1 bg var(--bg).
                                            let key = "model:provider:enabled";
                                            if crate::components::settings_pages::toggle_switch(
                                                ui, shell.cfg.toggle(key, true)) {
                                                shell.cfg.flip(key, true);
                                            }
                                            if config_button(ui, "删除", 1, true, 44) { shell.cfg.notice = crate::components::settings_pages::delete_provider(&mut shell.cfg); }
                                        });
                                    });
                                    ui.row().w_fill().justify_end().children(|ui| {
                                        // .config-detail-heading-note: 11px, lh 1.5 → 16.5.
                                        ui.text("至少需要保留一个启用的模型。").text_size(11)
                                            .line_height(16.5).text_color(c(theme::DIM()));
                                    });
                                });
                                // Field values from models.json first provider;
                                // apiKey masked, never shown raw.
                                let agent = crate::agent_dir();
                                let mut field_values: Vec<(String, String)> = Vec::new();
                                if let Some(text) = crate::file_cache::cached_read(
                                    &format!("{agent}/models.json")) {
                                    use crate::lib::codemode_settings::SettingsValue as SV;
                                    if let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) {
                                        if let Some(SV::Object(providers)) =
                                            v.as_object().and_then(|o| o.get("providers")) {
                                            if let Some((name, cfg)) = providers.iter().nth(shell.cfg.selected.get("provider").copied().unwrap_or(0)) {
                                                let get = |k: &str| match cfg.as_object()
                                                    .and_then(|o| o.get(k)) {
                                                    Some(SV::String(s)) => s.clone(),
                                                    _ => String::new(),
                                                };
                                                let key = get("apiKey");
                                                field_values = vec![
                                                    ("Provider ID".into(), name.clone()),
                                                    ("显示名称".into(), name.clone()),
                                                    ("Base URL".into(), get("baseUrl")),
                                                    ("API Key".into(),
                                                        if key.is_empty() { String::new() }
                                                        else { "••••••".into() }),
                                                    ("API".into(), get("api")),
                                                ];
                                            }
                                        }
                                    }
                                }
                                if field_values.is_empty() {
                                    field_values = ["Provider ID", "显示名称", "Base URL", "API Key", "API"]
                                        .iter().map(|l| (l.to_string(), String::new())).collect();
                                }
                                for (label, value) in &field_values {
                                    let is_api = label == "API";
                                    let is_key = label == "API Key";
                                    // ModelsConfig TextInput: bg var(--bg-panel), mono
                                    // for Provider ID / Base URL / API Key.
                                    let mono = label == "Provider ID" || label == "Base URL" || is_key;
                                    let (_, fresp) = ui.column().w_fill().gap(5).children_with_response(|ui| {
                                        ui.text(label).text_size(11).line_height(14.85).font_medium().text_color(c(theme::MUTED()));
                                        let input = ui.row().w_fill().h(if is_api { 30 } else { 32 })
                                            .pl(if is_api { 14 } else { 9 }).pr(9)
                                            .items_center().rounded(5)
                                            .border(1, c(theme::BORDER())).bg(c(theme::PANEL()));
                                        let input = if is_api { input.gap(4).justify_between() } else { input };
                                        input.children(|ui| {
                                            if is_api {
                                                let fkey = format!("model:provider:{}:{label}", field_values[0].1);
                                                let val = shell.cfg.texts.entry(fkey).or_insert_with(|| value.clone());
                                                ui.text_input(val).unframed().w_fill().mono();
                                            } else {
                                                let fkey = format!("model:provider:{}:{label}", field_values[0].1);
                                                let val = shell.cfg.texts.entry(fkey).or_insert_with(|| value.clone());
                                                let ti = ui.text_input(val).unframed().w_fill();
                                                let ti = if mono { ti.mono() } else { ti };
                                                if is_key { ti.password(); }
                                            }
                                            if is_api {
                                                crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
                                            } else if is_key {
                                                ui.spacer();
                                                crate::icons::draw(ui, crate::icons::WebIcon::Eye, 14.0, c(theme::DIM()));
                                            }
                                        });
                                    });
                                    crate::geom::record_first("cfg_field", fresp.rect());
                                }
                                ui.column().w_fill().gap(5).children(|ui| {
                                    ui.text("Headers").text_size(11).line_height(14.85).font_medium().text_color(c(theme::MUTED()));
                                    let nheaders = shell.cfg.values.get("model:headers").copied().unwrap_or(0.0) as usize;
                                    for hi in 0..nheaders {
                                        ui.row().w_fill().gap(6).items_center().children(|ui| {
                                            for part in ["key", "value"] {
                                                let hk = format!("model:header:{hi}:{part}");
                                                let val = shell.cfg.texts.entry(hk).or_default();
                                                ui.row().w_fill().h(28).px(8).rounded(5).border(1, c(theme::BORDER())).bg(c(theme::PANEL())).items_center().children(|ui| {
                                                    ui.text_input(val).unframed().w_fill().mono();
                                                });
                                            }
                                            let (_, xresp) = ui.row().w(28).h(28).items_center().justify_center().rounded(5).hover(|s| s.bg(c(theme::HOVER()))).children_with_response(|ui| {
                                                ui.text("✕").text_size(11).text_color(c(theme::MUTED()));
                                            });
                                            crate::components::settings_pages::ptr(ui, &xresp);
                                            if xresp.clicked() {
                                                shell.cfg.values.insert("model:headers", (nheaders - 1) as f32);
                                            }
                                        });
                                    }
                                    ui.row().w_fill().gap(6).children(|ui| {
                                        let (_, hresp) = ui.row().h(28).px(9).gap(5).rounded(5)
                                            .border(1, c(theme::BORDER()))
                                            .items_center().justify_center()
                                            .hover(|s| s.bg(c(theme::HOVER())))
                                            .children_with_response(|ui| {
                                                ui.text("+ 添加 Header").text_size(11).text_color(c(theme::MUTED()));
                                            });
                                        crate::components::settings_pages::ptr(ui, &hresp);
                                        if hresp.clicked() {
                                            shell.cfg.values.insert("model:headers", (nheaders + 1) as f32);
                                        }
                                    });
                                });
                                // import-model section: one stack child,
                                // border-top 1 + padding-top 14 + h30 button
                                // (web y645.1 h45 → button y660.1).
                                ui.column().w_fill().gap(0).children(|ui| {
                                    ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
                                    ui.row().w_fill().pt(14).children(|ui| {
                                        let (_, iresp) = ui.row().h(30).px(12).rounded(5)
                                            .border(1, c(theme::BORDER()))
                                            .items_center().justify_center()
                                            .hover(|s| s.bg(c(theme::HOVER())))
                                            .children_with_response(|ui| {
                                                ui.text("导入模型…").text_size(11).text_color(c(theme::MUTED()));
                                            });
                                        crate::components::settings_pages::ptr(ui, &iresp);
                                        if iresp.clicked() {
                                            let base = shell.cfg.texts.get(&format!("model:provider:{}:Base URL", field_values[0].1)).cloned().unwrap_or_default();
                                            shell.cfg.notice = crate::components::settings_pages::fetch_models_into(&mut shell.cfg, &base);
                                        }
                                    });
                                });
                                // Import checklist (web: 已获取 N 个模型 / 已添加 / 添加所选模型).
                                let import_list = shell.cfg.texts.get("model:import:list").cloned().unwrap_or_default();
                                if !import_list.is_empty() {
                                    let existing = crate::components::settings_pages::existing_model_ids(&shell.cfg);
                                    ui.column().w_fill().gap(4).children(|ui| {
                                        for id in import_list.lines() {
                                            let added = existing.iter().any(|e| e == id);
                                            let key = format!("import:{id}");
                                            let label = if added { format!("{id}（已添加）") } else { id.to_string() };
                                            if crate::components::settings_pages::checkbox_row(ui, &label, shell.cfg.toggle(&key, false)) && !added {
                                                shell.cfg.flip(&key, false);
                                            }
                                        }
                                        ui.row().w_fill().pt(6).children(|ui| {
                                            let (_, aresp) = ui.row().h(30).px(12).rounded(5)
                                                .bg(c(theme::ACCENT())).border(1, c(theme::ACCENT()))
                                                .items_center().justify_center()
                                                .children_with_response(|ui| {
                                                    ui.text("添加所选模型").text_size(11).font_semibold().text_color(c(0x182234));
                                                });
                                            crate::components::settings_pages::ptr(ui, &aresp);
                                            if aresp.clicked() {
                                                shell.cfg.notice = crate::components::settings_pages::add_selected_models(&shell.cfg);
                                            }
                                        });
                                    });
                                }
                            });
                        } else if section == "技能" {
                            // config-empty-state grid center min-height160 (:825).
                            ui.column().w_fill().h_fill().items_center().justify_center().children(|ui| {
                                ui.text("选择技能").text_size(12).text_color(c(theme::DIM()));
                            });
                        } else if section == "子代理" {
                            crate::components::settings_pages::agents_detail(ui, &mut shell.cfg);
                        } else if section == "插件" {
                            crate::components::settings_pages::plugins_detail(ui, &mut shell.cfg);
                        } else if section == "MCP" {
                            crate::components::settings_pages::mcp_detail(ui, &mut shell.cfg);
                        }
                        });
                        });
                    });
                    crate::geom::record("cfg_detail", dresp.rect());
                    }
                });
                ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
                // config-footer h52 pad 9 14 gap8.
                // config-footer h52 incl top border (separator above is the
                // border) → content row 51.
                let (_, fresp) = ui.row().w_fill().h(51).px(14).items_center().gap(8).justify_between().children_with_response(|ui| {
                    if section == "模型" {
                        ui.text(if shell.cfg.notice.is_empty() { "已打开的会话：重选该模型后生效。" } else { &shell.cfg.notice }).text_size(11).truncate().text_color(c(theme::DIM()));
                        ui.column().fill().children(|_| {});
                        let (_, save) = ui.row().w(96).h(32).rounded(5)
                            .bg(c(theme::ACCENT())).border(1, c(theme::ACCENT()))
                            .items_center().justify_center()
                            .children_with_response(|ui| {
                                ui.text("保存").text_size(12).font_semibold()
                                    .text_color(c(0x182234));
                            });
                        crate::geom::record("save", save.rect());
                        if save.clicked() { shell.cfg.notice = crate::components::settings_save::save_model(&shell.cfg); }
                    } else if let Some(summary) = crate::components::settings_pages::footer_summary(section) {
                        let text = if shell.cfg.notice.is_empty() { summary } else { shell.cfg.notice.clone() };
                        ui.text(&text).text_size(11).truncate().text_color(c(theme::DIM()));
                        ui.column().fill().children(|_| {});
                        if config_button(ui, if section == "MCP" { "保存" } else { "刷新" }, 0, false, 96) {
                            shell.cfg.notice = if section == "MCP" {
                                crate::components::settings_pages::save_mcp(&shell.cfg)
                            } else { "已刷新".to_string() };
                        }
                    }
                });
                crate::geom::record("footer", fresp.rect());
            });
        crate::geom::record("surface", sresp.rect());
    });
}

/// Model detail form (ModelsConfig model pane): ID/Name, capabilities,
/// specs, per-million pricing, test/remove. Fields seed from models.json
/// once per selection (cfg texts model:sel:*), save writes back.
fn model_detail(shell: &mut Shell, ui: &mut Ui<'_>, detail_w: i32) {
    let sel = shell.cfg.texts.get("model:selected").cloned().unwrap_or_default();
    let Some((provider, id)) = sel.split_once('/') else { return };
    let (provider, id) = (provider.to_string(), id.to_string());
    // Seed field texts from models.json when empty.
    if !shell.cfg.texts.contains_key("model:sel:ID") {
        let agent = crate::agent_dir();
        let mut seed: Vec<(String, String)> = vec![("ID".into(), id.clone())];
        let mut reasoning = false;
        let mut image = false;
        if let Some(text) = crate::file_cache::cached_read(&format!("{agent}/models.json")) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(m) = v.get("providers").and_then(|p| p.get(&provider))
                    .and_then(|p| p.get("models")).and_then(|m| m.as_array())
                    .and_then(|ms| ms.iter().find(|m| m.get("id").and_then(|i| i.as_str()) == Some(&id))) {
                    let gs = |k: &str| m.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
                    let gn = |k: &str| m.get(k).and_then(|x| x.as_f64())
                        .map(|n| if n.fract() == 0.0 { format!("{}", n as i64) } else { format!("{n}") })
                        .unwrap_or_default();
                    seed.push(("Name".into(), gs("name")));
                    seed.push(("contextWindow".into(), gn("contextWindow")));
                    seed.push(("maxTokens".into(), gn("maxTokens")));
                    for k in ["input", "output", "cacheRead", "cacheWrite"] {
                        let val = m.get("cost").and_then(|c| c.get(k)).and_then(|x| x.as_f64())
                            .map(|n| format!("{n}")).unwrap_or_default();
                        seed.push((format!("cost:{k}"), val));
                    }
                    for k in ["baseUrl", "api"] {
                        seed.push((k.into(), gs(k)));
                    }
                    if let Some(n) = m.get("inputLimits").and_then(|x| x.get("images"))
                        .and_then(|x| x.get("resize")).and_then(|x| x.get("maxBytes"))
                        .and_then(|x| x.as_u64()) {
                        seed.push(("imageMaxBytes".into(), n.to_string()));
                    }
                    if let Some(h) = m.get("headers").and_then(|x| x.as_object()) {
                        let mut hi = 0usize;
                        for (k, v) in h {
                            shell.cfg.texts.insert(format!("model:header:{hi}:key"), k.clone());
                            shell.cfg.texts.insert(format!("model:header:{hi}:value"),
                                v.as_str().unwrap_or("").to_string());
                            hi += 1;
                        }
                        shell.cfg.values.insert("model:headers".into(), hi as f32);
                    }
                    reasoning = m.get("reasoning").and_then(|x| x.as_bool()).unwrap_or(false);
                    image = m.get("input").and_then(|x| x.as_array())
                        .map(|a| a.iter().any(|x| x.as_str() == Some("image"))).unwrap_or(false);
                }
            }
        }
        for (k, v) in seed {
            shell.cfg.texts.entry(format!("model:sel:{k}")).or_insert(v);
        }
        shell.cfg.toggles.entry("model:sel:reasoning".into()).or_insert(reasoning);
        shell.cfg.toggles.entry("model:sel:image".into()).or_insert(image);
    }
    let field = |ui: &mut Ui<'_>, shell: &mut Shell, label: &str, key: &str, placeholder: &str| {
        ui.column().w_fill().gap(5).children(|ui| {
            ui.text(label).text_size(11).line_height(14.85).font_medium().text_color(c(theme::MUTED()));
            let val = shell.cfg.texts.entry(format!("model:sel:{key}")).or_default();
            ui.row().w_fill().h(32).px(9).items_center().rounded(5)
                .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
                .children(|ui| {
                    ui.text_input(val).unframed().w_fill().placeholder(placeholder);
                });
        });
    };
    ui.column().w(detail_w - 40).gap(16).children(|ui| {
        ui.row().w_fill().h(28).gap(8).items_center().justify_between().children(|ui| {
            ui.text("模型").text_size(11).font_semibold().line_height(14.85).text_color(c(theme::DIM()));
            ui.row().gap(8).items_center().children(|ui| {
                if config_button(ui, "测试", 0, true, 52) {
                    shell.cfg.notice = crate::components::settings_save::test_model(&shell.cfg);
                }
                if config_button(ui, "移除", 1, true, 52) {
                    shell.cfg.notice = crate::components::settings_save::delete_model(&mut shell.cfg);
                }
            });
        });
        ui.row().w_fill().gap(10).children(|ui| {
            field(ui, shell, "ID *", "ID", "model-id");
            field(ui, shell, "Name", "Name", "显示名称");
        });
        ui.row().w_fill().py(2).items_center().justify_between().children(|ui| {
            if config_button(ui, "填入模型信息", 0, true, 96) {
                shell.cfg.notice = crate::components::settings_save::fill_model_info(&mut shell.cfg);
            }
            ui.text("来源：models.dev ↗").text_size(10).line_height(15).text_color(c(theme::DIM()));
        });
        ui.column().w_fill().gap(0).children(|ui| {
            ui.text("能力").text_size(11).font_semibold().line_height(14.85).text_color(c(theme::DIM()));
            ui.row().mt(8).gap(20).min_h(18).items_center().children(|ui| {
                if crate::components::settings_pages::checkbox_row(ui, "推理 / 思考", shell.cfg.toggle("model:sel:reasoning", false)) {
                    shell.cfg.flip("model:sel:reasoning", false);
                    ui.request_repaint();
                }
                if crate::components::settings_pages::checkbox_row(ui, "图片输入", shell.cfg.toggle("model:sel:image", false)) {
                    shell.cfg.flip("model:sel:image", false);
                    ui.request_repaint();
                }
            });
        });
        // models.modelSpecs section: heading row with the price edit link,
        // then the two-column specs grid (ModelsConfig.tsx 1264-1298).
        ui.column().w_fill().gap(0).children(|ui| {
            ui.row().w_fill().items_center().justify_between().children(|ui| {
                ui.text("模型规格").text_size(11).font_semibold().line_height(14.85).text_color(c(theme::DIM()));
                let editing = shell.cfg.toggle("model:edit-price", false);
                let (_, presp) = ui.row().px(4).py(2).rounded(4).hover(|s| s.bg(c(theme::HOVER())))
                    .children_with_response(|ui| {
                        ui.text(if editing { "完成" } else { "编辑价格" }).text_size(10)
                            .text_color(c(theme::ACCENT()));
                    });
                crate::components::settings_pages::ptr(ui, &presp);
                if presp.clicked() {
                    shell.cfg.flip("model:edit-price", false);
                    ui.request_repaint();
                }
            });
            ui.row().w_fill().mt(13).gap(10).children(|ui| {
                field(ui, shell, "上下文窗口（tokens）", "contextWindow", "128000");
                field(ui, shell, "最大输出 tokens", "maxTokens", "16384");
            });
            // models.costPerMillion: uppercase 10px dim heading, margin-top 16.
            ui.column().w_fill().mt(16).gap(0).children(|ui| {
                ui.text("每百万 TOKENS 价格").text_size(10).font_semibold().line_height(15)
                    .text_color(c(theme::DIM()));
                if shell.cfg.toggle("model:edit-price", false) {
                    ui.row().w_fill().mt(8).gap(8).children(|ui| {
                        field(ui, shell, "输入", "cost:input", "0");
                        field(ui, shell, "输出", "cost:output", "0");
                        field(ui, shell, "缓存读取", "cost:cacheRead", "0");
                        field(ui, shell, "缓存写入", "cost:cacheWrite", "0");
                    });
                } else {
                    ui.row().w_fill().mt(8).gap(16).children(|ui| {
                        let cols: [(&str, &str); 4] = [
                            ("输入", "cost:input"),
                            ("输出", "cost:output"),
                            ("缓存读取", "cost:cacheRead"),
                            ("缓存写入", "cost:cacheWrite"),
                        ];
                        let col_w = ((detail_w - 40 - 16 * 3) / 4).max(60);
                        for (label, key) in cols {
                            let val = shell.cfg.texts.get(&format!("model:sel:{key}"))
                                .cloned().unwrap_or_default();
                            let missing = val.is_empty();
                            ui.column().w(col_w).gap(0).children(|ui| {
                                ui.text(label).text_size(10).line_height(15).text_color(c(theme::DIM()));
                                ui.text(if missing { "未提供".to_string() } else { format!("${val}") })
                                    .mt(4).text_size(12).line_height(18).mono()
                                    .text_color(c(if missing { theme::DIM() } else { theme::TEXT() }));
                            });
                        }
                    });
                }
            });
        });
        // Advanced settings section (ModelsConfig.tsx 1347-1380): border-top
        // 1, padding-top 4, 48px toggle row with the summary and a 16px
        // chevron; expanded fields below.
        let advanced_open = shell.cfg.toggle("model:advanced", false);
        ui.column().w_fill().gap(0).children(|ui| {
            ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
            let (_, aresp) = ui.row().w_fill().pt(4).children_with_response(|ui| {
                let (_, btn) = ui.row().w_fill().min_h(48).py(8).gap(10).items_center()
                    .children_with_response(|ui| {
                        let summary = advanced_summary(&shell.cfg);
                        ui.column().w_fill().gap(0).children(|ui| {
                            ui.text("高级设置").text_size(11).font_semibold().line_height(14.85).text_color(c(theme::TEXT()));
                            ui.text(&summary).mt(3).text_size(10).line_height(15).truncate().text_color(c(theme::DIM()));
                        });
                        ui.row().w(18).h(18).items_center().justify_center().children(|ui| {
                            crate::icons::draw(ui,
                                if advanced_open { crate::icons::WebIcon::ChevronUp } else { crate::icons::WebIcon::ChevronDown },
                                16.0, c(theme::DIM()));
                        });
                    });
                crate::components::settings_pages::ptr(ui, &btn);
                if btn.clicked() {
                    shell.cfg.flip("model:advanced", false);
                    ui.request_repaint();
                }
            });
            let _ = aresp;
            if advanced_open {
                ui.column().w_fill().gap(14).pt(4).pb(16).children(|ui| {
                    let pbase = provider_base_url(&provider).unwrap_or_else(|| "沿用 Provider 默认设置".to_string());
                    field(ui, shell, "Base URL 覆盖", "baseUrl", &pbase);
                    ui.column().w_fill().gap(5).children(|ui| {
                        ui.text("API 覆盖").text_size(11).line_height(14.85).font_medium().text_color(c(theme::MUTED()));
                        let fw = detail_w - 40;
                        let val = shell.cfg.texts.entry("model:sel:api".to_string()).or_default();
                        ui.row().w(fw).h(32).px(9).gap(6).rounded(5)
                            .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
                            .items_center()
                            .children(|ui| {
                                ui.text_input(val).unframed().w(fw - 34).placeholder("— 默认 / none —");
                                crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
                            });
                    });
                    ui.column().w_fill().gap(5).children(|ui| {
                        ui.text("Headers").text_size(11).line_height(14.85).font_medium().text_color(c(theme::MUTED()));
                        let nheaders = shell.cfg.values.get("model:headers").copied().unwrap_or(0.0) as usize;
                        for hi in 0..nheaders {
                            ui.row().w_fill().gap(6).items_center().children(|ui| {
                                for part in ["key", "value"] {
                                    let hk = format!("model:header:{hi}:{part}");
                                    let val = shell.cfg.texts.entry(hk).or_default();
                                    ui.row().w_fill().h(28).px(8).rounded(5).border(1, c(theme::BORDER())).bg(c(theme::PANEL())).items_center().children(|ui| {
                                        ui.text_input(val).unframed().w_fill().mono();
                                    });
                                }
                                let (_, xresp) = ui.row().w(28).h(28).items_center().justify_center().rounded(5).hover(|s| s.bg(c(theme::HOVER()))).children_with_response(|ui| {
                                    ui.text("✕").text_size(11).text_color(c(theme::MUTED()));
                                });
                                crate::components::settings_pages::ptr(ui, &xresp);
                                if xresp.clicked() {
                                    shell.cfg.values.insert("model:headers", (nheaders - 1) as f32);
                                    ui.request_repaint();
                                }
                            });
                        }
                        ui.row().w_fill().gap(6).children(|ui| {
                            let (_, hresp) = ui.row().h(28).px(9).gap(5).rounded(5)
                                .border(1, c(theme::BORDER()))
                                .items_center().justify_center()
                                .hover(|s| s.bg(c(theme::HOVER())))
                                .children_with_response(|ui| {
                                    ui.text("+ 添加 Header").text_size(11).text_color(c(theme::MUTED()));
                                });
                            crate::components::settings_pages::ptr(ui, &hresp);
                            if hresp.clicked() {
                                shell.cfg.values.insert("model:headers", (nheaders + 1) as f32);
                                ui.request_repaint();
                            }
                        });
                        ui.text("覆盖 Provider 的同名 Header。").mt(2).text_size(10)
                            .text_color(c(theme::DIM()));
                    });
                    let img_limit = shell.cfg.texts.get("model:sel:imageMaxBytes")
                        .map(|s| !s.trim().is_empty()).unwrap_or(false);
                    if shell.cfg.toggle("model:sel:image", false) || img_limit {
                        field(ui, shell, "图片大小上限（字节）", "imageMaxBytes", "4718592");
                        let raw = shell.cfg.texts.get("model:sel:imageMaxBytes")
                            .cloned().unwrap_or_default();
                        let parsed = if !raw.trim().is_empty() && raw.trim().bytes().all(|b| b.is_ascii_digit()) {
                            raw.trim().parse::<u64>().ok().filter(|n| *n >= 1)
                        } else { None };
                        let def = format_image_bytes(4718592);
                        let help = match parsed {
                            Some(n) => format!("{} · 单张图片 base64 后的上限，留空使用默认 {}。",
                                format_image_bytes(n), def),
                            None => format!("单张图片 base64 后的上限，留空使用默认 {}。", def),
                        };
                        ui.text(&help).mt(2).text_size(10).line_height(15).text_color(c(theme::DIM()));
                        ui.text("inputLimits.images.resize.maxBytes").mt(2).text_size(10)
                            .mono().line_height(15).text_color(c(theme::DIM()));
                    }
                });
            }
        });
        provider_usage_section(ui, shell, &provider);
    });
}

/// ProviderUsageSummary (ModelsConfig): only for usage providers;
/// refresh POSTs /api/provider-usage/query on the pi-web server,
/// report buckets/metrics in the 180px label grid.
fn provider_usage_section(ui: &mut Ui<'_>, shell: &mut Shell, provider: &str) {
    use crate::components::provider_usage_summary as pus;
    if !crate::lib::provider_usage_ids::is_provider_usage_id(provider) { return; }
    let cache_key = format!("usage:{provider}");
    let error_key = format!("usage-err:{provider}");
    ui.column().w_fill().pt(10).gap(10).children(|ui| {
        ui.row().items_center().gap(8).children(|ui| {
            ui.text("用量").text_size(13).font_semibold().line_height(17.55)
                .text_color(c(theme::TEXT()));
            let (_, resp) = ui.row().w(32).h(30).rounded(5).items_center()
                .justify_center().hover(|s| s.bg(c(theme::HOVER())))
                .children_with_response(|ui| {
                    crate::icons::draw(ui, crate::icons::WebIcon::Refresh, 14.0, c(theme::DIM()));
                });
            crate::components::settings_pages::ptr(ui, &resp);
            if resp.clicked() {
                let base = std::env::var("PI_CPUI_WEB_URL")
                    .unwrap_or_else(|_| "http://127.0.0.1:30141".to_string());
                let body = format!("{{\"providerId\":{}}}",
                    crate::lib::builtin_extensions::json_string(provider));
                let out = std::process::Command::new("curl")
                    .args(["-s", "--max-time", "10", "-X", "POST",
                        "-H", "Content-Type: application/json",
                        "-d", &body, &format!("{base}/api/provider-usage/query")])
                    .output();
                match out {
                    Ok(out) => {
                        let text = String::from_utf8_lossy(&out.stdout).to_string();
                        let v: serde_json::Value = serde_json::from_str(&text)
                            .unwrap_or(serde_json::Value::Null);
                        if v["status"].as_str() == Some("ready") {
                            shell.cfg.texts.insert(cache_key.clone(), text);
                            shell.cfg.texts.remove(&error_key);
                        } else {
                            let msg = v["message"].as_str()
                                .or_else(|| v["error"].as_str())
                                .unwrap_or("查询失败").to_string();
                            shell.cfg.texts.insert(error_key.clone(), msg);
                        }
                    }
                    Err(e) => {
                        shell.cfg.texts.insert(error_key.clone(),
                            format!("查询失败（pi-web 未运行？）：{e}"));
                    }
                }
                ui.request_repaint();
            }
        });
        if let Some(err) = shell.cfg.texts.get(&error_key).cloned() {
            ui.text(&err).text_size(12).text_color(c(theme::DANGER()));
        }
        let report = shell.cfg.texts.get(&cache_key)
            .and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok())
            .and_then(|v| v.get("report").cloned());
        match report {
            None => {
                if !shell.cfg.texts.contains_key(&error_key) {
                    ui.text("尚未查询").text_size(12).text_color(c(theme::DIM()));
                }
            }
            Some(report) => {
                ui.column().w(420).gap(8).children(|ui| {
                    if let Some(buckets) = report["buckets"].as_array() {
                        for b in buckets {
                            let label = pus::format_bucket_label(
                                b["label"].as_str().unwrap_or(""),
                                b["groupLabel"].as_str());
                            let value = pus::format_bucket(
                                b["unit"].as_str().unwrap_or(""),
                                b["remaining"].as_f64(), b["limit"].as_f64(),
                                b["resetsAt"].as_f64(), b["currency"].as_str(),
                                b["period"].as_str(), "可用");
                            ui.row().gap(14).items_center().children(|ui| {
                                ui.row().w(180).children(|ui| {
                                    ui.text(&label).text_size(12).mono().truncate()
                                        .text_color(c(theme::MUTED()));
                                });
                                ui.text(&value).text_size(12).mono().truncate()
                                    .text_color(c(theme::TEXT()));
                            });
                        }
                    }
                    if let Some(metrics) = report["metrics"].as_array() {
                        for m in metrics {
                            let raw = match &m["value"] {
                                serde_json::Value::String(s) => s.clone(),
                                other => other.to_string(),
                            };
                            let value = pus::format_metric(
                                m["unit"].as_str(), m["currency"].as_str(), &raw);
                            ui.row().gap(14).items_center().children(|ui| {
                                ui.row().w(180).children(|ui| {
                                    ui.text(m["label"].as_str().unwrap_or(""))
                                        .text_size(12).mono().truncate()
                                        .text_color(c(theme::MUTED()));
                                });
                                ui.text(&value).text_size(12).mono().truncate()
                                    .text_color(c(theme::TEXT()));
                            });
                        }
                    }
                });
            }
        }
    });
}

/// ModelsConfig's advancedSummary: the overrides in effect, else the
/// provider-defaults line.
fn advanced_summary(cfg: &crate::components::settings_pages::CfgState) -> String {
    let mut parts: Vec<String> = Vec::new();
    let base = cfg.texts.get("model:sel:baseUrl").map(|s| s.trim()).unwrap_or("");
    if !base.is_empty() { parts.push("Base URL 覆盖".to_string()); }
    let api = cfg.texts.get("model:sel:api").map(|s| s.trim()).unwrap_or("");
    if !api.is_empty() { parts.push(format!("API: {api}")); }
    let nheaders = cfg.values.get("model:headers").copied().unwrap_or(0.0) as usize;
    if nheaders > 0 { parts.push(format!("Headers：{nheaders}")); }
    if let Some(raw) = cfg.texts.get("model:sel:imageMaxBytes") {
        if !raw.trim().is_empty() && raw.trim().bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = raw.trim().parse::<u64>() {
                if n >= 1 { parts.push(format!("图片 ≤ {}", format_image_bytes(n))); }
            }
        }
    }
    if parts.is_empty() { "沿用 Provider 默认设置".to_string() } else { parts.join(" · ") }
}

/// The provider's baseUrl, used as the Base URL override placeholder
/// (ModelsConfig.tsx: `provider.baseUrl ?? t("models.providerDefaults")`).
fn provider_base_url(provider: &str) -> Option<String> {
    let agent = crate::agent_dir();
    let text = crate::file_cache::cached_read(&format!("{agent}/models.json"))?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("providers")?.get(provider)?.get("baseUrl")?.as_str()
        .filter(|s| !s.is_empty()).map(|s| s.to_string())
}

/// lib/model-image-limits.ts formatImageBytes: `512 KiB`, `4.5 MiB`.
fn format_image_bytes(bytes: u64) -> String {
    let units = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let rounded = if unit == 0 { format!("{}", value) }
        else { format!("{}", (value * 10.0).round() / 10.0) };
    format!("{rounded} {}", units[unit])
}
