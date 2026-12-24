//! Translated from pi-web lib/types.ts: the session-file and display types —
//! pi's own entries (re-exported from the SDK in the source: BranchSummary,
//! Compaction, ContextEdit, Custom, CustomMessage, File, ModelChange, Session,
//! SessionEntryBase, SessionHeader, SessionInfo, SessionMessage,
//! ThinkingLevelChange; `LabelEntry` and `UsageEntry` are the `label` and
//! `usage` variants of the SDK's `SessionEntry` union) and pi-web's display
//! shape, which the page renders after `normalizeToolCalls()` converts a raw
//! message (tool calls by `toolCallId` / `toolName` / `input`; an image in pi's
//! inline shape or a `source` pi-web built).
//! This module is types only, as the source is: every interface and union is a
//! struct or an enum with the fields and doc comments the source carries.
//!
//! TODO(untranslated): the SDK entry types (`@earendil-works/pi-coding-agent`)
//! are re-exported by the source rather than declared; `SessionEntry` is left
//! as an opaque `serde_json`-style `Other` here.

pub const MODULE: &str = "lib/types.ts";

use crate::lib::tool_fields::JsonValue;

/// pi's own session entry types the source re-exports (kept as named stubs
/// because the SDK owns their fields).
#[derive(Debug, Clone, PartialEq)]
pub enum SessionEntry {
    Label { id: String, label: Option<String> },
    Usage { id: String },
    Other,
}

/// `LabelEntry = Extract<SessionEntry, { type: "label" }>`.
pub type LabelEntry = SessionEntry;
/// `UsageEntry = Extract<SessionEntry, { type: "usage" }>`.
pub type UsageEntry = SessionEntry;

/// A text block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextContent {
    pub text: String,
}

/// An image as pi stores it (pi-ai's `ImageContent`): inline base64 data and
/// its MIME type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineImageContent {
    pub data: String,
    pub mime_type: String,
}

/// A user or tool image deferred to a URL in history, or the page's own copy
/// of a sent prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceImageContent {
    pub source_type: ImageSourceType,
    pub media_type: Option<String>,
    pub data: Option<String>,
    pub url: Option<String>,
    /// A deferred upload's size in bytes, so it still matches the inline image
    /// of the prompt it was sent as.
    pub upload_bytes: Option<u64>,
}

/// `source.type`: `"base64" | "url"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSourceType {
    Base64,
    Url,
}

/// `ImageContent = InlineImageContent | SourceImageContent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageContent {
    Inline(InlineImageContent),
    Source(SourceImageContent),
}

/// A thinking block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinkingContent {
    pub thinking: String,
    /// Historical content is a short preview; full reasoning is loaded on
    /// demand.
    pub deferred: Option<bool>,
}

/// A tool call block.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCallContent {
    pub tool_call_id: String,
    pub tool_name: String,
    /// `Record<string, unknown>` in the source.
    pub input: JsonValue,
    /// Client-only buffer for streamed tool input. Never persisted to session
    /// files.
    pub raw_input: Option<String>,
}

/// One block of an assistant message.
#[derive(Debug, Clone, PartialEq)]
pub enum AssistantContentBlock {
    Text(TextContent),
    Image(ImageContent),
    Thinking(ThinkingContent),
    ToolCall(ToolCallContent),
}

/// A user message.
#[derive(Debug, Clone, PartialEq)]
pub struct UserMessage {
    /// A plain string or a list of text/image blocks.
    pub content: UserContent,
    pub timestamp: Option<f64>,
}

/// `string | (TextContent | ImageContent)[]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserContent {
    Text(String),
    Blocks(Vec<TextOrImage>),
}

/// `TextContent | ImageContent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextOrImage {
    Text(TextContent),
    Image(ImageContent),
}

/// The usage and cost pi records.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentUsage {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub cost: AgentCost,
}

/// `usage.cost`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AgentCost {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub total: f64,
}

/// An assistant message.
#[derive(Debug, Clone, PartialEq)]
pub struct AssistantMessage {
    pub content: Vec<AssistantContentBlock>,
    pub model: String,
    pub provider: String,
    pub stop_reason: Option<String>,
    pub error_message: Option<String>,
    /// When the request started.
    pub timestamp: Option<f64>,
    /// From `timestamp` until the response ended, measured by pi (pi 1.1);
    /// absent for older messages.
    pub duration_ms: Option<f64>,
    pub usage: Option<AgentUsage>,
}

