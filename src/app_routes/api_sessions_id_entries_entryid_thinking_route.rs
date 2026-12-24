//! Translated from pi-web
//! app/api/sessions/[id]
//! /entries/[entryId]
//! /thinking/route.ts
//! (route core).
//!
//! GET one assistant
//! message's thinking
//! block.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str =
    "app/api/sessions/[id]/entries/[entryId]/thinking/route.ts";

/// The 400 body.
pub const THINKING_BLOCK_INDEX: &str = "Valid blockIndex is required";

/// The 404 bodies, in
/// source order.
pub const THINKING_NOT_FOUND_SESSION: &str = "Session not found";
pub const THINKING_NOT_FOUND_ASSISTANT: &str = "Assistant message not found";
pub const THINKING_NOT_FOUND_BLOCK: &str = "Thinking block not found";

/// The answer key.
pub const THINKING_KEY: &str = "thinking";

/// The query parameter
/// the route reads.
pub const THINKING_QUERY_PARAM: &str = "blockIndex";

/// `const blockIndexParam =
/// searchParams.get("blockIndex");
/// const blockIndex =
/// blockIndexParam === null
/// ? Number.NaN :
/// Number(blockIndexParam)`.
pub fn thinking_block_index(raw: Option<&str>) -> f64 {
    match raw {
        None => f64::NAN,
        Some(value) => value.parse::<f64>().unwrap_or(f64::NAN),
    }
}

/// `!Number.isSafeInteger(blockIndex)
/// || blockIndex < 0`.
pub fn thinking_block_index_valid(raw: f64) -> bool {
    raw.is_finite() && raw >= 0.0 && raw.fract() == 0.0
}

/// `entry.type !==
/// "message" ||
/// entry.message.role
/// !== "assistant"`.
pub fn thinking_entry_is_assistant(entry_type: &str, role: &str) -> bool {
    entry_type == "message" && role == "assistant"
}

/// `block.type !==
/// "thinking"`.
pub fn thinking_block_is_thinking(block_type: Option<&str>) -> bool {
    block_type == Some("thinking")
}

/// The GET flow, in
/// source order: BadIndex,
/// NotFound, NotAssistant,
/// NotThinking, Answered,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThinkingDecision {
    BadIndex,
    NotFound,
    NotAssistant,
    NotThinking,
    Answered,
    Failed,
}

pub fn thinking_decision(
    index_valid: bool,
    read_found: bool,
    is_assistant: bool,
    is_thinking: bool,
    ok: bool,
) -> ThinkingDecision {
    if !index_valid {
        return ThinkingDecision::BadIndex;
    }
    if !read_found {
        return ThinkingDecision::NotFound;
    }
    if !is_assistant {
        return ThinkingDecision::NotAssistant;
    }
    if !is_thinking {
        return ThinkingDecision::NotThinking;
    }
    if ok {
        ThinkingDecision::Answered
    } else {
        ThinkingDecision::Failed
    }
}

// TODO(untranslated): readSessionEntryById
// (lib/session-entry-read.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn block_index_rules() {
        assert!(thinking_block_index_valid(thinking_block_index(Some("0"))));
        assert!(thinking_block_index_valid(thinking_block_index(Some("7"))));
        assert!(!thinking_block_index_valid(thinking_block_index(None)));
        assert!(!thinking_block_index_valid(thinking_block_index(Some("abc"))));
        assert!(!thinking_block_index_valid(thinking_block_index(Some("-1"))));
        assert!(!thinking_block_index_valid(thinking_block_index(Some("1.5"))));
        assert!(thinking_block_index(Some("0")).is_nan() == false);
    }
    #[test]
    fn shape_checks() {
        assert!(thinking_entry_is_assistant("message", "assistant"));
        assert!(!thinking_entry_is_assistant("message", "user"));
        assert!(!thinking_entry_is_assistant("tool", "assistant"));
        assert!(thinking_block_is_thinking(Some("thinking")));
        assert!(!thinking_block_is_thinking(Some("text")));
        assert!(!thinking_block_is_thinking(None));
    }
    #[test]
    fn decision_order() {
        assert_eq!(thinking_decision(false, true, true, true, true), ThinkingDecision::BadIndex);
        assert_eq!(thinking_decision(true, false, true, true, true), ThinkingDecision::NotFound);
        assert_eq!(thinking_decision(true, true, false, true, true), ThinkingDecision::NotAssistant);
        assert_eq!(thinking_decision(true, true, true, false, true), ThinkingDecision::NotThinking);
        assert_eq!(thinking_decision(true, true, true, true, true), ThinkingDecision::Answered);
        assert_eq!(thinking_decision(true, true, true, true, false), ThinkingDecision::Failed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(THINKING_BLOCK_INDEX, "Valid blockIndex is required");
        assert_eq!(THINKING_NOT_FOUND_SESSION, "Session not found");
        assert_eq!(THINKING_NOT_FOUND_ASSISTANT, "Assistant message not found");
        assert_eq!(THINKING_NOT_FOUND_BLOCK, "Thinking block not found");
        assert_eq!(THINKING_KEY, "thinking");
        assert_eq!(THINKING_QUERY_PARAM, "blockIndex");
    }
}
