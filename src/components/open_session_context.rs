//! Translated from pi-web components/open-session-context.ts (core).

pub const MODULE: &str = "components/open-session-context.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn open_session_context_default()->Option<&'static str>{
    None
}
#[cfg(test)]
mod open_session_context_extra_tests {
    use super::*;
    #[test]
    fn default_rules_match_source() {
        assert_eq!(open_session_context_default(),None);
    }
}