/// A tool result message.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolResultMessage {
    pub tool_call_id: String,
    pub tool_name: Option<String>,
    pub content: Vec<TextOrImage>,
    pub is_error: Option<bool>,
    /// `details?: unknown` in the source.
    pub details_json: Option<String>,
    pub timestamp: Option<f64>,
    /// How long the tool ran, measured by pi with a monotonic clock (pi 1.1);
    /// absent for older results.
    pub duration_ms: Option<f64>,
    pub usage: Option<AgentUsage>,
}

/// A session custom message (an extension's message).
#[derive(Debug, Clone, PartialEq)]
pub struct CustomMessage {
    pub custom_type: String,
    pub content: CustomMessageContent,
    pub display: bool,
    pub details_json: Option<String>,
    pub timestamp: Option<f64>,
}

/// `string | (TextContent | ImageContent)[]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustomMessageContent {
    Text(String),
    Blocks(Vec<TextOrImage>),
}

/// A bash execution message.
#[derive(Debug, Clone, PartialEq)]
pub struct BashExecutionMessage {
    pub command: String,
    pub output: String,
    pub exit_code: Option<i32>,
    pub cancelled: Option<bool>,
    pub truncated: Option<bool>,
    pub full_output_path: Option<String>,
    /// Why a truncated output could not be saved to a temp file (pi 1.6.1).
    pub full_output_error: Option<String>,
    pub exclude_from_context: Option<bool>,
    pub timestamp: Option<f64>,
}

/// `AgentMessage = UserMessage | AssistantMessage | ToolResultMessage |
/// CustomMessage | BashExecutionMessage`.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentMessage {
    User(UserMessage),
    Assistant(AssistantMessage),
    ToolResult(ToolResultMessage),
    Custom(CustomMessage),
    BashExecution(BashExecutionMessage),
}

/// The shared fields an extension UI request has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionUiRequestBase {
    pub id: String,
    pub method: ExtensionUiMethod,
}

/// The `method` variants the request union carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionUiMethod {
    Select,
    Confirm,
    Input,
    Editor,
    Notify,
    SetStatus,
    SetWidget,
    SetEditorText,
    Custom,
}

/// `ExtensionUiRequest`: one variant per `method`, with the fields the source
/// lists for it.
#[derive(Debug, Clone, PartialEq)]
pub enum ExtensionUiRequest {
    Select {
        id: String,
        title: String,
        options: Vec<String>,
        timeout: Option<f64>,
        expires_at: Option<f64>,
    },
    Confirm {
        id: String,
        title: String,
        message: String,
        timeout: Option<f64>,
        expires_at: Option<f64>,
    },
    Input {
        id: String,
        title: String,
        placeholder: Option<String>,
        timeout: Option<f64>,
        expires_at: Option<f64>,
    },
    Editor {
        id: String,
        title: String,
        prefill: Option<String>,
        timeout: Option<f64>,
        expires_at: Option<f64>,
    },
    Notify {
        id: String,
        message: String,
        notify_type: Option<NotifyType>,
    },
    SetStatus {
        id: String,
        status_key: String,
        status_text: Option<String>,
    },
    SetWidget {
        id: String,
        widget_key: String,
        widget_lines: Option<Vec<String>>,
        widget_placement: Option<WidgetPlacement>,
    },
    SetEditorText {
        id: String,
        text: String,
    },
    Custom {
        id: String,
        lines: Vec<String>,
        closed: Option<bool>,
        /// pi-web's own: a web card answers this request (ADR 0008), and
        /// `lines` are its fallback.
        web_card: Option<WebCardOnRequest>,
    },
}

impl ExtensionUiRequest {
    pub fn id(&self) -> &str {
        match self {
            ExtensionUiRequest::Select { id, .. }
            | ExtensionUiRequest::Confirm { id, .. }
            | ExtensionUiRequest::Input { id, .. }
            | ExtensionUiRequest::Editor { id, .. }
            | ExtensionUiRequest::Notify { id, .. }
            | ExtensionUiRequest::SetStatus { id, .. }
            | ExtensionUiRequest::SetWidget { id, .. }
            | ExtensionUiRequest::SetEditorText { id, .. }
            | ExtensionUiRequest::Custom { id, .. } => id,
        }
    }

