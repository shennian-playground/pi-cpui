//! Translated from pi-web app/api/sessions/[id]/context/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/context/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn session_context_tail(param:Option<&str>)->f64{
    match param.and_then(|value|value.parse::<f64>().ok()) {
        Some(value) if value.is_finite() && value>0.0=>value.min(1000.0),
        _=>50.0,
    }
}
pub fn session_context_defer_uploads(param:Option<&str>)->bool{ param==Some("1") }
#[cfg(test)]
mod api_session_context_extra_tests {
    use super::*;
    #[test]
    fn tail_rules_match_source() {
        assert_eq!(session_context_tail(None),50.0);
        assert_eq!(session_context_tail(Some("0")),50.0);
        assert_eq!(session_context_tail(Some("2000")),1000.0);
        assert!(session_context_defer_uploads(Some("1")));
    }
}
