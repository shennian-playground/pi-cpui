//! Shell state and simulated streaming. Frontend only: no real agent,
//! replies are simulated so the UI can be judged against the target.

use std::time::Instant;

use cpui::{App, Ui};

use crate::model::{seed_messages, Message, Role};
use crate::theme;
use crate::view;

pub struct Stream {
    full: String,
    start: Instant,
}

pub struct Shell {
    pub selected: usize,
    pub input: String,
    pub messages: Vec<Message>,
    pub stream: Option<Stream>,
    pub queue: Vec<String>,
    pub fps: f32,
    pub sidebar_open: bool,
    /// pi-web lib/sidebar-open.ts: mobile sheet state separate
    /// from desktop, defaults closed.
    pub sidebar_open_mobile: bool,
    pub expanded_tools: std::collections::HashSet<usize>,
    last: Instant,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            selected: 2, // muse1, as in the target screenshot
            input: String::new(),
            messages: seed_messages(),
            stream: None,
            queue: Vec::new(),
            fps: 60.0,
            sidebar_open: true,
            sidebar_open_mobile: false,
            expanded_tools: std::collections::HashSet::new(),
            last: Instant::now(),
        }
    }
}

impl Shell {
    fn start_reply(&mut self, text: String) {
        self.messages.push(Message { role: Role::User, text: text.clone() });
        self.messages.push(Message::tool("bash|mock 工具调用：cargo test --release|0.4s"));
        self.messages.push(Message { role: Role::Assistant, text: String::new() });
        let full = format!(
            "收到：**{text}**\n\n流式 Markdown 回复中，验证边流边渲染不闪不跳：**粗体**、`inline code`、中文长文本自动换行，文本可选中复制。\n\n- 会话列表\n- 工具卡片\n- 引导 / 后续消息 / 停止\n\n```rust\nfn main() {{ println!(\"pi-cpui core\"); }}\n```\n\n纯前端阶段：不接真 agent，先把 UI 对着 pi-web 截图做对。"
        );
        self.stream = Some(Stream { full, start: Instant::now() });
    }

    /// 引导: send now; while streaming it steers (interrupts current reply).
    pub fn steer(&mut self) {
        let text = self.input.trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        self.stream = None;
        self.start_reply(text);
    }

    /// 后续消息: queue behind the current reply.
    pub fn enqueue(&mut self) {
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

    pub fn stop(&mut self) {
        self.stream = None;
        self.queue.clear();
    }

    pub fn new_session(&mut self) {
        self.stop();
        self.messages.clear();
    }

    fn advance_stream(&mut self) {
        let Some(stream) = &self.stream else { return };
        let elapsed = stream.start.elapsed().as_secs_f32();
        // 0.8s waiting-for-model phase, then ~90 chars/sec.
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

    pub fn waiting(&self) -> bool {
        self.stream
            .as_ref()
            .is_some_and(|s| s.start.elapsed().as_secs_f32() < 0.8)
    }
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

        ui.column().fill().bg(theme::c(theme::BG)).children(|ui| {
            view::topbar(self, ui);
            ui.separator();
            ui.row().fill().children(|ui| {
                view::sidebar(self, ui);
                view::chat(self, ui);
                view::minimap(ui);
            });
        });

        if streaming {
            ui.request_repaint();
        }
    }
}
