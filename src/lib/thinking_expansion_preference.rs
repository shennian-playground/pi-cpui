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

// full logic

pub const THINKING_EXPANDED_STORAGE_KEY: &str = "pi-thinking-expanded";
pub fn is_thinking_expanded_by_default(stored: Option<&str>) -> bool { stored == Some("true") }
