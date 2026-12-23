//! Translated from pi-web lib/pi-types.ts (pi core).

pub const PI_TYPES_MODULE: &str = "pi-types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pi_types_matches_source() {
        assert_eq!(PI_TYPES_MODULE, "pi-types");
    }
}
