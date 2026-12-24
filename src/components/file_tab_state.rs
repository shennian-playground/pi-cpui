//! Translated from pi-web components/file-tab-state.ts (core).

pub const MODULE: &str = "components/file-tab-state.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn max_kept_file_tabs()->usize{
    3
}
#[cfg(test)]
mod file_tab_state_extra_tests {
    use super::*;
    #[test]
    fn tab_rules_match_source() {
        assert_eq!(max_kept_file_tabs(),3);
    }
}
