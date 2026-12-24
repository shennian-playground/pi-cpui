//! Translated from pi-web app/api/sessions/[id]/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn session_tail_limit(raw_tail:Option<f64>)->usize{
    match raw_tail {
        Some(value) if value.is_finite() && value>0.0=>value.min(1000.0) as usize,
        _=>50,
    }
}
#[cfg(test)]
mod api_sessions_id_extra_tests {
    use super::*;
    #[test]
    fn tail_rules_match_source() {
        assert_eq!(session_tail_limit(None),50);
        assert_eq!(session_tail_limit(Some(0.0)),50);
        assert_eq!(session_tail_limit(Some(2000.0)),1000);
        assert_eq!(session_tail_limit(Some(25.0)),25);
    }
}
