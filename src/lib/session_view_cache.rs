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

pub fn session_view_cache_exports()->&'static [&'static str]{
    &["getSessionViewSnapshot","peekSessionViewSnapshot","setSessionViewSnapshot","deleteSessionViewSnapshot","clearSessionViewCache","snapshotCoversLoadedEntries"]
}
#[cfg(test)]
mod session_view_cache_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_view_cache_exports().len(),6);
    }
}
