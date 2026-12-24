//! Translated from pi-web lib/tool-output-delta.ts.
//!
//! A running command's output on the event stream, as what changed since the last
//! update. Each `tool_execution_update` carries the tool's whole partial result: for
//! a shell command, the last 2,000 lines or 50 KB of its output, several times a
//! second, of which a line or two is new. A page that asks for it (`?outputDeltas=1`)
//! gets the new text alone and puts the output together before anything else reads
//! the event.
use std::collections::HashMap;

use crate::lib::tool_fields::JsonValue;

#[derive(Clone, Debug, PartialEq)]
pub struct ToolOutputDelta {
    pub start: usize,
    pub end: usize,
    pub append: String,
}

const PROBE_CHARS: usize = 256;
const MAX_PROBES: usize = 16;

fn common_length(previous: &[char], start: usize, next: &[char]) -> usize {
    let limit = (previous.len() - start).min(next.len());
    let mut length = 0;
    while length < limit && previous[start + length] == next[length] {
        length += 1;
    }
    length
}

pub fn tool_output_delta(previous: &str, next: &str) -> Option<ToolOutputDelta> {
    let prev: Vec<char> = previous.chars().collect();
    let nxt: Vec<char> = next.chars().collect();
    let probe: String = nxt.iter().take(PROBE_CHARS).collect();
    let mut start = 0usize;
    let mut length = common_length(&prev, 0, &nxt);
    let mut at = 0usize;
    for _ in 0..MAX_PROBES {
        if start + length >= prev.len() {
            break;
        }
        let haystack: String = prev[at + 1..].iter().collect();
        match haystack.find(&probe) {
            None => break,
            Some(found_at) => {
                at = at + 1 + haystack[..found_at].chars().count();
                let found = common_length(&prev, at, &nxt);
                if found > length {
                    start = at;
                    length = found;
                }
            }
        }
    }
    if length * 2 > nxt.len() {
        Some(ToolOutputDelta {
            start,
            end: start + length,
            append: nxt[length..].iter().collect(),
        })
    } else {
        None
    }
}

pub fn apply_delta(previous: &str, delta: &ToolOutputDelta) -> String {
    let prev: Vec<char> = previous.chars().collect();
    let kept: String = prev[delta.start..delta.end].iter().collect();
    kept + &delta.append
}

/// One wire event as the delta stream sees it: `tool_execution_update`,
/// `tool_execution_end`, `agent_end`, and everything else untouched.
#[derive(Clone, Debug, PartialEq)]
pub struct WireEvent {
    pub kind: String,
    pub tool_call_id: Option<String>,
    pub partial_result: Option<JsonValue>,
    pub output_delta: Option<ToolOutputDelta>,
}

/// `outputText(partialResult)`: the text of a partial result that is one plain
/// text block and no more (a `type` and a `text`, nothing else).
pub fn output_text(partial_result: Option<&JsonValue>) -> Option<String> {
    let JsonValue::Object(entries) = partial_result? else { return None };
    let content = entries.iter().find(|(key, _)| key == "content").map(|(_, value)| value)?;
    let JsonValue::Array(blocks) = content else { return None };
    if blocks.len() != 1 {
        return None;
    }
    let JsonValue::Object(block) = &blocks[0] else { return None };
    if block.len() != 2 {
        return None;
    }
    let is_text = block
        .iter()
        .any(|(key, value)| key == "type" && matches!(value, JsonValue::Text(text) if text == "text"));
    if !is_text {
        return None;
    }
    match block.iter().find(|(key, _)| key == "text") {
        Some((_, JsonValue::Text(text))) => Some(text.clone()),
        _ => None,
    }
}

/// `{ ...partialResult, content }`: the partial result with its content replaced.
fn with_content(partial_result: Option<&JsonValue>, content: JsonValue) -> JsonValue {
    let mut entries = match partial_result {
        Some(JsonValue::Object(entries)) => entries.clone(),
        _ => Vec::new(),
    };
    match entries.iter_mut().find(|(key, _)| key == "content") {
        Some(entry) => entry.1 = content,
        None => entries.push(("content".to_string(), content)),
    }
    JsonValue::Object(entries)
}

