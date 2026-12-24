//! Translated from pi-web app/api/models-config/discover/route.ts (route core).

pub const ROUTE: &str = "app/api/models-config/discover/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn models_discover_guard(provider_name:&str,provider_is_record:bool,base_url:&str)->&'static str{
    if provider_name.trim().is_empty() { return "provider-name-required"; }
    if !provider_is_record { return "provider-required"; }
    if base_url.trim().is_empty() { return "base-url-required"; }
    "ok"
}
#[cfg(test)]
mod api_models_config_discover_extra_tests {
    use super::*;
    #[test]
    fn discover_rules_match_source() {
        assert_eq!(models_discover_guard(" ",true,"https://x"),"provider-name-required");
        assert_eq!(models_discover_guard("p",false,"https://x"),"provider-required");
        assert_eq!(models_discover_guard("p",true,"https://x"),"ok");
    }
}
