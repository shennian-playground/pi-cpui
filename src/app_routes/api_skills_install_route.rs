//! Translated from pi-web
//! app/api/skills/install/route.ts
//! (route core).
//!
//! POST /api/skills/install —
//! installs a skills package
//! through `npx skills add`,
//! globally or, for a trusted
//! project folder, into the
//! project.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/install/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_INSTALL_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source
/// order.
pub const SKILLS_INSTALL_UNTRUSTED: &str = "Untrusted API request";
pub const SKILLS_INSTALL_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const SKILLS_INSTALL_PACKAGE_REQUIRED: &str = "package required";
pub const SKILLS_INSTALL_CWD_REQUIRED: &str = "cwd required for project install";
pub const SKILLS_INSTALL_ACCESS_DENIED: &str = "Access denied";
pub const SKILLS_INSTALL_NOT_TRUSTED: &str =
    "Project resources must be trusted before installing project skills";
pub const SKILLS_INSTALL_FAILED: &str = "Install failed";

/// The `npx` invocation:
/// `["skills", "add", pkg.trim(),
/// "-y", "--agent", "pi"]`; a
/// global install appends
/// `"-g"`.
pub const SKILLS_INSTALL_BASE_ARGS: [&str; 5] = ["skills", "add", "", "-y", "--agent"];
pub const SKILLS_INSTALL_AGENT: &str = "pi";
pub const SKILLS_INSTALL_GLOBAL_FLAG: &str = "-g";

pub fn install_args(pkg: &str, is_global: bool) -> Vec<String> {
    let mut args = vec![
        "skills".to_string(),
        "add".to_string(),
        pkg.trim().to_string(),
        "-y".to_string(),
        "--agent".to_string(),
        SKILLS_INSTALL_AGENT.to_string(),
    ];
    if is_global {
        args.push(SKILLS_INSTALL_GLOBAL_FLAG.to_string());
    }
    args
}

/// `timeout: 60000`.
pub const SKILLS_INSTALL_TIMEOUT_MS: u64 = 60_000;

/// `timeout: 60000` for `runNpx`,
/// with `cwd` only for a
/// project install.
pub fn install_cwd(is_global: bool, cwd: Option<&str>) -> Option<String> {
    if !is_global {
        cwd.map(|cwd| cwd.to_string())
    } else {
        None
    }
}

/// `const isGlobal = scope !== "project"`.
pub fn is_global_install(scope: Option<&str>) -> bool {
    scope != Some("project")
}

/// `const success =
/// /Installation complete|Installed \d+ skill/.test(output)`
/// → the answer's success
/// signal.
pub fn install_success(output: &str) -> bool {
    output.contains("Installation complete") || has_installed_skill_count(output)
}

fn has_installed_skill_count(output: &str) -> bool {
    let bytes: Vec<char> = output.chars().collect();
    let needle = "Installed ";
    let text: String = bytes.iter().collect();
    let mut from = 0;
    while let Some(pos) = text[from..].find(needle) {
        let after = from + pos + needle.len();
        let rest: String = text[after..].chars().collect();
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            let tail: String = rest[digits.chars().count()..].chars().collect();
            if tail.starts_with(" skill") {
                return true;
            }
        }
        from = after;
    }
    false
}

/// `output.slice(-300) || "Install failed"`
/// — the last 300 chars, else
/// the fallback.
pub fn install_failure_body(output: &str) -> String {
    let chars: Vec<char> = output.chars().collect();
    if chars.is_empty() {
        SKILLS_INSTALL_FAILED.to_string()
    } else if chars.len() <= 300 {
        output.to_string()
    } else {
        chars[chars.len() - 300..].iter().collect()
    }
}

/// The catch branch:
/// `stripAnsi(err.stdout + err.stderr)`
/// then `output || (err.message ??
/// String(e))`.
pub fn install_catch_body(stdout: &str, stderr: &str, message: Option<&str>) -> String {
    let output = format!("{}{}", stdout, stderr);
    if !output.is_empty() {
        output
    } else {
        message.unwrap_or("").to_string()
    }
}

/// The POST flow, in source
/// order: Untrusted (403),
/// ContentType (415),
/// PackageRequired (400),
/// ProjectCwdMissing (400),
/// AccessDenied (403),
/// NotTrusted (403),
/// Installed, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsInstallDecision {
    Untrusted,
    ContentType,
    PackageRequired,
    ProjectCwdMissing,
    AccessDenied,
    NotTrusted,
    Installed,
    Failed,
}

