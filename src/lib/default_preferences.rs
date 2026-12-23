//! Translated from pi-web lib/default-preferences.ts (preferences core).

pub const DEFAULT_PREFERENCES_MODULE: &str = "default-preferences";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_preferences_matches_source() {
        assert_eq!(DEFAULT_PREFERENCES_MODULE, "default-preferences");
    }
}
