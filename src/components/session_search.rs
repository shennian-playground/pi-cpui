//! Translated from pi-web components/SessionSearch.tsx (numeric layout).

pub const SESSION_SEARCH_TITLE_GAP: f32 = 6.0;
pub const SESSION_SEARCH_META_MARGIN_TOP: f32 = 4.0;
pub const SESSION_SEARCH_META_GAP: f32 = 8.0;
pub const SESSION_SEARCH_META_FONT_SIZE: f32 = 10.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_search_matches_source() {
        assert_eq!(SESSION_SEARCH_META_FONT_SIZE, 10.0);
    }
}

pub const SESSION_SEARCH_DEBOUNCE_MS: u64 = 300;
pub fn session_search_status_key(failed:bool,has_response:bool,result_count:usize)->&'static str{
    if failed { return "sidebar.sessionSearchFailed"; }
    if !has_response { return "sidebar.sessionSearching"; }
    if result_count==0 { return "sidebar.sessionSearchEmpty"; }
    "sidebar.sessionSearchCount"
}
pub fn session_search_selects_side_chat(is_side:bool,session_id:&str,selected_session_id:Option<&str>)->bool{
    is_side && Some(session_id)!=selected_session_id
}
#[cfg(test)]
mod session_search_extra_tests {
    use super::*;
    #[test]
    fn search_rules_match_source() {
        assert_eq!(session_search_status_key(true,true,3),"sidebar.sessionSearchFailed");
        assert_eq!(session_search_status_key(false,false,0),"sidebar.sessionSearching");
        assert_eq!(session_search_status_key(false,true,0),"sidebar.sessionSearchEmpty");
        assert!(session_search_selects_side_chat(true,"a",Some("b")));
        assert!(!session_search_selects_side_chat(true,"a",Some("a")));
    }
}
