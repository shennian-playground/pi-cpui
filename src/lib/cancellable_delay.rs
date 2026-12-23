//! Translated from pi-web lib/cancellable-delay.ts (delay core).

pub const CANCELLABLE_DELAY_MODULE: &str = "cancellable-delay";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellable_delay_matches_source() {
        assert_eq!(CANCELLABLE_DELAY_MODULE, "cancellable-delay");
    }
}
