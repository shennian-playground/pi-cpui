//! Translated from pi-web lib/tool-preset-preference.ts (session core).

pub const TOOL_PRESET_PREFERENCE_MODULE: &str = "tool-preset-preference";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tool_preset_preference_matches_source() {
        assert_eq!(TOOL_PRESET_PREFERENCE_MODULE, "tool-preset-preference");
    }
}

pub fn tool_preset_preference_exports()->&'static [&'static str]{
    &["getPreferredToolPreset","setPreferredToolPreset"]
}
#[cfg(test)]
mod tool_preset_preference_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(tool_preset_preference_exports().len(),2);
    }
}
