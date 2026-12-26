//! Settings pages beyond Models: Skills / Agents / Plugins / MCP
//! (settings.css config-* + agents-* + mcp-* classes; components
//! AgentsConfig.tsx / PluginsConfig.tsx / McpConfig.tsx).

use cpui::Ui;

use crate::components::settings_dialog::config_button;
use crate::theme::{self, c};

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

pub fn unchecked_switch(ui: &mut Ui<'_>) {
    ui.stack().w(32).h(18).children(|ui| {
        ui.row().w(32).h(18).rounded(9)
            .border(1, c(theme::BORDER())).bg(c(theme::SELECTED())).children(|_| {});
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

fn field_label(ui: &mut Ui<'_>, label: &str) {
    ui.text(label).text_size(11).line_height(14.85).font_medium()
        .text_color(c(theme::MUTED()));
}

fn field_box(ui: &mut Ui<'_>, h: i32, mono: bool, text: &str) {
    ui.row().w_fill().h(h).px(9).items_center().rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::BG()))
        .children(|ui| {
            if mono {
                ui.text(text).text_size(12).mono().truncate().text_color(c(theme::TEXT()));
            } else {
                ui.text(text).text_size(12).truncate().text_color(c(theme::TEXT()));
            }
        });
}

fn checkbox_row(ui: &mut Ui<'_>, label: &str, checked: bool) {
    ui.row().gap(7).items_center().children(|ui| {
        ui.row().w(13).h(13).rounded(2)
            .border(1, c(theme::BORDER()))
            .bg(c(if checked { theme::ACCENT() } else { theme::BG() }))
            .items_center().justify_center()
            .children(|ui| {
                if checked {
                    crate::icons::draw(ui, crate::icons::WebIcon::Check, 9.0, c(theme::BG()));
                }
            });
        ui.text(label).text_size(12).text_color(c(theme::MUTED()));
    });
}

fn group_label(ui: &mut Ui<'_>, label: &str) {
    ui.row().w_fill().h(21).px(8).items_center().gap(6).children(|ui| {
        ui.text(label).text_size(10).font_semibold().text_color(c(theme::DIM()));
    });
}

fn sidebar_item(ui: &mut Ui<'_>, label: &str, dot: Option<bool>, muted: bool, selected: bool) {
    let row = ui.row().w_fill().h(30).px(8).gap(8).items_center().rounded(5);
    let row = if selected { row.bg(c(theme::SELECTED())) } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
    row.children(|ui| {
        if let Some(active) = dot {
            status_dot(ui, active);
        }
        let col = if muted { theme::DIM() } else { theme::TEXT() };
        ui.text(label).text_size(12).truncate().text_color(c(col));
    });
}

struct McpServerRow {
    name: String,
    enabled: bool,
    direct: bool,
    url: String,
    path: String,
}

fn mcp_servers() -> Vec<McpServerRow> {
    let home = std::env::var("HOME").unwrap_or_default();
    let path = format!("{home}/.pi/agent/mcp.json");
    let mut out = Vec::new();
    let Ok(text) = std::fs::read_to_string(&path) else { return out };
    use crate::lib::codemode_settings::SettingsValue as SV;
    if let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) {
        if let Some(SV::Object(servers)) = v.as_object().and_then(|o| o.get("mcpServers")) {
            for (name, cfg) in servers {
                let o = cfg.as_object();
                let get = |k: &str| match o.and_then(|m| m.get(k)) {
                    Some(SV::String(s)) => s.clone(),
                    _ => String::new(),
                };
                let enabled = match o.and_then(|m| m.get("enabled")) {
                    Some(SV::Bool(b)) => *b,
                    _ => true,
                };
                let direct = get("exposure") == "direct";
                out.push(McpServerRow {
                    name: name.clone(),
                    enabled,
                    direct,
                    url: get("url"),
                    path: path.clone(),
                });
            }
        }
    }
    out
}

fn extensions_list() -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let dir = format!("{home}/.pi/agent/extensions");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            let display = fname.strip_suffix(".js").unwrap_or(&fname).to_string();
            out.push((display, format!("{home}/.pi/agent/extensions/{fname}")));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// agents-feature-setting: content 67 + border-bottom 1 = 68.
