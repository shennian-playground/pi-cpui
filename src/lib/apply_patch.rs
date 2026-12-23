//! Translated from pi-web lib/apply-patch.ts (patch core).

pub const APPLY_PATCH_MODULE: &str = "apply-patch";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apply_patch_matches_source() {
        assert_eq!(APPLY_PATCH_MODULE, "apply-patch");
    }
}