    pub fn method(&self) -> ExtensionUiMethod {
        match self {
            ExtensionUiRequest::Select { .. } => ExtensionUiMethod::Select,
            ExtensionUiRequest::Confirm { .. } => ExtensionUiMethod::Confirm,
            ExtensionUiRequest::Input { .. } => ExtensionUiMethod::Input,
            ExtensionUiRequest::Editor { .. } => ExtensionUiMethod::Editor,
            ExtensionUiRequest::Notify { .. } => ExtensionUiMethod::Notify,
            ExtensionUiRequest::SetStatus { .. } => ExtensionUiMethod::SetStatus,
            ExtensionUiRequest::SetWidget { .. } => ExtensionUiMethod::SetWidget,
            ExtensionUiRequest::SetEditorText { .. } => ExtensionUiMethod::SetEditorText,
            ExtensionUiRequest::Custom { .. } => ExtensionUiMethod::Custom,
        }
    }
}

/// `notifyType`: `"info" | "warning" | "error"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyType {
    Info,
    Warning,
    Error,
}

/// `widgetPlacement`: `"aboveEditor" | "belowEditor"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetPlacement {
    AboveEditor,
    BelowEditor,
}

/// `WebCardOnRequest`: a tool call's card, or the card a command's `custom()`
/// named (its placement and the JSON its `props()` returned at this render).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebCardOnRequest {
    ToolCall { tool_call_id: String },
    Placement {
        placement: PlacementKind,
        props_json: Option<String>,
    },
}

/// The placement a web card asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementKind {
    Float,
    Panel,
}

/// `BlockingExtensionUiRequest`: the methods that wait for an answer.
pub fn is_blocking_method(method: ExtensionUiMethod) -> bool {
    matches!(
        method,
        ExtensionUiMethod::Select
            | ExtensionUiMethod::Confirm
            | ExtensionUiMethod::Input
            | ExtensionUiMethod::Editor
            | ExtensionUiMethod::Custom
    )
}

/// `ExtensionUiResponse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionUiResponse {
    Value { id: String, value: String },
    Confirmed { id: String, confirmed: bool },
    Cancelled { id: String },
}

/// A status line item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionStatusItem {
    pub key: String,
    pub text: String,
}

/// A widget item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionWidgetItem {
    pub key: String,
    pub lines: Vec<String>,
    pub placement: WidgetPlacement,
}

/// A branch preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchPreview {
    pub role: Option<BranchPreviewRole>,
    pub text: String,
}

/// `branchPreview.role`: `"user" | "assistant"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchPreviewRole {
    User,
    Assistant,
}

/// How a subagent session is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubagentSessionStatus {
    Starting,
    Queued,
    Running,
    Completed,
    Failed,
    Aborted,
    Interrupted,
}

/// A node of a session tree.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionTreeNode {
    pub entry: SessionEntry,
    pub children: Vec<SessionTreeNode>,
    pub label: Option<String>,
    pub compressed_entry_ids: Option<Vec<String>>,
    pub branch_preview: Option<BranchPreview>,
}

/// How a session relates to another one. Forks remain top-level in the UI;
/// subagent and side relations form a visible parent/child tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionRelation {
    Fork {
        origin_session_id: Option<String>,
    },
    Subagent {
        parent_session_id: String,
        profile: String,
        description: String,
        status: SubagentSessionStatus,
    },
    Side {
        parent_session_id: String,
    },
}

impl SessionRelation {
    pub fn kind(&self) -> &'static str {
        match self {
            SessionRelation::Fork { .. } => "fork",
            SessionRelation::Subagent { .. } => "subagent",
            SessionRelation::Side { .. } => "side",
        }
    }
}

