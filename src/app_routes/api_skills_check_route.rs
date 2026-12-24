//! Translated from pi-web
//! app/api/skills/check/route.ts
//! (route core).
//!
//! POST /api/skills/check —
//! which installed skills
//! have updates.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/check/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_CHECK_DYNAMIC: &str = "force-dynamic";

/// The error bodies.
pub const SKILLS_CHECK_PAIR: &str =
    "package and scope must be provided together";
pub const SKILLS_CHECK_NOT_FOUND: &str = "Installed skill not found";

/// The answer's `updates` key.
pub const SKILLS_CHECK_UPDATES_KEY: &str = "updates";

/// The environment keys the
/// GitHub token reads, in
/// source order.
pub const SKILLS_CHECK_TOKEN_ENV: [&str; 2] = ["GITHUB_TOKEN", "GH_TOKEN"];

/// `const cwd = typeof
/// body.cwd === "string" ?
/// body.cwd : ""`.
pub fn skill_check_cwd(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `const pkg = typeof
/// body.package === "string" ?
/// body.package : undefined`.
pub fn skill_check_package(raw: Option<&str>) -> Option<&str> {
    raw
}

/// `body.scope === "global"
/// || body.scope === "project"`.
pub fn skill_check_scope(raw: Option<&str>) -> Option<&str> {
    raw.filter(|scope| *scope == "global" || *scope == "project")
}

/// `(pkg && !scope) ||
/// (!pkg && scope)`.
pub fn skill_check_pair_invalid(pkg: Option<&str>, scope: Option<&str>) -> bool {
    pkg.is_some() != scope.is_some()
}

/// `.filter(install => Boolean(install))`
/// then
/// `.filter(install => !pkg ||
/// (install.package === pkg &&
/// install.scope === scope))`.
pub fn install_filter(
    install_pkg: Option<&str>,
    pkg: Option<&str>,
    install_scope: Option<&str>,
    scope: Option<&str>,
) -> bool {
    let install_pkg = match install_pkg {
        Some(value) => value,
        None => return false,
    };
    match pkg {
        None => true,
        Some(pkg) => {
            install_pkg == pkg && install_scope == scope
        }
    }
}

/// `pkg && installs.length ===
/// 0` → 404 `Installed skill
/// not found`.
pub fn skill_check_not_found(pkg: Option<&str>, install_count: usize) -> bool {
    pkg.is_some() && install_count == 0
}

/// `process.env.GITHUB_TOKEN
/// || process.env.GH_TOKEN`.
pub fn skill_check_token(github_token: Option<&str>, gh_token: Option<&str>) -> Option<String> {
    github_token
        .filter(|token| !token.is_empty())
        .or_else(|| gh_token.filter(|token| !token.is_empty()))
        .map(|token| token.to_string())
}

/// The POST flow, in source
/// order: CwdRefused,
/// PairInvalid, NotFound,
/// Answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsCheckDecision {
    CwdRefused,
    PairInvalid,
    NotFound,
    Answered,
}

pub fn skills_check_decision(
    cwd_refused: bool,
    pair_invalid: bool,
    not_found: bool,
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
    SkillsCheckDecision::Answered
}

// TODO(untranslated): cwdAccessRefusal
// (lib/file-access.ts),
// loadSkillsWithInstallInfo
// (lib/skills-service.ts),
// checkSkillUpdates
// (lib/skill-updates.ts),
// errorMessage (lib/errors.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn scope_and_pair() {
        assert_eq!(skill_check_scope(Some("global")), Some("global"));
        assert_eq!(skill_check_scope(Some("project")), Some("project"));
        assert_eq!(skill_check_scope(Some("bogus")), None);
        assert!(skill_check_pair_invalid(Some("p"), None));
        assert!(skill_check_pair_invalid(None, Some("global")));
        assert!(!skill_check_pair_invalid(Some("p"), Some("global")));
        assert!(!skill_check_pair_invalid(None, None));
        assert_eq!(skill_check_cwd(None), "");
    }
    #[test]
    fn install_filter_rules() {
        assert!(!install_filter(None, None, None, None));
        assert!(install_filter(Some("p"), None, Some("global"), None));
        assert!(install_filter(Some("p"), Some("p"), Some("global"), Some("global")));
        assert!(!install_filter(Some("q"), Some("p"), Some("global"), Some("global")));
        assert!(!install_filter(Some("p"), Some("p"), Some("project"), Some("global")));
        assert!(skill_check_not_found(Some("p"), 0));
        assert!(!skill_check_not_found(Some("p"), 1));
        assert!(!skill_check_not_found(None, 0));
    }
    #[test]
    fn token_and_decision() {
        assert_eq!(skill_check_token(Some("a"), Some("b")), Some("a".to_string()));
        assert_eq!(skill_check_token(None, Some("b")), Some("b".to_string()));
        assert_eq!(skill_check_token(Some(""), Some("b")), Some("b".to_string()));
        assert_eq!(skill_check_token(None, None), None);
        assert_eq!(skills_check_decision(true, false, false), SkillsCheckDecision::CwdRefused);
        assert_eq!(skills_check_decision(false, true, false), SkillsCheckDecision::PairInvalid);
        assert_eq!(skills_check_decision(false, false, true), SkillsCheckDecision::NotFound);
        assert_eq!(skills_check_decision(false, false, false), SkillsCheckDecision::Answered);
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(SKILLS_CHECK_PAIR, "package and scope must be provided together");
        assert_eq!(SKILLS_CHECK_NOT_FOUND, "Installed skill not found");
        assert_eq!(SKILLS_CHECK_UPDATES_KEY, "updates");
        assert_eq!(SKILLS_CHECK_TOKEN_ENV, ["GITHUB_TOKEN", "GH_TOKEN"]);
        assert_eq!(SKILLS_CHECK_DYNAMIC, "force-dynamic");
    }
}
