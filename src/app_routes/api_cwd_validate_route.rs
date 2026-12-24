//! Translated from pi-web app/api/cwd/validate/route.ts (route core).
//!
//! POST /api/cwd/validate  body: { cwd: string }
//! Validates a candidate workspace before the UI
//! selects it.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/cwd/validate/route.ts";

/// The 400 error for an empty path: `Path is required`.
pub const VALIDATE_PATH_REQUIRED: &str = "Path is required";

/// `Path is not a directory: ${cwd}`.
pub fn path_not_directory(cwd: &str) -> String {
    format!("Path is not a directory: {}", cwd)
}

/// `normalizeCwd`: "~" is the runtime home, a
/// `~/`-prefixed path is home-relative, an absolute
/// path passes through, anything else is resolved
/// against the process cwd.
/// TODO(untranslated): `runtimeHome()` (lib/runtime-home.ts),
/// `isHomeRelative`/`resolveDirectory` (lib/directory-browser.ts),
/// and path::resolve/is_absolute themselves.
pub fn normalize_cwd(cwd: &str, runtime_home: &str, is_home_relative: bool, is_absolute: bool) -> String {
    if cwd == "~" {
        return runtime_home.to_string();
    }
    if is_home_relative {
        return format!("{}/{}", runtime_home, &cwd[2..]);
    }
    if is_absolute {
        cwd.to_string()
    } else {
        cwd.to_string()
    }
}

/// The POST body check: `typeof body.cwd === "string" ? body.cwd.trim() : ""`.
pub fn validate_cwd_input(body_cwd: Option<&str>) -> String {
    body_cwd.unwrap_or_default().trim().to_string()
}

/// The stat failure branch, in source order:
/// Missing (ENOENT/ENOTDIR → 400 `cwdMissingBody`),
/// Unreadable (any other error → 400 `errorMessage`).
/// `cwd` is the user's original, untrimmed-by-here value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidateStatDecision {
    Missing,
    Unreadable,
}

pub fn validate_stat_decision(code: Option<&str>) -> ValidateStatDecision {
    match code {
        Some("ENOENT") | Some("ENOTDIR") => ValidateStatDecision::Missing,
        _ => ValidateStatDecision::Unreadable,
    }
}

/// The POST decision tree, in source order:
/// PathRequired (400 `Path is required`),
/// StatFailed (400), NotDirectory (400
/// `Path is not a directory: …`), Validated
/// (success body).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidateDecision {
    PathRequired,
    StatFailed,
    NotDirectory,
    Validated,
}

pub fn validate_decision(path_present: bool, stat_ok: bool, is_directory: bool) -> ValidateDecision {
    if !path_present {
        return ValidateDecision::PathRequired;
    }
    if !stat_ok {
        return ValidateDecision::StatFailed;
    }
    if !is_directory {
        return ValidateDecision::NotDirectory;
    }
    ValidateDecision::Validated
}

/// The success body: `{ success, cwd, projectRoot, projectKey }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidateResponse {
    pub success: bool,
    pub cwd: String,
    pub project_root: String,
    pub project_key: String,
}

pub fn validate_response(cwd: &str, project_root: &str, project_key: &str) -> ValidateResponse {
    ValidateResponse {
        success: true,
        cwd: cwd.to_string(),
        project_root: project_root.to_string(),
        project_key: project_key.to_string(),
    }
}

/// The catch branch: `{ error: String(error) }` with
/// status 500.
pub const VALIDATE_ERROR_STATUS: u16 = 500;

/// The missing-cwd body from lib/missing-cwd.ts:
/// `{ error: cwdMissingMessage(cwd), reason: "cwd-missing", cwd }`.
/// TODO(untranslated): reuse lib/missing_cwd.rs's
/// builders once integration moves them.
pub const CWD_MISSING_REASON: &str = "cwd-missing";

// TODO(untranslated): `statSync`, `allowFileRoot`
// (lib/file-access.ts), `resolveProject`
// (lib/worktree.ts), `projectIdentityKey`
// (lib/project-identity.ts), `runtimeHome`
// (lib/runtime-home.ts), and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn normalize_rules() {
        assert_eq!(normalize_cwd("~", "/home/u", false, false), "/home/u");
        assert_eq!(normalize_cwd("~/pi", "/home/u", true, false), "/home/u/pi");
        assert_eq!(normalize_cwd("/abs", "/home/u", false, true), "/abs");
        assert_eq!(normalize_cwd("rel", "/home/u", false, false), "rel");
    }
    #[test]
    fn decision_order() {
        assert_eq!(validate_decision(false, true, true), ValidateDecision::PathRequired);
        assert_eq!(validate_decision(true, false, true), ValidateDecision::StatFailed);
        assert_eq!(validate_decision(true, true, false), ValidateDecision::NotDirectory);
        assert_eq!(validate_decision(true, true, true), ValidateDecision::Validated);
        assert_eq!(validate_stat_decision(Some("ENOENT")), ValidateStatDecision::Missing);
        assert_eq!(validate_stat_decision(Some("ENOTDIR")), ValidateStatDecision::Missing);
        assert_eq!(validate_stat_decision(Some("EACCES")), ValidateStatDecision::Unreadable);
    }
    #[test]
    fn bodies_and_messages() {
        assert_eq!(VALIDATE_PATH_REQUIRED, "Path is required");
        assert_eq!(path_not_directory("/x"), "Path is not a directory: /x");
        assert_eq!(validate_cwd_input(Some("  /tmp  ")), "/tmp");
        assert_eq!(validate_cwd_input(None), "");
        let response = validate_response("/tmp", "/tmp", "k");
        assert!(response.success && response.cwd == "/tmp" && response.project_key == "k");
        assert_eq!(VALIDATE_ERROR_STATUS, 500);
        assert_eq!(CWD_MISSING_REASON, "cwd-missing");
    }
}
