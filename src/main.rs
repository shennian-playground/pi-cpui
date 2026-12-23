//! pi-cpui core shell, aligned to the pi-web target screenshot
//! (docs/目标界面.md). Core only: sessions, streaming chat, tool cards,
//! steer / queue / stop. Non-core panels are visual placeholders only.

use std::time::Instant;

use cpui::{App, Appearance, Color, Options, Ui};

const BG: u32 = 0x141414;
const PANEL: u32 = 0x1b1b1b;
const TOOL_BG: u32 = 0x12241a;
const TOOL_GREEN: u32 = 0x46c26e;
const MUTED: u32 = 0x9a9a9a;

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

const SESSIONS: [(&str, &str); 7] = [
    ("你好 现在在什么目录？", "4分"),
    ("muse1", ""),
    ("远程agent", "11分"),
    ("webnewpai", "3小时"),
    ("freepi测试", "23小时"),
    ("华为freeapi测试", "1天"),
    ("马上查两仪这个项目", "3天"),
];

struct Shell {
    selected: usize,
    input: String,
    messages: Vec<Message>,
    stream: Option<Stream>,
    queue: Vec<String>,
    fps: f32,
    last: Instant,
}

impl Default for Shell {
    fn default() -> Self {
        let messages = vec![
            Message { role: Role::User, text: "核心内容才做，不核心不做。关键把 agent 功能干好，动手吧。".into() },
            Message { role: Role::Assistant, text: "收到，只做核心。先把 CPUI 壳和流式渲染跑通，再接真 agent。".into() },
            Message { role: Role::Tool, text: "write|/mnt/shared/pi-cpui/Cargo.toml".into() },
            Message { role: Role::Tool, text: "bash|cd /mnt/shared/pi-cpui && cargo build --release|5m 11s".into() },
            Message { role: Role::Assistant, text: "原型编译通过，增量重编 **2.92 秒**，窗口内存约 **30MB**。".into() },
            Message { role: Role::Tool, text: "write|/mnt/shared/pi-cpui/docs/目标界面.md".into() },
            Message { role: Role::Assistant, text: "# 对着目标图做\n\n深色底、绿色工具卡片、token 行、引导 / 后续消息 / 停止，都按 pi-web 截图对齐。发一条消息试试流式。".into() },
        ];
        Self {
            selected: 1,
            input: String::new(),
            messages,
            stream: None,
            queue: Vec::new(),
            fps: 60.0,
            last: Instant::now(),
        }
    }
}

impl Shell {
    fn start_reply(&mut self, text: String) {
        self.messages.push(Message { role: Role::User, text: text.clone() });
        self.messages.push(Message { role: Role::Assistant, text: String::new() });
        let full = format!(
            "收到：**{text}**\n\n流式 Markdown 回复中，验证边流边渲染不闪不跳：**粗体**、`inline code`、中文长文本自动换行，文本可选中复制。\n\n- 会话列表\n- 工具卡片\n- 引导 / 后续消息 / 停止\n\n```rust\nfn main() {{ println!(\"pi-cpui core\"); }}\n```\n\n下一步接 pi-rust 核心和 AgentLine 三线，真模型、真工具、真会话。"
        );
        self.stream = Some(Stream { full, start: Instant::now() });
    }

    fn steer(&mut self) {
        let text = self.input.trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        self.stream = None;
        self.start_reply(text);
    }

    fn enqueue(&mut self) {
        let text = self.input.trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        if self.stream.is_some() {
            self.queue.push(text);
        } else {
            self.start_reply(text);
        }
    }

    fn stop(&mut self) {
        self.stream = None;
        self.queue.clear();
    }

    fn advance_stream(&mut self) {
        let Some(stream) = &self.stream else { return };
        let elapsed = stream.start.elapsed().as_secs_f32();
        let chars = ((elapsed - 0.8).max(0.0) * 90.0) as usize;
        let total = stream.full.chars().count();
        let shown: String = stream.full.chars().take(chars.min(total)).collect();
        if let Some(last) = self.messages.last_mut() {
            last.text = shown;
        }
        if chars >= total {
            self.stream = None;
            if !self.queue.is_empty() {
                let next = self.queue.remove(0);
                self.start_reply(next);
            }
        }
    }

