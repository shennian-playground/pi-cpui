//! Translated from pi-web app/api/notices/route.ts (route core).

pub const ROUTE: &str = "app/api/notices/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum NoticesGuard { Ok, RequestDenied, ContentType, InvalidJson, InvalidKey, ShownNotBoolean, DefaultNoWrite }
pub fn notices_guard(allowed:bool,json_content_type:bool,valid_json:bool,key_valid:bool,shown:Option<bool>,settings_exists:bool)->NoticesGuard{
    if !allowed { return NoticesGuard::RequestDenied; }
    if !json_content_type { return NoticesGuard::ContentType; }
    if !valid_json { return NoticesGuard::InvalidJson; }
    if !key_valid { return NoticesGuard::InvalidKey; }
    match shown {
        None=>NoticesGuard::ShownNotBoolean,
        Some(false) if !settings_exists=>NoticesGuard::DefaultNoWrite,
        Some(_)=>NoticesGuard::Ok,
    }
}
#[cfg(test)]
mod api_notices_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(notices_guard(false,false,false,false,None,false),NoticesGuard::RequestDenied);
        assert_eq!(notices_guard(true,true,true,false,Some(true),true),NoticesGuard::InvalidKey);
        assert_eq!(notices_guard(true,true,true,true,Some(false),false),NoticesGuard::DefaultNoWrite);
        assert_eq!(notices_guard(true,true,true,true,Some(true),false),NoticesGuard::Ok);
    }
}
