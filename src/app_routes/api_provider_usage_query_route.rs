//! Translated from pi-web
//! app/api/provider-usage/query/route.ts
//! (route core).
//!
//! POST /api/provider-usage/query
//! — one provider's usage.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/provider-usage/query/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const PROVIDER_USAGE_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source
/// order.
pub const USAGE_UNTRUSTED: &str = "Untrusted API request";
pub const USAGE_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const USAGE_INVALID_JSON: &str = "Invalid JSON";
pub const USAGE_UNSUPPORTED: &str = "Unsupported provider";

/// The failure answer.
pub const USAGE_FAILED_STATUS: &str = "query-failed";
pub const USAGE_FAILED_MESSAGE: &str =
    "The provider usage query failed.";

/// `typeof body.providerId ===
/// "string" ? body.providerId : ""`.
pub fn usage_provider_id(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `PROVIDER_USAGE_IDS` from lib/provider-usage-ids.ts, re-exported by
/// lib/provider-usage.ts.
pub const PROVIDER_USAGE_IDS: [&str; 10] = [
    "openai-codex",
    "deepseek",
    "openrouter",
    "moonshotai",
    "moonshotai-cn",
    "minimax",
    "minimax-cn",
    "vercel-ai-gateway",
    "opencode-go",
    "kimi-coding",
];

/// `isProviderUsageId(value)` —
/// `(PROVIDER_USAGE_IDS as readonly string[]).includes(value)`.
pub fn usage_supported(provider_id: &str) -> bool {
    PROVIDER_USAGE_IDS.contains(&provider_id)
}

/// The failure answer body:
/// `{ providerId, status:
/// "query-failed", message }`.
pub fn usage_failure_body(provider_id: &str) -> Vec<(String, String)> {
    vec![
        ("providerId".to_string(), provider_id.to_string()),
        ("status".to_string(), USAGE_FAILED_STATUS.to_string()),
        ("message".to_string(), USAGE_FAILED_MESSAGE.to_string()),
    ]
}

/// The POST flow, in source
/// order: Untrusted (403),
/// ContentType (415), InvalidJson
/// (400), Unsupported (400),
/// Queried, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageDecision {
    Untrusted,
    ContentType,
    InvalidJson,
    Unsupported,
    Queried,
    Failed,
}

pub fn usage_decision(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
    supported: bool,
    query_ok: bool,
) -> UsageDecision {
    if !allowed {
        return UsageDecision::Untrusted;
    }
    if !json_content_type {
        return UsageDecision::ContentType;
    }
    if !json_valid {
        return UsageDecision::InvalidJson;
    }
    if !supported {
        return UsageDecision::Unsupported;
    }
    if query_ok {
        UsageDecision::Queried
    } else {
        UsageDecision::Failed
    }
}

// TODO(untranslated): queryProviderUsage
// (lib/provider-usage.ts),
// isApiRequestAllowed/
// hasJsonContentType (lib/request-security.ts),
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn guard_order() {
        assert_eq!(usage_decision(false, true, true, true, true), UsageDecision::Untrusted);
        assert_eq!(usage_decision(true, false, true, true, true), UsageDecision::ContentType);
        assert_eq!(usage_decision(true, true, false, true, true), UsageDecision::InvalidJson);
        assert_eq!(usage_decision(true, true, true, false, true), UsageDecision::Unsupported);
        assert_eq!(usage_decision(true, true, true, true, true), UsageDecision::Queried);
        assert_eq!(usage_decision(true, true, true, true, false), UsageDecision::Failed);
    }
    #[test]
    fn provider_and_failure() {
        assert_eq!(usage_provider_id(None), "");
        assert_eq!(usage_provider_id(Some("openai")), "openai");
        assert!(usage_supported("deepseek"));
        assert!(!usage_supported("openai"));
        assert!(!usage_supported(""));
        let body = usage_failure_body("openai");
        assert_eq!(body[0].0, "providerId");
        assert_eq!(body[1].1, USAGE_FAILED_STATUS);
        assert_eq!(body[2].1, USAGE_FAILED_MESSAGE);
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(USAGE_UNTRUSTED, "Untrusted API request");
        assert_eq!(USAGE_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(USAGE_INVALID_JSON, "Invalid JSON");
        assert_eq!(USAGE_UNSUPPORTED, "Unsupported provider");
        assert_eq!(USAGE_FAILED_STATUS, "query-failed");
        assert_eq!(USAGE_FAILED_MESSAGE, "The provider usage query failed.");
        assert_eq!(PROVIDER_USAGE_DYNAMIC, "force-dynamic");
    }
}
