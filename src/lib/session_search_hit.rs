//! Translated from pi-web lib/session-search-hit.ts (session core).

pub const SESSION_SEARCH_HIT_MODULE: &str = "session-search-hit";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_search_hit_matches_source() {
        assert_eq!(SESSION_SEARCH_HIT_MODULE, "session-search-hit");
    }
}
