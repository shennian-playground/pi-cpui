//! Mirrors pi-web components/ChatInput.tsx.

use cpui::{IconName, Ui};

use crate::app::Shell;
use crate::theme::{self, c};
use crate::lib::panel_layout::layout;

pub fn composer(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    let streaming = shell.stream.is_some();
    ui.row().w_fill().py(10).children(|ui| {
        ui.spacer();
        ui.column()
            .w(lay.content_w)
            .p(10)
            .gap(8)
            .border(1, c(if streaming { theme::AMBER } else { theme::BORDER }))
            .rounded_lg()
            .bg(c(theme::PANEL))
            .children(|ui| {
                ui.textarea(&mut shell.input)
                    .placeholder("立即引导 / 排队后续消息…")
                    .multiline(2)
                    .unframed();
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.button("").icon(IconName::Paperclip).ghost().small();
                    ui.button("").icon(IconName::Image).ghost().small();
                    if !lay.mobile {
                        ui.icon(IconName::Cpu).size(13).text_color(c(theme::DIM));
                        ui.text("agentline/muse-spark-1.3")
                            .text_size(12)
                            .text_color(c(theme::MUTED));
                    }
                    ui.spacer();
                    ui.icon(IconName::Zap).size(13).text_color(c(theme::DIM));
                    ui.text("off").text_size(12).text_color(c(theme::DIM));
                    if ui
                        .button("引导")
                        .icon(IconName::Send)
                        .outline()
                        .small()
                        .clicked()
                    {
                        shell.steer();
                    }
                    if ui
                        .button("后续消息")
                        .icon(IconName::ArrowUp)
                        .outline()
                        .small()
                        .clicked()
                    {
                        shell.enqueue();
                    }
                    if ui
                        .button("停止")
                        .icon(IconName::Ban)
                        .danger()
                        .small()
                        .clicked()
                    {
                        shell.stop();
                    }
                    ui.button("").icon(IconName::Volume).ghost().small();
                });
            });
        ui.spacer();
    });
}

