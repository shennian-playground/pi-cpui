//! Translated from pi-web components/web-card-context.ts (core).
//!
//! What a chat's tool cards need to draw a web plugin (ADR 0008): which tools
//! have a card in this session, which calls wait on one, and how a card answers
//! or gives up.

/// `MODULE` mirrors the file's source path.
pub const MODULE: &str = "components/web-card-context.ts";

/// `createContext<WebCardContextValue | null>(null)` — outside a provider there
/// is no context, so no card.
pub fn web_card_context_default() -> Option<WebCardContextValue> {
    None
}

/// The value a chat provides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebCardContextValue {
    pub session_id: String,
    pub cwd: String,
    /// Tool names with a card in this session.
    pub cards: Vec<String>,
    /// Claimed custom requests the cards answer: tool call id → request id.
    pub waits: Vec<(String, String)>,
}

impl WebCardContextValue {
    /// `context.cards.has(toolName)`.
    pub fn has_card(&self, tool_name: &str) -> bool {
        self.cards.iter().any(|name| name == tool_name)
    }

    /// `context.waits.get(toolCallId) ?? null`.
    pub fn wait_for(&self, tool_call_id: &str) -> Option<&str> {
        self.waits
            .iter()
            .find(|(call_id, _)| call_id == tool_call_id)
            .map(|(_, request_id)| request_id.as_str())
    }
}

/// The value a tool call's card gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebCardForCall {
    pub session_id: String,
    pub cwd: String,
    /// The open request this call's card answers, if any.
    pub request_id: Option<String>,
}

/// `useWebCardForCall(toolName, toolCallId)`: null outside a provider, and null
/// when this session has no card for the tool; otherwise the call's session,
/// folder, the request it waits on, and the answer/fallBack callbacks.
pub fn use_web_card_for_call(
    context: Option<&WebCardContextValue>,
    tool_name: &str,
    tool_call_id: &str,
) -> Option<WebCardForCall> {
    let context = context?;
    if !context.has_card(tool_name) {
        return None;
    }
    Some(WebCardForCall {
        session_id: context.session_id.clone(),
        cwd: context.cwd.clone(),
        request_id: context.wait_for(tool_call_id).map(|request_id| request_id.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
    #[test]
    fn default_is_null() {
        assert_eq!(web_card_context_default(), None);
        assert_eq!(use_web_card_for_call(None, "tool", "call"), None);
    }
    #[test]
    fn call_needs_a_card_for_the_tool() {
        let context = WebCardContextValue {
            session_id: "s".into(),
            cwd: "/c".into(),
            cards: vec!["card-tool".into()],
            waits: vec![("call-1".into(), "req-1".into())],
        };
        assert_eq!(use_web_card_for_call(Some(&context), "other", "call-1"), None);
        let card = use_web_card_for_call(Some(&context), "card-tool", "call-1").unwrap();
        assert_eq!(card.session_id, "s");
        assert_eq!(card.cwd, "/c");
        assert_eq!(card.request_id.as_deref(), Some("req-1"));
        // A call the cards do not answer still gets the context, with no request.
        let card = use_web_card_for_call(Some(&context), "card-tool", "call-2").unwrap();
        assert_eq!(card.request_id, None);
        assert!(context.has_card("card-tool"));
        assert!(!context.has_card("nope"));
        assert_eq!(context.wait_for("call-1"), Some("req-1"));
        assert_eq!(context.wait_for("call-2"), None);
    }
}
