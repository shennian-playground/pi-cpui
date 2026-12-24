//! Translated from pi-web app/api/subagents/profiles/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/profiles/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SUBAGENTS_PROFILES_DYNAMIC: &str = "force-dynamic";

/// The errors, in source order.
pub const PROFILES_CWD_REQUIRED: &str = "Valid cwd required";
pub const PROFILES_ACCESS_DENIED: &str = "Access denied";
pub const PROFILES_SCOPE: &str = "scope must be global or project";
pub const PROFILES_TOGGLE_SCOPE: &str =
    "scope must be global, project, or builtin";
pub const PROFILES_REQUIRED: &str = "profile required";
pub const PROFILES_NAME_REQUIRED: &str = "name required";
pub const PROFILES_ENABLED_REQUIRED: &str = "enabled required";
pub const PROFILES_NOT_FOUND: &str = "Agent profile not found";
pub const PROFILES_NOT_FOUND_STATUS: u16 = 404;
pub const PROFILES_BAD_REQUEST: u16 = 400;
pub const PROFILES_FORBIDDEN: u16 = 403;

/// The answer key.
pub const PROFILES_KEY: &str = "profiles";

/// `validateCwd`: a non-empty string that exists, then the allowed roots.
pub fn validate_cwd(
    cwd: Option<&str>,
    exists: bool,
    allowed: bool,
) -> Result<String, &'static str> {
    let cwd = cwd.filter(|value| !value.is_empty()).ok_or(PROFILES_CWD_REQUIRED)?;
    if !exists {
        return Err(PROFILES_CWD_REQUIRED);
    }
    if !allowed {
        return Err(PROFILES_ACCESS_DENIED);
    }
    Ok(cwd.to_string())
}

/// `validateScope` / `validateToggleScope`.
pub fn validate_scope(scope: Option<&str>, allow_builtin: bool) -> Result<String, &'static str> {
    match scope {
        Some("global") => Ok("global".to_string()),
        Some("project") => Ok("project".to_string()),
        Some("builtin") if allow_builtin => Ok("builtin".to_string()),
        _ => Err(if allow_builtin {
            PROFILES_TOGGLE_SCOPE
        } else {
            PROFILES_SCOPE
        }),
    }
}

/// The route's error status: Access denied is 403, everything else 400.
pub fn profiles_error_status(message: &str) -> u16 {
    if message == PROFILES_ACCESS_DENIED {
        PROFILES_FORBIDDEN
    } else {
        PROFILES_BAD_REQUEST
    }
}

/// `profile.scope === scope && profile.name.toLowerCase() === name.toLowerCase()`.
pub fn profile_name_matches(
    profile_scope: &str,
    profile_name: &str,
    scope: &str,
    name: &str,
) -> bool {
    profile_scope == scope && profile_name.eq_ignore_ascii_case(name)
}

/// The PATCH toggles a built-in's switch through `writeDisabledBuiltInSubagent`
/// (`!enabled`) and saves every other scope's profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileToggleKind {
    Builtin,
    Saved,
}

pub fn profile_toggle_kind(scope: &str) -> ProfileToggleKind {
    if scope == "builtin" {
        ProfileToggleKind::Builtin
    } else {
        ProfileToggleKind::Saved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn subagent_profile_scope_valid(scope:&str,allow_builtin:bool)->bool{
    scope=="global" || scope=="project" || (allow_builtin && scope=="builtin")
}
#[cfg(test)]
mod api_subagents_profiles_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert!(subagent_profile_scope_valid("global",false));
        assert!(!subagent_profile_scope_valid("builtin",false));
        assert!(subagent_profile_scope_valid("builtin",true));
        assert_eq!(validate_cwd(None, true, true), Err("Valid cwd required"));
        assert_eq!(validate_cwd(Some(""), true, true), Err("Valid cwd required"));
        assert_eq!(validate_cwd(Some("/x"), false, true), Err("Valid cwd required"));
        assert_eq!(validate_cwd(Some("/x"), true, false), Err("Access denied"));
        assert_eq!(validate_cwd(Some("/x"), true, true), Ok("/x".to_string()));
        assert_eq!(validate_scope(Some("global"), false), Ok("global".to_string()));
        assert_eq!(validate_scope(Some("builtin"), false), Err("scope must be global or project"));
        assert_eq!(validate_scope(Some("builtin"), true), Ok("builtin".to_string()));
        assert_eq!(validate_scope(None, true), Err("scope must be global, project, or builtin"));
        assert_eq!(profiles_error_status("Access denied"), 403);
        assert_eq!(profiles_error_status("name required"), 400);
        assert!(profile_name_matches("project", "Builder", "project", "builder"));
        assert!(!profile_name_matches("global", "Builder", "project", "builder"));
        assert_eq!(profile_toggle_kind("builtin"), ProfileToggleKind::Builtin);
        assert_eq!(profile_toggle_kind("global"), ProfileToggleKind::Saved);
        assert_eq!(PROFILES_NOT_FOUND_STATUS, 404);
        assert_eq!(SUBAGENTS_PROFILES_DYNAMIC, "force-dynamic");
    }
}
