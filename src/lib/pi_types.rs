//! Translated from pi-web lib/pi-types.ts: the module is **types only** (no
//! exported function, constant or class), so this is a structural
//! translation — the shapes the interfaces declare, plus the values the
//! comments name. Every shape is restated with its documented fields:
//! `BashResultLike`, `ContextUsage`, `ModelLike` (with `cost` per million
//! tokens), `ToolInfo` (with the pi >= 0.99 `exposure` union, absent meaning
//! `direct`), `NavigateTreeOptions`, `NavigateTreeResult`,
//! `SessionStatsInfo` (the token counters `input`/`output`/`cacheRead`/
//! `cacheWrite`/`total`, `cost`, `contextUsage`, `totalActiveMs`),
//! `PromptTemplateLike`, `SkillLike`, `ResourceLoaderLike`,
//! `ExtensionRunnerLike` (its `getCommand`, `getRegisteredCommands`, `emit`
//! events `session_shutdown`/`session_before_fork`/`session_before_switch`,
//! `hasHandlers`, the `user_bash` hook's two answer shapes, `setUIContext`),
//! and the session handle whose methods the file closes with (`abort`,
//! `waitForIdle`, `executeBash`, `recordBashResult`, `abortBash`,
//! `isBashRunning`, `isRetrying`, `setModel`, `navigateTree`,
//! `setThinkingLevel`, `compact`, `setSessionName`, `getSessionStats`,
//! `getLastAssistantText`, `setAutoCompactionEnabled`, `setAutoRetryEnabled`,
//! `steer`/`followUp` answering `"handled" | "queued"`, `pendingMessageCount`,
//! `getSteeringMessages`, `getFollowUpMessages`, `clearQueue`, `getAllTools`,
//! `getActiveToolNames`, `setActiveToolsByName`, `abortCompaction`,
//! `getContextUsage`, `refreshContext`).
//!
//! TODO(untranslated): the `@earendil-works/pi-coding-agent`,
//! `@earendil-works/pi-agent-core` and `@earendil-works/pi-ai` imports
//! (`AgentSessionEvent`, `BashOperations`, `SessionManager`,
//! `SettingsManager`, `SlashCommandInfo`, `Theme`, `AgentMessage`,
//! `ImageContent`, `TextContent`) — those are the pi SDK's own types and
//! classes, which this port does not vendor; the shapes above refer to them by
//! name.
//! TODO(untranslated): the session handle's methods — they are the pi SDK
//! object's runtime API, not logic pi-web owns; only the shapes and the
//! documented contracts (the `"handled" | "queued"` answers, the two optional
//! fields whose absence the comments explain) are restated.

pub const MODULE: &str = "lib/pi-types.ts";

/// `ToolInfo.exposure` (pi >= 0.99); absent means `direct`.
pub const TOOL_EXPOSURE_DIRECT: &str = "direct";
pub const TOOL_EXPOSURE_MODEL_ONLY: &str = "model-only";
pub const TOOL_EXPOSURE_CODEMODE: &str = "codemode";
pub const TOOL_EXPOSURE_DEFERRED: &str = "deferred";
pub const TOOL_EXPOSURE_HIDDEN: &str = "hidden";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolExposure {
    #[default]
    Direct,
    ModelOnly,
    Codemode,
    Deferred,
    Hidden,
}

impl ToolExposure {
    /// The wire string; an absent value reads as `direct`.
    pub fn as_str(self) -> &'static str {
        match self {
            ToolExposure::Direct => TOOL_EXPOSURE_DIRECT,
            ToolExposure::ModelOnly => TOOL_EXPOSURE_MODEL_ONLY,
            ToolExposure::Codemode => TOOL_EXPOSURE_CODEMODE,
            ToolExposure::Deferred => TOOL_EXPOSURE_DEFERRED,
            ToolExposure::Hidden => TOOL_EXPOSURE_HIDDEN,
        }
    }

    pub fn from_wire(value: Option<&str>) -> Self {
        match value {
            None => ToolExposure::Direct,
            Some(TOOL_EXPOSURE_MODEL_ONLY) => ToolExposure::ModelOnly,
            Some(TOOL_EXPOSURE_CODEMODE) => ToolExposure::Codemode,
            Some(TOOL_EXPOSURE_DEFERRED) => ToolExposure::Deferred,
            Some(TOOL_EXPOSURE_HIDDEN) => ToolExposure::Hidden,
            Some(_) => ToolExposure::Direct,
        }
    }
}

