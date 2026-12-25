//! Translated from pi-web lib/streaming-message.ts, function by function.
//!
//! The streaming reply as a reducer over the assistant message the deltas build, and
//! the store the page reads it from: a chunk re-renders only the components that
//! subscribe to the part of it they show, not everything around the reply.

use crate::lib::tool_fields::JsonValue;
use crate::lib::types::{AssistantContentBlock, AssistantMessage, TextContent, ThinkingContent, ToolCallContent};

/// The event the page applies, `ClientAssistantMessageEvent` with `partial` left off:
/// the deltas' own fields, plus the call's id and name on a start or delta.
#[derive(Clone, Debug, PartialEq)]
pub enum ClientAssistantMessageEvent {
    TextStart {
        content_index: i64,
    },
    TextDelta {
        content_index: i64,
        delta: String,
    },
    TextEnd {
        content_index: i64,
        content: String,
    },
    ThinkingStart {
        content_index: i64,
    },
    ThinkingDelta {
        content_index: i64,
        delta: String,
    },
    ThinkingEnd {
        content_index: i64,
        content: String,
    },
    ToolCallStart {
        content_index: i64,
        id: Option<String>,
        tool_name: Option<String>,
    },
    ToolCallDelta {
        content_index: i64,
        delta: String,
        id: Option<String>,
        tool_name: Option<String>,
    },
    ToolCallEnd {
        content_index: i64,
        tool_call: WireToolCall,
    },
    /// An event the page has nothing to apply for.
    Other,
}

/// The finished call a `toolcall_end` carries: `event.toolCall`.
#[derive(Clone, Debug, PartialEq)]
pub struct WireToolCall {
    pub id: String,
    pub name: String,
    pub arguments: JsonValue,
}

/// `StreamingState`.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamingState {
    pub is_streaming: bool,
    pub streaming_message: Option<AssistantMessage>,
}

/// `StreamAction`.
#[derive(Clone, Debug, PartialEq)]
pub enum StreamAction {
    Start,
    Resume,
    /// `snapshot`: a message as pi holds it, in JSON, normalized on the way in.
    Snapshot(JsonValue),
    Delta(ClientAssistantMessageEvent),
    End,
}

/// `INITIAL_STREAMING_STATE`.
pub fn initial_streaming_state() -> StreamingState {
    StreamingState {
        is_streaming: false,
        streaming_message: None,
    }
}

/// `updateContentBlock()`: the block at `contentIndex` replaced by `update`'s answer;
/// the state unchanged when there is no message, the index is not a non-negative
/// integer, or `update` declines.
fn update_content_block(
    state: &StreamingState,
    content_index: i64,
    update: impl FnOnce(Option<&AssistantContentBlock>) -> Option<AssistantContentBlock>,
) -> StreamingState {
    let Some(message) = state.streaming_message.as_ref() else {
        return state.clone();
    };
    if content_index < 0 {
        return state.clone();
    }
    let index = content_index as usize;
    // A JavaScript array would grow holes here; the page never sends an index past
    // the blocks it already announced, so the state is left as it is instead.
    if index > message.content.len() {
        return state.clone();
    }
    let Some(next_block) = update(message.content.get(index)) else {
        return state.clone();
    };
    let mut content = message.content.clone();
    if index == content.len() {
        content.push(next_block);
    } else {
        content[index] = next_block;
    }
    StreamingState {
        is_streaming: true,
        streaming_message: Some(AssistantMessage {
            content,
            ..message.clone()
        }),
    }
}

fn snapshot_field<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    entries.iter().find(|(name, _)| name == key).map(|(_, value)| value)
}

