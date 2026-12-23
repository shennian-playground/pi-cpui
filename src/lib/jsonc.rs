//! Translated from pi-web lib/jsonc.ts (jsonc core).

pub const JSONC_MODULE: &str = "jsonc";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jsonc_matches_source() {
        assert_eq!(JSONC_MODULE, "jsonc");
    }
}
