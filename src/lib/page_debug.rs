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
