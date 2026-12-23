//! Mirrors pi-web components/SessionSidebar.tsx.

use cpui::{IconName, Ui};

use crate::app::Shell;
use crate::model::GROUPS;
use crate::theme::{self, c};
use crate::lib::panel_layout::layout;
use crate::lib::session_tree::{row_height, SidebarLayout, SidebarRowKind, GROUP_VISIBLE_LIMIT};

pub fn sidebar(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    if lay.sidebar_w == 0 {
        return;
    }
    ui.column()
        .w(lay.sidebar_w)
        .h_fill()
        .p(10)
        .gap(2)
        .bg(c(theme::PANEL))
        .children(|ui| {
            let mut index = 0usize;
            for group in GROUPS {
                ui.row().h(28).gap(4).items_center().children(|ui| {
                    ui.icon(IconName::ChevronDown)
                        .size(14)
                        .text_color(c(theme::DIM));
                    ui.text(group.name)
                        .text_size(13)
                        .font_bold()
                        .text_color(c(theme::MUTED));
                });
                for session in group.sessions.iter().take(GROUP_VISIBLE_LIMIT) {
                    let selected = shell.selected == index;
                    let bg = if selected { theme::SELECTED } else { theme::PANEL };
                    let (_, response) = ui
                        .row()
                        .w_fill()
                        .h(row_height(if lay.mobile { SidebarLayout::Mobile } else { SidebarLayout::Desktop }, SidebarRowKind::Session))
                        .px(8)
                        .gap(6)
                        .items_center()
                        .rounded_md()
                        .bg(c(bg))
                        .hover(|s| s.bg(c(theme::HOVER)))
                        .children_with_response(|ui| {
                            ui.column()
                                .w(3)
                                .h(16)
                                .rounded_full()
                                .bg(c(if selected { theme::ACCENT } else { theme::PANEL }))
                                .children(|_| {});
                            ui.text(session.title).text_size(13).truncate();
                            ui.spacer();
                            if session.running {
                                ui.spinner();
                            } else if !session.when.is_empty() {
                                ui.text(session.when)
                                    .text_size(11)
                                    .text_color(c(theme::DIM));
                            }
                        });
                    if response.clicked() {
                        shell.selected = index;
                    }
                    index += 1;
                }
                ui.text(" ").text_sm();
            }
            ui.text("收起").text_size(12).text_color(c(theme::DIM));
            ui.separator();
            ui.row().h(28).gap(6).items_center().children(|ui| {
                ui.icon(IconName::Folder).size(14).text_color(c(theme::DIM));
                ui.text("打开其他项目…").text_size(13).text_color(c(theme::DIM));
            });
            ui.row().h(28).gap(6).items_center().children(|ui| {
                ui.icon(IconName::Archive).size(14).text_color(c(theme::DIM));
                ui.text("已归档 · 19").text_size(13).text_color(c(theme::DIM));
            });
            ui.spacer();
            ui.separator();
            ui.row().h(28).gap(6).items_center().children(|ui| {
                ui.icon(IconName::ChevronRight)
                    .size(14)
                    .text_color(c(theme::DIM));
                ui.text("文件").text_size(13).text_color(c(theme::MUTED));
                ui.spacer();
                for icon in [IconName::Terminal, IconName::Eye, IconName::Search] {
                    ui.button("").icon(icon).ghost().small();
                }
            });
            ui.separator();
            ui.row().gap(6).children(|ui| {
                ui.button("模型").icon(IconName::Cpu).ghost().small();
                ui.button("技能").icon(IconName::Layers).ghost().small();
                ui.button("设置").icon(IconName::Settings).ghost().small();
            });
        });
}

