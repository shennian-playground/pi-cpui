//! Translated from pi-web app/api/subagents/settings/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/settings/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SUBAGENTS_SETTINGS_DYNAMIC: &str = "force-dynamic";

/// `MAX_SUBAGENT_MAX_CONCURRENT = 32`.
pub const MAX_SUBAGENT_MAX_CONCURRENT: i64 = 32;

/// The refusals, in source order.
pub const SUBAGENTS_UNTRUSTED: &str = "Untrusted API request";
pub const SUBAGENTS_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const SUBAGENTS_NOTHING: &str = "enabled or maxConcurrent is required";
pub const SUBAGENTS_ENABLED_BOOLEAN: &str = "enabled must be a boolean";
pub const SUBAGENTS_BAD_REQUEST: u16 = 400;
pub const SUBAGENTS_FORBIDDEN: u16 = 403;
pub const SUBAGENTS_UNSUPPORTED_STATUS: u16 = 415;
pub const SUBAGENTS_ERROR_STATUS: u16 = 500;

/// `maxConcurrent must be an integer between 1 and 32`.
pub fn subagents_max_error() -> String {
    format!(
        "maxConcurrent must be an integer between 1 and {}",
        MAX_SUBAGENT_MAX_CONCURRENT
    )
}

/// The answer body: `{ enabled, maxConcurrent }`.
pub fn subagents_settings_body(enabled: bool, max_concurrent: i64) -> Vec<(String, String)> {
    vec![
        ("enabled".to_string(), enabled.to_string()),
        ("maxConcurrent".to_string(), max_concurrent.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SubagentsSettingsGuard { Ok, Missing, EnabledNotBoolean, MaxConcurrentInvalid }
pub fn subagents_settings_guard(enabled_present:bool,enabled_is_boolean:bool,max_present:bool,max_value:Option<f64>)->SubagentsSettingsGuard{
    if !enabled_present && !max_present { return SubagentsSettingsGuard::Missing; }
    if enabled_present && !enabled_is_boolean { return SubagentsSettingsGuard::EnabledNotBoolean; }
    if max_present {
        match max_value {
            Some(value) if value.fract()==0.0 && value>=1.0 && value<=MAX_SUBAGENT_MAX_CONCURRENT as f64=>{}
            _=>return SubagentsSettingsGuard::MaxConcurrentInvalid,
        }
    }
    SubagentsSettingsGuard::Ok
}
#[cfg(test)]
mod api_subagents_settings_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(subagents_settings_guard(false,false,false,None),SubagentsSettingsGuard::Missing);
        assert_eq!(subagents_settings_guard(true,false,false,None),SubagentsSettingsGuard::EnabledNotBoolean);
        assert_eq!(subagents_settings_guard(false,false,true,Some(33.0)),SubagentsSettingsGuard::MaxConcurrentInvalid);
        assert_eq!(subagents_settings_guard(true,true,true,Some(32.0)),SubagentsSettingsGuard::Ok);
        assert_eq!(MAX_SUBAGENT_MAX_CONCURRENT, 32);
        assert_eq!(subagents_max_error(), "maxConcurrent must be an integer between 1 and 32");
        assert_eq!(subagents_settings_body(true, 4), vec![("enabled".to_string(), "true".to_string()), ("maxConcurrent".to_string(), "4".to_string())]);
        assert_eq!(SUBAGENTS_NOTHING, "enabled or maxConcurrent is required");
        assert_eq!(SUBAGENTS_ENABLED_BOOLEAN, "enabled must be a boolean");
        assert_eq!(SUBAGENTS_SETTINGS_DYNAMIC, "force-dynamic");
    }
}
