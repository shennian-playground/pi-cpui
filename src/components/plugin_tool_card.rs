//! Translated from pi-web components/PluginToolCard.tsx: the module request a
//! card makes (`loadWebCardModule({ session, cwd, tool: tool.name })`) and the
//! `WebCardFrame` it hands that to.
//!
//! TODO(untranslated): the `useCallback`/`WebCardFrame` React body — the frame
//! is a sandboxed `srcDoc` iframe driven by `postMessage` (`components/
//! WebCardFrame.tsx`, another line's file); the request's parameters are below.
//!
//! A tool call's web card body (ADR 0008). A card that fails falls back to the
//! default tool card, and a request it was to answer goes back to the
//! extension's own panel.

pub const MODULE: &str = "components/PluginToolCard.tsx";
pub const PLUGIN_TOOL_CARD_COMPONENT: &str = "PluginToolCard";

/// pi-web `lib/web-card-shell.ts` `WebCardTool`.
#[derive(Clone, Debug, PartialEq)]
pub struct WebCardTool {
    pub tool_call_id: String,
    pub name: String,
    /// The call's arguments, as the card's snapshot carries them.
    pub args: String,
    /// "running" | "done" | "error"
    pub status: &'static str,
    pub result_content: Option<String>,
    pub result_details: Option<String>,
}

/// The query `loadWebCardModule` is called with, in the source's key order:
/// `session`, `cwd`, `tool`.
pub fn web_card_module_params(
    session_id: &str,
    cwd: &str,
    tool: &WebCardTool,
) -> Vec<(String, String)> {
    vec![
        ("session".to_string(), session_id.to_string()),
        ("cwd".to_string(), cwd.to_string()),
        ("tool".to_string(), tool.name.clone()),
    ]
}

/// `new URLSearchParams(params).toString()`: percent-encoded `k=v` pairs joined
/// by `&`, spaces as `+`.
pub fn web_card_module_query(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{}={}", form_encode(key), form_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// `URLSearchParams`' encoding: everything but `A-Z a-z 0-9 * - . _` is
/// escaped, and a space is `+`.
fn form_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b' ' => out.push('+'),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The whole request: `GET /api/web-plugins?{query}`, with `cache: "no-store"`.
pub fn web_card_module_url(session_id: &str, cwd: &str, tool: &WebCardTool) -> String {
    format!(
        "/api/web-plugins?{}",
        web_card_module_query(&web_card_module_params(session_id, cwd, tool))
    )
}

/// The frame's accessible name: the tool's own name.
pub fn plugin_tool_card_title(tool: &WebCardTool) -> &str {
    &tool.name
}

/// A module that answers `!ok` reports `Card module: HTTP {status}`.
pub fn web_card_module_error(status: u16) -> String {
    format!("Card module: HTTP {status}")
}

/// The frame's inputs, as `PluginToolCard` passes them: the title, the module
/// request, the tool, the request it answers and the three callbacks.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginToolCardFrame {
    pub title: String,
    pub url: String,
    pub tool: WebCardTool,
    /// The open request this card answers, or None.
    pub request_id: Option<String>,
    /// `onAnswer`, `onFallBack` and `onFailed` are set by the caller: a card
    /// with no `onAnswer` cannot answer and no `onFallBack` cannot fall back.
    pub can_answer: bool,
    pub can_fall_back: bool,
}

pub fn plugin_tool_card_frame(
    session_id: &str,
    cwd: &str,
    tool: &WebCardTool,
    request_id: Option<&str>,
) -> PluginToolCardFrame {
    PluginToolCardFrame {
        title: plugin_tool_card_title(tool).to_string(),
        url: web_card_module_url(session_id, cwd, tool),
        tool: tool.clone(),
        request_id: request_id.map(|id| id.to_string()),
        // Both callbacks are required props of the component.
        can_answer: true,
        can_fall_back: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str) -> WebCardTool {
        WebCardTool {
            tool_call_id: "call-1".into(),
            name: name.into(),
            args: "{}".into(),
            status: "running",
            result_content: None,
            result_details: None,
        }
    }

    #[test]
    fn module_matches_source() {
        assert_eq!(PLUGIN_TOOL_CARD_COMPONENT, "PluginToolCard");
        assert!(MODULE.contains('/'));
    }

    #[test]
    fn the_params_carry_session_cwd_and_tool() {
        let params = web_card_module_params("s-1", "/work", &tool("bash"));
        assert_eq!(
            params,
            vec![
                ("session".to_string(), "s-1".to_string()),
                ("cwd".to_string(), "/work".to_string()),
                ("tool".to_string(), "bash".to_string()),
            ]
        );
    }

    #[test]
    fn the_query_is_form_encoded() {
        assert_eq!(
            web_card_module_query(&[("cwd".into(), "/work/a b".into())]),
            "cwd=%2Fwork%2Fa+b"
        );
        assert_eq!(
            web_card_module_query(&[("a".into(), "x*y-z._".into())]),
            "a=x*y-z._"
        );
    }

    #[test]
    fn the_url_is_the_web_plugins_route() {
        assert_eq!(
            web_card_module_url("s-1", "/work", &tool("bash")),
            "/api/web-plugins?session=s-1&cwd=%2Fwork&tool=bash"
        );
    }

    #[test]
    fn the_title_is_the_tool_name() {
        assert_eq!(plugin_tool_card_title(&tool("bash")), "bash");
        assert_eq!(plugin_tool_card_title(&tool("codemode")), "codemode");
    }

    #[test]
    fn a_refused_module_names_its_status() {
        assert_eq!(web_card_module_error(404), "Card module: HTTP 404");
        assert_eq!(web_card_module_error(500), "Card module: HTTP 500");
    }

    #[test]
    fn the_frame_carries_the_request_it_answers() {
        let frame = plugin_tool_card_frame("s-1", "/work", &tool("bash"), Some("req-1"));
        assert_eq!(frame.title, "bash");
        assert_eq!(frame.request_id.as_deref(), Some("req-1"));
        assert!(frame.can_answer);
        assert!(frame.can_fall_back);
        assert_eq!(frame.tool.name, "bash");
        let frame = plugin_tool_card_frame("s-1", "/work", &tool("bash"), None);
        assert_eq!(frame.request_id, None);
    }
}
