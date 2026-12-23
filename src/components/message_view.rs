//! Mirrors pi-web components/MessageView.tsx.

use cpui::{IconName, Ui};

use crate::lib::session_stats_format::format_compact_count;
use crate::markdown;
use crate::model::Role;
use crate::theme::{self, c};

pub fn message(ui: &mut Ui<'_>, role: Role, text: &str, expanded: bool) -> bool {
    let mut clicked = false;
    match role {
        Role::User => {
            ui.column()
                .w_fill()
                .px(12)
                .py(8)
                .border(1, c(0x2c3e5a))
                .rounded_lg()
                .bg(c(theme::USER_BG))
                .children(|ui| markdown::render(ui, text));
        }
        Role::Assistant => {
            ui.column().w_fill().gap(4).children(|ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    ui.icon(IconName::Cpu).size(12).text_color(c(theme::DIM));
                    ui.text("agentline/muse-spark-1.3")
                        .text_size(11)
                        .text_color(c(theme::DIM));
                });
                markdown::render(ui, text);
                ui.row().w_fill().children(|ui| {
                    ui.text(format!("↓248  R{}", format_compact_count(50_000.0))).text_size(11).text_color(c(theme::DIM));
                    ui.spacer();
                    ui.text("00:20").text_size(11).text_color(c(theme::DIM));
                });
            });
        }
        Role::Tool => {
            let mut parts = text.split('|');
            let name = parts.next().unwrap_or("tool").to_owned();
            let detail = parts.next().unwrap_or("").to_owned();
            let duration = parts.next().unwrap_or("").to_owned();
            let (_, response) = ui.column()
                .w_fill()
                .px(10)
                .py(6)
                .border(1, c(theme::TOOL_BORDER))
                .rounded_md()
                .bg(c(theme::TOOL_BG))
                .children_with_response(|ui| {
                    ui.row().w_fill().gap(10).items_center().children(|ui| {
                        ui.text(name)
                            .mono()
                            .text_size(11)
                            .font_bold()
                            .text_color(c(theme::SUCCESS));
                        ui.text(detail.clone())
                            .mono()
                            .truncate()
                            .text_size(11)
                            .text_color(c(theme::DIM));
                        ui.spacer();
                        if !duration.is_empty() {
                            ui.text(duration).text_size(11).text_color(c(theme::DIM));
                        }
                        ui.icon(if expanded { IconName::ChevronDown } else { IconName::ChevronRight })
                            .size(14)
                            .text_color(c(theme::DIM));
                    });
                    if expanded {
                        ui.text(detail.clone())
                            .mono()
                            .text_size(11)
                            .text_color(c(theme::MUTED));
                    }
                });
            clicked = response.clicked();
        }
    }
    clicked
}