pub fn skills_install_decision(
    allowed: bool,
    json_content_type: bool,
    package_present: bool,
    is_global: bool,
    cwd_present: bool,
    path_allowed: bool,
    trusted: bool,
    install_ok: bool,
) -> SkillsInstallDecision {
    if !allowed {
        return SkillsInstallDecision::Untrusted;
    }
    if !json_content_type {
        return SkillsInstallDecision::ContentType;
    }
    if !package_present {
        return SkillsInstallDecision::PackageRequired;
    }
    if !is_global {
        if !cwd_present {
            return SkillsInstallDecision::ProjectCwdMissing;
        }
        if !path_allowed {
            return SkillsInstallDecision::AccessDenied;
        }
        if !trusted {
            return SkillsInstallDecision::NotTrusted;
        }
    }
    if install_ok {
        SkillsInstallDecision::Installed
    } else {
        SkillsInstallDecision::Failed
    }
}

/// The success answer:
/// `{ success: true, output }`.
pub fn install_success_body(output: &str) -> Vec<(String, String)> {
    vec![
        ("success".to_string(), "true".to_string()),
        ("output".to_string(), output.to_string()),
    ]
}

// TODO(untranslated): stripAnsi
// (lib/ansi.ts), runNpx (lib/npx.ts),
// getAllowedFileRoots/
// isExistingFilePathAllowed
// (lib/file-access.ts),
// hasJsonContentType/
// isApiRequestAllowed
// (lib/request-security.ts),
// getProjectTrustStatus
// (lib/project-trust.ts),
// console.log, and
// NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn args_and_scope() {
        let global = install_args(" pkg ", true);
        assert_eq!(global, vec!["skills", "add", "pkg", "-y", "--agent", "pi", "-g"]);
        let project = install_args("pkg", false);
        assert_eq!(project.len(), 6);
        assert!(is_global_install(None));
        assert!(is_global_install(Some("global")));
        assert!(!is_global_install(Some("project")));
        assert_eq!(install_cwd(false, Some("/p")), Some("/p".to_string()));
        assert_eq!(install_cwd(true, Some("/p")), None);
        assert_eq!(SKILLS_INSTALL_TIMEOUT_MS, 60_000);
    }
    #[test]
    fn success_detection() {
        assert!(install_success("Installation complete"));
        assert!(install_success("Installed 2 skills"));
        assert!(install_success("Installed 1 skill"));
        assert!(!install_success("Installed skills"));
        assert!(!install_success("boom"));
    }
    #[test]
    fn failure_bodies() {
        assert_eq!(install_failure_body(""), "Install failed");
        assert_eq!(install_failure_body("bad"), "bad");
        let long = "x".repeat(400);
        assert_eq!(install_failure_body(&long).chars().count(), 300);
        assert_eq!(install_catch_body("o", "e", Some("m")), "oe");
        assert_eq!(install_catch_body("", "", Some("m")), "m");
    }
    #[test]
    fn decision_order() {
        assert_eq!(
            skills_install_decision(false, true, true, true, true, true, true, true),
            SkillsInstallDecision::Untrusted
        );
        assert_eq!(
            skills_install_decision(true, false, true, true, true, true, true, true),
            SkillsInstallDecision::ContentType
        );
        assert_eq!(
            skills_install_decision(true, true, false, true, true, true, true, true),
            SkillsInstallDecision::PackageRequired
        );
        assert_eq!(
            skills_install_decision(true, true, true, false, false, true, true, true),
            SkillsInstallDecision::ProjectCwdMissing
        );
        assert_eq!(
            skills_install_decision(true, true, true, false, true, false, true, true),
            SkillsInstallDecision::AccessDenied
        );
        assert_eq!(
            skills_install_decision(true, true, true, false, true, true, false, true),
            SkillsInstallDecision::NotTrusted
        );
        assert_eq!(
            skills_install_decision(true, true, true, true, false, false, false, true),
            SkillsInstallDecision::Installed
        );
        assert_eq!(
            skills_install_decision(true, true, true, true, false, false, false, false),
            SkillsInstallDecision::Failed
        );
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(SKILLS_INSTALL_UNTRUSTED, "Untrusted API request");
        assert_eq!(SKILLS_INSTALL_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(SKILLS_INSTALL_PACKAGE_REQUIRED, "package required");
        assert_eq!(SKILLS_INSTALL_CWD_REQUIRED, "cwd required for project install");
        assert_eq!(SKILLS_INSTALL_ACCESS_DENIED, "Access denied");
        assert_eq!(SKILLS_INSTALL_NOT_TRUSTED, "Project resources must be trusted before installing project skills");
        assert_eq!(SKILLS_INSTALL_FAILED, "Install failed");
        assert_eq!(SKILLS_INSTALL_AGENT, "pi");
        assert_eq!(SKILLS_INSTALL_GLOBAL_FLAG, "-g");
        assert_eq!(install_success_body("o")[0].0, "success");
        assert_eq!(SKILLS_INSTALL_DYNAMIC, "force-dynamic");
    }
}
