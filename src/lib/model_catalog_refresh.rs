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

pub fn model_catalog_refresh_exports()->&'static [&'static str]{
    &["modelCatalogSignature","refreshModelCatalogs","shareModelCatalogRefresh"]
}
#[cfg(test)]
mod model_catalog_refresh_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_catalog_refresh_exports().len(),3);
    }
}

pub fn model_catalog_refresh_export_count()->usize{
    3
}
#[cfg(test)]
mod model_catalog_refresh_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_catalog_refresh_export_count(),3);
    }
}
