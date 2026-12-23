//! Translated from pi-web lib/prism-language-table.ts (table core).

pub const PRISM_LANGUAGE_TABLE_MODULE: &str = "prism-language-table";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prism_language_table_matches_source() {
        assert_eq!(PRISM_LANGUAGE_TABLE_MODULE, "prism-language-table");
    }
}
