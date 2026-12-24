//! Translated from pi-web app/api/subagents/settings/route.ts (route core).
//!
//! GET — the built-in subagent switch and the concurrency cap.
//! PUT — `{ enabled?, maxConcurrent? }`.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/subagents/settings/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SUBAGENT_SETTINGS_DYNAMIC: &str = "force-dynamic";

/// `MAX_SUBAGENT_MAX_CONCURRENT` from lib/subagent-settings.ts.
pub const MAX_SUBAGENT_MAX_CONCURRENT: i64 = 32;

/// The error bodies, in source order.
pub const SUBAGENT_SETTINGS_UNTRUSTED: &str = "Untrusted API request";
pub const SUBAGENT_SETTINGS_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const SUBAGENT_SETTINGS_REQUIRED: &str = "enabled or maxConcurrent is required";
pub const SUBAGENT_SETTINGS_ENABLED: &str = "enabled must be a boolean";

/// `maxConcurrent must be an integer between 1 and
/// ${MAX_SUBAGENT_MAX_CONCURRENT}`.
pub fn max_concurrent_error() -> String {
    format!(
        "maxConcurrent must be an integer between 1 and {}",
        MAX_SUBAGENT_MAX_CONCURRENT
    )
}

/// The answer keys.
pub const SUBAGENT_SETTINGS_ENABLED_KEY: &str = "enabled";
pub const SUBAGENT_SETTINGS_MAX_KEY: &str = "maxConcurrent";

/// `body.enabled === undefined && body.maxConcurrent === undefined`.
pub fn settings_nothing_given(enabled_present: bool, max_present: bool) -> bool {
    !enabled_present && !max_present
}

/// `body.maxConcurrent !== undefined && (typeof body.maxConcurrent !== "number"
/// || !Number.isInteger(body.maxConcurrent) || body.maxConcurrent < 1
/// || body.maxConcurrent > MAX_SUBAGENT_MAX_CONCURRENT)`.
pub fn max_concurrent_invalid(present: bool, is_integer: bool, value: i64) -> bool {
    present && (!is_integer || value < 1 || value > MAX_SUBAGENT_MAX_CONCURRENT)
}

/// The GET/PUT answer: `{ enabled: settings.builtInEnabled, maxConcurrent:
/// settings.maxConcurrent }`.
pub fn subagent_settings_body(enabled: bool, max_concurrent: i64) -> Vec<(String, String)> {
    vec![
        (SUBAGENT_SETTINGS_ENABLED_KEY.to_string(), enabled.to_string()),
        (SUBAGENT_SETTINGS_MAX_KEY.to_string(), max_concurrent.to_string()),
    ]
}

/// The PUT flow, in source order: Untrusted (403), ContentType (415),
/// NothingGiven (400), EnabledType (400), MaxInvalid (400), Written, Failed
/// (500).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubagentSettingsDecision {
    Untrusted,
    ContentType,
    NothingGiven,
    EnabledType,
    MaxInvalid,
    Written,
    Failed,
}

pub fn subagent_settings_decision(
    allowed: bool,
    json_content_type: bool,
    nothing_given: bool,
    enabled_present: bool,
    enabled_is_bool: bool,
    max_invalid: bool,
    written: bool,
) -> SubagentSettingsDecision {
    if !allowed {
        return SubagentSettingsDecision::Untrusted;
    }
    if !json_content_type {
        return SubagentSettingsDecision::ContentType;
    }
    if nothing_given {
        return SubagentSettingsDecision::NothingGiven;
    }
    if enabled_present && !enabled_is_bool {
        return SubagentSettingsDecision::EnabledType;
    }
    if max_invalid {
        return SubagentSettingsDecision::MaxInvalid;
    }
    if written {
        SubagentSettingsDecision::Written
    } else {
        SubagentSettingsDecision::Failed
    }
}

// TODO(untranslated): readSubagentSettings/writeBuiltInSubagentsEnabled/
// writeSubagentMaxConcurrent (lib/subagent-settings.ts), hasJsonContentType/
// isApiRequestAllowed (lib/request-security.ts), errorMessage (lib/errors.ts),
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn field_rules() {
        assert!(settings_nothing_given(false, false));
        assert!(!settings_nothing_given(true, false));
        assert!(!settings_nothing_given(false, true));
        assert!(max_concurrent_invalid(true, false, 4));
        assert!(max_concurrent_invalid(true, true, 0));
        assert!(max_concurrent_invalid(true, true, 33));
        assert!(!max_concurrent_invalid(true, true, 32));
        assert!(!max_concurrent_invalid(false, false, 0));
        assert_eq!(max_concurrent_error(), "maxConcurrent must be an integer between 1 and 32");
    }
    #[test]
    fn decision_order() {
        assert_eq!(subagent_settings_decision(false, true, false, true, true, false, true), SubagentSettingsDecision::Untrusted);
        assert_eq!(subagent_settings_decision(true, false, false, true, true, false, true), SubagentSettingsDecision::ContentType);
        assert_eq!(subagent_settings_decision(true, true, true, false, true, false, true), SubagentSettingsDecision::NothingGiven);
        assert_eq!(subagent_settings_decision(true, true, false, true, false, false, true), SubagentSettingsDecision::EnabledType);
        assert_eq!(subagent_settings_decision(true, true, false, false, true, true, true), SubagentSettingsDecision::MaxInvalid);
        assert_eq!(subagent_settings_decision(true, true, false, true, true, false, true), SubagentSettingsDecision::Written);
        assert_eq!(subagent_settings_decision(true, true, false, true, true, false, false), SubagentSettingsDecision::Failed);
    }
    #[test]
    fn body_and_constants() {
        let body = subagent_settings_body(true, 4);
        assert_eq!(body[0], (SUBAGENT_SETTINGS_ENABLED_KEY.to_string(), "true".to_string()));
        assert_eq!(body[1], (SUBAGENT_SETTINGS_MAX_KEY.to_string(), "4".to_string()));
        assert_eq!(MAX_SUBAGENT_MAX_CONCURRENT, 32);
        assert_eq!(SUBAGENT_SETTINGS_UNTRUSTED, "Untrusted API request");
        assert_eq!(SUBAGENT_SETTINGS_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(SUBAGENT_SETTINGS_REQUIRED, "enabled or maxConcurrent is required");
        assert_eq!(SUBAGENT_SETTINGS_ENABLED, "enabled must be a boolean");
        assert_eq!(SUBAGENT_SETTINGS_DYNAMIC, "force-dynamic");
    }
}
