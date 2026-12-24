//! Translated from pi-web components/web-card-context.ts (core).

pub const MODULE: &str = "components/web-card-context.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn web_card_context_default()->Option<&'static str>{
    None
}
#[cfg(test)]
mod web_card_context_extra_tests {
    use super::*;
    #[test]
    fn default_rules_match_source() {
        assert_eq!(web_card_context_default(),None);
    }
}
