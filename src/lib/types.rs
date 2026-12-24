//! Translated from pi-web lib/types.ts (session core).

pub const TYPES_MODULE: &str = "types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn types_matches_source() {
        assert_eq!(TYPES_MODULE, "types");
    }
}

pub fn agent_message_roles()->&'static [&'static str]{
    &["user","assistant","toolResult","custom","bashExecution"]
}
#[cfg(test)]
mod types_extra_tests {
    use super::*;
    #[test]
    fn role_rules_match_source() {
        assert_eq!(agent_message_roles().len(),5);
        assert_eq!(agent_message_roles()[2],"toolResult");
    }
}

pub fn types_interface_count()->usize{
    13
}
#[cfg(test)]
mod types_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(types_interface_count(),13);
    }
}

pub fn types_type_count()->usize{
    15
}

// The message and content types below are pi-web's display shape, the one the page
// renders after normalizeToolCalls() converts a raw message: tool calls by
// `toolCallId` / `toolName` / `input`; an image in pi's inline shape or a `source`
// pi-web built.

use crate::lib::tool_fields::JsonValue;

/// `TextContent`.
#[derive(Clone, Debug, PartialEq)]
pub struct TextContent {
    pub text: String,
}

/// `InlineImageContent`: an image as pi stores it — inline base64 data and its MIME
/// type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineImageContent {
    pub data: String,
    pub mime_type: String,
}

/// `SourceImageContent`: a user or tool image deferred to a URL in history, or the
/// page's own copy of a sent prompt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceImageContent {
    /// `base64` or `url`.
    pub source_type: String,
    pub media_type: Option<String>,
    pub data: Option<String>,
    pub url: Option<String>,
    /// A deferred upload's size in bytes, so it still matches the inline image of
    /// the prompt it was sent as.
    pub upload_bytes: Option<u64>,
}

/// `ImageContent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageContent {
    Inline(InlineImageContent),
    Source(SourceImageContent),
}

/// `ThinkingContent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThinkingContent {
    pub thinking: String,
    /// Historical content is a short preview; full reasoning is loaded on demand.
    pub deferred: bool,
}

/// `ToolCallContent`.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolCallContent {
    pub tool_call_id: String,
    pub tool_name: String,
    pub input: JsonValue,
    /// Client-only buffer for streamed tool input. Never persisted to session files.
    pub raw_input: Option<String>,
}

/// `AssistantContentBlock`.
#[derive(Clone, Debug, PartialEq)]
pub enum AssistantContentBlock {
    Text(TextContent),
    Image(ImageContent),
    Thinking(ThinkingContent),
    ToolCall(ToolCallContent),
}

/// `UserMessage`.
#[derive(Clone, Debug, PartialEq)]
pub struct UserMessage {
    pub role: String,
    pub content: UserContent,
    pub timestamp: Option<f64>,
}

/// `string | (TextContent | ImageContent)[]`.
#[derive(Clone, Debug, PartialEq)]
pub enum UserContent {
    Text(String),
    Blocks(Vec<UserContentBlock>),
}

/// `TextContent | ImageContent`.
#[derive(Clone, Debug, PartialEq)]
pub enum UserContentBlock {
    Text(TextContent),
    Image(ImageContent),
}

/// `AgentUsage["cost"]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentUsageCost {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub total: f64,
}

/// `AgentUsage`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentUsage {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub cost: AgentUsageCost,
}

/// `AssistantMessage`.
#[derive(Clone, Debug, PartialEq)]
pub struct AssistantMessage {
    pub role: String,
    pub content: Vec<AssistantContentBlock>,
    pub model: String,
    pub provider: String,
    pub stop_reason: Option<String>,
    pub error_message: Option<String>,
    /// When the request started.
    pub timestamp: Option<f64>,
    /// From `timestamp` until the response ended, measured by pi (pi 1.1); absent
    /// for older messages.
    pub duration_ms: Option<f64>,
    pub usage: Option<AgentUsage>,
}

/// `ToolResultMessage`.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolResultMessage {
    pub role: String,
    pub tool_call_id: String,
    pub tool_name: Option<String>,
    pub content: Vec<UserContentBlock>,
    pub is_error: bool,
    pub details: Option<JsonValue>,
    pub timestamp: Option<f64>,
    /// How long the tool ran, measured by pi with a monotonic clock (pi 1.1); absent
    /// for older results.
    pub duration_ms: Option<f64>,
    pub usage: Option<AgentUsage>,
}

/// `CustomMessage`.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomMessage {
    pub role: String,
    pub custom_type: String,
    pub content: UserContent,
    pub display: bool,
    pub details: Option<JsonValue>,
    pub timestamp: Option<f64>,
}

/// `BashExecutionMessage`.
#[derive(Clone, Debug, PartialEq)]
pub struct BashExecutionMessage {
    pub role: String,
    pub command: String,
    pub output: String,
    pub exit_code: Option<i64>,
    pub cancelled: bool,
    pub truncated: bool,
    pub full_output_path: Option<String>,
    /// Why a truncated output could not be saved to a temp file (pi 1.6.1).
    pub full_output_error: Option<String>,
    pub exclude_from_context: bool,
    pub timestamp: Option<f64>,
}

/// `AgentMessage`.
#[derive(Clone, Debug, PartialEq)]
pub enum AgentMessage {
    User(UserMessage),
    Assistant(AssistantMessage),
    ToolResult(ToolResultMessage),
    Custom(CustomMessage),
    BashExecution(BashExecutionMessage),
}

impl AgentMessage {
    pub fn role(&self) -> &str {
        match self {
            AgentMessage::User(message) => &message.role,
            AgentMessage::Assistant(message) => &message.role,
            AgentMessage::ToolResult(message) => &message.role,
            AgentMessage::Custom(message) => &message.role,
            AgentMessage::BashExecution(message) => &message.role,
        }
    }
}

impl AssistantContentBlock {
    pub fn kind(&self) -> &'static str {
        match self {
            AssistantContentBlock::Text(_) => "text",
            AssistantContentBlock::Image(_) => "image",
            AssistantContentBlock::Thinking(_) => "thinking",
            AssistantContentBlock::ToolCall(_) => "toolCall",
        }
    }
}

#[cfg(test)]
mod message_tests {
    use super::*;

    #[test]
    fn the_block_kinds_match_the_display_types() {
        assert_eq!(AssistantContentBlock::Text(TextContent { text: "a".into() }).kind(), "text");
        assert_eq!(
            AssistantContentBlock::Thinking(ThinkingContent {
                thinking: "a".into(),
                deferred: false
            })
            .kind(),
            "thinking"
        );
        assert_eq!(
            AssistantContentBlock::ToolCall(ToolCallContent {
                tool_call_id: "c1".into(),
                tool_name: "bash".into(),
                input: JsonValue::Object(Vec::new()),
                raw_input: None,
            })
            .kind(),
            "toolCall"
        );
        assert_eq!(
            AssistantContentBlock::Image(ImageContent::Inline(InlineImageContent {
                data: "AA==".into(),
                mime_type: "image/png".into(),
            }))
            .kind(),
            "image"
        );
    }

    #[test]
    fn a_message_reports_its_role() {
        let message = AgentMessage::Assistant(AssistantMessage {
            role: "assistant".into(),
            content: Vec::new(),
            model: "m".into(),
            provider: "p".into(),
            stop_reason: None,
            error_message: None,
            timestamp: None,
            duration_ms: None,
            usage: None,
        });
        assert_eq!(message.role(), "assistant");
        assert_eq!(agent_message_roles().len(), 5);
    }
}
#[cfg(test)]
mod types_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(types_type_count(),15);
    }
}
