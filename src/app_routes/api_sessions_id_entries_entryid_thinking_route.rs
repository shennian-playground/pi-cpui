//! Translated from pi-web app/api/sessions/[id]/entries/[entryId]/thinking/route.ts.
//!
//! GET /api/sessions/[id]/entries/[entryId]/thinking?blockIndex=N returns one
//! thinking block's text from an assistant message.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str =
    "app/api/sessions/[id]/entries/[entryId]/thinking/route.ts";

/// The refusals and their statuses, in source order.
pub const THINKING_BLOCK_INDEX_ERROR: &str = "Valid blockIndex is required";
pub const THINKING_BLOCK_INDEX_STATUS: u16 = 400;
pub const THINKING_SESSION_NOT_FOUND: &str = "Session not found";
pub const THINKING_SESSION_NOT_FOUND_STATUS: u16 = 404;
pub const THINKING_ASSISTANT_NOT_FOUND: &str = "Assistant message not found";
pub const THINKING_ASSISTANT_NOT_FOUND_STATUS: u16 = 404;
pub const THINKING_BLOCK_NOT_FOUND: &str = "Thinking block not found";
pub const THINKING_BLOCK_NOT_FOUND_STATUS: u16 = 404;
pub const THINKING_ERROR_STATUS: u16 = 500;

/// The answer's key.
pub const THINKING_KEY: &str = "thinking";

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn js_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(0.0);
    }
    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        return i64::from_str_radix(hex, 16).ok().map(|value| value as f64);
    }
    trimmed.parse::<f64>().ok()
}

/// `Number(blockIndexParam)` then `Number.isSafeInteger(blockIndex) &&
/// blockIndex >= 0`. `Number("")` is 0, so an empty value names block 0.
pub fn thinking_block_index(param: Option<&str>) -> Option<usize> {
    let value = param.and_then(js_number)?;
    if value.is_finite()
        && value.fract() == 0.0
        && value >= 0.0
        && value <= MAX_SAFE_INTEGER
    {
        Some(value as usize)
    } else {
        None
    }
}

/// `entry.message.role === "assistant"`.
pub fn is_assistant_message(entry_type: &str, role: &str) -> bool {
    entry_type == "message" && role == "assistant"
}

/// `!block || block.type !== "thinking"` → the thinking refusal.
pub fn thinking_block_present(block_type: Option<&str>) -> bool {
    block_type == Some("thinking")
}

/// The GET flow, in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThinkingRouteDecision {
    InvalidBlockIndex,
    SessionNotFound,
    AssistantNotFound,
    ThinkingNotFound,
    Ok(String),
}

pub fn thinking_route_decision(
    block_index_valid: bool,
    session_found: bool,
    assistant_message: bool,
    thinking_block: bool,
    thinking: Option<&str>,
) -> ThinkingRouteDecision {
    if !block_index_valid {
        return ThinkingRouteDecision::InvalidBlockIndex;
    }
    if !session_found {
        return ThinkingRouteDecision::SessionNotFound;
    }
    if !assistant_message {
        return ThinkingRouteDecision::AssistantNotFound;
    }
    if !thinking_block {
        return ThinkingRouteDecision::ThinkingNotFound;
    }
    ThinkingRouteDecision::Ok(thinking.unwrap_or_default().to_string())
}

/// The refusal's `(status, message)`.
pub fn thinking_refusal(decision: &ThinkingRouteDecision) -> Option<(u16, &'static str)> {
    match decision {
        ThinkingRouteDecision::InvalidBlockIndex => {
            Some((THINKING_BLOCK_INDEX_STATUS, THINKING_BLOCK_INDEX_ERROR))
        }
        ThinkingRouteDecision::SessionNotFound => {
            Some((THINKING_SESSION_NOT_FOUND_STATUS, THINKING_SESSION_NOT_FOUND))
        }
        ThinkingRouteDecision::AssistantNotFound => Some((
            THINKING_ASSISTANT_NOT_FOUND_STATUS,
            THINKING_ASSISTANT_NOT_FOUND,
        )),
        ThinkingRouteDecision::ThinkingNotFound => {
            Some((THINKING_BLOCK_NOT_FOUND_STATUS, THINKING_BLOCK_NOT_FOUND))
        }
        ThinkingRouteDecision::Ok(_) => None,
    }
}

/// The answer body: `{ thinking: block.thinking }`.
pub fn thinking_body(thinking: &str) -> Vec<(String, String)> {
    vec![(THINKING_KEY.to_string(), thinking.to_string())]
}

// TODO(untranslated): readSessionEntryById (lib/session-entry-read.ts), URL
// parsing, and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn block_index_validation_matches_source() {
        assert_eq!(thinking_block_index(Some("0")), Some(0));
        assert_eq!(thinking_block_index(Some("2")), Some(2));
        assert_eq!(thinking_block_index(Some("")), Some(0));
        assert_eq!(thinking_block_index(Some(" 3 ")), Some(3));
        assert_eq!(thinking_block_index(Some("0x10")), Some(16));
        assert_eq!(thinking_block_index(Some("-1")), None);
        assert_eq!(thinking_block_index(Some("1.5")), None);
        assert_eq!(thinking_block_index(Some("9007199254740992")), None);
        assert_eq!(thinking_block_index(Some("NaN")), None);
        assert_eq!(thinking_block_index(None), None);
    }

    #[test]
    fn decisions_match_source() {
        assert!(is_assistant_message("message", "assistant"));
        assert!(!is_assistant_message("message", "user"));
        assert!(!is_assistant_message("session_info", "assistant"));
        assert!(thinking_block_present(Some("thinking")));
        assert!(!thinking_block_present(Some("text")));
        assert!(!thinking_block_present(None));
        assert_eq!(
            thinking_route_decision(false, false, false, false, None),
            ThinkingRouteDecision::InvalidBlockIndex
        );
        assert_eq!(
            thinking_route_decision(true, false, true, true, Some("t")),
            ThinkingRouteDecision::SessionNotFound
        );
        assert_eq!(
            thinking_route_decision(true, true, false, true, Some("t")),
            ThinkingRouteDecision::AssistantNotFound
        );
        assert_eq!(
            thinking_route_decision(true, true, true, false, None),
            ThinkingRouteDecision::ThinkingNotFound
        );
        assert_eq!(
            thinking_route_decision(true, true, true, true, Some("t")),
            ThinkingRouteDecision::Ok("t".into())
        );
        assert_eq!(
            thinking_refusal(&ThinkingRouteDecision::Ok("t".into())),
            None
        );
        assert_eq!(
            thinking_refusal(&ThinkingRouteDecision::InvalidBlockIndex),
            Some((400, "Valid blockIndex is required"))
        );
        assert_eq!(
            thinking_refusal(&ThinkingRouteDecision::ThinkingNotFound),
            Some((404, "Thinking block not found"))
        );
    }

    #[test]
    fn constants_and_body_match_source() {
        assert_eq!(THINKING_SESSION_NOT_FOUND_STATUS, 404);
        assert_eq!(THINKING_ASSISTANT_NOT_FOUND_STATUS, 404);
        assert_eq!(THINKING_BLOCK_NOT_FOUND_STATUS, 404);
        assert_eq!(THINKING_ERROR_STATUS, 500);
        assert_eq!(
            thinking_body("why"),
            vec![("thinking".to_string(), "why".to_string())]
        );
    }
}
