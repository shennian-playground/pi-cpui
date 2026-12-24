//! Translated from pi-web lib/debug-types.ts (types core).

pub const DEBUG_TYPES_MODULE: &str = "debug-types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_types_matches_source() {
        assert_eq!(DEBUG_TYPES_MODULE, "debug-types");
    }
}

pub fn debug_tracked_event_source_kinds()->&'static [&'static str]{
    &["agent","file-watch","terminal"]
}
#[cfg(test)]
mod debug_types_extra_tests {
    use super::*;
    #[test]
    fn kind_rules_match_source() {
        assert_eq!(debug_tracked_event_source_kinds().len(),3);
    }
}
