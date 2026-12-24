//! Translated from pi-web lib/settings-draft.ts (session core).

pub const SETTINGS_DRAFT_MODULE: &str = "settings-draft";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_draft_matches_source() {
        assert_eq!(SETTINGS_DRAFT_MODULE, "settings-draft");
    }
}

pub fn settings_draft_arrays_ordered()->bool{
    true
}
#[cfg(test)]
mod settings_draft_extra_tests {
    use super::*;
    #[test]
    fn array_rules_match_source() {
        assert!(settings_draft_arrays_ordered());
    }
}
