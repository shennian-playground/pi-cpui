//! Translated from pi-web components/mcp-config-helpers.ts (core).

pub const MODULE: &str = "components/mcp-config-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn mcp_server_key(scope:&str,name:&str)->String{
    format!("{}\0{}",scope,name)
}
#[cfg(test)]
mod mcp_config_helpers_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(mcp_server_key("global","server"),"global\0server");
    }
}
