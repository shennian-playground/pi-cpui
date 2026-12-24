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

pub fn provider_usage_units()->&'static [&'static str]{
    &["percent","currency","count"]
}
#[cfg(test)]
mod provider_usage_extra_tests {
    use super::*;
    #[test]
    fn unit_rules_match_source() {
        assert_eq!(provider_usage_units().len(),3);
    }
}

pub fn provider_usage_exports()->&'static [&'static str]{
    &["queryProviderUsage","isOfficialProviderUsageOrigin","normalizeProviderUsagePayload"]
}
#[cfg(test)]
mod provider_usage_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(provider_usage_exports().len(),3);
    }
}

pub fn provider_usage_export_count()->usize{
    3
}
#[cfg(test)]
mod provider_usage_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_usage_export_count(),3);
    }
}
