//! Translated from pi-web lib/page-stream-registry.ts (page core).

pub const PAGE_STREAM_REGISTRY_MODULE: &str = "page-stream-registry";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_stream_registry_matches_source() {
        assert_eq!(PAGE_STREAM_REGISTRY_MODULE, "page-stream-registry");
    }
}
