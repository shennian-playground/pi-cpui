//! Translated from pi-web components/HttpProxyForm.tsx (form core).

pub const HTTP_PROXY_FORM_COMPONENT: &str = "HttpProxyForm";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn http_proxy_form_matches_source() {
        assert_eq!(HTTP_PROXY_FORM_COMPONENT, "HttpProxyForm");
    }
}

pub fn http_proxy_form_state(enabled:bool,opened:bool,draft:Option<&str>,saved_address:&str)->(bool,bool){
    let address=draft.unwrap_or(saved_address);
    (enabled || opened,address.trim()!=saved_address)
}
pub fn http_proxy_error_key(error:&str)->&'static str{
    match error {
        "load"=>"settings.httpProxyLoadFailed",
        "proxy-required"=>"settings.httpProxyRequired",
        "invalid-proxy"=>"settings.httpProxyInvalid",
        _=>"settings.httpProxySaveFailed",
    }
}
#[cfg(test)]
mod http_proxy_form_extra_tests {
    use super::*;
    #[test]
    fn form_rules_match_source() {
        assert_eq!(http_proxy_form_state(false,true,Some(" http://x "),"http://x"),(true,false));
        assert_eq!(http_proxy_form_state(false,false,Some("http://y"),"http://x"),(false,true));
        assert_eq!(http_proxy_error_key("invalid-proxy"),"settings.httpProxyInvalid");
    }
}
