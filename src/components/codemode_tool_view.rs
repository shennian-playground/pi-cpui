//! Translated from pi-web components/CodemodeToolView.tsx (view core).

pub const CODEMODE_TOOL_VIEW_GAP: f32 = 3.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_tool_view_matches_source() {
        assert_eq!(CODEMODE_TOOL_VIEW_GAP, 3.0);
    }
}

pub const CODEMODE_VISIBLE_CALLS: usize = 20;
pub fn codemode_hidden_calls(total:usize,show_all:bool)->usize{
    if show_all {0} else {total.saturating_sub(CODEMODE_VISIBLE_CALLS)}
}
pub fn codemode_status_style(status:&str)->(&'static str,&'static str){
    match status {
        "running"=>("…","var(--warning)"),
        "ok"=>("✓","var(--success)"),
        "error"=>("✗","var(--danger)"),
        "cancelled"=>("⊘","var(--text-dim)"),
        _=>("","var(--text-dim)"),
    }
}
pub fn codemode_list_shown(calls:usize,omitted:usize)->bool{ calls>0 || omitted>0 }
#[cfg(test)]
mod codemode_tool_view_extra_tests {
    use super::*;
    #[test]
    fn codemode_list_rules_match_source() {
        assert_eq!(codemode_hidden_calls(25,false),5);
        assert_eq!(codemode_hidden_calls(25,true),0);
        assert_eq!(codemode_status_style("ok"),("✓","var(--success)"));
        assert!(!codemode_list_shown(0,0));
        assert!(codemode_list_shown(0,2));
    }
}