/// `class ToolOutputs`: the output each running tool has reached on one stream.
/// Both ends keep one, in step.
#[derive(Debug, Default)]
pub struct ToolOutputs {
    texts: HashMap<String, String>,
}

impl ToolOutputs {
    pub fn new() -> Self {
        Self { texts: HashMap::new() }
    }

    pub fn text(&self, tool_call_id: &str) -> Option<&String> {
        self.texts.get(tool_call_id)
    }

    pub fn len(&self) -> usize {
        self.texts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }

    /// `note(update)`: an update both ends now have.
    pub fn note(&mut self, event: &WireEvent) {
        let Some(id) = event.tool_call_id.as_deref() else { return };
        match output_text(event.partial_result.as_ref()) {
            Some(text) => {
                self.texts.insert(id.to_string(), text);
            }
            None => {
                self.texts.remove(id);
            }
        }
    }

    /// `settle(event)`: forget a call that ended, or all once the run has.
    pub fn settle(&mut self, event: &WireEvent) {
        if event.kind == "tool_execution_end" {
            if let Some(id) = event.tool_call_id.as_deref() {
                self.texts.remove(id);
            }
        } else if event.kind == "agent_end" {
            self.texts.clear();
        }
    }
}

/// `class ToolOutputEncoder`: the update as it goes out. Call `note()` with the
/// original only once it did: a stream that is behind drops updates, and the
/// next one is then told against the last the page got.
#[derive(Debug, Default)]
pub struct ToolOutputEncoder {
    outputs: ToolOutputs,
}

impl ToolOutputEncoder {
    pub fn new() -> Self {
        Self { outputs: ToolOutputs::new() }
    }

    pub fn note(&mut self, event: &WireEvent) {
        self.outputs.note(event);
    }

    pub fn settle(&mut self, event: &WireEvent) {
        self.outputs.settle(event);
    }

    /// `encode(update)`: the update with its content emptied and the delta beside it.
    pub fn encode(&self, event: &WireEvent) -> WireEvent {
        let Some(id) = event.tool_call_id.as_deref() else { return event.clone() };
        let Some(previous) = self.outputs.text(id) else { return event.clone() };
        let Some(text) = output_text(event.partial_result.as_ref()) else { return event.clone() };
        let Some(delta) = tool_output_delta(previous, &text) else { return event.clone() };
        WireEvent {
            partial_result: Some(with_content(event.partial_result.as_ref(), JsonValue::Array(Vec::new()))),
            output_delta: Some(delta),
            ..event.clone()
        }
    }
}

/// `class ToolOutputDecoder`: the event with its whole output back; `None` for a
/// change to an output this stream never sent.
#[derive(Debug, Default)]
pub struct ToolOutputDecoder {
    outputs: ToolOutputs,
}

impl ToolOutputDecoder {
    pub fn new() -> Self {
        Self { outputs: ToolOutputs::new() }
    }

    /// `note(update)`, inherited from `ToolOutputs`.
    pub fn note(&mut self, event: &WireEvent) {
        self.outputs.note(event);
    }

    /// The output this stream has for a call.
    pub fn text(&self, tool_call_id: &str) -> Option<&String> {
        self.outputs.text(tool_call_id)
    }

    pub fn decode(&mut self, event: &WireEvent) -> Option<WireEvent> {
        if event.kind != "tool_execution_update" {
            self.outputs.settle(event);
            return Some(event.clone());
        }
        let mut update = event.clone();
        if let Some(delta) = &event.output_delta {
            let Some(id) = event.tool_call_id.as_deref() else { return None };
            let previous = self.outputs.text(id)?;
            let text = apply_delta(previous, delta);
            update.partial_result = Some(with_content(
                event.partial_result.as_ref(),
                JsonValue::Array(vec![JsonValue::Object(vec![
                    ("type".to_string(), JsonValue::Text("text".to_string())),
                    ("text".to_string(), JsonValue::Text(text)),
                ])]),
            ));
        }
        self.outputs.note(&update);
        Some(update)
    }
}

