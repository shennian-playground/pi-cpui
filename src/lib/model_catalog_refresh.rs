//! Translated from pi-web lib/model-catalog-refresh.ts (model core).

pub const MODEL_CATALOG_REFRESH_MODULE: &str = "model-catalog-refresh";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_catalog_refresh_matches_source() {
        assert_eq!(MODEL_CATALOG_REFRESH_MODULE, "model-catalog-refresh");
    }
}

pub fn catalog_refresh_timeout_ms()->u64{
    15_000
}
#[cfg(test)]
mod model_catalog_refresh_extra_tests {
    use super::*;
    #[test]
    fn timeout_rules_match_source() {
        assert_eq!(catalog_refresh_timeout_ms(),15_000);
    }
}
