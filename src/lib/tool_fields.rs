//! Translated from pi-web lib/tool-fields.ts.
use crate::lib::display_path::shorten_path;
use crate::lib::session_revision::json_escape;

#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolField {
    pub key: String,
    pub value: String,
    pub multiline: bool,
}

/// `JSON.stringify(value)` without indentation: the module's own writer for the
/// values the page sends and measures.
pub fn json_stringify(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(value) => value.to_string(),
        JsonValue::Number(number) => {
            if number.fract() == 0.0 && number.is_finite() && number.abs() < 1e21 {
                format!("{}", *number as i64)
            } else {
                format!("{}", number)
            }
        }
        JsonValue::Text(text) => format!("\"{}\"", json_escape(text)),
        JsonValue::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(json_stringify)
                .collect::<Vec<String>>()
                .join(",")
        ),
        JsonValue::Object(entries) => format!(
            "{{{}}}",
            entries
                .iter()
                .map(|(key, value)| format!("\"{}\":{}", json_escape(key), json_stringify(value)))
                .collect::<Vec<String>>()
                .join(",")
        ),
    }
}


impl Default for JsonValue {
    fn default() -> Self {
        JsonValue::Null
    }
}

pub const EMPTY_FIELD_VALUE: &str = "(empty)";

pub fn tool_fields_of_input(input: &JsonValue) -> Option<Vec<ToolField>> {
    let JsonValue::Object(entries) = input else { return None };
    if entries.is_empty() {
        return None;
    }
    let mut fields = Vec::new();
    for (key, value) in entries {
        let text = match value {
            JsonValue::Null => "null".to_string(),
            JsonValue::Text(s) => s.clone(),
            JsonValue::Number(n) => format_number(*n),
            JsonValue::Bool(b) => b.to_string(),
            _ => return None,
        };
        fields.push(ToolField {
            key: key.clone(),
            value: if text.is_empty() { EMPTY_FIELD_VALUE.to_string() } else { text.clone() },
            multiline: text.contains('\n'),
        });
    }
    Some(fields)
}