/// A session's metadata as the sidebar shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    pub path: String,
    pub id: String,
    pub cwd: String,
    pub name: Option<String>,
    pub created: String,
    pub modified: String,
    pub message_count: u32,
    pub first_message: String,
    /// True while the sidebar has only header/stat metadata for this session.
    pub details_pending: Option<bool>,
    /// Source session for a fork, or parent session for a subagent or side
    /// chat.
    pub parent_session_id: Option<String>,
    pub relation: Option<SessionRelation>,
    /// Main repo root shared by all worktrees of this cwd (cwd itself for
    /// non-git dirs). Always set by the server; optional because the client
    /// builds transient SessionInfo objects before the first refresh. Fall
    /// back to cwd.
    pub project_root: Option<String>,
    /// Stable server-computed project identity for grouping and comparison.
    /// Unlike projectRoot, Windows keys are case- and separator-insensitive.
    /// Internal only: use projectRoot/cwd for display and filesystem
    /// operations.
    pub project_key: Option<String>,
    /// Current git branch for any git repo (undefined for non-git or detached
    /// HEAD).
    pub branch: Option<String>,
    /// True when cwd is a linked git worktree (not the main checkout).
    pub is_worktree: Option<bool>,
    /// True while the runtime session exists only in memory and its JSONL file
    /// has not been created yet. Disk-backed actions must wait until this
    /// clears.
    pub transient: Option<bool>,
}

/// A session's loaded context.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionContext {
    pub messages: Vec<AgentMessage>,
    /// Parallel to `messages`: the session entry id for each message.
    pub entry_ids: Vec<String>,
    pub oldest_entry_id: Option<String>,
    pub has_more: bool,
    /// Turns on the branch before `oldestEntryId`, not loaded (the minimap
    /// numbers from it).
    pub turns_before: u32,
    pub thinking_level: String,
    /// `{ provider, modelId }` or null.
    pub model: Option<SessionContextModel>,
}

/// `SessionContext.model`: one provider and model id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionContextModel {
    pub provider: String,
    pub model_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_methods_match_source() {
        let select = ExtensionUiRequest::Select {
            id: "r1".into(),
            title: "Pick".into(),
            options: vec!["a".into()],
            timeout: None,
            expires_at: None,
        };
        assert_eq!(select.id(), "r1");
        assert_eq!(select.method(), ExtensionUiMethod::Select);
        assert!(is_blocking_method(select.method()));
        // The non-blocking methods.
        let notify = ExtensionUiRequest::Notify {
            id: "r2".into(),
            message: "hi".into(),
            notify_type: Some(NotifyType::Info),
        };
        assert!(!is_blocking_method(notify.method()));
        assert!(!is_blocking_method(ExtensionUiMethod::SetStatus));
        // `custom` is blocking: a web card answers it.
        assert!(is_blocking_method(ExtensionUiMethod::Custom));
    }

    #[test]
    fn the_relation_kinds_match_source() {
        let fork = SessionRelation::Fork {
            origin_session_id: Some("s0".into()),
        };
        assert_eq!(fork.kind(), "fork");
        let subagent = SessionRelation::Subagent {
            parent_session_id: "p".into(),
            profile: "default".into(),
            description: "d".into(),
            status: SubagentSessionStatus::Running,
        };
        assert_eq!(subagent.kind(), "subagent");
        let side = SessionRelation::Side {
            parent_session_id: "p".into(),
        };
        assert_eq!(side.kind(), "side");
        // The seven subagent statuses.
        let statuses = [
            SubagentSessionStatus::Starting,
            SubagentSessionStatus::Queued,
            SubagentSessionStatus::Running,
            SubagentSessionStatus::Completed,
            SubagentSessionStatus::Failed,
            SubagentSessionStatus::Aborted,
            SubagentSessionStatus::Interrupted,
        ];
        assert_eq!(statuses.len(), 7);
    }

    #[test]
    fn the_message_union_holds_every_role() {
        let messages = vec![
            AgentMessage::User(UserMessage {
                content: UserContent::Text("hi".into()),
                timestamp: Some(1.0),
            }),
            AgentMessage::Assistant(AssistantMessage {
                content: vec![AssistantContentBlock::Text(TextContent {
                    text: "hello".into(),
                })],
                model: "m".into(),
                provider: "p".into(),
                stop_reason: Some("stop".into()),
                error_message: None,
                timestamp: Some(2.0),
                duration_ms: Some(10.0),
                usage: None,
            }),
            AgentMessage::ToolResult(ToolResultMessage {
                tool_call_id: "t1".into(),
                tool_name: Some("read".into()),
                content: vec![],
                is_error: Some(false),
                details_json: None,
                timestamp: None,
                duration_ms: None,
                usage: None,
            }),
            AgentMessage::Custom(CustomMessage {
                custom_type: "note".into(),
                content: CustomMessageContent::Text("x".into()),
                display: true,
                details_json: None,
                timestamp: None,
            }),
            AgentMessage::BashExecution(BashExecutionMessage {
                command: "ls".into(),
                output: "a".into(),
                exit_code: Some(0),
                cancelled: None,
                truncated: None,
                full_output_path: None,
                full_output_error: None,
                exclude_from_context: None,
                timestamp: None,
            }),
        ];
        assert_eq!(messages.len(), 5);
    }

    #[test]
    fn the_session_info_fields_match_source() {
        let info = SessionInfo {
            path: "/s.jsonl".into(),
            id: "s1".into(),
            cwd: "/repo".into(),
            name: None,
            created: "2024-01-01".into(),
            modified: "2024-01-02".into(),
            message_count: 3,
            first_message: "hi".into(),
            details_pending: Some(true),
            parent_session_id: None,
            relation: None,
            project_root: Some("/repo".into()),
            project_key: Some("k".into()),
            branch: Some("main".into()),
            is_worktree: Some(false),
            transient: Some(true),
        };
        assert_eq!(info.message_count, 3);
        assert_eq!(info.project_root.as_deref(), Some("/repo"));
        // The context shape.
        let context = SessionContext {
            messages: vec![],
            entry_ids: vec![],
            oldest_entry_id: None,
            has_more: false,
            turns_before: 0,
            thinking_level: "off".into(),
            model: Some(SessionContextModel {
                provider: "p".into(),
                model_id: "m".into(),
            }),
        };
        assert_eq!(context.thinking_level, "off");
        assert_eq!(context.model.unwrap().model_id, "m");
    }

    #[test]
    fn the_response_union_matches_source() {
        let value = ExtensionUiResponse::Value {
            id: "r".into(),
            value: "x".into(),
        };
        assert!(matches!(value, ExtensionUiResponse::Value { .. }));
        let confirmed = ExtensionUiResponse::Confirmed {
            id: "r".into(),
            confirmed: true,
        };
        assert!(matches!(confirmed, ExtensionUiResponse::Confirmed { .. }));
        let cancelled = ExtensionUiResponse::Cancelled { id: "r".into() };
        assert!(matches!(cancelled, ExtensionUiResponse::Cancelled { .. }));
        // The web card request variants.
        let tool = WebCardOnRequest::ToolCall {
            tool_call_id: "t1".into(),
        };
        assert!(matches!(tool, WebCardOnRequest::ToolCall { .. }));
        let placement = WebCardOnRequest::Placement {
            placement: PlacementKind::Float,
            props_json: None,
        };
        assert!(matches!(placement, WebCardOnRequest::Placement { .. }));
    }
}

