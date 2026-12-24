//! Translated from pi-web `lib/mcp-tool-display.ts`: display names for MCP tools.
//!
//! pi registers them as `mcp__<server>__<tool>`, sanitized to `[A-Za-z0-9_-]` and given a hash
//! suffix past 64 characters or when another tool already has the name, so the registered name
//! cannot be split back into the server's names: `docs.v2` / `search.pages` and `docs_v2` /
//! `search_pages` sanitize alike, and either part may hold `__`. pi's TUI labels them
//! `server/tool` from the tool definition; the browser has those names only in a result's
//! details (`{ server, tool }`). Without a result a call keeps its registered name, which is
//! also the name codemode scripts call it by.

use crate::lib::codemode_settings::SettingsValue;
use crate::lib::global_settings_file::parse_json_value;
use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::model_sampling_params::json_stringify_pretty;

pub const MODULE: &str = "lib/mcp-tool-display.ts";

/// Larger results are shown as the server sent them.
pub const PRETTY_JSON_MAX_CHARS: usize = 200_000;
pub const MCP_TOOL_PREFIX: &str = "mcp__";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpToolLabel {
    pub server: String,
    pub tool: String,
}

/// Whether `text` looks like one JSON document worth indenting.
pub fn pretty_json_candidate(text: &str) -> bool {
    let trimmed = text.trim();
    // `trimmed.length`: JavaScript counts UTF-16 code units.
    trimmed.encode_utf16().count() <= PRETTY_JSON_MAX_CHARS
        && (trimmed.starts_with('[') || trimmed.starts_with('{'))
}

/// The server and tool an MCP call's result names, or `None` when there is none to go by.
pub fn mcp_tool_label(tool_name: &str, details: Option<&ConfigValue>) -> Option<McpToolLabel> {
    if !tool_name.starts_with(MCP_TOOL_PREFIX) {
        return None;
    }
    let details = details.filter(|details| details.as_object().is_some())?;
    let server = details.get("server").and_then(|server| server.as_str())?;
    let tool = details.get("tool").and_then(|tool| tool.as_str())?;
    if server.is_empty() || tool.is_empty() {
        return None;
    }
    Some(McpToolLabel {
        server: server.to_string(),
        tool: tool.to_string(),
    })
}

/// MCP servers often answer with one JSON document as text, compacted. Show it indented;
/// anything else, including JSON surrounded by other text, as sent. A document holding a number
/// JSON cannot keep exactly (an integer past 2^53, or an infinity) is shown as sent too, since
/// rewriting it would change it.
///
/// `JSON.parse()` is `global_settings_file::parse_json_value()` (a strict JSON parser), read back
/// as a `ConfigValue`, and `JSON.stringify(parsed, null, 2)` is
/// `model_sampling_params::json_stringify_pretty()`.
pub fn pretty_mcp_result_text(text: &str) -> String {
    let trimmed = text.trim();
    // `trimmed.length > PRETTY_JSON_MAX_CHARS`: UTF-16 code units, as `String.length` counts.
    if trimmed.encode_utf16().count() > PRETTY_JSON_MAX_CHARS {
        return text.to_string();
    }
    match trimmed.chars().next() {
        Some('[') | Some('{') => {}
        _ => return text.to_string(),
    }
    let Ok(parsed) = parse_json_value(trimmed).map(|value| config_value_of(&value)) else {
        return text.to_string();
    };
    if !has_exact_numbers(&parsed) {
        return text.to_string();
    }
    json_stringify_pretty(&parsed)
}

/// A parsed `SettingsValue` as the `ConfigValue` shape the display helpers hold.
fn config_value_of(value: &SettingsValue) -> ConfigValue {
    match value {
        SettingsValue::Undefined => ConfigValue::Undefined,
        SettingsValue::Null => ConfigValue::Null,
        SettingsValue::Bool(flag) => ConfigValue::Bool(*flag),
        SettingsValue::Number(number) => ConfigValue::Number(*number),
        SettingsValue::String(text) => ConfigValue::String(text.clone()),
        SettingsValue::Array(items) => {
            ConfigValue::Array(items.iter().map(config_value_of).collect())
        }
        SettingsValue::Object(entries) => ConfigValue::Object(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), config_value_of(value)))
                .collect(),
        ),
    }
}

