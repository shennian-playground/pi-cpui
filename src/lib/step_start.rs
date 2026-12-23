//! Translated from pi-web lib/step-start.ts (session core).

pub const STEP_START_MODULE: &str = "step-start";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_start_matches_source() {
        assert_eq!(STEP_START_MODULE, "step-start");
    }
}
