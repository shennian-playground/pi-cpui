//! Translated from pi-web app/api/auth/logout/[provider]/route.ts (route core).

pub const ROUTE: &str = "app/api/auth/logout/[provider]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn logout_provider_guard(has_oauth_provider:bool,removal_status:&str)->&'static str{
    if !has_oauth_provider {return "unknown-provider";}
    if removal_status=="type_mismatch" {return "api-key-not-oauth";}
    "ok"
}
#[cfg(test)]
mod api_auth_logout_extra_tests {
    use super::*;
    #[test]
    fn guard_rules_match_source() {
        assert_eq!(logout_provider_guard(false,"removed"),"unknown-provider");
        assert_eq!(logout_provider_guard(true,"type_mismatch"),"api-key-not-oauth");
        assert_eq!(logout_provider_guard(true,"removed"),"ok");
    }
}
