//! Views aligned to the pi-web target screenshot: 36px top bar with icon
//! segments, grouped session sidebar (28px rows, time right, running
//! spinner, selected accent bar), 820px centered chat column, green tool
//! cards, amber steer composer, right minimap column.

use cpui::{IconName, Ui};

use crate::app::Shell;
use crate::markdown;
use crate::model::{Role, GROUPS};
use crate::theme::{self, c};

/// Responsive breakpoints, pi-web style: full / compact / mobile.
/// Elastic: sidebar and content widths derive from the window width.
pub struct Layout {
    pub width: f32,
    pub mobile: bool,
    pub compact: bool,
    pub sidebar_w: i32,
    pub content_w: i32,
    pub minimap: bool,
}

pub fn layout(ui: &Ui<'_>, shell: &Shell) -> Layout {
    // pi-web lib/panel-layout.ts, verbatim constants:
    // MOBILE_MAX_WIDTH 640, SPLIT_PANEL_MIN_WIDTH 960,
    // SIDEBAR 260 default / 180 min / 480 max,
    // chat min width 320 compact / 420 desktop.
    let width = ui.window_size().0;
    let mobile = width <= 640.0;
    let compact = width < 960.0;
    let sidebar_w = if mobile {
        // Mobile sidebar is a sheet over the chat, capped at 480.
        if shell.sidebar_open_mobile { (width as i32 - 40).min(480).max(260) } else { 0 }
    } else if !shell.sidebar_open {
        0
    } else {
        let chat_min = if compact { 320 } else { 420 };
        theme::SIDEBAR_W.min(width as i32 - chat_min).clamp(180, 480)
    };
    let minimap = !compact;
    let avail = width as i32 - sidebar_w - if minimap { theme::MINIMAP_W } else { 0 } - 32;
    let content_w = theme::CONTENT_W.min(avail).max(280);
    Layout { width, mobile, compact, sidebar_w, content_w, minimap }
}

fn vsep(ui: &mut Ui<'_>) {
    ui.column().w(1).h(20).bg(c(theme::BORDER)).children(|_| {});
}

pub fn topbar(shell: &mut Shell, ui: &mut Ui<'_>) {
    let fps = shell.fps;
    let lay = layout(ui, shell);
    ui.row()
        .w_fill()
        .h(theme::TOP_BAR_H)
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
                format!("↑ 45.8M   ↓ 304k   ⟳ 735.5M   7% / 1.0M   ·   {fps:.0} fps")
            })
            .text_size(12)
            .text_color(c(theme::DIM));
            vsep(ui);
            ui.button("").icon(IconName::PanelRight).ghost().small();
        });
}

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
                for session in group.sessions {
                    let selected = shell.selected == index;
                    let bg = if selected { theme::SELECTED } else { theme::PANEL };
                    let (_, response) = ui
                        .row()
                        .w_fill()
                        .h(if lay.mobile { 44 } else { 28 })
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
                            ui.text(session.title).text_size(13);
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

pub fn chat(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    let messages = shell.messages.clone();
    let waiting = shell.waiting();
    let queued = shell.queue.len();

    ui.column().fill().children(|ui| {
        ui.scroll().fill().py(16).children(|ui| {
            ui.row().w_fill().children(|ui| {
                ui.spacer();
                ui.column().w(lay.content_w).gap(14).children(|ui| {
                    for msg in &messages {
                        message(ui, msg.role, &msg.text);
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
}

fn message(ui: &mut Ui<'_>, role: Role, text: &str) {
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
                    ui.text("↓248  R50k").text_size(11).text_color(c(theme::DIM));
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
            ui.column()
                .w_fill()
                .px(10)
                .py(6)
                .border(1, c(theme::TOOL_BORDER))
                .rounded_md()
                .bg(c(theme::TOOL_BG))
                .children(|ui| {
                    ui.row().w_fill().gap(10).items_center().children(|ui| {
                        ui.text(name)
                            .mono()
                            .text_size(11)
                            .font_bold()
                            .text_color(c(theme::SUCCESS));
                        ui.text(detail)
                            .mono()
                            .truncate()
                            .text_size(11)
                            .text_color(c(theme::DIM));
                        ui.spacer();
                        if !duration.is_empty() {
                            ui.text(duration).text_size(11).text_color(c(theme::DIM));
                        }
                        ui.icon(IconName::ChevronDown)
                            .size(14)
                            .text_color(c(theme::DIM));
                    });
                });
        }
    }
}

fn composer(shell: &mut Shell, ui: &mut Ui<'_>) {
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
                    .multiline(2);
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

pub fn minimap(ui: &mut Ui<'_>) {
    if ui.window_size().0 < 960.0 {
        return;
    }
    ui.column()
        .w(theme::MINIMAP_W)
        .h_fill()
        .py(16)
        .gap(18)
        .items_center()
        .children(|ui| {
            for _ in 0..14 {
                ui.column()
                    .w(6)
                    .h(6)
                    .rounded_full()
                    .bg(c(theme::DIM))
                    .children(|_| {});
            }
            ui.spacer();
            ui.icon(IconName::Lock).size(14).text_color(c(theme::AMBER));
        });
}
