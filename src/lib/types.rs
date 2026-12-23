//! Translated from pi-web lib/types.ts (session core).

pub const TYPES_MODULE: &str = "types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn types_matches_source() {
        assert_eq!(TYPES_MODULE, "types");
    }
}
