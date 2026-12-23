//! Translated from pi-web lib/session-view-cache.ts (session core).

pub const SESSION_VIEW_CACHE_MODULE: &str = "session-view-cache";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_view_cache_matches_source() {
        assert_eq!(SESSION_VIEW_CACHE_MODULE, "session-view-cache");
    }
}
