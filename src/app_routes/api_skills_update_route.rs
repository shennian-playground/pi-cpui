//! Translated from pi-web
//! app/api/skills/update/route.ts
//! (route core).
//!
//! POST /api/skills/update —
//! update one installed skill
//! through `npx`, then reload
//! the list.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/update/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_UPDATE_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source
/// order.
pub const SKILLS_UPDATE_REQUIRED: &str =
    "cwd, package, and scope are required";
pub const SKILLS_UPDATE_ACCESS_DENIED: &str = "Access denied";
pub const SKILLS_UPDATE_NOT_FOUND: &str = "Installed skill not found";
pub const SKILLS_UPDATE_CANNOT: &str =
    "This skill cannot be updated automatically";

/// The npx timeout:
/// `timeout: 60_000`.
pub const SKILLS_UPDATE_TIMEOUT_MS: u64 = 60_000;

/// `output:
/// `${stdout}${stderr}`.slice(-500)`.
pub const SKILLS_UPDATE_OUTPUT_TAIL: usize = 500;

/// The answer keys.
pub const SKILLS_UPDATE_SUCCESS_KEY: &str = "success";
pub const SKILLS_UPDATE_SKILL_KEY: &str = "skill";
pub const SKILLS_UPDATE_OUTPUT_KEY: &str = "output";

