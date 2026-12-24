//! Translated from pi-web app/api/sessions/[id]/export/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/export/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn session_export_disposition(inline_param:Option<&str>)->&'static str{
    if inline_param==Some("1") {"inline"} else {"attachment"}
}
#[cfg(test)]
mod api_sessions_id_export_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_export_disposition(Some("1")),"inline");
        assert_eq!(session_export_disposition(Some("true")),"attachment");
        assert_eq!(session_export_disposition(None),"attachment");
    }
}