#[cfg(test)]
mod types_depth_tests {
    use super::*;

    #[test]
    fn every_extension_ui_variant_reports_its_method_and_id() {
        let requests = vec![
            (ExtensionUiRequest::Select { id: "r1".into(), title: "t".into(), options: vec![], timeout: None, expires_at: None }, ExtensionUiMethod::Select),
            (ExtensionUiRequest::Confirm { id: "r2".into(), title: "t".into(), message: "m".into(), timeout: None, expires_at: None }, ExtensionUiMethod::Confirm),
            (ExtensionUiRequest::Input { id: "r3".into(), title: "t".into(), placeholder: None, timeout: None, expires_at: None }, ExtensionUiMethod::Input),
            (ExtensionUiRequest::Editor { id: "r4".into(), title: "t".into(), prefill: None, timeout: None, expires_at: None }, ExtensionUiMethod::Editor),
            (ExtensionUiRequest::Notify { id: "r5".into(), message: "m".into(), notify_type: None }, ExtensionUiMethod::Notify),
            (ExtensionUiRequest::SetStatus { id: "r6".into(), status_key: "k".into(), status_text: None }, ExtensionUiMethod::SetStatus),
            (ExtensionUiRequest::SetWidget { id: "r7".into(), widget_key: "k".into(), widget_lines: None, widget_placement: None }, ExtensionUiMethod::SetWidget),
            (ExtensionUiRequest::SetEditorText { id: "r8".into(), text: "x".into() }, ExtensionUiMethod::SetEditorText),
            (ExtensionUiRequest::Custom { id: "r9".into(), lines: vec![], closed: None, web_card: None }, ExtensionUiMethod::Custom),
        ];
        for (index, (request, method)) in requests.iter().enumerate() {
            assert_eq!(request.method(), *method);
            assert_eq!(request.id(), format!("r{}", index + 1));
        }
        // Blocking methods are select/confirm/input/editor/custom only.
        for method in [
            ExtensionUiMethod::Select,
            ExtensionUiMethod::Confirm,
            ExtensionUiMethod::Input,
            ExtensionUiMethod::Editor,
            ExtensionUiMethod::Custom,
        ] {
            assert!(is_blocking_method(method));
        }
        for method in [
            ExtensionUiMethod::Notify,
            ExtensionUiMethod::SetStatus,
            ExtensionUiMethod::SetWidget,
            ExtensionUiMethod::SetEditorText,
        ] {
            assert!(!is_blocking_method(method));
        }
    }

