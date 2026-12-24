//! Translated from pi-web app/api/provider-usage/query/route.ts (route core).

pub const ROUTE: &str = "app/api/provider-usage/query/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ProviderUsageGuard { Allowed, Untrusted, WrongContentType, InvalidJson, UnsupportedProvider }
pub fn provider_usage_guard(request_allowed:bool,json_content_type:bool,json_valid:bool,provider_supported:bool)->ProviderUsageGuard{
    if !request_allowed { return ProviderUsageGuard::Untrusted; }
    if !json_content_type { return ProviderUsageGuard::WrongContentType; }
    if !json_valid { return ProviderUsageGuard::InvalidJson; }
    if !provider_supported { return ProviderUsageGuard::UnsupportedProvider; }
    ProviderUsageGuard::Allowed
}
pub fn provider_usage_guard_status(guard:ProviderUsageGuard)->Option<u16>{
    match guard {
        ProviderUsageGuard::Allowed=>None,
        ProviderUsageGuard::Untrusted=>Some(403),
        ProviderUsageGuard::WrongContentType=>Some(415),
        ProviderUsageGuard::InvalidJson|ProviderUsageGuard::UnsupportedProvider=>Some(400),
    }
}
pub const PROVIDER_USAGE_QUERY_FAILED_STATUS: &str = "query-failed";
pub const PROVIDER_USAGE_QUERY_FAILED_MESSAGE: &str = "The provider usage query failed.";
#[cfg(test)]
mod api_provider_usage_query_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(provider_usage_guard(false,false,false,false),ProviderUsageGuard::Untrusted);
        assert_eq!(provider_usage_guard(true,false,false,false),ProviderUsageGuard::WrongContentType);
        assert_eq!(provider_usage_guard(true,true,true,true),ProviderUsageGuard::Allowed);
    }
}