/// `cwd = typeof body.cwd ===
/// "string" ? body.cwd : ""`.
pub fn skill_update_cwd(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `pkg = typeof body.package ===
/// "string" ? body.package : ""`.
pub fn skill_update_package(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `scope = body.scope ===
/// "global" || body.scope ===
/// "project" ? body.scope :
/// undefined`.
pub fn skill_update_scope(raw: Option<&str>) -> Option<&str> {
    raw.filter(|scope| *scope == "global" || *scope == "project")
}

/// `!cwd || !pkg || !scope` →
/// 400 `cwd, package, and scope
/// are required`.
pub fn skill_update_missing(cwd: &str, pkg: &str, scope: Option<&str>) -> bool {
    cwd.is_empty() || pkg.is_empty() || scope.is_none()
}

/// `item.install?.package === pkg
/// && item.install.scope === scope`.
pub fn skill_matches(install_pkg: Option<&str>, install_scope: Option<&str>, pkg: &str, scope: &str) -> bool {
    install_pkg == Some(pkg) && install_scope == Some(scope)
}

/// `scope === "project" ? cwd :
/// undefined` — the npx cwd.
pub fn skill_update_cwd_arg(scope: Option<&str>, cwd: &str) -> Option<String> {
    if scope == Some("project") {
        Some(cwd.to_string())
    } else {
        None
    }
}

/// `output.slice(-500)` — the
/// last 500 chars of the
/// combined streams.
pub fn skill_update_output(stdout: &str, stderr: &str) -> String {
    let combined = format!("{}{}", stdout, stderr);
    let chars: Vec<char> = combined.chars().collect();
    if chars.len() <= SKILLS_UPDATE_OUTPUT_TAIL {
        combined
    } else {
        chars[chars.len() - SKILLS_UPDATE_OUTPUT_TAIL..].iter().collect()
    }
}

/// The catch branch:
/// `output || detail.message ||
/// String(error)`.
pub fn skill_update_catch_body(stdout: &str, stderr: &str, message: Option<&str>) -> String {
    let output = format!("{}{}", stdout, stderr);
    if !output.is_empty() {
        output
    } else {
        message.unwrap_or("").to_string()
    }
}

/// The POST flow, in source
/// order: Missing (400),
/// AccessDenied (403),
/// NotFound (404), Cannot (400),
/// Updated, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsUpdateDecision {
    Missing,
    AccessDenied,
    NotFound,
    Cannot,
    Updated,
    Failed,
}

pub fn skills_update_decision(
    missing: bool,
    path_allowed: bool,
    skill_found: bool,
    can_check: bool,
    updated: bool,
) -> SkillsUpdateDecision {
    if missing {
        return SkillsUpdateDecision::Missing;
    }
    if !path_allowed {
        return SkillsUpdateDecision::AccessDenied;
    }
    if !skill_found {
        return SkillsUpdateDecision::NotFound;
    }
    if !can_check {
        return SkillsUpdateDecision::Cannot;
    }
    if updated {
        SkillsUpdateDecision::Updated
    } else {
        SkillsUpdateDecision::Failed
    }
}

// TODO(untranslated): runNpx (lib/npx.ts),
// buildSkillUpdateArgs
// (lib/skill-updates.ts),
// loadSkillsWithInstallInfo
// (lib/skills-service.ts),
// getAllowedFileRoots/
// isExistingFilePathAllowed
// (lib/file-access.ts), and
// NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn body_fields() {
        assert_eq!(skill_update_cwd(None), "");
        assert_eq!(skill_update_package(Some("p")), "p");
        assert_eq!(skill_update_scope(Some("global")), Some("global"));
        assert_eq!(skill_update_scope(Some("bogus")), None);
        assert!(skill_update_missing("", "p", Some("global")));
        assert!(skill_update_missing("/c", "", Some("global")));
        assert!(skill_update_missing("/c", "p", None));
        assert!(!skill_update_missing("/c", "p", Some("project")));
    }
    #[test]
    fn matching_and_cwd() {
        assert!(skill_matches(Some("p"), Some("global"), "p", "global"));
        assert!(!skill_matches(Some("q"), Some("global"), "p", "global"));
        assert!(!skill_matches(None, None, "p", "global"));
        assert_eq!(skill_update_cwd_arg(Some("project"), "/c"), Some("/c".to_string()));
        assert_eq!(skill_update_cwd_arg(Some("global"), "/c"), None);
    }
    #[test]
    fn output_handling() {
        assert_eq!(skill_update_output("o", "e"), "oe");
        let long = "x".repeat(600);
        assert_eq!(skill_update_output(&long, "").chars().count(), 500);
        assert_eq!(skill_update_catch_body("", "", Some("m")), "m");
        assert_eq!(skill_update_catch_body("s", "", Some("m")), "s");
    }
    #[test]
    fn decision_order() {
        assert_eq!(skills_update_decision(true, true, true, true, true), SkillsUpdateDecision::Missing);
        assert_eq!(skills_update_decision(false, false, true, true, true), SkillsUpdateDecision::AccessDenied);
        assert_eq!(skills_update_decision(false, true, false, true, true), SkillsUpdateDecision::NotFound);
        assert_eq!(skills_update_decision(false, true, true, false, true), SkillsUpdateDecision::Cannot);
        assert_eq!(skills_update_decision(false, true, true, true, true), SkillsUpdateDecision::Updated);
        assert_eq!(skills_update_decision(false, true, true, true, false), SkillsUpdateDecision::Failed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(SKILLS_UPDATE_REQUIRED, "cwd, package, and scope are required");
        assert_eq!(SKILLS_UPDATE_ACCESS_DENIED, "Access denied");
        assert_eq!(SKILLS_UPDATE_NOT_FOUND, "Installed skill not found");
        assert_eq!(SKILLS_UPDATE_CANNOT, "This skill cannot be updated automatically");
        assert_eq!(SKILLS_UPDATE_TIMEOUT_MS, 60_000);
        assert_eq!(SKILLS_UPDATE_OUTPUT_TAIL, 500);
        assert_eq!(SKILLS_UPDATE_SUCCESS_KEY, "success");
        assert_eq!(SKILLS_UPDATE_SKILL_KEY, "skill");
        assert_eq!(SKILLS_UPDATE_OUTPUT_KEY, "output");
        assert_eq!(SKILLS_UPDATE_DYNAMIC, "force-dynamic");
    }
}
