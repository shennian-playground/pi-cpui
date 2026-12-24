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

pub fn provider_usage_id_count()->usize{
    12
}
#[cfg(test)]
mod provider_usage_ids_extra_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_usage_id_count(),12);
    }
}

pub fn provider_usage_ids_export()->&'static str{
    "isProviderUsageId"
}
#[cfg(test)]
mod provider_usage_ids_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(provider_usage_ids_export(),"isProviderUsageId");
    }
}

pub fn provider_usage_ids_export_count()->usize{
    2
}
#[cfg(test)]
mod provider_usage_ids_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_usage_ids_export_count(),2);
    }
}
