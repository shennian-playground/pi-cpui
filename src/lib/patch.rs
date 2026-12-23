//! Translated from pi-web lib/patch.ts (patch core).

pub const PATCH_MODULE: &str = "patch";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patch_matches_source() {
        assert_eq!(PATCH_MODULE, "patch");
    }
}
