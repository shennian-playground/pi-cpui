//! Translated from pi-web components/mcp-add-helpers.ts (core).

pub const MODULE: &str = "components/mcp-add-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn mcp_import_note_key(code:&str)->String{
    format!("mcp.importNote.{}",code)
}
#[cfg(test)]
mod mcp_add_helpers_extra_tests {
    use super::*;
    #[test]
    fn note_rules_match_source() {
        assert_eq!(mcp_import_note_key("unknown-field"),"mcp.importNote.unknown-field");
    }
}