#[cfg(test)]
fn text_update(id: &str, text: &str) -> WireEvent {
    WireEvent {
        kind: "tool_execution_update".to_string(),
        tool_call_id: Some(id.to_string()),
        partial_result: Some(JsonValue::Object(vec![(
            "content".to_string(),
            JsonValue::Array(vec![JsonValue::Object(vec![
                ("type".to_string(), JsonValue::Text("text".to_string())),
                ("text".to_string(), JsonValue::Text(text.to_string())),
            ])]),
        )])),
        output_delta: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delta_matches_source() {
        let prev = "line one\nline two\n";
        let next = "line one\nline two\nline three\n";
        let delta = tool_output_delta(prev, next).unwrap();
        assert_eq!(apply_delta(prev, &delta), next);
        assert!(tool_output_delta("abc", "xyz completely different").is_none());
    }

    #[test]
    fn encoder_and_decoder_agree_on_the_output() {
        let first = "line one\nline two\n";
        let second = "line one\nline two\nline three\n";
        let mut encoder = ToolOutputEncoder::new();
        let start = text_update("t1", first);
        assert_eq!(output_text(start.partial_result.as_ref()).as_deref(), Some(first));
        encoder.note(&start);

        let encoded = encoder.encode(&text_update("t1", second));
        assert!(encoded.output_delta.is_some());
        // The content goes out empty; the delta carries the change.
        assert_eq!(
            encoded.partial_result,
            Some(JsonValue::Object(vec![("content".to_string(), JsonValue::Array(Vec::new()))]))
        );
        encoder.note(&text_update("t1", second));

        let mut decoder = ToolOutputDecoder::new();
        decoder.note(&text_update("t1", first));
        let decoded = decoder.decode(&encoded).unwrap();
        assert_eq!(output_text(decoded.partial_result.as_ref()).as_deref(), Some(second));
        assert_eq!(decoder.text("t1"), Some(&second.to_string()));
    }

    #[test]
    fn a_stream_without_the_output_drops_the_change() {
        let mut decoder = ToolOutputDecoder::new();
        let encoded = WireEvent {
            output_delta: Some(ToolOutputDelta { start: 0, end: 0, append: "x".into() }),
            ..text_update("t1", "")
        };
        assert!(decoder.decode(&encoded).is_none());
    }

    #[test]
    fn an_unknown_output_is_sent_whole() {
        let encoder = ToolOutputEncoder::new();
        let event = text_update("t1", "abc");
        assert_eq!(encoder.encode(&event), event);
        // Output that says little of itself is not worth a delta.
        let mut encoder = ToolOutputEncoder::new();
        encoder.note(&text_update("t1", "abc"));
        let unrelated = text_update("t1", "xyz completely different");
        assert_eq!(encoder.encode(&unrelated), unrelated);
    }

    #[test]
    fn settling_forgets_ended_calls() {
        let mut outputs = ToolOutputs::new();
        outputs.note(&text_update("a", "one"));
        outputs.note(&text_update("b", "two"));
        assert_eq!(outputs.len(), 2);
        outputs.settle(&WireEvent {
            kind: "tool_execution_end".into(),
            tool_call_id: Some("a".into()),
            partial_result: None,
            output_delta: None,
        });
        assert_eq!(outputs.len(), 1);
        outputs.settle(&WireEvent {
            kind: "agent_end".into(),
            tool_call_id: None,
            partial_result: None,
            output_delta: None,
        });
        assert!(outputs.is_empty());
        // A partial result that is not one plain text block is not tracked.
        outputs.note(&text_update("c", "three"));
        outputs.note(&WireEvent {
            kind: "tool_execution_update".into(),
            tool_call_id: Some("c".into()),
            partial_result: Some(JsonValue::Object(vec![("content".to_string(), JsonValue::Array(vec![]))])),
            output_delta: None,
        });
        assert!(outputs.is_empty());
    }
}
