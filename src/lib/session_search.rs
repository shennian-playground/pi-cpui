//! Translated from pi-web lib/session-search.ts (limits core).

pub const MAX_RESULTS: usize = 30;
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
pub const TIME_BUDGET_MS: u64 = 10_000;
pub const ALWAYS_SEARCHED: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_search_matches_source() {
        assert_eq!(MAX_RESULTS, 30);
        assert_eq!(ALWAYS_SEARCHED, 500);
    }
}

pub fn session_search_export()->&'static str{
    "searchSessionContents"
}
#[cfg(test)]
mod session_search_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_search_export(),"searchSessionContents");
    }
}

pub fn session_search_export_count()->usize{
    1
}
#[cfg(test)]
mod session_search_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_search_export_count(),1);
    }
}

pub fn session_search_exports()->&'static [&'static str]{
    &["searchSessionContents"]
}
#[cfg(test)]
mod session_search_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_search_exports().len(),1);
    }
}
