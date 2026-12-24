//! Translated from pi-web app/api/models/refresh/route.ts (route core).

pub const ROUTE: &str = "app/api/models/refresh/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn refresh_provider(provider:Option<&str>)->Option<String>{
    provider.map(|value|value.trim()).filter(|value|!value.is_empty()).map(|value|value.to_string())
}
#[cfg(test)]
mod api_models_refresh_extra_tests {
    use super::*;
    #[test]
    fn empty_body_means_all_providers() {
        assert_eq!(refresh_provider(None),None);
        assert_eq!(refresh_provider(Some("  ")),None);
        assert_eq!(refresh_provider(Some(" openai ")),Some("openai".into()));
    }
}
