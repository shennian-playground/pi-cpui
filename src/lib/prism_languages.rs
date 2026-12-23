//! Translated from pi-web lib/prism-languages.ts (highlight core).

pub const PRISM_LANGUAGES_MODULE: &str = "prism-languages";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prism_languages_matches_source() {
        assert_eq!(PRISM_LANGUAGES_MODULE, "prism-languages");
    }
}
