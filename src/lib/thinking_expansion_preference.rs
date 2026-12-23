//! Translated from pi-web lib/thinking-expansion-preference.ts (session core).

pub const THINKING_EXPANDED_EVENT: &str = "pi-thinking-expanded-changed";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thinking_expansion_preference_matches_source() {
        assert_eq!(THINKING_EXPANDED_EVENT, "pi-thinking-expanded-changed");
    }
}
