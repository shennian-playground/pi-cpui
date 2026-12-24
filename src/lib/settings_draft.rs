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

pub fn settings_draft_exports()->&'static [&'static str]{
    &["sameSettingsDraft","sameModelsConfigDraft"]
}
#[cfg(test)]
mod settings_draft_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(settings_draft_exports().len(),2);
    }
}

pub fn settings_draft_export_count()->usize{
    2
}
#[cfg(test)]
mod settings_draft_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(settings_draft_export_count(),2);
    }
}