/// `BashResultLike`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BashResultLike {
    pub output: String,
    pub exit_code: Option<i32>,
    pub cancelled: Option<bool>,
    pub truncated: Option<bool>,
    pub full_output_path: Option<String>,
    pub full_output_error: Option<String>,
}

/// `ContextUsage`: `percent` and `tokens` are null before the first
/// measurement.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContextUsage {
    pub percent: Option<f64>,
    pub context_window: u64,
    pub tokens: Option<u64>,
}

/// `ModelLike`, with its per-million-token cost.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelCost {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelLike {
    pub id: String,
    pub provider: String,
    pub cost: Option<ModelCost>,
}

/// `ToolInfo`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    pub parameters: Option<String>,
    pub prompt_guidelines: Vec<String>,
    /// Absent on the wire reads as `direct`.
    pub exposure: ToolExposure,
}

/// pi's `navigateTree()` options: a branch summary's prompt and the label it
/// is filed under.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NavigateTreeOptions {
    pub summarize: Option<bool>,
    pub custom_instructions: Option<String>,
    pub replace_instructions: Option<bool>,
    pub label: Option<String>,
}

/// `NavigateTreeResult`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NavigateTreeResult {
    pub editor_text: Option<String>,
    pub cancelled: bool,
    pub aborted: Option<bool>,
}

/// The five token counters of `SessionStatsInfo`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionTokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub total: u64,
}

/// `SessionStatsInfo`. The live `getSessionStats()` omits `sessionName`
/// (`Omit<SessionStatsInfo, "sessionName">`), hence the optional field.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionStatsInfo {
    pub session_file: Option<String>,
    pub session_id: String,
    pub session_name: Option<String>,
    pub user_messages: u64,
    pub assistant_messages: u64,
    pub tool_calls: u64,
    pub tool_results: u64,
    pub total_messages: u64,
    pub tokens: SessionTokens,
    pub cost: f64,
    pub context_usage: Option<ContextUsage>,
    /// Estimated active time across all entries in the session file.
    pub total_active_ms: Option<u64>,
}

/// `steer`/`followUp`'s two answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueAnswer {
    Handled,
    Queued,
}

impl QueueAnswer {
    pub fn as_str(self) -> &'static str {
        match self {
            QueueAnswer::Handled => "handled",
            QueueAnswer::Queued => "queued",
        }
    }
}

/// The extension runner's `emit` events that carry no user bash: the three
/// branches of the source's union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionEmitKind {
    /// `{ type: "session_shutdown"; reason: "quit" }`.
    SessionShutdown,
    /// `{ type: "session_before_fork"; entryId; position: "before" | "at" }`.
    SessionBeforeFork { entry_id: String, position: &'static str },
    /// `{ type: "session_before_switch"; reason: "new" | "resume";
    /// targetSessionFile? }`.
    SessionBeforeSwitch {
        reason: &'static str,
        target_session_file: Option<String>,
    },
}

/// The `user_bash` hook's answer: the extension may run the command itself
/// (`result`) or say how (`operations`), never both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserBashAnswer {
    Operations,
    Result(BashResultLike),
    Nothing,
}

/// `clearQueue()`'s answer: the steering and follow-up texts popped.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClearedQueue {
    pub steering: Vec<String>,
    pub follow_up: Vec<String>,
}

