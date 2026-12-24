//! Translated from pi-web lib/normalize.ts, function by function.
//!
//! A message as pi holds it (a session file's `message` entry, an event's message), or
//! one already in pi-web's display shape. Leaves out the roles pi keeps elsewhere:
//! transcript system messages never render, and branch and compaction summaries are
//! entries of their own. `normalizeToolCalls()` turns pi's tool call (`id`, `name`,
//! `arguments`) into the display one; text and thinking blocks are the same in both.

use crate::lib::tool_fields::JsonValue;
use crate::lib::types::{
    AgentUsage, AgentUsageCost, AssistantContentBlock, AssistantMessage, ImageContent,
    InlineImageContent, SourceImageContent, TextContent, ThinkingContent, ToolCallContent,
};

/// `isRecord()`: an object, not null, not an array.
pub fn is_record(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Object(_))
}

fn entries(value: &JsonValue) -> Option<&[(String, JsonValue)]> {
    match value {
        JsonValue::Object(entries) => Some(entries),
        _ => None,
    }
}

fn field<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    entries
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn text_field(entries: &[(String, JsonValue)], key: &str) -> Option<String> {
    match field(entries, key) {
        Some(JsonValue::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

fn number_field(entries: &[(String, JsonValue)], key: &str) -> Option<f64> {
    match field(entries, key) {
        Some(JsonValue::Number(number)) => Some(*number),
        _ => None,
    }
}

fn object_field(entries: &[(String, JsonValue)], key: &str) -> Option<JsonValue> {
    field(entries, key).filter(|value| is_record(value)).cloned()
}

/// `streamingRawInput()`: the streamed argument buffer, wherever pi put it.
pub fn streaming_raw_input(block: &JsonValue) -> Option<String> {
    let block_entries = entries(block)?;
    for key in ["rawInput", "partialJson", "partialArgs"] {
        if let Some(text) = text_field(block_entries, key) {
            return Some(text);
        }
    }

    let custom_input = field(block_entries, "customInput").filter(|value| is_record(value));
    let property = custom_input
        .and_then(entries)
        .and_then(|entries| text_field(entries, "property"));
    let args = object_field(block_entries, "arguments");
    match (property, args) {
        (Some(property), Some(args)) => args
            .as_object_entries()
            .and_then(|entries| text_field(entries, &property)),
        _ => None,
    }
}

impl JsonValue {
    fn as_object_entries(&self) -> Option<&[(String, JsonValue)]> {
        entries(self)
    }
}

/// `normalizeToolCallBlock()`: pi's tool call as the display one, or `None` when the
/// block is not a tool call.
pub fn normalize_tool_call_block(
    block: &JsonValue,
    include_streaming_raw_input: bool,
) -> Option<ToolCallContent> {
    let block_entries = entries(block)?;
    if text_field(block_entries, "type").as_deref() != Some("toolCall") {
        return None;
    }
    let tool_call_id = text_field(block_entries, "toolCallId")
        .or_else(|| text_field(block_entries, "id"))
        .unwrap_or_default();
    let tool_name = text_field(block_entries, "toolName")
        .or_else(|| text_field(block_entries, "name"))
        .unwrap_or_default();
    let input = object_field(block_entries, "input")
        .or_else(|| object_field(block_entries, "arguments"))
        .unwrap_or(JsonValue::Object(Vec::new()));
    let raw_input = if include_streaming_raw_input {
        streaming_raw_input(block)
    } else {
        None
    };
    Some(ToolCallContent {
        tool_call_id,
        tool_name,
        input,
        raw_input,
    })
}

/// A content block after normalization: pi's tool call in the display shape, the
/// other blocks as the page reads them, anything else untouched.
#[derive(Clone, Debug, PartialEq)]
pub enum DisplayBlock {
    Text(TextContent),
    Thinking(ThinkingContent),
    Image(ImageContent),
    ToolCall(ToolCallContent),
    Other(JsonValue),
}

/// `normalizeAssistantToolCalls()`'s content map: each tool call block becomes the
/// display one, and the others stay as they are.
pub fn normalize_assistant_blocks(
    blocks: &[JsonValue],
    include_streaming_raw_input: bool,
) -> Vec<DisplayBlock> {
    blocks
        .iter()
        .map(|block| {
            if let Some(tool_call) = normalize_tool_call_block(block, include_streaming_raw_input) {
                return DisplayBlock::ToolCall(tool_call);
            }
            display_block(block)
        })
        .collect()
}

/// A text, thinking or image block as the display types hold it.
pub fn display_block(block: &JsonValue) -> DisplayBlock {
    let Some(block_entries) = entries(block) else {
        return DisplayBlock::Other(block.clone());
    };
    match text_field(block_entries, "type").as_deref() {
        Some("text") => DisplayBlock::Text(TextContent {
            text: text_field(block_entries, "text").unwrap_or_default(),
        }),
        Some("thinking") => DisplayBlock::Thinking(ThinkingContent {
            thinking: text_field(block_entries, "thinking").unwrap_or_default(),
            deferred: matches!(field(block_entries, "deferred"), Some(JsonValue::Bool(true))),
        }),
        Some("image") => DisplayBlock::Image(display_image(block_entries)),
        _ => DisplayBlock::Other(block.clone()),
    }
}

/// pi's inline image (`data` and `mimeType`) or pi-web's `source` shape.
fn display_image(block_entries: &[(String, JsonValue)]) -> ImageContent {
    if let (Some(data), Some(mime_type)) = (
        text_field(block_entries, "data"),
        text_field(block_entries, "mimeType"),
    ) {
        return ImageContent::Inline(InlineImageContent { data, mime_type });
    }
    let source = object_field(block_entries, "source").unwrap_or(JsonValue::Object(Vec::new()));
    let source_entries = source.as_object_entries().unwrap_or(&[]);
    ImageContent::Source(SourceImageContent {
        source_type: text_field(source_entries, "type").unwrap_or_default(),
        media_type: text_field(source_entries, "media_type"),
        data: text_field(source_entries, "data"),
        url: text_field(source_entries, "url"),
        upload_bytes: number_field(source_entries, "uploadBytes").map(|bytes| bytes as u64),
    })
}

fn display_usage(entries: &[(String, JsonValue)]) -> Option<AgentUsage> {
    let cost = object_field(entries, "cost")?;
    let cost_entries = cost.as_object_entries().unwrap_or(&[]);
    Some(AgentUsage {
        input: number_field(entries, "input").unwrap_or(0.0),
        output: number_field(entries, "output").unwrap_or(0.0),
        cache_read: number_field(entries, "cacheRead").unwrap_or(0.0),
        cache_write: number_field(entries, "cacheWrite").unwrap_or(0.0),
        cost: AgentUsageCost {
            input: number_field(cost_entries, "input").unwrap_or(0.0),
            output: number_field(cost_entries, "output").unwrap_or(0.0),
            cache_read: number_field(cost_entries, "cacheRead").unwrap_or(0.0),
            cache_write: number_field(cost_entries, "cacheWrite").unwrap_or(0.0),
            total: number_field(cost_entries, "total").unwrap_or(0.0),
        },
    })
}

fn block_from_display(block: DisplayBlock) -> AssistantContentBlock {
    match block {
        DisplayBlock::Text(text) => AssistantContentBlock::Text(text),
        DisplayBlock::Thinking(thinking) => AssistantContentBlock::Thinking(thinking),
        DisplayBlock::Image(image) => AssistantContentBlock::Image(image),
        DisplayBlock::ToolCall(tool_call) => AssistantContentBlock::ToolCall(tool_call),
        // A block the page does not render: kept as an empty text block so the
        // message still parses.
        DisplayBlock::Other(_) => AssistantContentBlock::Text(TextContent {
            text: String::new(),
        }),
    }
}

/// `normalizeAssistantToolCalls()` for an assistant message: `None` when the message
/// is not an assistant one (the source returns it unchanged and the caller keeps its
/// own state), and the message with its tool calls normalized otherwise.
pub fn normalize_assistant_message(
    message: &JsonValue,
    include_streaming_raw_input: bool,
) -> Option<AssistantMessage> {
    let message_entries = entries(message)?;
    if text_field(message_entries, "role").as_deref() != Some("assistant") {
        return None;
    }
    let blocks = match field(message_entries, "content") {
        // A legacy assistant message whose content is a string: the session reader
        // turns it into a text block.
        Some(JsonValue::Text(text)) => vec![JsonValue::Object(vec![
            ("type".to_string(), JsonValue::Text("text".to_string())),
            ("text".to_string(), JsonValue::Text(text.clone())),
        ])],
        Some(JsonValue::Array(blocks)) => blocks.clone(),
        _ => return None,
    };
    Some(AssistantMessage {
        role: "assistant".to_string(),
        content: normalize_assistant_blocks(&blocks, include_streaming_raw_input)
            .into_iter()
            .map(block_from_display)
            .collect(),
        model: text_field(message_entries, "model").unwrap_or_default(),
        provider: text_field(message_entries, "provider").unwrap_or_default(),
        stop_reason: text_field(message_entries, "stopReason"),
        error_message: text_field(message_entries, "errorMessage"),
        timestamp: number_field(message_entries, "timestamp"),
        duration_ms: number_field(message_entries, "durationMs"),
        usage: object_field(message_entries, "usage")
            .and_then(|usage| usage.as_object_entries().map(display_usage))
            .flatten(),
    })
}

/// `normalizeToolCalls()`.
pub fn normalize_tool_calls(message: &JsonValue) -> Option<AssistantMessage> {
    normalize_assistant_message(message, false)
}

/// `normalizeStreamingToolCalls()`: the same, keeping the streamed argument buffer.
pub fn normalize_streaming_tool_calls(message: &JsonValue) -> Option<AssistantMessage> {
    normalize_assistant_message(message, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    #[test]
    fn a_pi_tool_call_becomes_the_display_one() {
        let block = object(vec![
            ("type", text("toolCall")),
            ("id", text("call-1")),
            ("name", text("bash")),
            ("arguments", object(vec![("command", text("ls"))])),
        ]);
        let normalized = normalize_tool_call_block(&block, false).unwrap();
        assert_eq!(normalized.tool_call_id, "call-1");
        assert_eq!(normalized.tool_name, "bash");
        assert_eq!(normalized.raw_input, None);
        // A display tool call keeps its own field names.
        let display = object(vec![
            ("type", text("toolCall")),
            ("toolCallId", text("c2")),
            ("toolName", text("read")),
            ("input", object(vec![])),
        ]);
        assert_eq!(normalize_tool_call_block(&display, false).unwrap().tool_call_id, "c2");
        // A non-object input is dropped.
        let odd = object(vec![
            ("type", text("toolCall")),
            ("toolCallId", text("c3")),
            ("toolName", text("x")),
            ("input", JsonValue::Array(vec![])),
        ]);
        assert_eq!(
            normalize_tool_call_block(&odd, false).unwrap().input,
            JsonValue::Object(Vec::new())
        );
        assert!(normalize_tool_call_block(&object(vec![("type", text("text"))]), false).is_none());
    }

    #[test]
    fn the_streamed_argument_buffer_is_found_where_pi_put_it() {
        assert_eq!(
            streaming_raw_input(&object(vec![("rawInput", text("{\"a\":"))])),
            Some("{\"a\":".to_string())
        );
        assert_eq!(
            streaming_raw_input(&object(vec![("partialJson", text("{"))])),
            Some("{".to_string())
        );
        assert_eq!(
            streaming_raw_input(&object(vec![("partialArgs", text("["))])),
            Some("[".to_string())
        );
        // A codemode call keeps its buffer inside customInput/arguments.
        let codemode = object(vec![
            (
                "customInput",
                object(vec![("property", text("script"))]),
            ),
            ("arguments", object(vec![("script", text("1+1"))])),
        ]);
        assert_eq!(streaming_raw_input(&codemode), Some("1+1".to_string()));
        assert_eq!(streaming_raw_input(&object(vec![])), None);
        // Only a streaming normalization keeps it.
        let block = object(vec![
            ("type", text("toolCall")),
            ("toolCallId", text("c")),
            ("toolName", text("t")),
            ("input", object(vec![])),
            ("rawInput", text("{\"a\":1}")),
        ]);
        assert_eq!(normalize_tool_call_block(&block, true).unwrap().raw_input.as_deref(), Some("{\"a\":1}"));
        assert_eq!(normalize_tool_call_block(&block, false).unwrap().raw_input, None);
    }

    #[test]
    fn an_assistant_message_is_normalized_and_other_roles_are_not() {
        let message = object(vec![
            ("role", text("assistant")),
            ("model", text("claude")),
            ("provider", text("anthropic")),
            ("content", JsonValue::Array(vec![
                object(vec![("type", text("text")), ("text", text("hi"))]),
                object(vec![
                    ("type", text("toolCall")),
                    ("id", text("call-1")),
                    ("name", text("bash")),
                    ("arguments", object(vec![])),
                ]),
            ])),
            ("usage", object(vec![
                ("input", JsonValue::Number(10.0)),
                ("output", JsonValue::Number(2.0)),
                ("cost", object(vec![("total", JsonValue::Number(0.5))])),
            ])),
        ]);
        let normalized = normalize_tool_calls(&message).unwrap();
        assert_eq!(normalized.content.len(), 2);
        assert_eq!(
            normalized.content[0],
            AssistantContentBlock::Text(TextContent { text: "hi".into() })
        );
        match &normalized.content[1] {
            AssistantContentBlock::ToolCall(call) => assert_eq!(call.tool_call_id, "call-1"),
            other => panic!("expected a tool call, got {other:?}"),
        }
        assert_eq!(normalized.usage.as_ref().unwrap().input, 10.0);
        assert_eq!(normalized.usage.as_ref().unwrap().cost.total, 0.5);

        let user = object(vec![("role", text("user")), ("content", text("hi"))]);
        assert!(normalize_tool_calls(&user).is_none());
        // A legacy string content becomes a text block.
        let legacy = object(vec![("role", text("assistant")), ("content", text("old"))]);
        assert_eq!(
            normalize_tool_calls(&legacy).unwrap().content,
            vec![AssistantContentBlock::Text(TextContent { text: "old".into() })]
        );
    }

    #[test]
    fn thinking_and_image_blocks_are_read_in_both_shapes() {
        let thinking = display_block(&object(vec![
            ("type", text("thinking")),
            ("thinking", text("why")),
            ("deferred", JsonValue::Bool(true)),
        ]));
        assert_eq!(
            thinking,
            DisplayBlock::Thinking(ThinkingContent {
                thinking: "why".into(),
                deferred: true
            })
        );
        let inline = display_block(&object(vec![
            ("type", text("image")),
            ("data", text("AA==")),
            ("mimeType", text("image/png")),
        ]));
        assert_eq!(
            inline,
            DisplayBlock::Image(ImageContent::Inline(InlineImageContent {
                data: "AA==".into(),
                mime_type: "image/png".into(),
            }))
        );
        let deferred = display_block(&object(vec![
            ("type", text("image")),
            (
                "source",
                object(vec![
                    ("type", text("url")),
                    ("url", text("https://x/y.png")),
                    ("uploadBytes", JsonValue::Number(12.0)),
                ]),
            ),
        ]));
        match deferred {
            DisplayBlock::Image(ImageContent::Source(source)) => {
                assert_eq!(source.source_type, "url");
                assert_eq!(source.url.as_deref(), Some("https://x/y.png"));
                assert_eq!(source.upload_bytes, Some(12));
            }
            other => panic!("expected a source image, got {other:?}"),
        }
        assert_eq!(
            display_block(&object(vec![("type", text("unknown"))])),
            DisplayBlock::Other(object(vec![("type", text("unknown"))]))
        );
    }
}
