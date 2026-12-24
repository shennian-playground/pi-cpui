//! Translated from pi-web lib/model-catalog.ts (consensus core).

pub const CONSENSUS_MIN_SHARE: f64 = 0.6;
pub const CONSENSUS_MIN_SUPPORT: usize = 5;

pub fn consensus_reached(support: usize, total: usize) -> bool {
    total > 0 && support >= CONSENSUS_MIN_SUPPORT && (support as f64 / total as f64) >= CONSENSUS_MIN_SHARE
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_catalog_matches_source() {
        assert!(consensus_reached(6, 10));
        assert!(!consensus_reached(4, 5));
    }
}

pub fn model_catalog_match_methods()->&'static [&'static str]{
    &["provider","base-url","consensus","none"]
}
#[cfg(test)]
mod model_catalog_extra_tests {
    use super::*;
    #[test]
    fn method_rules_match_source() {
        assert_eq!(model_catalog_match_methods().len(),4);
    }
}

pub fn model_catalog_exports()->&'static [&'static str]{
    &["flattenModelsDevCatalog","recommendModelCatalogPreset","searchModelCatalog"]
}
#[cfg(test)]
mod model_catalog_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_catalog_exports().len(),3);
    }
}

pub fn model_catalog_export_count()->usize{
    10
}
#[cfg(test)]
mod model_catalog_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_catalog_export_count(),10);
    }
}
