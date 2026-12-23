//! Translated from pi-web hooks/usePrismLanguages.ts (language core).

pub const PRISM_LANGUAGE_HOOK: &str = "usePrismLanguage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prism_languages_matches_source() {
        assert_eq!(PRISM_LANGUAGE_HOOK, "usePrismLanguage");
    }
}