/// `Number.isFinite()` and, for an integer, `Number.isSafeInteger()` over every number of a
/// document.
fn has_exact_numbers(value: &ConfigValue) -> bool {
    match value {
        ConfigValue::Number(number) => {
            number.is_finite() && (number.fract() != 0.0 || number.abs() <= 9_007_199_254_740_991.0)
        }
        ConfigValue::Array(items) => items.iter().all(has_exact_numbers),
        ConfigValue::Object(entries) => entries.iter().all(|(_, value)| has_exact_numbers(value)),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn a_label_needs_the_prefix_and_both_names() {
        let details = ConfigValue::object(vec![
            ("server", text("docs.v2")),
            ("tool", text("search.pages")),
        ]);
        assert_eq!(
            mcp_tool_label("mcp__abc__def", Some(&details)),
            Some(McpToolLabel {
                server: "docs.v2".to_string(),
                tool: "search.pages".to_string()
            })
        );
        assert_eq!(
            mcp_tool_label("bash", Some(&details)),
            None,
            "not an MCP tool"
        );
        assert_eq!(mcp_tool_label("mcp__abc", None), None);
        let empty_server = ConfigValue::object(vec![("server", text("")), ("tool", text("t"))]);
        assert_eq!(mcp_tool_label("mcp__abc", Some(&empty_server)), None);
        let no_tool = ConfigValue::object(vec![("server", text("s"))]);
        assert_eq!(mcp_tool_label("mcp__abc", Some(&no_tool)), None);
        assert_eq!(
            mcp_tool_label("mcp__abc", Some(&ConfigValue::Array(vec![]))),
            None
        );
    }

    #[test]
    fn only_a_whole_json_document_is_pretty_printed() {
        assert_eq!(pretty_mcp_result_text("  {\"a\":1}  "), "{\n  \"a\": 1\n}");
        assert_eq!(pretty_mcp_result_text("[1,2]"), "[\n  1,\n  2\n]");
        assert_eq!(
            pretty_mcp_result_text("result: {\"a\":1}"),
            "result: {\"a\":1}",
            "JSON inside other text is shown as sent"
        );
        assert_eq!(pretty_mcp_result_text("plain"), "plain");
        assert_eq!(
            pretty_mcp_result_text("{\"a\":9007199254740993}"),
            "{\"a\":9007199254740993}",
            "a number JSON cannot keep exactly is shown as sent"
        );
        let long = format!("[{}]", "x".repeat(PRETTY_JSON_MAX_CHARS));
        assert_eq!(pretty_mcp_result_text(&long), long);
    }
}

#[cfg(test)]
mod mcp_tool_display_depth_tests {
    //! `prettyMcpResultText()` with the crate's strict JSON parser and two-space writer: what
    //! `JSON.parse` plus `JSON.stringify(parsed, null, 2)` answer for each answer a server sends.
    use super::*;

    #[test]
    fn nested_documents_are_indented_as_json_stringify_writes_them() {
        assert_eq!(
            pretty_mcp_result_text("{\"server\":{\"tools\":[\"a\",\"b\"]},\"ok\":true}"),
            "{\n  \"server\": {\n    \"tools\": [\n      \"a\",\n      \"b\"\n    ]\n  },\n  \"ok\": true\n}"
        );
        // An empty container keeps one line, as `JSON.stringify` writes it.
        assert_eq!(pretty_mcp_result_text("{}"), "{}");
        assert_eq!(pretty_mcp_result_text("[]"), "[]");
        // A string, a number and `null` are documents too; they are not worth indenting and
        // start with neither `[` nor `{`.
        assert_eq!(pretty_mcp_result_text("\"text\""), "\"text\"");
        assert_eq!(pretty_mcp_result_text("null"), "null");
    }

    #[test]
    fn a_number_json_cannot_keep_exactly_is_shown_as_sent() {
        // `Number.isInteger(value) && !Number.isSafeInteger(value)`.
        assert_eq!(
            pretty_mcp_result_text("{\"n\":9007199254740993}"),
            "{\"n\":9007199254740993}"
        );
        assert_eq!(
            pretty_mcp_result_text("{\"n\":9007199254740991}"),
            "{\n  \"n\": 9007199254740991\n}"
        );
        // A float past 2^53 is no integer, and keeps its value: it is indented.
        assert_eq!(
            pretty_mcp_result_text("{\"n\":1e308}"),
            "{\n  \"n\": 1e+308\n}"
        );
    }

    #[test]
    fn an_unparsable_document_is_shown_as_sent() {
        assert_eq!(pretty_mcp_result_text("{not json}"), "{not json}");
        assert_eq!(pretty_mcp_result_text("[1,2"), "[1,2");
        assert_eq!(
            pretty_mcp_result_text("{\"a\":1} trailing"),
            "{\"a\":1} trailing"
        );
    }

    #[test]
    fn the_size_limit_counts_utf16_code_units() {
        // `String.length` is UTF-16 code units: an astral character counts twice.
        let limit = PRETTY_JSON_MAX_CHARS;
        let exact = format!("[{}]", "\u{1F600}".repeat((limit - 2) / 2));
        assert_eq!(exact.encode_utf16().count(), limit);
        assert!(
            pretty_mcp_result_text(&exact).contains("\n  \""),
            "parsed and indented at the limit"
        );
        let over = format!("[{}]", "\u{1F600}".repeat((limit - 2) / 2 + 1));
        assert!(over.encode_utf16().count() > limit);
        assert_eq!(pretty_mcp_result_text(&over), over, "shown as sent");
    }
}
