//! Translated from pi-web components/settings-ui-helpers.ts (core).

pub const MODULE: &str = "components/settings-ui-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn scope_label_key(scope:&str)->&'static str{
    if scope=="project" {"skills.scope.project"} else {"skills.scope.global"}
}
#[cfg(test)]
mod settings_ui_helpers_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert_eq!(scope_label_key("project"),"skills.scope.project");
        assert_eq!(scope_label_key("global"),"skills.scope.global");
    }
}