fn snapshot_text(entries: &[(String, JsonValue)], key: &str) -> Option<String> {
    match snapshot_field(entries, key) {
        Some(JsonValue::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

fn normalize_snapshot(message: &JsonValue) -> Option<AssistantMessage> {
    let JsonValue::Object(entries) = message else {
        return None;
    };
    if snapshot_text(entries, "role").as_deref() != Some("assistant") {
        return None;
    }
    let mut content = Vec::new();
    let blocks: Vec<JsonValue> = match snapshot_field(entries, "content") {
        Some(JsonValue::Text(text)) => vec![JsonValue::Object(vec![
            ("type".to_string(), JsonValue::Text("text".to_string())),
            ("text".to_string(), JsonValue::Text(text.clone())),
        ])],
        Some(JsonValue::Array(blocks)) => blocks.clone(),
        _ => return None,
    };
    for block in blocks {
        let JsonValue::Object(block) = block else { continue };
        let kind = snapshot_text(&block, "type").unwrap_or_default();
        let converted = match kind.as_str() {
            "text" => Some(AssistantContentBlock::Text(TextContent {
                text: snapshot_text(&block, "text").unwrap_or_default(),
            })),
            "thinking" => Some(AssistantContentBlock::Thinking(ThinkingContent {
                thinking: snapshot_text(&block, "thinking").unwrap_or_default(),
                deferred: snapshot_field(&block, "deferred").and_then(|value| match value {
                    JsonValue::Bool(value) => Some(*value),
                    _ => None,
                }),
            })),
            "toolCall" | "tool_call" => {
                let tool_call_id = snapshot_text(&block, "toolCallId")
                    .or_else(|| snapshot_text(&block, "id"))
                    .unwrap_or_default();
                let tool_name = snapshot_text(&block, "toolName")
                    .or_else(|| snapshot_text(&block, "name"))
                    .unwrap_or_default();
                let input = snapshot_field(&block, "input")
                    .or_else(|| snapshot_field(&block, "arguments"))
                    .cloned()
                    .unwrap_or_else(|| JsonValue::Object(Vec::new()));
                let raw_input = snapshot_text(&block, "rawInput")
                    .or_else(|| snapshot_text(&block, "partialJson"))
                    .or_else(|| snapshot_text(&block, "partialArgs"));
                Some(AssistantContentBlock::ToolCall(ToolCallContent {
                    tool_call_id,
                    tool_name,
                    input,
                    raw_input,
                }))
            }
            _ => None,
        };
        if let Some(block) = converted {
            content.push(block);
        }
    }
    Some(AssistantMessage {
        content,
        model: snapshot_text(entries, "model").unwrap_or_default(),
        provider: snapshot_text(entries, "provider").unwrap_or_default(),
        stop_reason: snapshot_text(entries, "stopReason"),
        error_message: snapshot_text(entries, "errorMessage"),
        timestamp: None,
        duration_ms: None,
        usage: None,
    })
}

/// `applyDelta()`.
fn apply_delta(state: &StreamingState, event: &ClientAssistantMessageEvent) -> StreamingState {
    match event {
        // pi-ai documents `partial` as a shared live response-so-far helper, not an
        // event-time snapshot, and blocks as empty at their `*_start` and grown only
        // by `*_delta` until the authoritative `*_end`. By the time this start is
        // consumed the helper may already carry the block's first delta, so a start
        // must reset the block instead of keeping snapshot text: otherwise that
        // chunk renders twice until `text_end` arrives.
        ClientAssistantMessageEvent::TextStart { content_index } => update_content_block(
            state,
            *content_index,
            |_| {
                Some(AssistantContentBlock::Text(TextContent {
                    text: String::new(),
                }))
            },
        ),
        ClientAssistantMessageEvent::TextDelta {
            content_index,
            delta,
        } => update_content_block(state, *content_index, |current| match current {
            Some(AssistantContentBlock::Text(text)) => {
                Some(AssistantContentBlock::Text(TextContent {
                    text: format!("{}{}", text.text, delta),
                }))
            }
            _ => None,
        }),
        ClientAssistantMessageEvent::TextEnd {
            content_index,
            content,
        } => update_content_block(state, *content_index, |_| {
            Some(AssistantContentBlock::Text(TextContent {
                text: content.clone(),
            }))
        }),
        // Same snapshot leak as text_start: reset, or the first thinking chunk renders
        // twice until `thinking_end` replaces the block.
        ClientAssistantMessageEvent::ThinkingStart { content_index } => update_content_block(
            state,
            *content_index,
            |_| {
                Some(AssistantContentBlock::Thinking(ThinkingContent {
                    thinking: String::new(),
                    deferred: Some(false),
                }))
            },
        ),
        ClientAssistantMessageEvent::ThinkingDelta {
            content_index,
            delta,
        } => update_content_block(state, *content_index, |current| match current {
            Some(AssistantContentBlock::Thinking(thinking)) => {
                Some(AssistantContentBlock::Thinking(ThinkingContent {
                    thinking: format!("{}{}", thinking.thinking, delta),
                    deferred: thinking.deferred,
                }))
            }
            _ => None,
        }),
        ClientAssistantMessageEvent::ThinkingEnd {
            content_index,
            content,
        } => update_content_block(state, *content_index, |_| {
            Some(AssistantContentBlock::Thinking(ThinkingContent {
                thinking: content.clone(),
                deferred: Some(false),
            }))
        }),
        ClientAssistantMessageEvent::ToolCallStart {
            content_index,
            id,
            tool_name,
        } => update_content_block(state, *content_index, |current| match current {
            Some(AssistantContentBlock::ToolCall(call)) => {
                Some(AssistantContentBlock::ToolCall(ToolCallContent {
                    tool_call_id: id.clone().unwrap_or_else(|| call.tool_call_id.clone()),
                    tool_name: tool_name.clone().unwrap_or_else(|| call.tool_name.clone()),
                    input: call.input.clone(),
                    // Same snapshot leak as text_start: the deltas rebuild rawInput.
                    raw_input: Some(String::new()),
                }))
            }
            _ => {
                let tool_name = tool_name.as_ref()?;
                Some(AssistantContentBlock::ToolCall(ToolCallContent {
                    tool_call_id: id.clone().unwrap_or_default(),
                    tool_name: tool_name.clone(),
                    input: JsonValue::Object(Vec::new()),
                    raw_input: Some(String::new()),
                }))
            }
        }),
        ClientAssistantMessageEvent::ToolCallDelta {
            content_index,
            delta,
            id,
            tool_name,
        } => update_content_block(state, *content_index, |current| match current {
            Some(AssistantContentBlock::ToolCall(call)) => {
                let next_id = id
                    .clone()
                    .filter(|id| !id.is_empty())
                    .unwrap_or_else(|| call.tool_call_id.clone());
                let next_name = tool_name
                    .clone()
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| call.tool_name.clone());
                Some(AssistantContentBlock::ToolCall(ToolCallContent {
                    tool_call_id: next_id,
                    tool_name: next_name,
                    input: call.input.clone(),
                    raw_input: Some(format!(
                        "{}{}",
                        call.raw_input.as_deref().unwrap_or(""),
                        delta
                    )),
                }))
            }
            _ => None,
        }),
        ClientAssistantMessageEvent::ToolCallEnd {
            content_index,
            tool_call,
        } => update_content_block(state, *content_index, |_| {
            Some(AssistantContentBlock::ToolCall(ToolCallContent {
                tool_call_id: tool_call.id.clone(),
                tool_name: tool_call.name.clone(),
                input: tool_call.arguments.clone(),
                raw_input: None,
            }))
        }),
        ClientAssistantMessageEvent::Other => state.clone(),
    }
}

/// `streamReducer()`.
pub fn stream_reducer(state: &StreamingState, action: &StreamAction) -> StreamingState {
    match action {
        StreamAction::Start => StreamingState {
            is_streaming: true,
            streaming_message: None,
        },
        StreamAction::Resume => StreamingState {
            is_streaming: true,
            streaming_message: state.streaming_message.clone(),
        },
        StreamAction::Snapshot(message) => match normalize_snapshot(message) {
            Some(message) => StreamingState {
                is_streaming: true,
                streaming_message: Some(message),
            },
            None => state.clone(),
        },
        StreamAction::Delta(event) => apply_delta(state, event),
        StreamAction::End => initial_streaming_state(),
    }
}

/// The streaming state outside React: `dispatch` notifies every listener
/// synchronously, so their state updates batch with the ones the same event makes
/// (`message_end` appends the reply and ends the stream in one render).
pub struct StreamingStore {
    state: StreamingState,
    listeners: Vec<(u64, Box<dyn FnMut()>)>,
    next_listener: u64,
}

impl StreamingStore {
    pub fn new() -> Self {
        Self {
            state: initial_streaming_state(),
            listeners: Vec::new(),
            next_listener: 0,
        }
    }

    pub fn state(&self) -> &StreamingState {
        &self.state
    }

    /// `dispatch()`: reduce and, when the state changed, notify the listeners in the
    /// order they subscribed.
    pub fn dispatch(&mut self, action: &StreamAction) {
        let next = stream_reducer(&self.state, action);
        if next == self.state {
            return;
        }
        self.state = next;
        for (_, listener) in self.listeners.iter_mut() {
            listener();
        }
    }

    /// `subscribe()`: the id to pass to `unsubscribe()`.
    pub fn subscribe(&mut self, listener: impl FnMut() + 'static) -> u64 {
        let id = self.next_listener;
        self.next_listener += 1;
        self.listeners.push((id, Box::new(listener)));
        id
    }

    pub fn unsubscribe(&mut self, id: u64) {
        self.listeners.retain(|(listener, _)| *listener != id);
    }
}

impl Default for StreamingStore {
    fn default() -> Self {
        Self::new()
    }
}

// TODO(untranslated): `useSyncExternalStore`, the React subscription the page uses
// for this store: `subscribe`/`state` are the store's side of it.

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_message(message: AssistantMessage) -> StreamingState {
        StreamingState {
            is_streaming: true,
            streaming_message: Some(message),
        }
    }

    fn assistant() -> AssistantMessage {
        AssistantMessage {
            content: Vec::new(),
            model: "m".into(),
            provider: "p".into(),
            stop_reason: None,
            error_message: None,
            timestamp: None,
            duration_ms: None,
            usage: None,
        }
    }

    #[test]
    fn a_start_ends_and_starts_again() {
        let state = stream_reducer(&initial_streaming_state(), &StreamAction::Start);
        assert!(state.is_streaming);
        assert!(state.streaming_message.is_none());
        let resumed = stream_reducer(
            &state_with_message(assistant()),
            &StreamAction::Resume,
        );
        assert!(resumed.is_streaming);
        assert!(resumed.streaming_message.is_some());
        let ended = stream_reducer(&resumed, &StreamAction::End);
        assert_eq!(ended, initial_streaming_state());
    }

    #[test]
    fn text_starts_empty_grows_by_deltas_and_ends_authoritatively() {
        let mut state = state_with_message(assistant());
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextStart { content_index: 0 }),
        );
        assert_eq!(
            state.streaming_message.as_ref().unwrap().content,
            vec![AssistantContentBlock::Text(TextContent { text: "".into() })]
        );
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextDelta {
                content_index: 0,
                delta: "he".into(),
            }),
        );
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextDelta {
                content_index: 0,
                delta: "llo".into(),
            }),
        );
        assert_eq!(
            state.streaming_message.as_ref().unwrap().content,
            vec![AssistantContentBlock::Text(TextContent { text: "hello".into() })]
        );
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextEnd {
                content_index: 0,
                content: "hello!".into(),
            }),
        );
        assert_eq!(
            state.streaming_message.as_ref().unwrap().content,
            vec![AssistantContentBlock::Text(TextContent { text: "hello!".into() })]
        );
    }

    #[test]
    fn a_delta_for_another_kind_of_block_is_ignored() {
        let state = state_with_message(assistant());
        let unchanged = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextDelta {
                content_index: 0,
                delta: "x".into(),
            }),
        );
        // No block at the index and no way to create one from a delta.
        assert_eq!(unchanged, state);
        // A negative index is ignored too.
        let started = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextStart { content_index: 0 }),
        );
        let negative = stream_reducer(
            &started,
            &StreamAction::Delta(ClientAssistantMessageEvent::TextDelta {
                content_index: -1,
                delta: "x".into(),
            }),
        );
        assert_eq!(negative, started);
    }

    #[test]
    fn a_tool_call_grows_its_raw_input_and_ends_with_the_arguments() {
        let mut state = state_with_message(assistant());
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::ToolCallStart {
                content_index: 0,
                id: Some("call-1".into()),
                tool_name: Some("bash".into()),
            }),
        );
        let block = &state.streaming_message.as_ref().unwrap().content[0];
        match block {
            AssistantContentBlock::ToolCall(call) => {
                assert_eq!(call.tool_call_id, "call-1");
                assert_eq!(call.tool_name, "bash");
                assert_eq!(call.raw_input.as_deref(), Some(""));
            }
            other => panic!("expected a tool call, got {other:?}"),
        }
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::ToolCallDelta {
                content_index: 0,
                delta: "{\"command\":".into(),
                id: None,
                tool_name: None,
            }),
        );
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::ToolCallDelta {
                content_index: 0,
                delta: "\"ls\"}".into(),
                id: None,
                tool_name: None,
            }),
        );
        let block = &state.streaming_message.as_ref().unwrap().content[0];
        match block {
            AssistantContentBlock::ToolCall(call) => {
                assert_eq!(call.raw_input.as_deref(), Some("{\"command\":\"ls\"}"))
            }
            other => panic!("expected a tool call, got {other:?}"),
        }
        state = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::ToolCallEnd {
                content_index: 0,
                tool_call: WireToolCall {
                    id: "call-1".into(),
                    name: "bash".into(),
                    arguments: JsonValue::Object(vec![(
                        "command".into(),
                        JsonValue::Text("ls".into()),
                    )]),
                },
            }),
        );
        let block = &state.streaming_message.as_ref().unwrap().content[0];
        match block {
            AssistantContentBlock::ToolCall(call) => {
                assert_eq!(call.raw_input, None);
                assert_eq!(
                    call.input,
                    JsonValue::Object(vec![("command".into(), JsonValue::Text("ls".into()))])
                );
            }
            other => panic!("expected a tool call, got {other:?}"),
        }
    }

    #[test]
    fn a_tool_call_start_without_a_name_cannot_create_a_block() {
        let state = state_with_message(assistant());
        let unchanged = stream_reducer(
            &state,
            &StreamAction::Delta(ClientAssistantMessageEvent::ToolCallStart {
                content_index: 0,
                id: Some("c".into()),
                tool_name: None,
            }),
        );
        assert_eq!(unchanged, state);
    }

    #[test]
    fn a_snapshot_is_normalized_and_a_non_assistant_one_is_ignored() {
        let snapshot = JsonValue::Object(vec![
            ("role".into(), JsonValue::Text("assistant".into())),
            (
                "content".into(),
                JsonValue::Array(vec![JsonValue::Object(vec![
                    ("type".into(), JsonValue::Text("toolCall".into())),
                    ("id".into(), JsonValue::Text("call-1".into())),
                    ("name".into(), JsonValue::Text("bash".into())),
                    ("arguments".into(), JsonValue::Object(vec![])),
                    ("rawInput".into(), JsonValue::Text("{".into())),
                ])]),
            ),
        ]);
        let state = stream_reducer(&initial_streaming_state(), &StreamAction::Snapshot(snapshot));
        assert!(state.is_streaming);
        let message = state.streaming_message.as_ref().unwrap();
        match &message.content[0] {
            AssistantContentBlock::ToolCall(call) => {
                assert_eq!(call.tool_call_id, "call-1");
                assert_eq!(call.raw_input.as_deref(), Some("{"))
            }
            other => panic!("expected a tool call, got {other:?}"),
        }
        let user = JsonValue::Object(vec![("role".into(), JsonValue::Text("user".into()))]);
        assert_eq!(
            stream_reducer(&initial_streaming_state(), &StreamAction::Snapshot(user)),
            initial_streaming_state()
        );
    }

    #[test]
    fn the_store_notifies_only_on_change() {
        let mut store = StreamingStore::new();
        let count = std::rc::Rc::new(std::cell::Cell::new(0));
        let counter = count.clone();
        let id = store.subscribe(move || counter.set(counter.get() + 1));
        // A delta with no message changes nothing.
        store.dispatch(&StreamAction::Delta(ClientAssistantMessageEvent::TextStart {
            content_index: 0,
        }));
        assert_eq!(count.get(), 0);
        store.dispatch(&StreamAction::Start);
        assert_eq!(count.get(), 1);
        assert!(store.state().is_streaming);
        store.unsubscribe(id);
        store.dispatch(&StreamAction::End);
        assert_eq!(count.get(), 1);
    }
}

/// `createStreamingStore`.
pub fn create_streaming_store() -> StreamingStore {
    StreamingStore::new()
}

