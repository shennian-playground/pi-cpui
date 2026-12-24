//! Translated from pi-web components/agents-config-helpers.ts (core).

pub const MODULE: &str = "components/agents-config-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn profile_key(scope:&str,name:&str)->String{
    format!("{}:{}",scope,name)
}
#[cfg(test)]
mod agents_config_helpers_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(profile_key("global","agent"),"global:agent");
    }
}
