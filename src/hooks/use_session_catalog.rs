//! Translated from pi-web hooks/useSessionCatalog.ts (timing core).

pub const RUNNING_SESSIONS_POLL_MS: u64 = 2500;
pub const SESSION_DETAILS_HYDRATION_DELAY_MS: u64 = 750;
pub const INITIAL_SUMMARY_WAIT_MS: u64 = 15_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_catalog_matches_source() {
        assert_eq!(RUNNING_SESSIONS_POLL_MS, 2500);
    }
}

pub fn session_list_url(summary:bool,force:bool)->&'static str{
    if summary { return "/api/sessions?summary=1"; }
    if force { return "/api/sessions?force=1"; }
    "/api/sessions"
}
pub fn same_session_ids(previous:&[String],ids:&[String])->bool{
    let mut previous_sorted:Vec<&str>=previous.iter().map(|id|id.as_str()).collect();
    let mut ids_sorted:Vec<&str>=ids.iter().map(|id|id.as_str()).collect();
    previous_sorted.sort();
    previous_sorted.dedup();
    ids_sorted.sort();
    ids_sorted.dedup();
    previous_sorted==ids_sorted
}
#[cfg(test)]
mod use_session_catalog_extra_tests {
    use super::*;
    #[test]
    fn catalog_rules_match_source() {
        assert_eq!(session_list_url(true,true),"/api/sessions?summary=1");
        assert_eq!(session_list_url(false,true),"/api/sessions?force=1");
        assert!(same_session_ids(&["a".into(),"b".into()],&["b".into(),"a".into(),"a".into()]));
        assert!(!same_session_ids(&["a".into()],&["b".into()]));
    }
}
