//! Translated from pi-web app/api/http-proxy/route.ts (route core).

pub const ROUTE: &str = "app/api/http-proxy/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum HttpProxyGuard { Ok, RequestDenied, ContentType, InvalidJson, EnabledNotBoolean, ProxyRequired, InvalidProxy }
pub fn http_proxy_guard(allowed:bool,json_content_type:bool,valid_json:bool,enabled:Option<bool>,proxy_present:bool,proxy_valid:bool)->HttpProxyGuard{
    if !allowed { return HttpProxyGuard::RequestDenied; }
    if !json_content_type { return HttpProxyGuard::ContentType; }
    if !valid_json { return HttpProxyGuard::InvalidJson; }
    match enabled {
        None=>HttpProxyGuard::EnabledNotBoolean,
        Some(false)=>HttpProxyGuard::Ok,
        Some(true) if !proxy_present=>HttpProxyGuard::ProxyRequired,
        Some(true) if !proxy_valid=>HttpProxyGuard::InvalidProxy,
        Some(true)=>HttpProxyGuard::Ok,
    }
}
pub fn http_proxy_display_address(proxy_url:Option<&str>)->Option<String>{
    let url=proxy_url?;
    let scheme_end=url.find("://")?;
    let rest=&url[scheme_end+3..];
    let host=rest.rsplit('@').next().unwrap_or(rest).split('/').next().unwrap_or("");
    Some(format!("{}//{}", &url[..scheme_end+1], host))
}
#[cfg(test)]
mod api_http_proxy_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(http_proxy_guard(true,true,true,Some(true),false,false),HttpProxyGuard::ProxyRequired);
        assert_eq!(http_proxy_guard(true,true,true,Some(true),true,false),HttpProxyGuard::InvalidProxy);
        assert_eq!(http_proxy_guard(true,true,true,Some(false),false,false),HttpProxyGuard::Ok);
        assert_eq!(http_proxy_display_address(Some("http://user:pass@127.0.0.1:7890/path")).as_deref(),Some("http://127.0.0.1:7890"));
    }
}
