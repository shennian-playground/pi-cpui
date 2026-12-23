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
