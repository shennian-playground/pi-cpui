//! Translated from pi-web app/api/sessions/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SessionsListMode { Summary, AllForce, AllCached }
pub fn sessions_list_mode(force:Option<&str>,summary:Option<&str>)->SessionsListMode{
    if summary==Some("1") { return SessionsListMode::Summary; }
    if force==Some("1") { return SessionsListMode::AllForce; }
    SessionsListMode::AllCached
}
#[cfg(test)]
mod api_sessions_extra_tests {
    use super::*;
    #[test]
    fn mode_rules_match_source() {
        assert_eq!(sessions_list_mode(Some("1"),Some("1")),SessionsListMode::Summary);
        assert_eq!(sessions_list_mode(Some("1"),None),SessionsListMode::AllForce);
        assert_eq!(sessions_list_mode(Some("true"),Some("0")),SessionsListMode::AllCached);
    }
}
