//! Translated from pi-web lib/tool-result-display.ts.
use crate::lib::tool_fields::JsonValue;

const TRUNCATING_TOOLS: [&str; 6] = ["bash", "powershell", "read", "grep", "find", "ls"];

/// `firstText(content)`: the first text block's text.
fn first_text(content: &JsonValue) -> Option<String> {
    let JsonValue::Array(blocks) = content else { return None };
    let block = blocks.iter().find(|block| {
        matches!(block, JsonValue::Object(entries)
            if entries.iter().any(|(key, value)| key == "type" && matches!(value, JsonValue::Text(text) if text == "text")))
    })?;
    match block {
        JsonValue::Object(entries) => match entries.iter().find(|(key, _)| key == "text") {
            Some((_, JsonValue::Text(text))) => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

pub fn without_repeated_details(tool_name: &str, content: &JsonValue, details: JsonValue) -> JsonValue {
    let JsonValue::Object(entries) = &details else { return details };
    if tool_name == "edit" {
        let has_patch = entries.iter().any(|(k, v)| k == "patch" && matches!(v, JsonValue::Text(t) if !t.is_empty()));
        let has_diff = entries.iter().any(|(k, _)| k == "diff");
        if !has_patch || !has_diff {
            return details;
        }
        return JsonValue::Object(entries.iter().filter(|(k, _)| k != "diff").cloned().collect());
    }
    if !TRUNCATING_TOOLS.contains(&tool_name) {
        return details;
    }
    let Some((_, JsonValue::Object(truncation))) = entries.iter().find(|(k, _)| k == "truncation") else {
        return details;
    };
    let kept = truncation.iter().find(|(k, _)| k == "content").and_then(|(_, v)| {
        if let JsonValue::Text(t) = v { Some(t.clone()) } else { None }
    });
    let Some(kept) = kept.filter(|t| !t.is_empty()) else { return details };
    if !first_text(content).is_some_and(|text| text.starts_with(&kept)) {
        return details;
    }
    let new_truncation: Vec<(String, JsonValue)> =
        truncation.iter().filter(|(k, _)| k != "content").cloned().collect();
    JsonValue::Object(
        entries
            .iter()
            .map(|(k, v)| {
                if k == "truncation" {
                    (k.clone(), JsonValue::Object(new_truncation.clone()))
                } else {
                    (k.clone(), v.clone())
                }
            })
            .collect(),
    )
}

/// `withoutRepeatedToolDetails(message)`: `withoutRepeatedDetails()` for a stored
/// or finished tool result message; any other message as it is.
pub fn without_repeated_tool_details(message: &JsonValue) -> JsonValue {
    let JsonValue::Object(entries) = message else { return message.clone() };
    let field = |key: &str| entries.iter().find(|(name, _)| name == key).map(|(_, value)| value);
    let is_tool_result = matches!(field("role"), Some(JsonValue::Text(role)) if role == "toolResult");
    if !is_tool_result {
        return message.clone();
    }
    let Some(JsonValue::Text(tool_name)) = field("toolName") else { return message.clone() };
    let content = field("content").cloned().unwrap_or(JsonValue::Null);
    let Some(details) = field("details").cloned() else { return message.clone() };
    let stripped = without_repeated_details(tool_name, &content, details.clone());
    if stripped == details {
        return message.clone();
    }
    JsonValue::Object(
        entries
            .iter()
            .map(|(key, value)| {
                if key == "details" {
                    (key.clone(), stripped.clone())
                } else {
                    (key.clone(), value.clone())
                }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn details_match_source() {
        let details = JsonValue::Object(vec![
            ("patch".into(), JsonValue::Text("p".into())),
            ("diff".into(), JsonValue::Text("d".into())),
        ]);
        let out = without_repeated_details("edit", &JsonValue::Null, details);
        let JsonValue::Object(entries) = out else { panic!() };
        assert_eq!(entries.len(), 1);
    }

    fn text_block(text: &str) -> JsonValue {
        JsonValue::Array(vec![JsonValue::Object(vec![
            ("type".to_string(), JsonValue::Text("text".to_string())),
            ("text".to_string(), JsonValue::Text(text.to_string())),
        ])])
    }

    #[test]
    fn a_truncation_already_in_the_text_is_dropped() {
        let details = JsonValue::Object(vec![
            ("truncation".to_string(), JsonValue::Object(vec![
                ("content".to_string(), JsonValue::Text("kept text".to_string())),
                ("truncated".to_string(), JsonValue::Bool(true)),
            ])),
        ]);
        let content = text_block("kept text\n[truncated]");
        let out = without_repeated_details("bash", &content, details);
        let JsonValue::Object(entries) = out else { panic!() };
        let Some((_, JsonValue::Object(truncation))) = entries.iter().find(|(key, _)| key == "truncation") else {
            panic!()
        };
        assert_eq!(truncation.len(), 1);
        assert_eq!(truncation[0].0, "truncated");
    }

    #[test]
    fn details_that_say_something_else_are_kept() {
        let details = JsonValue::Object(vec![(
            "truncation".to_string(),
            JsonValue::Object(vec![("content".to_string(), JsonValue::Text("kept".to_string()))]),
        )]);
        // The text does not start with the kept part.
        assert_eq!(
            without_repeated_details("bash", &text_block("other"), details.clone()),
            details
        );
        // A tool that does not truncate keeps its details whole.
        assert_eq!(without_repeated_details("todo", &text_block("kept"), details.clone()), details);
        // An edit without a diff keeps its details.
        let patch_only = JsonValue::Object(vec![("patch".to_string(), JsonValue::Text("p".to_string()))]);
        assert_eq!(without_repeated_details("edit", &JsonValue::Null, patch_only.clone()), patch_only);
        // An empty patch is no change to show.
        let empty_patch = JsonValue::Object(vec![
            ("patch".to_string(), JsonValue::Text(String::new())),
            ("diff".to_string(), JsonValue::Text("d".to_string())),
        ]);
        assert_eq!(without_repeated_details("edit", &JsonValue::Null, empty_patch.clone()), empty_patch);
    }

    #[test]
    fn a_tool_result_message_is_rewritten_in_place() {
        let message = JsonValue::Object(vec![
            ("role".to_string(), JsonValue::Text("toolResult".to_string())),
            ("toolName".to_string(), JsonValue::Text("edit".to_string())),
            ("content".to_string(), text_block("done")),
            ("details".to_string(), JsonValue::Object(vec![
                ("patch".to_string(), JsonValue::Text("p".to_string())),
                ("diff".to_string(), JsonValue::Text("d".to_string())),
            ])),
        ]);
        let out = without_repeated_tool_details(&message);
        let JsonValue::Object(entries) = out else { panic!() };
        let Some((_, JsonValue::Object(details))) = entries.iter().find(|(key, _)| key == "details") else {
            panic!()
        };
        assert_eq!(details.len(), 1);
        // Any other message is handed back as it is.
        let user = JsonValue::Object(vec![("role".to_string(), JsonValue::Text("user".to_string()))]);
        assert_eq!(without_repeated_tool_details(&user), user);
        // A result whose details do not change is the same message.
        let plain = JsonValue::Object(vec![
            ("role".to_string(), JsonValue::Text("toolResult".to_string())),
            ("toolName".to_string(), JsonValue::Text("todo".to_string())),
            ("details".to_string(), JsonValue::Object(vec![])),
        ]);
        assert_eq!(without_repeated_tool_details(&plain), plain);
    }
}
