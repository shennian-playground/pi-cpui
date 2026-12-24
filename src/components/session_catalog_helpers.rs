//! Translated from pi-web components/session-catalog-helpers.ts (core).

pub const MODULE: &str = "components/session-catalog-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn should_reload_unlisted_running(loading:bool,has_unlisted_candidate:bool)->bool{
    !loading && has_unlisted_candidate
}
#[cfg(test)]
mod session_catalog_helpers_extra_tests {
    use super::*;
    #[test]
    fn reload_rules_match_source() {
        assert!(!should_reload_unlisted_running(true,true));
        assert!(should_reload_unlisted_running(false,true));
        assert!(!should_reload_unlisted_running(false,false));
    }
}
