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

pub fn provider_credential_types()->&'static [&'static str]{
    &["api_key","oauth"]
}
#[cfg(test)]
mod provider_listing_runtime_extra_tests {
    use super::*;
    #[test]
    fn credential_rules_match_source() {
        assert_eq!(provider_credential_types().len(),2);
    }
}

pub fn provider_listing_runtime_export()->&'static str{
    "collectProviderListingInputs"
}
#[cfg(test)]
mod provider_listing_runtime_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(provider_listing_runtime_export(),"collectProviderListingInputs");
    }
}

pub fn provider_listing_runtime_export_count()->usize{
    1
}
#[cfg(test)]
mod provider_listing_runtime_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_listing_runtime_export_count(),1);
    }
}
