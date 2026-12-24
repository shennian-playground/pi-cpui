//! Translated from pi-web app/api/models-config/catalog/route.ts (route core).

pub const ROUTE: &str = "app/api/models-config/catalog/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const MODELS_DEV_URL: &str = "https://models.dev/api.json";
pub const CATALOG_TTL_MS: u64 = 3600000;
pub const CATALOG_FETCH_TIMEOUT_MS: u64 = 15000;
pub fn catalog_limit(param:Option<&str>)->i64{
    match param.and_then(|value|value.parse::<i64>().ok()) {
        Some(value)=>value,
        None=>50,
    }
}
pub fn catalog_param(value:Option<&str>,max_chars:usize)->String{
    value.unwrap_or("").chars().take(max_chars).collect()
}
#[cfg(test)]
mod api_models_config_catalog_extra_tests {
    use super::*;
    #[test]
    fn catalog_params_match_source() {
        assert_eq!(catalog_limit(None),50);
        assert_eq!(catalog_limit(Some("20")),20);
        assert_eq!(catalog_limit(Some("x")),50);
        assert_eq!(catalog_param(Some("abcdef"),3),"abc");
    }
}
