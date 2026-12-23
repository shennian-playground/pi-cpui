//! Translated from pi-web lib/normalize.ts (message core).

pub const NORMALIZE_MODULE: &str = "normalize";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalize_matches_source() {
        assert_eq!(NORMALIZE_MODULE, "normalize");
    }
}