fn format_number(n: f64) -> String {
    // `String(value)` for a number: NaN and the infinities have their own words.
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

const PREVIEW_MAX: usize = 120;

/// pi's built-in tools whose cards show their path through `shortenPath()`.
pub const HOME_SHORTENED_TOOLS: [&str; 4] = ["read", "edit", "write", "ls"];

/// The source's `clip()`: cut at `PREVIEW_MAX` UTF-16 code units, never between a
/// surrogate pair (`text.charCodeAt(PREVIEW_MAX - 1)` in the high-surrogate range
/// cuts one unit earlier).
fn clip(text: String) -> String {
    if text.chars().map(char::len_utf16).sum::<usize>() <= PREVIEW_MAX {
        return text;
    }
    let mut taken = 0usize;
    let mut clipped = String::new();
    for ch in text.chars() {
        let width = ch.len_utf16();
        if taken + width > PREVIEW_MAX {
            break;
        }
        taken += width;
        clipped.push(ch);
    }
    clipped
}

fn primitive_text(value: &JsonValue) -> Option<String> {
    match value {
        JsonValue::Text(s) if !s.trim().is_empty() => Some(s.clone()),
        JsonValue::Number(n) => Some(format_number(*n)),
        JsonValue::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn first_rank_text(value: &JsonValue, separator: &str) -> Option<String> {
    match value {
        JsonValue::Array(items) => {
            if items.is_empty()
                || !items.iter().all(|i| matches!(i, JsonValue::Null) || !matches!(i, JsonValue::Object(_) | JsonValue::Array(_)))
            {
                return None;
            }
            let texts: Vec<String> = items.iter().filter_map(primitive_text).collect();
            if texts.is_empty() { None } else { Some(texts.join(separator)) }
        }
        _ => primitive_text(value),
    }
}

fn nested_text(value: &JsonValue) -> Option<String> {
    match value {
        JsonValue::Array(items) => {
            let texts: Vec<String> = items
                .iter()
                .filter_map(|i| primitive_text(i).or_else(|| nested_text(i)))
                .collect();
            if texts.is_empty() { None } else { Some(texts.join(", ")) }
        }
        JsonValue::Object(entries) => entries
            .iter()
            .find_map(|(_, v)| first_rank_text(v, ", ").or_else(|| nested_text(v))),
        _ => None,
    }
}

pub fn tool_input_preview(
    input: &JsonValue,
    result_patch_path: Option<&str>,
    tool_name: Option<&str>,
) -> String {
    let JsonValue::Object(entries) = input else { return String::new() };
    let get = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    if matches!(tool_name, Some("grep" | "find")) {
        if let Some(pattern) = get("pattern").and_then(|v| first_rank_text(v, ", ")) {
            return clip(pattern);
        }
    }
    for key in ["command", "path", "file_path"] {
        if let Some(text) = get(key).and_then(|v| first_rank_text(v, if key == "command" { " " } else { ", " })) {
            let shortened = key != "command"
                && tool_name.is_some_and(|name| HOME_SHORTENED_TOOLS.contains(&name));
            return clip(if shortened { shorten_path(&text) } else { text });
        }
    }
    if let Some(path) = result_patch_path {
        return clip(path.to_string());
    }
    for key in ["pattern", "query"] {
        if let Some(text) = get(key).and_then(|v| first_rank_text(v, ", ")) {
            return clip(text);
        }
    }
    for (_, value) in entries {
        if let Some(text) = first_rank_text(value, ", ") {
            return clip(text);
        }
    }
    for (_, value) in entries {
        if let Some(text) = nested_text(value) {
            return clip(text);
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fields_match_source() {
        let input = JsonValue::Object(vec![
            ("path".into(), JsonValue::Text("/home/a1/x.rs".into())),
            ("limit".into(), JsonValue::Number(50.0)),
        ]);
        assert_eq!(tool_fields_of_input(&input).unwrap().len(), 2);
        assert_eq!(tool_input_preview(&input, None, Some("read")), "~/x.rs");
        let nested = JsonValue::Object(vec![("edits".into(), JsonValue::Array(vec![]))]);
        assert!(tool_fields_of_input(&nested).is_none());
        let grep = JsonValue::Object(vec![("pattern".into(), JsonValue::Text("TODO".into()))]);
        assert_eq!(tool_input_preview(&grep, None, Some("grep")), "TODO");
    }

    #[test]
    fn numbers_and_empty_values_match_source() {
        let input = JsonValue::Object(vec![
            ("blank".into(), JsonValue::Text(String::new())),
            ("nothing".into(), JsonValue::Null),
            ("flag".into(), JsonValue::Bool(false)),
            ("ratio".into(), JsonValue::Number(0.5)),
            ("nan".into(), JsonValue::Number(f64::NAN)),
        ]);
        let fields = tool_fields_of_input(&input).unwrap();
        assert_eq!(fields[0].value, EMPTY_FIELD_VALUE);
        assert_eq!(fields[1].value, "null");
        assert_eq!(fields[2].value, "false");
        assert_eq!(fields[3].value, "0.5");
        assert_eq!(fields[4].value, "NaN");
        // A nested value takes the whole card back to the JSON view.
        let nested = JsonValue::Object(vec![("deep".into(), JsonValue::Object(vec![]))]);
        assert!(tool_fields_of_input(&nested).is_none());
        let list = JsonValue::Array(vec![JsonValue::Number(1.0)]);
        assert!(tool_fields_of_input(&list).is_none());
    }

    #[test]
    fn preview_clips_at_the_source_limit() {
        let long = "x".repeat(200);
        let input = JsonValue::Object(vec![("command".into(), JsonValue::Text(long))]);
        assert_eq!(tool_input_preview(&input, None, Some("bash")).chars().count(), PREVIEW_MAX);
        // 120 code units of an astral character are 60 chars and cut cleanly.
        let astral = "😀".repeat(100);
        let input = JsonValue::Object(vec![("command".into(), JsonValue::Text(astral))]);
        let clipped = tool_input_preview(&input, None, Some("bash"));
        assert_eq!(clipped.chars().count(), 60);
        // An argv-style command reads as one command line.
        let argv = JsonValue::Object(vec![(
            "command".into(),
            JsonValue::Array(vec![JsonValue::Text("git".into()), JsonValue::Text("status".into())]),
        )]);
        assert_eq!(tool_input_preview(&argv, None, None), "git status");
        // A list of paths is joined with commas.
        let paths = JsonValue::Object(vec![(
            "path".into(),
            JsonValue::Array(vec![JsonValue::Text("a".into()), JsonValue::Text("b".into())]),
        )]);
        assert_eq!(tool_input_preview(&paths, None, Some("read")), "a, b");
        // The result's patch path is used when no argument reads.
        let empty = JsonValue::Object(vec![]);
        assert_eq!(tool_input_preview(&empty, Some("/p/q.rs"), None), "/p/q.rs");
        assert_eq!(tool_input_preview(&JsonValue::Null, None, None), "");
        // A nested argument's text stands in for `[object Object]`.
        let nested = JsonValue::Object(vec![(
            "questions".into(),
            JsonValue::Array(vec![JsonValue::Object(vec![(
                "question".into(),
                JsonValue::Text("Pick one".into()),
            )])]),
        )]);
        assert_eq!(tool_input_preview(&nested, None, Some("ask_user_question")), "Pick one");
    }
}
