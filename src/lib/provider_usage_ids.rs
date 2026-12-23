//! Translated from pi-web lib/provider-usage-ids.ts (provider core).

pub const PROVIDER_USAGE_IDS_MODULE: &str = "provider-usage-ids";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_usage_ids_matches_source() {
        assert_eq!(PROVIDER_USAGE_IDS_MODULE, "provider-usage-ids");
    }
}
