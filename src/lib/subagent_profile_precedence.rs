//! Translated from pi-web lib/subagent-profile-precedence.ts, function by function.
//!
//! Which of two subagent profiles of the same name wins: the broader scope, so the
//! Settings row for an overridden profile can say so.

/// `SUBAGENT_SCOPE_PRIORITY`: the wider scope wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentScope {
    Builtin,
    Global,
    Workspace,
    Project,
}

impl SubagentScope {
    pub fn priority(self) -> u8 {
        match self {
            SubagentScope::Builtin => 0,
            SubagentScope::Global => 1,
            SubagentScope::Workspace => 2,
            SubagentScope::Project => 3,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SubagentScope::Builtin => "builtin",
            SubagentScope::Global => "global",
            SubagentScope::Workspace => "workspace",
            SubagentScope::Project => "project",
        }
    }
}

/// `Pick<SubagentProfile, "name" | "scope">`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileRef {
    pub name: String,
    pub scope: SubagentScope,
}

impl ProfileRef {
    pub fn new(name: &str, scope: SubagentScope) -> Self {
        Self {
            name: name.to_string(),
            scope,
        }
    }
}

/// `isSubagentProfileOverridden()`: another profile of the same name (compared
/// case-insensitively) has a wider scope.
pub fn is_subagent_profile_overridden(profile: &ProfileRef, profiles: &[ProfileRef]) -> bool {
    let name = profile.name.to_lowercase();
    let priority = profile.scope.priority();
    profiles.iter().any(|candidate| {
        candidate.name.to_lowercase() == name && candidate.scope.priority() > priority
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scope_priorities_match_the_source() {
        assert_eq!(SubagentScope::Builtin.priority(), 0);
        assert_eq!(SubagentScope::Global.priority(), 1);
        assert_eq!(SubagentScope::Workspace.priority(), 2);
        assert_eq!(SubagentScope::Project.priority(), 3);
        assert_eq!(SubagentScope::Project.as_str(), "project");
    }

    #[test]
    fn a_wider_profile_of_the_same_name_overrides_a_narrower_one() {
        let profiles = vec![
            ProfileRef::new("Review", SubagentScope::Global),
            ProfileRef::new("review", SubagentScope::Project),
        ];
        assert!(is_subagent_profile_overridden(
            &ProfileRef::new("REVIEW", SubagentScope::Global),
            &profiles
        ));
        assert!(!is_subagent_profile_overridden(
            &ProfileRef::new("review", SubagentScope::Project),
            &profiles
        ));
        assert!(!is_subagent_profile_overridden(
            &ProfileRef::new("other", SubagentScope::Builtin),
            &profiles
        ));
        assert!(!is_subagent_profile_overridden(
            &ProfileRef::new("review", SubagentScope::Builtin),
            &[]
        ));
    }
}
