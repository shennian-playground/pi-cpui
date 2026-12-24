//! Translated from pi-web lib/session-reference.ts (session core).

pub const SESSION_REFERENCE_TAG: &str = "session-reference";
pub const TOTAL_REFERENCE_MAX_CHARS: usize = 60_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_reference_matches_source() {
        assert_eq!(SESSION_REFERENCE_TAG, "session-reference");
        assert_eq!(TOTAL_REFERENCE_MAX_CHARS, 60000);
    }
}

pub fn session_reference_tag()->&'static str{
    "session-reference"
}
#[cfg(test)]
mod session_reference_extra_tests {
    use super::*;
    #[test]
    fn tag_rules_match_source() {
        assert_eq!(session_reference_tag(),"session-reference");
    }
}
