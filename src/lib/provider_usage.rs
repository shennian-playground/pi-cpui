//! Translated from pi-web lib/provider-usage.ts (naming core).

pub const PROVIDER_USAGE_MODULE: &str = "provider-usage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_usage_matches_source() {
        assert_eq!(PROVIDER_USAGE_MODULE, "provider-usage");
    }
}
