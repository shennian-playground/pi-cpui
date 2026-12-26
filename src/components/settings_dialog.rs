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
        ui.column().fill().children(|_| {});
        ui.column().absolute().left((vw - w) / 2).top((vh - h) / 2)
            .w(w).h(h).bg(c(theme::BG())).rounded(8)
            .border(1, c(theme::BORDER()))
            .children(|ui| {
                // header
                ui.row().w_fill().h(50).pl(18).pr(52).items_center().children(|ui| {
                    ui.text("设置").text_size(15).font_bold();
                    ui.column().w(22).children(|_| {});
                    for tab in ["常规", "模型", "技能", "子代理", "插件", "MCP"] {
                        let active = tab == section || (section == "设置" && tab == "常规");
                        ui.row().w(96).h(50).gap(5).items_center().justify_center()
                            .children(|ui| {
                                ui.text(tab).text_size(12)
                                    .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                            });
                    }
                    ui.spacer();
                    if ui.button("×").ghost().small().clicked() {
                        shell.sidebar_panel = Some("文件");
                    }
                });
                ui.separator();
                // config-panel-header row (settings.css:52-60): h50,
                // subtitle mono 11 dim + enable-all button right.
                ui.row().w_fill().h(43).pl(18).pr(14).items_center().justify_between().children(|ui| {
                    ui.text("~/.pi/agent/settings.json").text_size(11).text_color(c(theme::DIM()));
                    ui.column().fill().children(|_| {});
                    ui.button("启用全部模型").outline().small();
                });
                // main split: sidebar y159 h524, footer y683 h52.
                ui.row().h(524).children(|ui| {
                    ui.column().w(240).h_fill().bg(c(theme::PANEL())).children(|ui| {
                        ui.scroll().fill().children(|ui| {
                            ui.column().px(6).py(8).children(|ui| {
                                for line in shell.sidebar_panel_lines() {
                                    ui.row().h(30).px(8).items_center().rounded(5)
                                        .children(|ui| {
                                            ui.text(&line).text_size(12).truncate();
                                        });
                                }
                            });
                        });
                    });
                    ui.column().fill().p(20).children(|ui| {
                        ui.text(section).text_size(12).text_color(c(theme::MUTED()));
                    });
                });
                ui.separator();
                // config-footer h52 pad 9 14 gap8.
                ui.row().w_fill().h(52).px(14).items_center().gap(8).justify_between().children(|ui| {
                    ui.text("已打开的会话：重选该模型后生效。").text_size(11).text_color(c(theme::MUTED()));
                    ui.column().fill().children(|_| {});
                    ui.button("保存").primary();
                });
            });
    });
}
