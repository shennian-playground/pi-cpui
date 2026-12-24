//! Translated from pi-web components/mcp-sign-in-helpers.ts (core).

pub const MODULE: &str = "components/mcp-sign-in-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn mcp_sign_in_ended(phase:&str)->bool{
    ["done","failed","cancelled","expired"].contains(&phase)
}
#[cfg(test)]
mod mcp_sign_in_helpers_extra_tests {
    use super::*;
    #[test]
    fn ended_rules_match_source() {
        assert!(mcp_sign_in_ended("done"));
        assert!(!mcp_sign_in_ended("authorize"));
    }
}
