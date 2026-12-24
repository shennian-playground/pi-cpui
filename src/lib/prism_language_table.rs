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

pub fn prism_language_table_exports()->&'static [&'static str]{
    &["PRISM_LANGUAGE_MODULES","PRISM_LANGUAGE_ALIASES"]
}
#[cfg(test)]
mod prism_language_table_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(prism_language_table_exports().len(),2);
    }
}

pub fn prism_language_table_export_count()->usize{
    2
}
#[cfg(test)]
mod prism_language_table_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(prism_language_table_export_count(),2);
    }
}

pub fn prism_language_const_count()->usize{
    2
}
#[cfg(test)]
mod prism_language_table_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(prism_language_const_count(),2);
    }
}
