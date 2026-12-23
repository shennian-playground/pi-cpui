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
