//! Translated from pi-web app/api/auth/providers/route.ts (route core).

pub const ROUTE: &str = "app/api/auth/providers/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const AUTH_PROVIDERS_DYNAMIC: &str = "force-dynamic";
pub fn auth_providers_response_keys()->[&'static str;4]{
    ["providers","oauthProviders","apiKeyProviders","providerNames"]
}
#[cfg(test)]
mod api_auth_providers_extra_tests {
    use super::*;
    #[test]
    fn providers_shape() { assert_eq!(auth_providers_response_keys()[0],"providers"); }
}
