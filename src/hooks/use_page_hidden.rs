//! Translated from pi-web hooks/usePageHidden.ts (timing core).

pub const HIDDEN_PAGE_GRACE_MS: u64 = 30_000;

pub fn page_hidden_for(hidden_ms: u64, grace_ms: u64) -> bool {
    hidden_ms >= grace_ms
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_hidden_matches_source() {
        assert!(page_hidden_for(30_000, HIDDEN_PAGE_GRACE_MS));
    }
}


pub fn page_is_hidden(visibility_state:&str)->bool{
    visibility_state=="hidden"
}
#[cfg(test)]
mod use_page_hidden_extra_tests {
    use super::*;
    #[test]
    fn hidden_rules_match_source() {
        assert!(page_is_hidden("hidden"));
        assert!(!page_is_hidden("visible"));
    }
}
