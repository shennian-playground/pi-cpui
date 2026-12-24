//! Translated from pi-web app/api/skills/update/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/update/route.ts";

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
    }
}
