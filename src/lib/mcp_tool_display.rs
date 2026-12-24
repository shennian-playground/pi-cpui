//! Translated from pi-web `lib/mcp-tool-display.ts`: display names for MCP tools.
//!
//! pi registers them as `mcp__<server>__<tool>`, sanitized to `[A-Za-z0-9_-]` and given a hash
//! suffix past 64 characters or when another tool already has the name, so the registered name
//! cannot be split back into the server's names: `docs.v2` / `search.pages` and `docs_v2` /
//! `search_pages` sanitize alike, and either part may hold `__`. pi's TUI labels them
//! `server/tool` from the tool definition; the browser has those names only in a result's
//! details (`{ server, tool }`). Without a result a call keeps its registered name, which is
//! also the name codemode scripts call it by.
//!
//! TODO(untranslated): `JSON.parse`/`JSON.stringify` in `prettyMcpResultText()` — the crate has
//! no JSON parser or serializer, so they come in as `parse` and `stringify`.

use crate::lib::mcp_config_values::ConfigValue;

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
    trimmed.chars().count() <= PRETTY_JSON_MAX_CHARS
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
pub fn pretty_mcp_result_text(
    text: &str,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
    stringify: &dyn Fn(&ConfigValue) -> Option<String>,
) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() > PRETTY_JSON_MAX_CHARS {
        return text.to_string();
    }
    match trimmed.chars().next() {
        Some('[') | Some('{') => {}
        _ => return text.to_string(),
    }
    let Ok(parsed) = parse(trimmed) else {
        return text.to_string();
    };
    if !has_exact_numbers(&parsed) {
        return text.to_string();
    }
    stringify(&parsed).unwrap_or_else(|| text.to_string())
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
        let parse = |text: &str| -> Result<ConfigValue, String> {
            Ok(match text {
                "{\"a\":1}" => ConfigValue::object(vec![("a", ConfigValue::Number(1.0))]),
                "[1,2]" => {
                    ConfigValue::Array(vec![ConfigValue::Number(1.0), ConfigValue::Number(2.0)])
                }
                "{\"a\":9007199254740993}" => {
                    ConfigValue::object(vec![("a", ConfigValue::Number(9_007_199_254_740_993.0))])
                }
                _ => return Err("Unexpected token".to_string()),
            })
        };
        let stringify = |value: &ConfigValue| {
            Some(match value {
                ConfigValue::Object(entries) if entries.len() == 1 => {
                    "{\n  \"a\": 1\n}".to_string()
                }
                ConfigValue::Array(_) => "[\n  1,\n  2\n]".to_string(),
                _ => "?".to_string(),
            })
        };
        assert_eq!(
            pretty_mcp_result_text("  {\"a\":1}  ", &parse, &stringify),
            "{\n  \"a\": 1\n}"
        );
        assert_eq!(
            pretty_mcp_result_text("[1,2]", &parse, &stringify),
            "[\n  1,\n  2\n]"
        );
        assert_eq!(
            pretty_mcp_result_text("result: {\"a\":1}", &parse, &stringify),
            "result: {\"a\":1}",
            "JSON inside other text is shown as sent"
        );
        assert_eq!(pretty_mcp_result_text("plain", &parse, &stringify), "plain");
        assert_eq!(
            pretty_mcp_result_text("{\"a\":9007199254740993}", &parse, &stringify),
            "{\"a\":9007199254740993}",
            "a number JSON cannot keep exactly is shown as sent"
        );
        let long = format!("[{}]", "x".repeat(PRETTY_JSON_MAX_CHARS));
        assert_eq!(pretty_mcp_result_text(&long, &parse, &stringify), long);
    }
}
