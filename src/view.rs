//! Views aligned to the pi-web target screenshot: 36px top bar, grouped
//! session sidebar (28px rows), 820px centered chat column, green tool
//! cards, amber steer composer, right minimap column.

use cpui::Ui;

use crate::app::Shell;
use crate::markdown;
use crate::model::{Role, GROUPS};
use crate::theme::{self, c};

pub fn topbar(shell: &mut Shell, ui: &mut Ui<'_>) {
    let fps = shell.fps;
    ui.row()
        .w_fill()
        .h(theme::TOP_BAR_H)
        .px(12)
        .gap(6)
        .items_center()
        .bg(c(theme::PANEL))
        .children(|ui| {
            ui.text("Pi Web").font_bold();
            if ui.button("+ 新建").ghost().small().clicked() {
                shell.new_session();
            }
            for label in ["完整历史", "生成标题", "Agents", "分支", "系统", "工具"] {
                ui.button(label).ghost().small();
            }
            ui.spacer();
            ui.text(format_args!(
                "↑ 45.8M   ↓ 304k   ⟳ 735.5M   7% / 1.0M   ·   {fps:.0} fps"
            ))
            .text_sm()
            .text_color(c(theme::DIM));
        });
}

pub fn sidebar(shell: &mut Shell, ui: &mut Ui<'_>) {
    ui.column()
        .w(theme::SIDEBAR_W)
        .h_fill()
        .p(10)
        .gap(2)
        .bg(c(theme::PANEL))
        .children(|ui| {
            let mut index = 0usize;
            for group in GROUPS {
                ui.text(format_args!("▾ {}", group.name))
                    .text_sm()
                    .font_bold()
                    .text_color(c(theme::MUTED));
                for session in group.sessions {
                    let mark = if session.running { " ⟳" } else { "" };
                    let label = if session.when.is_empty() {
                        format!("{}{mark}", session.title)
                    } else {
                        format!("{}   {}", session.title, session.when)
                    };
                    ui.sidebar_item(&mut shell.selected, index, label);
                    index += 1;
                }
                ui.text(" ").text_sm();
            }
            ui.text("收起").text_sm().text_color(c(theme::DIM));
            ui.separator();
            ui.text("打开其他项目…").text_sm().text_color(c(theme::DIM));
            ui.text("已归档 · 19").text_sm().text_color(c(theme::DIM));
            ui.spacer();
            ui.separator();
            ui.text("› 文件").text_sm().text_color(c(theme::MUTED));
            ui.separator();
            ui.row().gap(6).children(|ui| {
                for label in ["模型", "技能", "设置"] {
                    ui.button(label).ghost().small();
                }
            });
        });
}

pub fn chat(shell: &mut Shell, ui: &mut Ui<'_>) {
    let messages = shell.messages.clone();
    let waiting = shell.waiting();
    let queued = shell.queue.len();

    ui.column().fill().children(|ui| {
        ui.scroll().fill().py(16).children(|ui| {
            ui.row().w_fill().children(|ui| {
                ui.spacer();
                ui.column().w(theme::CONTENT_W).gap(14).children(|ui| {
                    for msg in &messages {
                        message(ui, msg.role, &msg.text);
                    }
                    if waiting {
                        ui.text("正在等待模型…").text_color(c(theme::DIM));
                    }
                    if queued > 0 {
                        ui.text(format_args!("排队后续消息 {queued} 条"))
                            .text_sm()
                            .text_color(c(theme::DIM));
                    }
                });
                ui.spacer();
            });
        });
        composer(shell, ui);
    });
}

fn message(ui: &mut Ui<'_>, role: Role, text: &str) {
    match role {
        Role::User => {
            // pi-web user card: --user-bg, radius 12, padding 8/12.
            ui.column()
                .w_fill()
                .px(12)
                .py(8)
                .bordered()
                .rounded_lg()
                .bg(c(theme::USER_BG))
                .children(|ui| markdown::render(ui, text));
        }
        Role::Assistant => {
            ui.column().w_fill().gap(4).children(|ui| {
                ui.text("agentline/muse-spark-1.3")
                    .text_sm()
                    .text_color(c(theme::DIM));
                markdown::render(ui, text);
                ui.row().w_fill().children(|ui| {
                    ui.text("↓248  R50k").text_sm().text_color(c(theme::DIM));
                    ui.spacer();
                    ui.text("00:20").text_sm().text_color(c(theme::DIM));
                });
            });
        }
        Role::Tool => {
            // pi-web tool card: radius 7, padding 6/10, mono 11px,
            // name in --success semibold, detail dim, duration right.
            let mut parts = text.split('|');
            let name = parts.next().unwrap_or("tool").to_owned();
            let detail = parts.next().unwrap_or("").to_owned();
            let duration = parts.next().unwrap_or("").to_owned();
            ui.column()
                .w_fill()
                .px(10)
                .py(6)
                .bordered()
                .rounded_md()
                .bg(c(theme::TOOL_BG))
                .children(|ui| {
                    ui.row().w_fill().gap(10).items_center().children(|ui| {
                        ui.text(name)
                            .text_sm()
                            .font_bold()
                            .text_color(c(theme::SUCCESS));
                        ui.text(detail).text_sm().text_color(c(theme::DIM));
                        ui.spacer();
                        if !duration.is_empty() {
                            ui.text(duration).text_sm().text_color(c(theme::DIM));
                        }
                        ui.text("▾").text_sm().text_color(c(theme::DIM));
                    });
                });
        }
    }
}

fn composer(shell: &mut Shell, ui: &mut Ui<'_>) {
    ui.row().w_fill().py(10).children(|ui| {
        ui.spacer();
        ui.column()
            .w(theme::CONTENT_W)
            .p(10)
            .gap(8)
            .bordered()
            .rounded_lg()
            .bg(c(theme::PANEL))
            .children(|ui| {
                ui.textarea(&mut shell.input)
                    .placeholder("立即引导 / 排队后续消息…")
                    .multiline(2);
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.button("+").ghost().small();
                    ui.text("agentline/muse-spark-1.3")
                        .text_sm()
                        .text_color(c(theme::MUTED));
                    ui.spacer();
                    ui.text("off").text_sm().text_color(c(theme::DIM));
                    if ui.button("→ 引导").outline().small().clicked() {
                        shell.steer();
                    }
                    if ui.button("↑ 后续消息").outline().small().clicked() {
                        shell.enqueue();
                    }
                    if ui.button("■ 停止").danger().small().clicked() {
                        shell.stop();
                    }
                });
            });
        ui.spacer();
    });
}

pub fn minimap(ui: &mut Ui<'_>) {
    ui.column()
        .w(theme::MINIMAP_W)
        .h_fill()
        .py(16)
        .gap(18)
        .items_center()
        .children(|ui| {
            for _ in 0..14 {
                ui.text("▫").text_sm().text_color(c(theme::DIM));
            }
            ui.spacer();
            ui.text("🔒").text_sm();
        });
}
