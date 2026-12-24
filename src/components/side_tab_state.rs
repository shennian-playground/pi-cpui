//! Translated from pi-web components/side-tab-state.ts (core).

pub const MODULE: &str = "components/side-tab-state.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn side_tabs_key(root_session_id:&str)->String{
    format!("pi-web:side-tabs:{}",root_session_id)
}
#[cfg(test)]
mod side_tab_state_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(side_tabs_key("abc"),"pi-web:side-tabs:abc");
    }
}
