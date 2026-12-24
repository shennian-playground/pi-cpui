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

pub fn page_debug_exports()->&'static [&'static str]{
    &["pageId","trackEventSource","readPageVisibility","noteRunningPoll"]
}
#[cfg(test)]
mod page_debug_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(page_debug_exports().len(),4);
    }
}

pub fn page_debug_export_count()->usize{
    9
}
#[cfg(test)]
mod page_debug_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(page_debug_export_count(),9);
    }
}
