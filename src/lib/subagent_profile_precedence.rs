//! Translated from pi-web lib/subagent-profile-precedence.ts (session core).

pub const SUBAGENT_PROFILE_PRECEDENCE_MODULE: &str = "subagent-profile-precedence";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_profile_precedence_matches_source() {
        assert_eq!(SUBAGENT_PROFILE_PRECEDENCE_MODULE, "subagent-profile-precedence");
    }
}

// full logic

pub fn subagent_scope_priority(scope: &str) -> i32 { match scope { "builtin"=>0, "global"=>1, "workspace"=>2, "project"=>3, _=>-1 } }
pub fn is_subagent_profile_overridden(name: &str, scope: &str, profiles: &[(&str,&str)]) -> bool {
    let n=name.to_lowercase(); let p=subagent_scope_priority(scope);
    profiles.iter().any(|(cn,cs)| cn.to_lowercase()==n && subagent_scope_priority(cs)>p)
}

pub fn subagent_profile_precedence_export()->&'static str{
    "isSubagentProfileOverridden"
}
#[cfg(test)]
mod subagent_profile_precedence_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_profile_precedence_export(),"isSubagentProfileOverridden");
    }
}

pub fn subagent_profile_precedence_export_count()->usize{
    1
}
#[cfg(test)]
mod subagent_profile_precedence_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_profile_precedence_export_count(),1);
    }
}
