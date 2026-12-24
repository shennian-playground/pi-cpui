//! Translated from pi-web app/api/skills/update/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/update/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_UPDATE_DYNAMIC: &str = "force-dynamic";

/// The npx invocation's timeout.
pub const SKILLS_UPDATE_TIMEOUT_MS: u64 = 60_000;

/// The refusals, in source order.
pub const SKILLS_UPDATE_REQUIRED: &str = "cwd, package, and scope are required";
pub const SKILLS_UPDATE_ACCESS_DENIED: &str = "Access denied";
pub const SKILLS_UPDATE_NOT_FOUND: &str = "Installed skill not found";
pub const SKILLS_UPDATE_CANNOT: &str =
    "This skill cannot be updated automatically";
pub const SKILLS_UPDATE_BAD_REQUEST: u16 = 400;
pub const SKILLS_UPDATE_FORBIDDEN: u16 = 403;
pub const SKILLS_UPDATE_NOT_FOUND_STATUS: u16 = 404;
pub const SKILLS_UPDATE_ERROR_STATUS: u16 = 500;

/// `output.slice(-500)` — the last 500 UTF-16 code units; Rust counts chars.
pub fn update_output_tail(output: &str) -> String {
    let chars: Vec<char> = output.chars().collect();
    let start = chars.len().saturating_sub(500);
    chars[start..].iter().collect()
}

/// The catch branch's message: `output || detail.message || String(error)`.
pub fn update_catch_error(output: &str, message: Option<&str>, fallback: &str) -> String {
    if !output.is_empty() {
        output.to_string()
    } else if let Some(message) = message {
        message.to_string()
    } else {
        fallback.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SkillsUpdateGuard { Ok, MissingFields, AccessDenied, NotFound, CannotUpdate }
pub fn skills_update_guard(cwd:&str,package:&str,scope:Option<&str>,allowed:bool,found:bool,can_update:bool)->SkillsUpdateGuard{
    if cwd.is_empty() || package.is_empty() || !matches!(scope,Some("global")|Some("project")) {
        return SkillsUpdateGuard::MissingFields;
    }
    if !allowed { return SkillsUpdateGuard::AccessDenied; }
    if !found { return SkillsUpdateGuard::NotFound; }
    if !can_update { return SkillsUpdateGuard::CannotUpdate; }
    SkillsUpdateGuard::Ok
}
#[cfg(test)]
mod api_skills_update_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(skills_update_guard("","pkg",Some("global"),true,true,true),SkillsUpdateGuard::MissingFields);
        assert_eq!(skills_update_guard("/repo","pkg",Some("project"),false,true,true),SkillsUpdateGuard::AccessDenied);
        assert_eq!(skills_update_guard("/repo","pkg",Some("project"),true,false,true),SkillsUpdateGuard::NotFound);
        assert_eq!(skills_update_guard("/repo","pkg",Some("project"),true,true,true),SkillsUpdateGuard::Ok);
        assert_eq!(skills_update_guard("/repo","pkg",Some("project"),true,true,false),SkillsUpdateGuard::CannotUpdate);
        assert_eq!(update_output_tail("abc"), "abc");
        assert_eq!(update_catch_error("", None, "boom"), "boom");
        assert_eq!(update_catch_error("out", Some("msg"), "boom"), "out");
        assert_eq!(update_catch_error("", Some("msg"), "boom"), "msg");
        assert_eq!(SKILLS_UPDATE_TIMEOUT_MS, 60_000);
        assert_eq!(SKILLS_UPDATE_REQUIRED, "cwd, package, and scope are required");
        assert_eq!(SKILLS_UPDATE_CANNOT, "This skill cannot be updated automatically");
        assert_eq!(SKILLS_UPDATE_DYNAMIC, "force-dynamic");
    }
}
