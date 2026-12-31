//! View model only. No real agent: seed data mirrors the target screenshot.

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    User,
    Assistant,
    Tool,
    Compaction,
    Custom,
}

#[derive(Clone)]
pub struct Message {
    pub role: Role,
    pub text: String,
    pub output_tokens: u64,
    pub input_tokens: u64,
    pub cache_read: u64,
    pub timestamp_ms: u64,
    pub tool_output: String,
    pub thinking: String,
    pub model: String,
    pub image: String,
    /// Files an apply_patch tool call actually wrote (TurnWrittenFiles chips).
    pub written_files: Vec<String>,
    pub args_text: String,
    pub diff_text: String,
    pub tokens_before: u64,
    pub body_text: String,
    pub duration_ms: u64,
    /// CustomMessageView details JSON (safeJson), empty when none.
    pub details_text: String,
    /// Compaction cost line (transcriptNotice.compactionCost).
    pub cost_text: String,
    /// Assistant stop reason (stop/error/aborted/length), empty when absent.
    pub stop_reason: String,
    /// Provider error message on an errored assistant reply.
    pub error_message: String,
    /// Session entry id this message came from (notices hang on it).
    pub entry_id: String,
    /// Transcript notices following this message (lib/transcript_notices_server).
    pub notices: Vec<crate::lib::transcript_notices::TranscriptNotice>,
}

impl Message {
    pub fn user(text: &str) -> Self {
        Self { role: Role::User, text: text.into(), output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: 0, tool_output: String::new(), thinking: String::new(), model: String::new(), image: String::new(), written_files: Vec::new(), args_text: String::new(), diff_text: String::new(), tokens_before: 0, body_text: String::new(), duration_ms: 0, details_text: String::new(), cost_text: String::new(), stop_reason: String::new(), error_message: String::new(), entry_id: String::new(), notices: Vec::new() }
    }
    pub fn assistant(text: &str) -> Self {
        Self { role: Role::Assistant, text: text.into(), output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: 0, tool_output: String::new(), thinking: String::new(), model: String::new(), image: String::new(), written_files: Vec::new(), args_text: String::new(), diff_text: String::new(), tokens_before: 0, body_text: String::new(), duration_ms: 0, details_text: String::new(), cost_text: String::new(), stop_reason: String::new(), error_message: String::new(), entry_id: String::new(), notices: Vec::new() }
    }
    /// Tool card: "name|detail|duration".
    pub fn tool(text: &str) -> Self {
        Self { role: Role::Tool, text: text.into(), output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: 0, tool_output: String::new(), thinking: String::new(), model: String::new(), image: String::new(), written_files: Vec::new(), args_text: String::new(), diff_text: String::new(), tokens_before: 0, body_text: String::new(), duration_ms: 0, details_text: String::new(), cost_text: String::new(), stop_reason: String::new(), error_message: String::new(), entry_id: String::new(), notices: Vec::new() }
    }
}

pub struct Session {
    pub title: &'static str,
    pub when: &'static str,
    pub running: bool,
}

pub struct Group {
    pub name: &'static str,
    pub sessions: &'static [Session],
}

pub const GROUPS: &[Group] = &[
    Group {
        name: "pi-remote-exec",
        sessions: &[Session { title: "你好 现在在什么目录？", when: "4分", running: false }],
    },
    Group {
        name: "tmp",
        sessions: &[
            Session { title: "/mnt/shared/my-project/freeLLM-…", when: "", running: true },
            Session { title: "muse1", when: "", running: true },
            Session { title: "远程agent", when: "11分", running: false },
            Session { title: "webnewpai", when: "3小时", running: false },
            Session { title: "freepi测试", when: "23小时", running: false },
            Session { title: "华为freeapi测试", when: "1天", running: false },
            Session { title: "马上查两仪这个项目 在我的本机 …", when: "3天", running: false },
        ],
    },
];

pub fn seed_messages() -> Vec<Message> {
    vec![
        Message::user("核心内容才做，不核心不做。我这个人不自己写代码不碰代码的。关键给我把 agent 功能干好。动手吧。开始在我本地干"),
        Message::assistant("收到，只做核心。先把 CPUI 壳和流式渲染跑通，前端对着 pi-web 截图做。"),
        Message::tool("write|/mnt/shared/pi-cpui/Cargo.toml|"),
        Message::tool("bash|cd /mnt/shared/pi-cpui && cargo build --release|5m 11s"),
        Message::assistant("原型编译通过，增量重编 **2.92 秒**，窗口内存约 **30MB**。"),
        Message::tool("write|/mnt/shared/pi-cpui/.gitignore|"),
        Message::tool("bash|cd /mnt/shared/pi-cpui && git add Cargo.toml src/main.rs && git commit|7.8s"),
        Message::assistant("# 对着目标图做\n\n深色底、项目分组侧栏、绿色工具卡片、token 行、引导 / 后续消息 / 停止，全部按 pi-web 截图对齐。**不接真 agent**，先把前端和 UI 做对。"),
    ]
}
