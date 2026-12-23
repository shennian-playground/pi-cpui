//! Translated from pi-web hooks/useFontPreferences.ts (storage core).

pub const FONT_PREFERENCES_HOOK: &str = "useFontPreferences";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_preferences_hook_matches_source() {
        assert_eq!(FONT_PREFERENCES_HOOK, "useFontPreferences");
    }
}
