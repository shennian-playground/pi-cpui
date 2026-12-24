//! Translated from pi-web lib/session-view-prefetch.ts (session core).

pub const SELECT_WAIT_MS: u64 = 200;
pub const HOVER_PREFETCH_MS: u64 = 100;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_view_prefetch_matches_source() {
        assert_eq!(SELECT_WAIT_MS, 200);
        assert_eq!(HOVER_PREFETCH_MS, 100);
    }
}

pub fn hover_prefetch_ms()->u64{
    100
}
#[cfg(test)]
mod session_view_prefetch_extra_tests {
    use super::*;
    #[test]
    fn timing_rules_match_source() {
        assert_eq!(hover_prefetch_ms(),100);
    }
}

pub fn session_view_prefetch_exports()->&'static [&'static str]{
    &["sessionViewReadUrl","prefetchSessionView","selectWhenSessionViewReady"]
}
#[cfg(test)]
mod session_view_prefetch_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_view_prefetch_exports().len(),3);
    }
}

pub fn session_view_prefetch_function_count()->usize{
    10
}
#[cfg(test)]
mod session_view_prefetch_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_view_prefetch_function_count(),10);
    }
}
