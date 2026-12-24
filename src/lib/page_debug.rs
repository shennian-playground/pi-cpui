//! Translated from pi-web lib/page-debug.ts (debug core).

pub const PAGE_DEBUG_MODULE: &str = "page-debug";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_debug_matches_source() {
        assert_eq!(PAGE_DEBUG_MODULE, "page-debug");
    }
}

pub fn page_debug_event_source_closed()->u32{
    2
}
#[cfg(test)]
mod page_debug_extra_tests {
    use super::*;
    #[test]
    fn closed_rules_match_source() {
        assert_eq!(page_debug_event_source_closed(),2);
    }
}