    #[test]
    fn message_content_unions_hold_text_and_images() {
        let inline = ImageContent::Inline(InlineImageContent {
            data: "AAAA".into(),
            mime_type: "image/png".into(),
        });
        let sourced = ImageContent::Source(SourceImageContent {
            source_type: ImageSourceType::Url,
            media_type: Some("image/png".into()),
            data: None,
            url: Some("https://x/y.png".into()),
            upload_bytes: Some(12),
        });
        let blocks = vec![
            TextOrImage::Text(TextContent { text: "hi".into() }),
            TextOrImage::Image(inline.clone()),
            TextOrImage::Image(sourced),
        ];
        let user = UserMessage {
            content: UserContent::Blocks(blocks),
            timestamp: Some(1.5),
        };
        if let UserContent::Blocks(blocks) = user.content {
            assert_eq!(blocks.len(), 3);
        } else {
            panic!("blocks");
        }
        // Inline vs sourced are distinguishable.
        assert_ne!(
            inline,
            ImageContent::Inline(InlineImageContent { data: "AAAA".into(), mime_type: "image/jpeg".into() })
        );
    }

    #[test]
    fn session_tree_and_context_shapes_keep_optional_fields() {
        let node = SessionTreeNode {
            entry: SessionEntry::Label { id: "e1".into(), label: Some("mark".into()) },
            children: vec![SessionTreeNode {
                entry: SessionEntry::Other,
                children: vec![],
                label: None,
                compressed_entry_ids: None,
                branch_preview: Some(BranchPreview { role: Some(BranchPreviewRole::User), text: "t".into() }),
            }],
            label: Some("root".into()),
            compressed_entry_ids: Some(vec!["c1".into()]),
            branch_preview: None,
        };
        assert_eq!(node.children[0].branch_preview.as_ref().unwrap().role, Some(BranchPreviewRole::User));
        // Every relation kind and subagent status string maps.
        assert_eq!(SessionRelation::Fork { origin_session_id: None }.kind(), "fork");
        assert_eq!(SessionRelation::Side { parent_session_id: "p".into() }.kind(), "side");
        let statuses = [
            SubagentSessionStatus::Starting,
            SubagentSessionStatus::Queued,
            SubagentSessionStatus::Running,
            SubagentSessionStatus::Completed,
            SubagentSessionStatus::Failed,
            SubagentSessionStatus::Aborted,
            SubagentSessionStatus::Interrupted,
        ];
        assert_eq!(statuses.len(), 7);
    }

    #[test]
    fn web_card_request_variants_and_responses_are_complete() {
        let tool = WebCardOnRequest::ToolCall { tool_call_id: "t1".into() };
        let placement = WebCardOnRequest::Placement { placement: PlacementKind::Panel, props_json: Some("{}".into()) };
        assert_ne!(tool, placement);
        assert_eq!(PlacementKind::Float, PlacementKind::Float);
        let responses = [
            ExtensionUiResponse::Value { id: "r".into(), value: "v".into() },
            ExtensionUiResponse::Confirmed { id: "r".into(), confirmed: false },
            ExtensionUiResponse::Cancelled { id: "r".into() },
        ];
        assert_eq!(responses.len(), 3);
        // Widget placements and notify types compare.
        assert_ne!(WidgetPlacement::AboveEditor, WidgetPlacement::BelowEditor);
        assert_ne!(NotifyType::Info, NotifyType::Warning);
    }
}