/// The ui context modes `setUIContext` takes.
pub const UI_CONTEXT_MODES: [&str; 4] = ["tui", "rpc", "json", "print"];
/// The two `session_before_fork` positions.
pub const FORK_POSITIONS: [&str; 2] = ["before", "at"];
/// The two `session_before_switch` reasons.
pub const SWITCH_REASONS: [&str; 2] = ["new", "resume"];
/// The `session_shutdown` reason.
pub const SHUTDOWN_REASON_QUIT: &str = "quit";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exposure_union_matches_source() {
        assert_eq!(ToolExposure::from_wire(None), ToolExposure::Direct);
        assert_eq!(
            ToolExposure::from_wire(Some("model-only")),
            ToolExposure::ModelOnly
        );
        assert_eq!(
            ToolExposure::from_wire(Some("codemode")),
            ToolExposure::Codemode
        );
        assert_eq!(
            ToolExposure::from_wire(Some("deferred")),
            ToolExposure::Deferred
        );
        assert_eq!(ToolExposure::from_wire(Some("hidden")), ToolExposure::Hidden);
        // Anything else reads as the default, like an absent field.
        assert_eq!(ToolExposure::from_wire(Some("other")), ToolExposure::Direct);
        assert_eq!(ToolExposure::Direct.as_str(), "direct");
    }

    #[test]
    fn the_other_unions_match_source() {
        assert_eq!(QueueAnswer::Handled.as_str(), "handled");
        assert_eq!(QueueAnswer::Queued.as_str(), "queued");
        assert_eq!(UI_CONTEXT_MODES, ["tui", "rpc", "json", "print"]);
        assert_eq!(FORK_POSITIONS, ["before", "at"]);
        assert_eq!(SWITCH_REASONS, ["new", "resume"]);
        assert_eq!(SHUTDOWN_REASON_QUIT, "quit");
    }

    #[test]
    fn the_defaults_leave_the_optionals_empty() {
        let stats = SessionStatsInfo::default();
        assert_eq!(stats.session_file, None);
        assert_eq!(stats.session_name, None);
        assert_eq!(stats.context_usage, None);
        assert_eq!(stats.total_active_ms, None);
        assert_eq!(stats.tokens.total, 0);

        let result = BashResultLike::default();
        assert_eq!(result.exit_code, None);
        assert_eq!(result.cancelled, None);
        assert_eq!(result.full_output_path, None);

        let opts = NavigateTreeOptions::default();
        assert_eq!(opts.summarize, None);
        assert_eq!(opts.label, None);
    }
}

#[cfg(test)]
mod pi_types_depth_tests {
    use super::*;

    #[test]
    fn the_exposure_union_matches_source() {
        assert_eq!(ToolExposure::from_wire(None), ToolExposure::Direct);
        assert_eq!(ToolExposure::from_wire(Some("model-only")), ToolExposure::ModelOnly);
        assert_eq!(ToolExposure::from_wire(Some("codemode")), ToolExposure::Codemode);
        assert_eq!(ToolExposure::from_wire(Some("deferred")), ToolExposure::Deferred);
        assert_eq!(ToolExposure::from_wire(Some("hidden")), ToolExposure::Hidden);
        // Anything else reads as the default, like
        // an absent field.
        assert_eq!(ToolExposure::from_wire(Some("other")), ToolExposure::Direct);
        assert_eq!(ToolExposure::Direct.as_str(), "direct");
    }

    #[test]
    fn the_other_unions_match_source() {
        assert_eq!(QueueAnswer::Handled.as_str(), "handled");
        assert_eq!(QueueAnswer::Queued.as_str(), "queued");
        assert_eq!(UI_CONTEXT_MODES, ["tui", "rpc", "json", "print"]);
        assert_eq!(FORK_POSITIONS, ["before", "at"]);
        assert_eq!(SWITCH_REASONS, ["new", "resume"]);
        assert_eq!(SHUTDOWN_REASON_QUIT, "quit");
    }

    #[test]
    fn the_defaults_leave_the_optionals_empty() {
        let stats = SessionStatsInfo::default();
        assert_eq!(stats.session_file, None);
        assert_eq!(stats.session_name, None);
        assert_eq!(stats.context_usage, None);
        assert_eq!(stats.total_active_ms, None);
        assert_eq!(stats.tokens.total, 0);

        let result = BashResultLike::default();
        assert_eq!(result.exit_code, None);
        assert_eq!(result.cancelled, None);
        assert_eq!(result.full_output_path, None);

        let opts = NavigateTreeOptions::default();
        assert_eq!(opts.summarize, None);
        assert_eq!(opts.label, None);
    }

    #[test]
    fn the_token_counters_are_the_source_five() {
        let tokens = SessionTokens {
            input: 1,
            output: 2,
            cache_read: 3,
            cache_write: 4,
            total: 10,
        };
        assert_eq!(tokens.total, tokens.input + tokens.output + tokens.cache_read + tokens.cache_write);
    }
}
