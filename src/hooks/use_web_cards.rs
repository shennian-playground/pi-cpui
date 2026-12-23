//! Translated from pi-web hooks/useWebCards.ts (cards core).

pub const WEB_CARDS_HOOK: &str = "useWebCards";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_cards_matches_source() {
        assert_eq!(WEB_CARDS_HOOK, "useWebCards");
    }
}

pub fn web_cards_key(session_id:Option<&str>,cwd:Option<&str>)->Option<String>{
    match (session_id,cwd) {
        (Some(session),Some(cwd)) if !session.is_empty() && !cwd.is_empty()=>Some(format!("{}\u{0}{}",session,cwd)),
        _=>None,
    }
}
pub fn web_cards_names_equal(previous:&[String],names:&[&str])->bool{
    previous.len()==names.len() && names.iter().all(|name|previous.iter().any(|item|item==name))
}
pub const WEB_PLUGINS_PATH: &str = "/api/web-plugins";
pub const WEB_CARDS_CACHE: &str = "no-store";
#[cfg(test)]
mod use_web_cards_extra_tests {
    use super::*;
    #[test]
    fn key_requires_session_and_cwd() {
        assert_eq!(web_cards_key(Some("s"),Some("/tmp")),Some("s\u{0}/tmp".to_string()));
        assert_eq!(web_cards_key(Some("s"),None),None);
        assert!(web_cards_names_equal(&["a".into(),"b".into()],&["b","a"]));
    }
}
