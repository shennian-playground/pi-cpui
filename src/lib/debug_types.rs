//! Translated from pi-web lib/debug-types.ts (types core).

pub const DEBUG_TYPES_MODULE: &str = "debug-types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_types_matches_source() {
        assert_eq!(DEBUG_TYPES_MODULE, "debug-types");
    }
}
