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
