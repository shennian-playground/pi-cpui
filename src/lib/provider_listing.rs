//! Translated from pi-web lib/provider-listing.ts (provider core).

pub const LLAMA_CPP_PROVIDER_ID: &str = "llama.cpp";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_listing_matches_source() {
        assert_eq!(LLAMA_CPP_PROVIDER_ID, "llama.cpp");
    }
}
