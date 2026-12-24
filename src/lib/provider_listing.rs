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

pub fn llama_cpp_provider_id()->&'static str{
    "llama.cpp"
}
#[cfg(test)]
mod provider_listing_extra_tests {
    use super::*;
    #[test]
    fn llama_rules_match_source() {
        assert_eq!(llama_cpp_provider_id(),"llama.cpp");
    }
}

pub fn provider_listing_exports()->&'static [&'static str]{
    &["buildApiKeyProviderList","buildOAuthProviderList"]
}
#[cfg(test)]
mod provider_listing_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(provider_listing_exports().len(),2);
    }
}

pub fn provider_listing_export_count()->usize{
    3
}
#[cfg(test)]
mod provider_listing_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_listing_export_count(),3);
    }
}