pub fn agents_feature(ui: &mut Ui<'_>) {
    let (_, resp) = ui.column().w_fill().h(68).children_with_response(|ui| {
        ui.row().w_fill().h(67).px(18).gap(18).items_center().bg(c(theme::PANEL()))
            .children(|ui| {
                ui.column().gap(3).children(|ui| {
                    ui.text("启用 Pi Web 内置子代理").text_size(12).font_semibold()
                        .text_color(c(theme::TEXT()));
                    ui.text("提供 Pi Web 集成的 Agent 工具，并停用发生冲突的 pi-subagents 扩展。")
                        .text_size(12).truncate().text_color(c(theme::MUTED()));
                });
                ui.spacer();
                ui.row().gap(10).items_center().children(|ui| {
                    ui.row().gap(5).items_center().children(|ui| {
                        ui.text("并发子代理数").text_size(11).text_color(c(theme::MUTED()));
                        ui.row().w(52).h(28).rounded(4).border(1, c(theme::BORDER()))
                            .bg(c(theme::BG())).items_center().justify_center()
                            .children(|ui| {
                                ui.text("10").text_size(11).text_color(c(theme::TEXT()));
                            });
                    });
                    unchecked_switch(ui);
                });
            });
        ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
    });
    crate::geom::record("agents_feature", resp.rect());
}

/// Sidebar list contents for sections other than Models (inside the px6 py8
/// scroll column). Returns true when it rendered something.
pub fn sidebar_for(ui: &mut Ui<'_>, section: &'static str) -> bool {
    match section {
        "技能" => {
            ui.row().h(38).px(8).py(10).items_center().children(|ui| {
                ui.text("未找到技能").text_size(12).text_color(c(theme::DIM()));
            });
        }
        "子代理" => {
            group_label(ui, "内置");
            for (i, name) in ["Explore", "General purpose", "Plan"].iter().enumerate() {
                sidebar_item(ui, name, Some(true), false, i == 0);
            }
        }
        "插件" => {
            group_label(ui, "扩展");
            for (i, (name, _)) in extensions_list().iter().enumerate() {
                sidebar_item(ui, name, Some(true), false, i == 0);
            }
        }
        "MCP" => {
            ui.column().w_fill().gap(4).children(|ui| {
                sidebar_item(ui, "代码模式", None, false, false);
            });
            group_label(ui, "项目");
            ui.row().w_fill().h(21).px(8).items_center().gap(6).children(|ui| {
                ui.text("全局").text_size(10).font_semibold().text_color(c(theme::DIM()));
                ui.spacer();
                let servers = mcp_servers();
                let enabled_n = servers.iter().filter(|s| s.enabled).count();
                ui.text(&format!("{}/{}", enabled_n, servers.len()))
                    .text_size(10).mono().text_color(c(theme::DIM()));
            });
            for (i, srv) in mcp_servers().iter().enumerate() {
                sidebar_item(ui, &srv.name, Some(srv.enabled && !srv.direct),
                    srv.direct || !srv.enabled, i == 0);
            }
        }
        _ => return false,
    }
    true
}

pub fn list_action_label(section: &str) -> &'static str {
    match section {
        "模型" => "添加 Provider",
        "技能" => "添加技能",
        "子代理" => "新建子代理",
        "插件" => "添加插件",
        _ => "添加 MCP",
    }
}

pub fn agents_detail(ui: &mut Ui<'_>) {
    ui.column().w_fill().gap(16).children(|ui| {
        ui.row().w_fill().h(28).gap(12).items_center().children(|ui| {
            ui.row().gap(7).items_center().children(|ui| {
                scope_tag(ui, "内置", false);
                ui.text("内置配置").text_size(11).mono().truncate()
                    .text_color(c(theme::DIM()));
            });
            ui.spacer();
            config_button(ui, "创建副本", 0, true, 66);
        });
        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "子代理 ID");
                ui.row().w_fill().h(34).px(9).items_center().children(|ui| {
                    ui.text("explore").text_size(12).mono().text_color(c(theme::TEXT()));
                });
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "显示名称");
                field_box(ui, 34, false, "Explore");
            });
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "描述");
            field_box(ui, 34, false, "Explore the codebase to answer questions");
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "系统指令");
            ui.row().w_fill().h(195).p(9).rounded(5)
                .border(1, c(theme::BORDER())).bg(c(theme::BG()))
                .items_start().children(|ui| {
                    ui.text("Explore the codebase to answer questions about the repository. Read files, search code, and report findings.")
                        .text_size(12).truncate().text_color(c(theme::TEXT()));
                });
        });
        ui.column().w_fill().gap(8).children(|ui| {
            field_label(ui, "工具");
            ui.row().gap(16).children(|ui| {
                for (tool, checked) in [
                    ("read", true), ("bash", true), ("edit", false), ("write", false),
                    ("grep", true), ("find", true), ("ls", true),
                ] {
                    checkbox_row(ui, tool, checked);
                }
            });
        });
        ui.column().w_fill().gap(8).children(|ui| {
            field_label(ui, "资源");
            ui.row().gap(16).children(|ui| {
                checkbox_row(ui, "加载技能", true);
                checkbox_row(ui, "加载扩展", true);
            });
        });
        ui.column().w_fill().gap(8).children(|ui| {
            field_label(ui, "代码模式");
            ui.text("「跟随父会话」沿用父会话当前的代码模式启用状态。")
                .text_size(11).truncate().text_color(c(theme::MUTED()));
        });
        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "指定模型");
                ui.row().w_fill().h(32).px(9).rounded(5)
                    .border(1, c(theme::BORDER())).bg(c(theme::BG()))
                    .items_center().justify_between().children(|ui| {
                        ui.text("跟随父会话").text_size(12).truncate().text_color(c(theme::TEXT()));
                        crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
                    });
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "思考级别");
                field_box(ui, 32, false, "继承");
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "最大轮次");
                field_box(ui, 32, true, "继承父会话");
            });
        });
    });
}

