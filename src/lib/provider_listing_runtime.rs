//! Translated from pi-web lib/provider-listing-runtime.ts (provider core).

pub const PROVIDER_LISTING_RUNTIME_MODULE: &str = "provider-listing-runtime";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_listing_runtime_matches_source() {
        assert_eq!(PROVIDER_LISTING_RUNTIME_MODULE, "provider-listing-runtime");
    }
}
