//! pi-cpui core shell prototype: session sidebar + streaming chat + tool cards.
//! Core only (agent conversation), no workbench layer.

use std::time::Instant;

use cpui::{App, Options, Ui};

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
    Tool,
}

#[derive(Clone)]
struct Message {
    role: Role,
    text: String,
}

struct Stream {
    full: String,
    start: Instant,
}

const SESSIONS: [&str; 6] = [
    "pi-cpui 立项",
    "AgentLine 三线联调",
    "deveco 桥回调修复",
    "freepi 工具透传",
    "seen 增量剥离",
    "VM 自恢复哨兵",
];

struct Shell {
    selected: usize,
    input: String,
    messages: Vec<Message>,
    stream: Option<Stream>,
    fps: f32,
    last: Instant,
}

impl Default for Shell {
    fn default() -> Self {
        let mut messages = Vec::new();
        for i in 0..40 {
            messages.push(Message {
                role: Role::User,
                text: format!("第 {} 轮：帮我看一下 **核心功能** 的状态，顺便跑 `cargo test`。", i + 1),
            });
            messages.push(Message {
                role: Role::Assistant,
                text: format!(
                    "第 {} 轮完成。核心链路正常，**流式渲染** 和 `工具卡片` 都在。\n- 会话列表\n- 流式聊天\n- 工具调用",
                    i + 1
                ),
            });
        }
        messages.push(Message {
            role: Role::Tool,
            text: "bash: cargo build --release\nFinished release profile in 5m 11s".to_owned(),
        });
        messages.push(Message {
            role: Role::Assistant,
            text: "# pi-cpui 原型\n\n这是 **CPUI 原生渲染** 的对话核心原型：左边会话列表，中间流式聊天，下面输入框。发一条消息，我会以流式 Markdown 回复，验证边流边渲染。".to_owned(),
        });
        Self {
            selected: 0,
            input: String::new(),
            messages,
            stream: None,
            fps: 60.0,
            last: Instant::now(),
        }
    }
}

impl Shell {
    fn send(&mut self) {
        let text = self.input.trim().to_owned();
        if text.is_empty() || self.stream.is_some() {
            return;
        }
        self.input.clear();
        self.messages.push(Message {
            role: Role::User,
            text: text.clone(),
        });
        self.messages.push(Message {
            role: Role::Assistant,
            text: String::new(),
        });
        let full = format!(
            "收到：**{text}**\n\n这是流式 Markdown 原型回复，用来验证 CPUI 边流边渲染：\n\n- **粗体** 和 `inline code` 混排\n- 中文长文本自动换行，文本可以选中复制，这是 agent 界面最核心的体验，流式输出时不能闪、不能跳、不能卡。\n- 工具卡片和 diff 显示是下一步。\n\n```rust\nfn main() {{\n    println!(\"pi-cpui core\");\n}}\n```\n\n原型验证看三件事：内存、帧率、输入法。数据好就正式立项接 pi-rust 核心和 AgentLine 三线。"
        );
        self.stream = Some(Stream {
            full,
            start: Instant::now(),
        });
    }

    fn advance_stream(&mut self) {
        let Some(stream) = &self.stream else { return };
        let chars = (stream.start.elapsed().as_secs_f32() * 90.0) as usize;
        let total = stream.full.chars().count();
        let shown: String = stream.full.chars().take(chars.min(total)).collect();
        if let Some(last) = self.messages.last_mut() {
            last.text = shown;
        }
        if chars >= total {
            self.stream = None;
        }
    }
}

/// Minimal markdown: headings, bold, inline code, code fences, plain lines.
fn markdown(ui: &mut Ui<'_>, text: &str) {
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            ui.rich_text::<()>(|t| {
                t.code(line);
            })
            .selectable();
            continue;
        }
        if let Some(head) = line.strip_prefix("# ") {
            ui.heading(head.to_owned());
            continue;
        }
        if line.is_empty() {
            ui.text(" ").text_sm();
            continue;
        }
        let runs = parse_inline(line);
        ui.rich_text::<()>(|t| {
            for (kind, chunk) in &runs {
                match kind {
                    1 => {
                        t.bold(chunk.clone());
                    }
                    2 => {
                        t.code(chunk.clone());
                    }
                    _ => {
                        t.text(chunk.clone());
                    }
                }
            }
        })
        .selectable();
    }
}