pub fn plugins_detail(ui: &mut Ui<'_>) {
    let exts = extensions_list();
    let (name, path) = exts.first().cloned()
        .unwrap_or_else(|| ("（没有插件）".to_string(), String::new()));
    ui.column().w_fill().gap(16).children(|ui| {
        ui.row().w_fill().h(28).gap(12).items_center().children(|ui| {
            scope_tag(ui, "全局", false);
            ui.text(name).text_size(14).font_semibold().truncate()
                .text_color(c(theme::TEXT()));
        });
        for (label, value, mono) in [
            ("状态", "已加载".to_string(), false),
            ("安装路径", path, true),
        ] {
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text(label).text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    if mono {
                        ui.text(value).text_size(12).mono().text_color(c(theme::TEXT()));
                    } else {
                        ui.text(value).text_size(12).text_color(c(theme::TEXT()));
                    }
                });
            });
        }
    });
}

pub fn mcp_detail(ui: &mut Ui<'_>) {
    let servers = mcp_servers();
    let sel = servers.first();
    let (name, url, path, enabled) = match sel {
        Some(s) => (s.name.clone(), s.url.clone(), s.path.clone(), s.enabled),
        None => ("（未配置 MCP）".to_string(), String::new(), String::new(), false),
    };
    ui.column().w_fill().gap(16).children(|ui| {
        ui.column().w_fill().gap(9).children(|ui| {
            ui.row().w_fill().h(28).gap(12).items_center().children(|ui| {
                ui.row().gap(7).items_center().children(|ui| {
                    scope_tag(ui, "全局", false);
                    ui.text(name).text_size(14).font_semibold().truncate()
                        .text_color(c(theme::TEXT()));
                });
                ui.spacer();
                ui.row().gap(8).items_center().children(|ui| {
                    config_button(ui, "测试连接", 0, true, 66);
                    config_button(ui, "移除", 1, true, 44);
                    if enabled { checked_switch(ui); } else { unchecked_switch(ui); }
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("状态").text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text("已在会话中连接").text_size(12).font_semibold()
                        .text_color(c(theme::ACCENT()));
                    ui.text("/tmp 中的一个会话于 20:38 连接了它。")
                        .text_size(12).truncate().text_color(c(theme::DIM()));
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("URL").text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    ui.text(url).text_size(11).mono().truncate().text_color(c(theme::TEXT()));
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("登录").text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text("未登录。").text_size(12).text_color(c(theme::TEXT()));
                    config_button(ui, "登录", 2, true, 44);
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("工具").text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.row().w(139).h(32).px(8).rounded(5)
                        .border(1, c(theme::BORDER())).bg(c(theme::BG()))
                        .items_center().justify_between().children(|ui| {
                            ui.text("直接暴露").text_size(12).truncate().text_color(c(theme::TEXT()));
                            crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
                        });
                    ui.text("只列出服务器名称和简介，代码模式脚本按需搜索它的工具。")
                        .text_size(12).truncate().text_color(c(theme::MUTED()));
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("文件").text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    ui.text(path).text_size(11).mono().truncate().text_color(c(theme::TEXT()));
                });
            });
        });
    });
}

pub fn footer_summary(section: &str) -> Option<String> {
    match section {
        "插件" => Some(format!("{} 扩展 · 0 技能 · 0 提示 · 0 主题", extensions_list().len())),
        "MCP" => {
            let servers = mcp_servers();
            let on = servers.iter().filter(|s| s.enabled).count();
            Some(format!("已开启 {}/{} 个服务器", on, servers.len()))
        }
        _ => None,
    }
}
