//! Mirrors pi-web components/AppShell.tsx (top bar part).

use cpui::{IconName, Ui};

use crate::app::Shell;
use crate::theme::{self, c};
use crate::lib::panel_layout::layout;
use crate::lib::session_stats_format::format_compact_count;

fn vsep(ui: &mut Ui<'_>) {
    ui.column().w(1).h(20).bg(c(theme::BORDER)).children(|_| {});
}

pub fn top_bar(shell: &mut Shell, ui: &mut Ui<'_>) {
    let fps = shell.fps;
    let lay = layout(ui, shell);
    ui.row()
        .w_fill()
        .h(if lay.mobile { 44 } else { theme::TOP_BAR_H })
        .px(12)
        .gap(4)
        .items_center()
        .bg(c(theme::PANEL))
        .children(|ui| {
            ui.text("Pi Web").text_size(15).font_bold();
            vsep(ui);
            if ui.button("新建").icon(IconName::Plus).ghost().small().clicked() {
                shell.new_session();
            }
            ui.button("").icon(IconName::Search).ghost().small();
            ui.button("").icon(IconName::History).ghost().small();
            if ui.button("").icon(IconName::PanelRight).ghost().small().clicked() {
                if lay.mobile {
                    shell.sidebar_open_mobile = !shell.sidebar_open_mobile;
                } else {
                    shell.sidebar_open = !shell.sidebar_open;
                }
            }
            vsep(ui);
            if !lay.mobile {
            for (icon, label) in [
                (IconName::History, "完整历史"),
                (IconName::Zap, "生成标题"),
                (IconName::Cpu, "Agents"),
                (IconName::GitBranch, "分支"),
                (IconName::Monitor, "系统"),
                (IconName::Wrench, "工具"),
            ] {
                if lay.compact {
                    ui.button("").icon(icon).ghost().small();
                } else {
                    ui.button(label).icon(icon).ghost().small();
                }
            }
            }
            ui.spacer();
            ui.icon(IconName::Bug).size(14).text_color(c(theme::DIM));
            ui.text(if lay.mobile {
                format!("7% / 1.0M · {fps:.0} fps")
            } else {
                format!("↑ {}   ↓ {}   ⟳ {}   7% / {}   ·   {fps:.0} fps", format_compact_count(45_800_000.0), format_compact_count(304_000.0), format_compact_count(735_500_000.0), format_compact_count(1_000_000.0))
            })
            .text_size(12)
            .text_color(c(theme::DIM));
            vsep(ui);
            ui.button("").icon(IconName::PanelRight).ghost().small();
        });
}

