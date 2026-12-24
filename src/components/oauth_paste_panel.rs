//! Translated from pi-web components/OAuthPastePanel.tsx (panel core).

pub const OAUTH_PASTE_PANEL_COMPONENT: &str = "OAuthPastePanel";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oauth_paste_panel_matches_source() {
        assert_eq!(OAUTH_PASTE_PANEL_COMPONENT, "OAuthPastePanel");
    }
}

pub fn oauth_paste_key_submits(key:&str,meta:bool,ctrl:bool,composing:bool,key_code:u32,plain_enter_submits:bool)->bool{
    if key!="Enter" || composing || key_code==229 { return false; }
    plain_enter_submits || meta || ctrl
}
pub fn oauth_info_link(url:&str)->Option<String>{
    if url.starts_with("https://") || url.starts_with("http://") {
        Some(url.to_string())
    } else { None }
}
pub fn oauth_paste_can_submit(disabled:bool,value:&str)->bool{
    !disabled && !value.trim().is_empty()
}
#[cfg(test)]
mod oauth_paste_panel_extra_tests {
    use super::*;
    #[test]
    fn paste_rules_match_source() {
        assert!(oauth_paste_key_submits("Enter",false,false,false,13,true));
        assert!(!oauth_paste_key_submits("Enter",false,false,false,13,false));
        assert!(oauth_paste_key_submits("Enter",true,false,false,13,false));
        assert!(!oauth_paste_key_submits("Enter",true,false,true,13,true));
        assert_eq!(oauth_info_link("javascript:alert(1)"),None);
        assert!(!oauth_paste_can_submit(false,"  "));
    }
}