fn parse_inline(line: &str) -> Vec<(u8, String)> {
    let mut runs = Vec::new();
    let mut rest = line;
    loop {
        let bold = rest.find("**");
        let code = rest.find('`');
        let next = match (bold, code) {
            (Some(b), Some(c)) => Some(b.min(c)),
            (Some(b), None) => Some(b),
            (None, Some(c)) => Some(c),
            (None, None) => None,
        };
        let Some(at) = next else {
            if !rest.is_empty() {
                runs.push((0, rest.to_owned()));
            }
            break;
        };
        if at > 0 {
            runs.push((0, rest[..at].to_owned()));
        }
        let tail = &rest[at..];
        if let Some(inner) = tail.strip_prefix("**") {
            match inner.find("**") {
                Some(end) => {
                    runs.push((1, inner[..end].to_owned()));
                    rest = &inner[end + 2..];
                }
                None => {
                    runs.push((0, tail.to_owned()));
                    break;
                }
            }
        } else {
            let inner = &tail[1..];
            match inner.find('`') {
                Some(end) => {
                    runs.push((2, inner[..end].to_owned()));
                    rest = &inner[end + 1..];
                }
                None => {
                    runs.push((0, tail.to_owned()));
                    break;
                }
            }
        }
    }
    if runs.is_empty() {
        runs.push((0, String::new()));
    }
    runs
}

impl App for Shell {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if dt > 0.0 && dt < 1.0 {
            self.fps = self.fps * 0.9 + 0.1 / dt;
        }
        self.advance_stream();
        let streaming = self.stream.is_some();
        let t = ui.theme();
        let messages = self.messages.clone();
        let fps = self.fps;

        ui.row().fill().children(|ui| {
            // Sidebar: session list (core).
            ui.column()
                .w(260)
                .h_fill()
                .p(12)
                .gap(6)
                .bg(t.muted)
                .children(|ui| {
                    ui.heading("pi-cpui");
                    if ui.button("New session").primary().clicked() {
                        self.messages.clear();
                        self.selected = 0;
                    }
                    ui.separator();
                    for (i, title) in SESSIONS.iter().enumerate() {
                        ui.sidebar_item(&mut self.selected, i, *title);
                    }
                    ui.separator();
                    ui.text(format_args!("{fps:.0} fps · {} messages", messages.len()))
                        .text_sm()
                        .muted();
                    ui.text(if streaming { "streaming…" } else { "idle" })
                        .text_sm()
                        .muted();
                });

            // Main: chat column (core).
            ui.column().fill().children(|ui| {
                ui.row().w_fill().px(16).py(10).gap(12).children(|ui| {
                    ui.heading(SESSIONS[self.selected]);
                    ui.text("agentline/muse-spark-1.3").text_sm().muted();
                });
                ui.separator();
                ui.scroll().fill().px(16).py(12).gap(14).children(|ui| {
                    for msg in &messages {
                        match msg.role {
                            Role::User => {
                                ui.column().w_fill().gap(2).children(|ui| {
                                    ui.text("You").text_sm().font_bold();
                                    markdown(ui, &msg.text);
                                });
                            }
                            Role::Assistant => {
                                ui.column().w_fill().gap(2).children(|ui| {
                                    ui.text("pi").text_sm().font_bold();
                                    markdown(ui, &msg.text);
                                });
                            }
                            Role::Tool => {
                                ui.column()
                                    .w_fill()
                                    .p(10)
                                    .gap(4)
                                    .bordered()
                                    .rounded_md()
                                    .bg(t.surface)
                                    .children(|ui| {
                                        ui.text("tool").text_sm().font_bold();
                                        for line in msg.text.lines() {
                                            ui.text(line.to_owned()).text_sm().muted();
                                        }
                                    });
                            }
                        }
                    }
                });
                ui.separator();
                ui.row().w_fill().p(12).gap(8).children(|ui| {
                    ui.textarea(&mut self.input)
                        .placeholder("Message pi… (core prototype, simulated stream)")
                        .multiline(3);
                    if ui.button("Send").primary().clicked() {
                        self.send();
                    }
                });
            });
        });

        if streaming {
            ui.request_repaint();
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    let options = Options::new("pi-cpui").size(1280, 800);
    cpui::run(options, Shell::default())
}

// incremental probe
