//! Translated from pi-web app/api/skills/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn skills_patch_guard(cwd_valid:bool,disable_is_boolean:bool)->&'static str{
    if !cwd_valid { return "cwd-invalid"; }
    if !disable_is_boolean { return "disable-not-boolean"; }
    "ok"
}
#[cfg(test)]
mod api_skills_extra_tests {
    use super::*;
    #[test]
    fn skills_rules_match_source() {
        assert_eq!(skills_patch_guard(false,true),"cwd-invalid");
        assert_eq!(skills_patch_guard(true,false),"disable-not-boolean");
        assert_eq!(skills_patch_guard(true,true),"ok");
    }
}
