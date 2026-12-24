//! Translated from pi-web app/api/skills/check/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/check/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn skills_check_scope(scope:Option<&str>)->Option<&str>{
    match scope {
        Some("global")=>Some("global"),
        Some("project")=>Some("project"),
        _=>None,
    }
}
pub fn skills_check_pair_valid(package:Option<&str>,scope:Option<&str>)->bool{
    let package=package.filter(|value|!value.is_empty());
    let scope=skills_check_scope(scope);
    package.is_some()==scope.is_some()
}
#[cfg(test)]
mod api_skills_check_extra_tests {
    use super::*;
    #[test]
    fn pair_rules_match_source() {
        assert!(skills_check_pair_valid(None,None));
        assert!(skills_check_pair_valid(Some("pkg"),Some("global")));
        assert!(!skills_check_pair_valid(Some("pkg"),None));
        assert!(!skills_check_pair_valid(None,Some("project")));
    }
}
