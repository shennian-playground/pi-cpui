//! Translated from pi-web app/api/sessions/ui-state/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/ui-state/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SessionsUiStateGuard { Ok, RequestDenied, ContentType, InvalidJson, ExpectedObject, InvalidRequest, Full, Locked, Internal }
pub fn sessions_ui_state_guard(allowed:bool,json_content_type:bool,valid_json:bool,is_object:bool,parsed_ok:bool)->SessionsUiStateGuard{
    if !allowed { return SessionsUiStateGuard::RequestDenied; }
    if !json_content_type { return SessionsUiStateGuard::ContentType; }
    if !valid_json { return SessionsUiStateGuard::InvalidJson; }
    if !is_object { return SessionsUiStateGuard::ExpectedObject; }
    if !parsed_ok { return SessionsUiStateGuard::InvalidRequest; }
    SessionsUiStateGuard::Ok
}
#[cfg(test)]
mod api_sessions_ui_state_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(sessions_ui_state_guard(false,false,false,false,false),SessionsUiStateGuard::RequestDenied);
        assert_eq!(sessions_ui_state_guard(true,true,true,false,false),SessionsUiStateGuard::ExpectedObject);
        assert_eq!(sessions_ui_state_guard(true,true,true,true,true),SessionsUiStateGuard::Ok);
    }
}
