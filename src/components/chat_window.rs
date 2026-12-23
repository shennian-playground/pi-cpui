//! Mirrors pi-web components/ChatWindow.tsx.

use cpui::{IconName, Ui};

use crate::app::Shell;
use crate::theme::{self, c};
use super::chat_input::composer;
use super::message_view::message;
use crate::lib::panel_layout::layout;

pub fn chat(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    let messages = shell.messages.clone();
    let waiting = shell.waiting();
    let queued = shell.queue.len();
    let expanded = shell.expanded_tools.clone();
    let mut toggled: Vec<usize> = Vec::new();

    ui.column().fill().children(|ui| {
        ui.scroll().fill().py(16).children(|ui| {
            ui.row().w_fill().children(|ui| {
                ui.spacer();
                ui.column().w(lay.content_w).gap(14).children(|ui| {
                    for (index, msg) in messages.iter().enumerate() {
                        if message(ui, msg.role, &msg.text, expanded.contains(&index)) {
                            toggled.push(index);
                        }
                    }
                    if waiting {
                        ui.row().gap(8).items_center().children(|ui| {
                            ui.spinner();
                            ui.text("正在等待模型…").text_color(c(theme::DIM));
                        });
                    }
                    if queued > 0 {
                        ui.text(format_args!("排队后续消息 {queued} 条"))
                            .text_size(12)
                            .text_color(c(theme::DIM));
                    }
                });
                ui.spacer();
            });
        });
        composer(shell, ui);
    });
    for index in toggled {
        if !shell.expanded_tools.remove(&index) {
            shell.expanded_tools.insert(index);
        }
    }
}
