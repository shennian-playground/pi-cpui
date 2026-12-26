//! Settings dialog (pi-web SettingsPanel + app/settings.css:1533-1760).
//! Surface 1080x84vh, header min-height 50 pad 0 52 0 18, tabs w96 gap2
//! ml22, config-sidebar w240, item h30 pad 0 8 radius5, detail pad20.
use cpui::{IconName, Ui};
use crate::app::Shell;
use crate::theme::{self, c};

pub fn settings_dialog(shell: &mut Shell, ui: &mut Ui<'_>, vw: i32, vh: i32) {
    let Some(section) = shell.sidebar_panel else { return };
    if !matches!(section, "模型" | "技能" | "设置") { return; }
    let w = 1080.min(vw - 16);
    let h = (vh * 84 / 100).min(vh - 16);
    // backdrop rgba(0,0,0,0.38): dim approximation via dark bg stack.
    ui.stack().fill().children(|ui| {
        // backdrop rgba(0,0,0,0.38) over bg #1a1a1a ~= #101010.
        ui.column().fill().bg(c(0x101010)).children(|_| {});
        ui.column().absolute().left((vw - w) / 2).top((vh - h) / 2)
            .w(w).h(h).bg(c(theme::BG())).rounded(8)
            .border(1, c(theme::BORDER()))
            .children(|ui| {
                // header
                ui.row().w_fill().h(50).pl(18).pr(52).items_center().children(|ui| {
                    ui.text("设置").text_size(15).font_bold();
                    ui.column().w(22).children(|_| {});
                    for (tab, icon) in [
                        ("常规", crate::icons::WebIcon::Settings),
                        ("模型", crate::icons::WebIcon::Models),
                        ("技能", crate::icons::WebIcon::Skills),
                        ("子代理", crate::icons::WebIcon::Agents),
                        ("插件", crate::icons::WebIcon::Plugins),
                        ("MCP", crate::icons::WebIcon::Mcp),
                    ] {
                        let active = tab == section || (section == "设置" && tab == "常规");
                        ui.stack().w(96).h(50).children(|ui| {
                            ui.row().w(96).h(50).gap(5).items_center().justify_center()
                                .children(|ui| {
                                    crate::icons::draw(ui, icon, 16.0,
                                        c(if active { theme::TEXT() } else { theme::MUTED() }));
                                    ui.text(tab).text_size(12)
                                        .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                                });
                            if active {
                                // ::after w24 h2 accent bottom center (:1610).
                                ui.row().absolute().left(36).top(48).w(24).h(2)
                                    .bg(c(theme::ACCENT())).children(|_| {});
                            }
                        });
                    }
                    ui.spacer();
                    if ui.button("×").ghost().small().clicked() {
                        shell.sidebar_panel = Some("文件");
                    }
                });
                ui.separator();
                if section == "设置" {
                    // settings-general full width, no config header/sidebar/footer.
                    ui.scroll().fill().children(|ui| {
                        ui.column().w_fill().pt(26).pb(40).items_center().children(|ui| {
                            ui.column().w(600).gap(30).children(|ui| {
                                // 外观: theme-options grid max428 pad4 gap10 row40
                                // (settings.css:1806), tile span3=76, wide span5.
                                ui.column().gap(5).children(|ui| {
                                    ui.text("外观").text_size(13).font_bold();
                                    ui.column().w(428).p(4).gap(10).children(|ui| {
                                        ui.row().w(420).h(40).rounded(9).bg(c(theme::PANEL()))
                                            .items_center().justify_center().children(|ui| {
                                                ui.text("跟随系统").text_size(12);
                                            });
                                        // tile bg/accent from globals.css data-theme blocks.
                                        for row in [
                                            [("浅色", 0xffffff, 0x245bce), ("雾青", 0xf4f8f7, 0x1e6559), ("丁香", 0xf8f6fc, 0x6a43a8), ("暖沙", 0xfaf6ee, 0x7a4f10), ("蔷薇", 0xfcf7f8, 0x914360)],
                                            [("深色", 0x1a1a1a, 0xa4c2f4), ("松夜", 0x19201f, 0xacccb7), ("暮紫", 0x1e1a24, 0xcdb4f0), ("余烬", 0x1f1a16, 0xe8b27a), ("岩蓝", 0x161b26, 0x8ccfe0)],
                                        ] {
                                            ui.row().gap(10).children(|ui| {
                                                for (name, bg, accent) in row {
                                                    ui.row().w(76).h(40).rounded(9).bg(c(bg))
                                                        .border(1, c(theme::BORDER()))
                                                        .items_center().justify_center().children(|ui| {
                                                            ui.text(name).text_size(12).font_bold()
                                                                .text_color(c(accent));
                                                        });
                                                }
                                            });
                                        }
                                        ui.row().gap(10).children(|ui| {
                                            for (name, bg, accent) in [("高对比浅色", 0xffffff, 0x0034a0), ("高对比深色", 0x000000, 0xffd60a), ("Zenburn", 0x3f3f3f, 0xf0dfaf)] {
                                                ui.row().w(133).h(40).rounded(9).bg(c(bg))
                                                    .border(1, c(theme::BORDER()))
                                                    .items_center().justify_center().children(|ui| {
                                                        ui.text(name).text_size(11).font_bold()
                                                            .text_color(c(accent));
                                                    });
                                            }
                                        });
                                    });
                                });
                                // 字体与排版: desc 11 dim, range option w420 h46,
                                // header h28 gap8 label12 (geom 实测).
                                ui.column().gap(5).children(|ui| {
                                    ui.text("字体与排版").text_size(13).font_bold();
                                    ui.text("填写本机已安装的字体名，多个用逗号分隔，留空使用默认。等宽字体用于代码和终端。仅保存在当前浏览器。")
                                        .text_size(11).text_color(c(theme::DIM()));
                                    for (label, value) in [("界面字体", "常规"), ("等宽字体", "常规"), ("聊天和终端字体大小", "14px"), ("聊天内容宽度", "820px")] {
                                        ui.column().w(420).h(46).children(|ui| {
                                            ui.row().w_fill().h(28).gap(8).items_center().justify_between().children(|ui| {
                                                ui.text(label).text_size(12);
                                                ui.text(value).text_size(11).text_color(c(theme::DIM()));
                                            });
                                            // range track h4 + knob 12 accent.
                                            ui.stack().w_fill().h(12).children(|ui| {
                                                ui.row().absolute().left(0).top(4).w(420).h(4)
                                                    .rounded(2).bg(c(theme::HOVER())).children(|_| {});
                                                ui.row().absolute().left(200).top(0).w(12).h(12)
                                                    .rounded(6).bg(c(theme::ACCENT())).children(|_| {});
                                            });
                                        });
                                    }
                                });
                                // 对话/提示: chat-options w420 gap12, switch-option
                                // h28 gap16 label12 (geom 实测).
                                for (heading, labels) in [
                                    ("对话", ["默认展开思考块", "选中文字时显示操作浮窗", "发送按键", "引导消息", "后续消息"].as_slice()),
                                    ("提示", ["缓存未命中", "缓存预热", "压缩费用", "推理被丢弃"].as_slice()),
                                ] {
                                    ui.column().gap(5).children(|ui| {
                                        ui.text(heading).text_size(13).font_bold();
                                        ui.column().w(420).gap(12).children(|ui| {
                                            for label in labels {
                                                ui.row().w_fill().h(28).gap(16).items_center().justify_between().children(|ui| {
                                                    ui.text(label).text_size(12);
                                                    ui.stack().w(32).h(18).children(|ui| {
                                                        ui.row().w(32).h(18).rounded(9)
                                                            .bg(c(theme::ACCENT())).children(|_| {});
                                                        ui.row().absolute().left(17).top(3).w(12).h(12)
                                                            .rounded(6).bg(c(theme::TEXT())).children(|_| {});
                                                    });
                                                });
                                            }
                                        });
                                    });
                                }
                                // 侧边栏/内置工具/网络代理/后台推送/语言 (geom 实测).
                                ui.column().gap(5).children(|ui| {
                                    ui.text("侧边栏").text_size(13).font_bold();
                                    ui.row().w(420).h(34).gap(16).items_center().justify_between().children(|ui| {
                                        ui.text("文件浏览器").text_size(12);
                                        ui.row().gap(8).children(|ui| {
                                            ui.text("会话下方").text_size(12);
                                            ui.text("单独标签页").text_size(12);
                                        });
                                    });
                                    ui.text("手机上始终用标签页切换。").text_size(11).text_color(c(theme::DIM()));
                                });
                                ui.column().gap(5).children(|ui| {
                                    ui.text("内置工具").text_size(13).font_bold();
                                    ui.text("工具菜单选 configured 时，新会话启用这些工具。保存到全局 defaultTools。")
                                        .text_size(11).text_color(c(theme::DIM()));
                                    ui.row().gap(16).children(|ui| {
                                        for name in ["read", "grep", "find", "ls", "edit", "write", "bash"] {
                                            ui.text(name).text_size(12);
                                        }
                                    });
                                });
                                ui.column().gap(5).children(|ui| {
                                    ui.text("网络代理").text_size(13).font_bold();
                                    ui.row().w(420).h(28).gap(16).items_center().justify_between().children(|ui| {
                                        ui.text("启用代理").text_size(12);
                                        ui.stack().w(32).h(18).children(|ui| {
                                            ui.row().w(32).h(18).rounded(9).bg(c(theme::HOVER())).children(|_| {});
                                            ui.row().absolute().left(3).top(3).w(12).h(12)
                                                .rounded(6).bg(c(theme::MUTED())).children(|_| {});
                                        });
                                    });
                                });
                                ui.column().gap(5).children(|ui| {
                                    ui.text("后台推送").text_size(13).font_bold();
                                    ui.row().w_fill().gap(16).items_center().justify_between().children(|ui| {
                                        ui.text("会话在后台完成时发送通知。iPhone 需先将本站添加到主屏幕（iOS 16.4+）。")
                                            .text_size(12).text_color(c(theme::MUTED()));
                                        ui.button("注册推送").outline().small();
                                    });
                                });
                                ui.column().gap(5).children(|ui| {
                                    ui.text("语言").text_size(13).font_bold();
                                    for (name, code) in [("English", "en"), ("简体中文", "zh-CN"), ("繁體中文", "zh-TW"), ("한국어", "ko"), ("Русский", "ru")] {
                                        ui.row().w_fill().h(46).px(36).items_center().justify_between().children(|ui| {
                                            ui.text(name).text_size(12);
                                            ui.text(code).text_size(11).text_color(c(theme::DIM()));
                                        });
                                    }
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
                ui.row().w_fill().h(43).pl(18).pr(14).items_center().justify_between().children(|ui| {
                    ui.text("~/.pi/agent/settings.json · enabledModels 13/27").text_size(11).text_color(c(theme::DIM()));
                    ui.column().fill().children(|_| {});
                    ui.button("启用全部模型").outline().small();
                });
                }
                // main split: sidebar y159 h524, footer y683 h52.
                ui.row().h(if section == "模型" { 524 } else { 567 }).children(|ui| {
                    ui.column().w(240).h_fill().bg(c(theme::PANEL())).children(|ui| {
                        ui.scroll().fill().children(|ui| {
                            ui.column().px(6).py(8).children(|ui| {
                                if section == "模型" {
                                    // Provider groups (ModelsConfig): provider row
                                    // h30, model items pl26, counts n/n.
                                    // Providers from models.json (ModelsConfig data
                                    // source), enabled count from settings
                                    // enabledModels patterns (cpa/** = all).
                                    let home = std::env::var("HOME").unwrap_or_default();
                                    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
                                    if let Ok(text) = std::fs::read_to_string(
                                        format!("{home}/.pi/agent/models.json")) {
                                        use crate::lib::codemode_settings::SettingsValue as SV;
                                        if let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) {
                                            if let Some(SV::Object(providers)) =
                                                v.as_object().and_then(|o| o.get("providers")) {
                                                for (name, cfg) in providers {
                                                    let ids = match cfg.as_object()
                                                        .and_then(|o| o.get("models")) {
                                                        Some(SV::Array(items)) => items.iter()
                                                            .filter_map(|m| match m.as_object()
                                                                .and_then(|o| o.get("id")) {
                                                                Some(SV::String(id)) => Some(id.clone()),
                                                                _ => None,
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
                                                g.1.push(id.clone());
                                            } else {
                                                groups.push((provider.clone(), vec![id.clone()]));
                                            }
                                        }
                                    }
                                    // Built-in provider row (web: Cloudflare
                                    // Workers AI 0/14 above custom providers).
                                    ui.row().h(30).px(8).gap(8).items_center().rounded(5)
                                        .children(|ui| {
                                            ui.text("Cloudflare Workers AI").text_size(12).truncate();
                                            ui.spacer();
                                            ui.text("0/14").text_size(11).text_color(c(theme::DIM()));
                                        });
                                    for (provider, ids) in &groups {
                                        // aria-current bg-selected weight600.
                                        ui.row().h(30).px(8).gap(8).items_center().rounded(5)
                                            .bg(c(theme::SELECTED()))
                                            .children(|ui| {
                                                ui.text(provider).text_size(12).font_bold().truncate();
                                                ui.spacer();
                                                ui.text(&format!("{}/{}", ids.len(), ids.len()))
                                                    .text_size(11).text_color(c(theme::DIM()));
                                            });
                                        for id in ids {
                                            ui.row().h(30).pl(26).pr(8).items_center().rounded(5)
                                                .children(|ui| {
                                                    ui.text(id).text_size(12).truncate();
                                                });
                                        }
                                    }
                                    ui.row().h(30).px(8).items_center().children(|ui| {
                                        ui.text("+ 添加 Provider").text_size(12)
                                            .text_color(c(theme::MUTED()));
                                    });
                                } else if section == "技能" {
                                    // config-sidebar-message is-empty pad10/8 fs12.
                                    ui.row().h(38).px(8).py(10).items_center().children(|ui| {
                                        ui.text("未找到技能").text_size(12)
                                            .text_color(c(theme::DIM()));
                                    });
                                } else {
                                    for line in shell.sidebar_panel_lines() {
                                        ui.row().h(30).px(8).items_center().rounded(5)
                                            .children(|ui| {
                                                ui.text(&line).text_size(12).truncate();
                                            });
                                    }
                                }
                            });
                        });
                    });
                    ui.column().w(838).h_fill().p(20).children(|ui| {
                        if section == "模型" {
                            // detail-stack gap16, heading gap4 (geom_scene).
                            ui.column().w(798).gap(16).children(|ui| {
                                ui.row().w_fill().h(28).gap(12).items_center().justify_between().children(|ui| {
                                    ui.text("PROVIDER").text_size(11).font_bold().text_color(c(theme::DIM()));
                                    ui.row().gap(8).items_center().children(|ui| {
                                        // config-switch 32x18 radius9 accent (:1399),
                                        // knob 12x12 top2 left2 (:1443).
                                        ui.stack().w(32).h(18).children(|ui| {
                                            ui.row().w(32).h(18).rounded(9)
                                                .bg(c(theme::ACCENT())).children(|_| {});
                                            ui.row().absolute().left(17).top(3).w(12).h(12)
                                                .rounded(6).bg(c(theme::TEXT())).children(|_| {});
                                        });
                                        ui.button("删除").outline().small();
                                    });
                                });
                                ui.row().w_fill().justify_end().children(|ui| {
                                    ui.text("至少需要保留一个启用的模型。").text_size(11)
                                        .text_color(c(theme::DIM()));
                                });
                                // Field values from models.json first provider;
                                // apiKey masked, never shown raw.
                                let home = std::env::var("HOME").unwrap_or_default();
                                let mut field_values: Vec<(String, String)> = Vec::new();
                                if let Ok(text) = std::fs::read_to_string(
                                    format!("{home}/.pi/agent/models.json")) {
                                    use crate::lib::codemode_settings::SettingsValue as SV;
                                    if let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) {
                                        if let Some(SV::Object(providers)) =
                                            v.as_object().and_then(|o| o.get("providers")) {
                                            if let Some((name, cfg)) = providers.iter().next() {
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
                                    ui.column().w_fill().gap(5).children(|ui| {
                                        ui.text(label).text_size(11).text_color(c(theme::MUTED()));
                                        ui.row().w_fill().h(32).px(10).items_center().rounded(6)
                                            .border(1, c(theme::BORDER())).children(|ui| {
                                                ui.text(value).text_size(12).truncate();
                                            });
                                    });
                                }
                                ui.column().w_fill().gap(5).children(|ui| {
                                    ui.text("Headers").text_size(11).text_color(c(theme::MUTED()));
                                    ui.row().children(|ui| {
                                        ui.button("+ 添加 Header").outline().small();
                                    });
                                });
                                ui.separator();
                                ui.row().children(|ui| {
                                    ui.button("导入模型…").outline().small();
                                });
                            });
                        } else if section == "技能" {
                            // config-empty-state grid center min-height160 (:825).
                            ui.column().w(798).h(527).items_center().justify_center().children(|ui| {
                                ui.text("选择技能").text_size(12).text_color(c(theme::DIM()));
                            });
                        } else {
                            // settings-general pad26/40/40, column max600 center,
                            // section mt30, heading 13/650 mb5, desc 11 dim mb12
                            // (settings.css:1765-1800). Rendered in detail pane.
                            ui.column().w(600).gap(30).children(|ui| {
                                for heading in ["外观", "字体与排版", "对话", "提示", "侧边栏", "内置工具", "网络代理", "后台推送", "语言"] {
                                    ui.column().gap(5).children(|ui| {
                                        ui.text(heading).text_size(13).font_bold();
                                    });
                                }
                            });
                        }
                    });
                });
                ui.separator();
                // config-footer h52 pad 9 14 gap8.
                ui.row().w_fill().h(52).px(14).items_center().gap(8).justify_between().children(|ui| {
                    ui.text("已打开的会话：重选该模型后生效。").text_size(11).text_color(c(theme::MUTED()));
                    ui.column().fill().children(|_| {});
                    // config-button-default min-width96 h32.
                    ui.row().w(96).h(32).rounded(6).bg(c(theme::ACCENT()))
                        .items_center().justify_center().children(|ui| {
                            ui.text("保存").text_size(12).font_bold()
                                .text_color(c(0x1a1a1a));
                        });
                });
            });
    });
}
