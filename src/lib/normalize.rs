//! Translated from pi-web lib/normalize.ts.
//!
//! A message as pi holds it (session file or event) normalized to pi-web's
//! display shape: pi's tool call (`id`, `name`, `arguments`) becomes the
//! display one (`toolCallId`, `toolName`, `input`).

use std::collections::BTreeMap;

use crate::lib::codemode_settings::SettingsValue;

fn streaming_raw_input(block: &BTreeMap<String, SettingsValue>) -> Option<String> {
    for field in ["rawInput", "partialJson", "partialArgs"] {
        if let Some(SettingsValue::String(value)) = block.get(field) {
            return Some(value.clone());
        }
    }
    let property = block
        .get("customInput")
        .and_then(SettingsValue::as_object)
        .and_then(|custom| custom.get("property"))
        .and_then(SettingsValue::as_str);
    let arguments = block.get("arguments").and_then(SettingsValue::as_object);
    match (property, arguments) {
        (Some(property), Some(arguments)) => arguments.get(property).and_then(SettingsValue::as_str).map(str::to_string),
        _ => None,
    }
}

/// `normalizeToolCallBlock`: a `toolCall` becomes the display fields; null for
/// other blocks.
pub fn normalize_tool_call_block(block: &SettingsValue, include_streaming_raw_input: bool) -> Option<SettingsValue> {
    let object = block.as_object()?;
    if object.get("type").and_then(SettingsValue::as_str) != Some("toolCall") {
        return None;
    }
    let string_field = |field: &str| object.get(field).and_then(SettingsValue::as_str).map(str::to_string);
    let tool_call_id = string_field("toolCallId").or_else(|| string_field("id")).unwrap_or_default();
    let tool_name = string_field("toolName").or_else(|| string_field("name")).unwrap_or_default();
    let input = object
        .get("input")
        .filter(|value| value.as_object().is_some())
        .or_else(|| object.get("arguments").filter(|value| value.as_object().is_some()))
        .cloned()
        .unwrap_or_else(|| SettingsValue::Object(BTreeMap::new()));
    let mut normalized = BTreeMap::new();
    normalized.insert("type".to_string(), SettingsValue::String("toolCall".to_string()));
    normalized.insert("toolCallId".to_string(), SettingsValue::String(tool_call_id));
    normalized.insert("toolName".to_string(), SettingsValue::String(tool_name));
    normalized.insert("input".to_string(), input);
    if include_streaming_raw_input {
        if let Some(raw_input) = streaming_raw_input(object) {
            normalized.insert("rawInput".to_string(), SettingsValue::String(raw_input));
        }
    }
    Some(SettingsValue::Object(normalized))
}

fn normalize_assistant_tool_calls(message: &SettingsValue, include_streaming_raw_input: bool) -> SettingsValue {
    let Some(object) = message.as_object() else {
        return message.clone();
    };
    if object.get("role").and_then(SettingsValue::as_str) != Some("assistant") {
        return message.clone();
    }
    let Some(SettingsValue::Array(content)) = object.get("content") else {
        return message.clone();
    };
    let normalized: Vec<SettingsValue> = content
        .iter()
        .map(|block| normalize_tool_call_block(block, include_streaming_raw_input).unwrap_or_else(|| block.clone()))
        .collect();
    let mut next = object.clone();
    next.insert("content".to_string(), SettingsValue::Array(normalized));
    SettingsValue::Object(next)
}

/// `normalizeToolCalls`.
pub fn normalize_tool_calls(message: &SettingsValue) -> SettingsValue {
    normalize_assistant_tool_calls(message, false)
}

/// `normalizeStreamingToolCalls`: also carries the streaming raw input.
pub fn normalize_streaming_tool_calls(message: &SettingsValue) -> SettingsValue {
    normalize_assistant_tool_calls(message, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(entries: &[(&str, SettingsValue)]) -> SettingsValue {
        SettingsValue::Object(entries.iter().map(|(key, value)| (key.to_string(), value.clone())).collect())
    }

    fn tool_block(entries: &[(&str, SettingsValue)]) -> SettingsValue {
        let mut fields = vec![("type", SettingsValue::String("toolCall".into()))];
        fields.extend_from_slice(entries);
        object(&fields)
    }

    #[test]
    fn tool_calls_take_the_display_fields() {
        let block = tool_block(&[
            ("id", SettingsValue::String("call".into())),
            ("name", SettingsValue::String("read".into())),
            ("arguments", object(&[("path", SettingsValue::String("a".into()))])),
        ]);
        let normalized = normalize_tool_call_block(&block, false).unwrap();
        let object = normalized.as_object().unwrap();
        assert_eq!(object.get("toolCallId").and_then(SettingsValue::as_str), Some("call"));
        assert_eq!(object.get("toolName").and_then(SettingsValue::as_str), Some("read"));
        assert!(object.get("input").and_then(SettingsValue::as_object).is_some());
        assert!(!object.contains_key("rawInput"));
    }

    #[test]
    fn non_tool_blocks_are_skipped() {
        let block = object(&[("type", SettingsValue::String("text".into()))]);
        assert_eq!(normalize_tool_call_block(&block, false), None);
        assert_eq!(normalize_tool_call_block(&SettingsValue::String("x".into()), false), None);
    }

    #[test]
    fn streaming_raw_input_sources() {
        let block = tool_block(&[("rawInput", SettingsValue::String("{\"a\":".into()))]);
        let normalized = normalize_tool_call_block(&block, true).unwrap();
        assert_eq!(normalized.as_object().unwrap().get("rawInput").and_then(SettingsValue::as_str), Some("{\"a\":"));
        let block = tool_block(&[("partialJson", SettingsValue::String("p".into()))]);
        assert_eq!(normalize_tool_call_block(&block, true).unwrap().as_object().unwrap().get("rawInput").and_then(SettingsValue::as_str), Some("p"));
        let block = tool_block(&[
            ("customInput", object(&[("property", SettingsValue::String("code".into()))])),
            ("arguments", object(&[("code", SettingsValue::String("x".into()))])),
        ]);
        assert_eq!(normalize_tool_call_block(&block, true).unwrap().as_object().unwrap().get("rawInput").and_then(SettingsValue::as_str), Some("x"));
    }

    #[test]
    fn assistant_content_is_projected_and_other_roles_left_alone() {
        let block = tool_block(&[("id", SettingsValue::String("c".into())), ("name", SettingsValue::String("n".into()))]);
        let message = object(&[("role", SettingsValue::String("assistant".into())), ("content", SettingsValue::Array(vec![block]))]);
        let normalized = normalize_tool_calls(&message);
        let content = normalized.as_object().unwrap().get("content").unwrap();
        let SettingsValue::Array(items) = content else { panic!() };
        assert!(items[0].as_object().unwrap().contains_key("toolCallId"));
        let user = object(&[("role", SettingsValue::String("user".into())), ("content", SettingsValue::String("x".into()))]);
        assert_eq!(normalize_tool_calls(&user), user);
        assert_eq!(normalize_streaming_tool_calls(&user), user);
    }

    #[test]
    fn a_legacy_string_content_stays() {
        let message = object(&[("role", SettingsValue::String("assistant".into())), ("content", SettingsValue::String("x".into()))]);
        assert_eq!(normalize_tool_calls(&message), message);
    }
}
