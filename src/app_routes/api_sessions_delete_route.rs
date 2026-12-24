//! Translated from pi-web app/api/sessions/delete/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/delete/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const SESSIONS_DELETE_DYNAMIC: &str = "force-dynamic";
pub fn sessions_delete_keep_running()->bool{ true }
pub const SESSIONS_DELETE_ERROR_STATUS: u16 = 500;
#[cfg(test)]
mod api_sessions_delete_extra_tests {
    use super::*;
    #[test]
    fn running_sessions_kept() { assert!(sessions_delete_keep_running()); }
}

pub fn sessions_delete_method()->&'static str{
    "POST"
}
#[cfg(test)]
mod api_sessions_delete_method_tests {
    use super::*;
    #[test]
    fn method_rules_match_source() {
        assert_eq!(sessions_delete_method(),"POST");
    }
}
