//! Translated from pi-web app/api/skills/install/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/install/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_INSTALL_DYNAMIC: &str = "force-dynamic";

/// The npx invocation's timeout and log line.
pub const SKILLS_INSTALL_TIMEOUT_MS: u64 = 60_000;
pub const SKILLS_INSTALL_LOG_PREFIX: &str = "[skills/install] running: npx ";

/// The refusals, in source order.
pub const SKILLS_INSTALL_UNTRUSTED: &str = "Untrusted API request";
pub const SKILLS_INSTALL_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const SKILLS_INSTALL_PACKAGE_REQUIRED: &str = "package required";
pub const SKILLS_INSTALL_CWD_REQUIRED: &str = "cwd required for project install";
pub const SKILLS_INSTALL_ACCESS_DENIED: &str = "Access denied";
pub const SKILLS_INSTALL_PROJECT_TRUST: &str =
    "Project resources must be trusted before installing project skills";
pub const SKILLS_INSTALL_FAILED: &str = "Install failed";

/// The statuses.
pub const SKILLS_INSTALL_BAD_REQUEST: u16 = 400;
pub const SKILLS_INSTALL_FORBIDDEN: u16 = 403;
pub const SKILLS_INSTALL_UNSUPPORTED_STATUS: u16 = 415;
pub const SKILLS_INSTALL_ERROR_STATUS: u16 = 500;

/// `output.slice(-300)` — the last 300 UTF-16 code units; Rust counts chars.
pub fn install_error_output(output: &str) -> String {
    let chars: Vec<char> = output.chars().collect();
    let start = chars.len().saturating_sub(300);
    let tail: String = chars[start..].iter().collect();
    if tail.is_empty() {
        SKILLS_INSTALL_FAILED.to_string()
    } else {
        tail
    }
}

/// The catch branch: `output || err.message || String(e)`.
pub fn install_catch_error(output: &str, message: Option<&str>, fallback: &str) -> String {
    if !output.is_empty() {
        output.to_string()
    } else if let Some(message) = message {
        message.to_string()
    } else {
        fallback.to_string()
    }
}

/// The POST guard order: untrusted → 415 → package, then the project checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsInstallGuard {
    Untrusted,
    ContentType,
    PackageRequired,
    CwdRequired,
    AccessDenied,
    ProjectUntrusted,
    Ok,
}

pub fn skills_install_guard(
    allowed: bool,
    json_content_type: bool,
    package_non_empty: bool,
    is_global: bool,
    has_cwd: bool,
    cwd_allowed: bool,
    project_trusted: bool,
) -> SkillsInstallGuard {
    if !allowed {
        return SkillsInstallGuard::Untrusted;
    }
    if !json_content_type {
        return SkillsInstallGuard::ContentType;
    }
    if !package_non_empty {
        return SkillsInstallGuard::PackageRequired;
    }
    if !is_global {
        if !has_cwd {
            return SkillsInstallGuard::CwdRequired;
        }
        if !cwd_allowed {
            return SkillsInstallGuard::AccessDenied;
        }
        if !project_trusted {
            return SkillsInstallGuard::ProjectUntrusted;
        }
    }
    SkillsInstallGuard::Ok
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn skills_install_is_global(scope:Option<&str>)->bool{ scope!=Some("project") }
pub fn skills_install_args(package:&str,scope:Option<&str>)->Vec<String>{
    let mut args=vec!["skills".into(),"add".into(),package.trim().into(),"-y".into(),"--agent".into(),"pi".into()];
    if skills_install_is_global(scope) { args.push("-g".into()); }
    args
}
pub fn skills_install_success(output:&str)->bool{
    if output.contains("Installation complete") { return true; }
    if let Some(rest)=output.split("Installed ").nth(1) {
        let digits:usize=rest.bytes().take_while(|byte|byte.is_ascii_digit()).count();
        return digits>0 && rest[digits..].starts_with(" skill");
    }
    false
}
#[cfg(test)]
mod api_skills_install_extra_tests {
    use super::*;
    #[test]
    fn install_rules_match_source() {
        assert!(skills_install_is_global(None));
        assert!(!skills_install_is_global(Some("project")));
        assert_eq!(skills_install_args(" pkg ",Some("project")).last().map(String::as_str),Some("pi"));
        assert!(skills_install_args("pkg",None).contains(&"-g".into()));
        assert!(skills_install_success("Installed 2 skills"));
        assert!(!skills_install_success("failed"));
        assert_eq!(install_error_output("failed"), "failed");
        assert_eq!(install_error_output(""), "Install failed");
        assert_eq!(install_catch_error("", None, "boom"), "boom");
        assert_eq!(install_catch_error("out", Some("msg"), "boom"), "out");
        assert_eq!(install_catch_error("", Some("msg"), "boom"), "msg");
        assert_eq!(skills_install_guard(false, true, true, true, false, true, true), SkillsInstallGuard::Untrusted);
        assert_eq!(skills_install_guard(true, false, true, true, false, true, true), SkillsInstallGuard::ContentType);
        assert_eq!(skills_install_guard(true, true, false, true, false, true, true), SkillsInstallGuard::PackageRequired);
        assert_eq!(skills_install_guard(true, true, true, false, false, true, true), SkillsInstallGuard::CwdRequired);
        assert_eq!(skills_install_guard(true, true, true, false, true, false, true), SkillsInstallGuard::AccessDenied);
        assert_eq!(skills_install_guard(true, true, true, false, true, true, false), SkillsInstallGuard::ProjectUntrusted);
        assert_eq!(skills_install_guard(true, true, true, true, false, false, false), SkillsInstallGuard::Ok);
        assert_eq!(SKILLS_INSTALL_TIMEOUT_MS, 60_000);
        assert_eq!(SKILLS_INSTALL_DYNAMIC, "force-dynamic");
    }
}
