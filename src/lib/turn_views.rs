//! Translated from pi-web lib/turn-views.ts (session core).

pub const TURN_VIEWS_MODULE: &str = "turn-views";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_views_matches_source() {
        assert_eq!(TURN_VIEWS_MODULE, "turn-views");
    }
}