    fn waiting(&self) -> bool {
        self.stream
            .as_ref()
            .is_some_and(|s| s.start.elapsed().as_secs_f32() < 0.8)
    }
}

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
        let next = match (rest.find("**"), rest.find('`')) {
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
        let waiting = self.waiting();
        let messages = self.messages.clone();
        let queued = self.queue.len();
        let fps = self.fps;

        ui.column().fill().bg(Color::hex(BG)).children(|ui| {
            ui.row()
                .w_fill()
                .h(44)
                .px(16)
                .gap(14)
                .items_center()
                .bg(Color::hex(PANEL))
                .children(|ui| {
                    ui.text("Pi Web").font_bold();
                    if ui.button("+ 新建").ghost().small().clicked() {
                        self.messages.clear();
                        self.stop();
                    }
                    for label in ["完整历史", "生成标题", "Agents", "分支", "系统", "工具"] {
                        ui.text(label).text_sm().text_color(Color::hex(MUTED));
                    }
                    ui.spacer();
                    ui.text(format_args!("↑ 45.8M  ↓ 304k  ⟳ 735.5M  7% / 1.0M  ·  {fps:.0} fps"))
                        .text_sm()
                        .text_color(Color::hex(MUTED));
                });
            ui.separator();

            ui.row().fill().children(|ui| {
                ui.column()
                    .w(300)
                    .h_fill()
                    .p(12)
                    .gap(4)
                    .bg(Color::hex(PANEL))
                    .children(|ui| {
                        ui.text("▾ pi-remote-exec").text_sm().font_bold();
                        ui.sidebar_item(&mut self.selected, 0, format!("{}   {}", SESSIONS[0].0, SESSIONS[0].1));
                        ui.text("▾ tmp").text_sm().font_bold();
                        for (i, (title, when)) in SESSIONS.iter().enumerate().skip(1) {
                            ui.sidebar_item(&mut self.selected, i, format!("{title}   {when}"));
                        }
                        ui.separator();
                        ui.text("打开其他项目…").text_sm().text_color(Color::hex(MUTED));
                        ui.text("已归档 · 19").text_sm().text_color(Color::hex(MUTED));
                        ui.spacer();
                        ui.separator();
                        ui.row().gap(8).children(|ui| {
                            for label in ["模型", "技能", "设置"] {
                                ui.button(label).ghost().small();
                            }
                        });
                    });

                ui.column().fill().children(|ui| {
                    ui.scroll().fill().px(24).py(16).gap(14).children(|ui| {
                        for msg in &messages {
                            match msg.role {
                                Role::User => {
                                    ui.column().w_fill().gap(2).children(|ui| {
                                        markdown(ui, &msg.text);
                                    });
                                }
                                Role::Assistant => {
                                    ui.column().w_fill().gap(4).children(|ui| {
                                        ui.text("agentline/muse-spark-1.3")
                                            .text_sm()
                                            .text_color(Color::hex(MUTED));
                                        markdown(ui, &msg.text);
                                        ui.text("↓248  R50k")
                                            .text_sm()
                                            .text_color(Color::hex(MUTED));
                                    });
                                }
                                Role::Tool => {
                                    let mut parts = msg.text.split('|');
                                    let name = parts.next().unwrap_or("tool").to_owned();
                                    let detail = parts.collect::<Vec<_>>().join("  ");
                                    ui.column()
                                        .w_fill()
                                        .px(12)
                                        .py(8)
                                        .bordered()
                                        .rounded_md()
                                        .bg(Color::hex(TOOL_BG))
                                        .children(|ui| {
                                            ui.row().w_fill().gap(10).children(|ui| {
                                                ui.text(name)
                                                    .font_bold()
                                                    .text_color(Color::hex(TOOL_GREEN));
                                                ui.text(detail)
                                                    .text_sm()
                                                    .text_color(Color::hex(MUTED));
                                            });
                                        });
                                }
                            }
                        }
                        if waiting {
                            ui.text("正在等待模型…")
                                .text_color(Color::hex(MUTED));
                        }
                        if queued > 0 {
                            ui.text(format_args!("排队后续消息 {queued} 条"))
                                .text_sm()
                                .text_color(Color::hex(MUTED));
                        }
                    });

                    ui.column().w_fill().px(24).py(12).gap(8).children(|ui| {
                        ui.textarea(&mut self.input)
                            .placeholder("立即引导 / 排队后续消息…")
                            .multiline(3);
                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text("agentline/muse-spark-1.3")
                                .text_sm()
                                .text_color(Color::hex(MUTED));
                            ui.spacer();
                            if ui.button("→ 引导").outline().clicked() {
                                self.steer();
                            }
                            if ui.button("↑ 后续消息").outline().clicked() {
                                self.enqueue();
                            }
                            if ui.button("■ 停止").danger().clicked() {
                                self.stop();
                            }
                        });
                    });
                });
            });
        });

        if streaming {
            ui.request_repaint();
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    let options = Options::new("pi-cpui")
        .size(1440, 900)
        .appearance(Appearance::Dark);
    cpui::run(options, Shell::default())
}
