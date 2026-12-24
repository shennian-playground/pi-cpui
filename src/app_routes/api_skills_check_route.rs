//! Translated from pi-web app/api/skills/check/route.ts.
//!
//! POST /api/skills/check — the updates available for the installed skills,
//! optionally narrowed to one `{ package, scope }` pair. The skill loader and
//! update checker are integration work; the pair rules and filter are below.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/check/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_CHECK_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const SKILLS_CHECK_PAIR: &str = "package and scope must be provided together";
pub const SKILLS_CHECK_NOT_FOUND: &str = "Installed skill not found";

/// The answer's key.
pub const SKILLS_CHECK_UPDATES_KEY: &str = "updates";

/// `[GITHUB_TOKEN, GH_TOKEN]`, in lookup order.
pub const SKILLS_CHECK_TOKEN_ENVS: [&str; 2] = ["GITHUB_TOKEN", "GH_TOKEN"];

/// The 400 and 404 statuses.
pub const SKILLS_CHECK_BAD_REQUEST: u16 = 400;
pub const SKILLS_CHECK_NOT_FOUND_STATUS: u16 = 404;
pub const SKILLS_CHECK_ERROR_STATUS: u16 = 500;

/// `typeof body.cwd === "string" ? body.cwd : ""`.
pub fn skills_check_cwd(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `typeof body.package === "string" ? body.package : undefined`.
pub fn skills_check_package(raw: Option<&str>) -> Option<&str> {
    raw
}

/// `body.scope === "global" || body.scope === "project"`.
pub fn skills_check_scope(scope: Option<&str>) -> Option<&str> {
    match scope {
        Some("global") => Some("global"),
        Some("project") => Some("project"),
        _ => None,
    }
}

fn js_truthy(value: Option<&str>) -> bool {
    value.map(|value| !value.is_empty()).unwrap_or(false)
}

/// `(pkg && !scope) || (!pkg && scope)` — an empty package is falsy in
/// JavaScript.
pub fn skills_check_pair_valid(package: Option<&str>, scope: Option<&str>) -> bool {
    let package = package.filter(|value| !value.is_empty());
    let scope = skills_check_scope(scope);
    package.is_some() == scope.is_some()
}

/// `!pkg || (install.package === pkg && install.scope === scope)`.
pub fn skills_check_matches(
    install_package: &str,
    install_scope: &str,
    package: Option<&str>,
    scope: Option<&str>,
) -> bool {
    let Some(package) = package.filter(|value| !value.is_empty()) else {
        return true;
    };
    install_package == package && Some(install_scope) == skills_check_scope(scope)
}

/// `pkg && installs.length === 0` → 404.
pub fn skills_check_not_found(
    package: Option<&str>,
    installs_len: usize,
) -> bool {
    js_truthy(package) && installs_len == 0
}

/// The first environment variable that is set, in lookup order.
pub fn skills_check_token(
    github_token: Option<&str>,
    gh_token: Option<&str>,
) -> Option<String> {
    github_token
        .filter(|value| !value.is_empty())
        .or_else(|| gh_token.filter(|value| !value.is_empty()))
        .map(|value| value.to_string())
}

/// The POST flow, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsCheckDecision {
    CwdRefused,
    PairInvalid,
    NotFound,
    Answered,
    Failed,
}

pub fn skills_check_decision(
    cwd_refused: bool,
    pair_invalid: bool,
    not_found: bool,
    ok: bool,
) -> SkillsCheckDecision {
    if cwd_refused {
        return SkillsCheckDecision::CwdRefused;
    }
    if pair_invalid {
        return SkillsCheckDecision::PairInvalid;
    }
    if not_found {
        return SkillsCheckDecision::NotFound;
    }
    if ok {
        SkillsCheckDecision::Answered
    } else {
        SkillsCheckDecision::Failed
    }
}

// TODO(untranslated): cwdAccessRefusal (lib/file-access.ts),
// loadSkillsWithInstallInfo (lib/skills-service.ts), checkSkillUpdates
// (lib/skill-updates.ts), process.env, Request.json(), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn pair_and_scope_match_source() {
        assert_eq!(skills_check_scope(Some("global")), Some("global"));
        assert_eq!(skills_check_scope(Some("project")), Some("project"));
        assert_eq!(skills_check_scope(Some("bogus")), None);
        assert!(!skills_check_pair_valid(Some("pkg"), None));
        assert!(!skills_check_pair_valid(None, Some("project")));
        assert!(skills_check_pair_valid(Some("pkg"), Some("global")));
        assert!(skills_check_pair_valid(None, None));
        assert!(skills_check_pair_valid(Some(""), None));
        assert!(!skills_check_pair_valid(Some(""), Some("global")));
    }

    #[test]
    fn filters_and_results_match_source() {
        assert!(skills_check_matches("p", "global", None, None));
        assert!(skills_check_matches("p", "global", Some("p"), Some("global")));
        assert!(!skills_check_matches("q", "global", Some("p"), Some("global")));
        assert!(!skills_check_matches("p", "project", Some("p"), Some("global")));
        assert!(skills_check_not_found(Some("p"), 0));
        assert!(!skills_check_not_found(Some(""), 0));
        assert!(!skills_check_not_found(Some("p"), 1));
        assert_eq!(skills_check_token(Some("g"), Some("h")), Some("g".into()));
        assert_eq!(skills_check_token(Some(""), Some("h")), Some("h".into()));
        assert_eq!(skills_check_token(None, None), None);
        assert_eq!(
            skills_check_decision(true, true, true, false),
            SkillsCheckDecision::CwdRefused
        );
        assert_eq!(
            skills_check_decision(false, true, true, false),
            SkillsCheckDecision::PairInvalid
        );
        assert_eq!(
            skills_check_decision(false, false, true, false),
            SkillsCheckDecision::NotFound
        );
        assert_eq!(
            skills_check_decision(false, false, false, true),
            SkillsCheckDecision::Answered
        );
        assert_eq!(
            skills_check_decision(false, false, false, false),
            SkillsCheckDecision::Failed
        );
        assert_eq!(SKILLS_CHECK_PAIR, "package and scope must be provided together");
        assert_eq!(SKILLS_CHECK_NOT_FOUND, "Installed skill not found");
        assert_eq!(SKILLS_CHECK_UPDATES_KEY, "updates");
        assert_eq!(SKILLS_CHECK_DYNAMIC, "force-dynamic");
        assert_eq!(SKILLS_CHECK_BAD_REQUEST, 400);
        assert_eq!(SKILLS_CHECK_NOT_FOUND_STATUS, 404);
        assert_eq!(SKILLS_CHECK_ERROR_STATUS, 500);
        assert_eq!(skills_check_cwd(None), "");
        assert_eq!(skills_check_package(Some("p")), Some("p"));
    }
}
