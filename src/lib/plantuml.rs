//! Translated from pi-web lib/plantuml.ts (diagram core).

pub const PLANTUML_MAX_URL_LENGTH: usize = 6000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plantuml_matches_source() {
        assert_eq!(PLANTUML_MAX_URL_LENGTH, 6000);
    }
}
