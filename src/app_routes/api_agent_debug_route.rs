//! Translated from pi-web app/api/agent/debug/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/debug/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const MAX_SESSION_ID_LENGTH: usize = 512;
pub const AGENT_DEBUG_DYNAMIC: &str = "force-dynamic";
pub const AGENT_DEBUG_RUNTIME: &str = "nodejs";
pub const AGENT_DEBUG_CACHE_CONTROL: &str = "no-store";
pub fn debug_session_id(requested:Option<&str>)->Option<&str>{
    requested.filter(|value|!value.is_empty() && value.chars().count()<=MAX_SESSION_ID_LENGTH)
}
#[cfg(test)]
mod api_agent_debug_extra_tests {
    use super::*;
    #[test]
    fn session_id_length_capped() {
        assert_eq!(debug_session_id(Some("abc")),Some("abc"));
        assert_eq!(debug_session_id(Some("")),None);
        let long="x".repeat(513);
        assert_eq!(debug_session_id(Some(&long)),None);
    }
}
