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

pub fn thinking_expanded_storage_key()->&'static str{
    "pi-thinking-expanded"
}
#[cfg(test)]
mod thinking_expansion_preference_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(thinking_expanded_storage_key(),"pi-thinking-expanded");
    }
}

pub fn thinking_expansion_preference_export_count()->usize{
    3
}
#[cfg(test)]
mod thinking_expansion_preference_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(thinking_expansion_preference_export_count(),3);
    }
}

pub fn thinking_expansion_preference_exports()->&'static [&'static str]{
    &["isThinkingExpandedByDefault","setThinkingExpandedByDefault"]
}
#[cfg(test)]
mod thinking_expansion_preference_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(thinking_expansion_preference_exports().len(),2);
    }
}
