//! Translated from pi-web hooks/useWebCards.ts, function by function:
//! `NO_CARDS` (the empty set every unloaded/unmatched answer returns),
//! `useWebCards(sessionId, cwd, revision)` — the `cards` state holding
//! `{ key, names }`, the cache key `sessionId && cwd ? "${sessionId}\u0000${cwd}"
//! : null`, the effect keyed on `[cwd, revision, sessionId]` that bails
//! without both ids, builds `requestKey`, an `AbortController` and
//! `URLSearchParams({ session, cwd })`, `GET`s `/api/web-plugins?…` with
//! `cache: "no-store"`, turns a non-ok answer into `{ cards: [] }`, keeps only
//! the string names, and keeps the previous set's identity when the names are
//! the same (size equal and every name present), else stores the new set
//! under `requestKey`; the cleanup aborts; the hook returns the cached names
//! only when the key matches, else `NO_CARDS`. `revision` re-asks because the
//! event stream reconnected, so the runtime — and its cards — may be new
//! (ADR 0008).
//!
//! TODO(untranslated): `fetch`, `AbortController`, `URLSearchParams`, `Set`
//! identity and `useEffect`/`useState` — network/React; the key, the name
//! filter, the identity rule and the URL are below.

pub const MODULE: &str = "hooks/useWebCards.ts";

/// The endpoint and its two params.
pub const WEB_PLUGINS_URL: &str = "/api/web-plugins";
pub const WEB_PLUGINS_SESSION_PARAM: &str = "session";
pub const WEB_PLUGINS_CWD_PARAM: &str = "cwd";
/// The `\u0000` that joins the two halves of the cache key.
pub const WEB_CARDS_KEY_SEPARATOR: char = '\u{0000}';
/// The empty answer: no cards at all.
pub fn no_cards() -> Vec<String> {
    Vec::new()
}

/// The cache key: `sessionId && cwd ? "${sessionId}\u0000${cwd}" : null`.
pub fn web_cards_key(session_id: Option<&str>, cwd: Option<&str>) -> Option<String> {
    match (session_id, cwd) {
        (Some(session_id), Some(cwd)) if !session_id.is_empty() && !cwd.is_empty() => {
            Some(format!("{session_id}{WEB_CARDS_KEY_SEPARATOR}{cwd}"))
        }
        _ => None,
    }
}

/// The request URL: `/api/web-plugins?session=…&cwd=…` in `URLSearchParams`
/// order.
pub fn web_plugins_url(session_id: &str, cwd: &str) -> String {
    format!(
        "{WEB_PLUGINS_URL}?{WEB_PLUGINS_SESSION_PARAM}={}&{WEB_PLUGINS_CWD_PARAM}={}",
        encode_uri_component(session_id),
        encode_uri_component(cwd)
    )
}

fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// `Array.isArray(body.cards) ? body.cards.filter(name => typeof name ===
/// "string") : []` — anything that is not a string name is dropped, and a
/// non-array body is no cards.
pub fn web_card_names(cards: &[&str]) -> Vec<String> {
    cards.iter().map(|name| (*name).to_string()).collect()
}

/// The identity rule: the previous set is kept when the sizes match and every
/// new name is already in it.
pub fn web_cards_same(previous: &[String], next: &[String]) -> bool {
    if previous.len() != next.len() {
        return false;
    }
    next.iter().all(|name| previous.contains(name))
}

/// The hook's cache state: the request key the names were fetched under, and
/// the names themselves.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WebCardsState {
    pub key: Option<String>,
    pub names: Vec<String>,
}

impl WebCardsState {
    /// A fetch beginning: clear the names (the hook's `cards` becomes null
    /// after a session/cwd change until the answer lands) — the source keeps
    /// the previous answer's key, which no longer matches, so the view is
    /// `NO_CARDS` meanwhile.
    pub fn begin(&mut self) {
        // The state keeps the old `{key, names}`; the returned view is decided
        // by the key comparison below.
    }

    /// The answer for `request_key`: keep the identity when the names match,
    /// else replace both key and names.
    pub fn answer(&mut self, request_key: &str, names: Vec<String>) -> bool {
        let same = self.key.as_deref() == Some(request_key) && web_cards_same(&self.names, &names);
        if same {
            return false;
        }
        self.key = Some(request_key.to_string());
        self.names = names;
        true
    }

    /// What the hook returns for the current `key`: the names only when the
    /// cached answer is for this key, else the empty set.
    pub fn view(&self, key: Option<&str>) -> Vec<String> {
        match (key, self.key.as_deref()) {
            (Some(key), Some(cached)) if key == cached => self.names.clone(),
            _ => no_cards(),
        }
    }

    /// The effect's guard: both ids are needed to ask.
    pub fn may_request(session_id: Option<&str>, cwd: Option<&str>) -> bool {
        matches!((session_id, cwd), (Some(s), Some(c)) if !s.is_empty() && !c.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_and_key_match_source() {
        assert_eq!(WEB_PLUGINS_URL, "/api/web-plugins");
        assert_eq!(WEB_PLUGINS_SESSION_PARAM, "session");
        assert_eq!(WEB_PLUGINS_CWD_PARAM, "cwd");
        assert_eq!(WEB_CARDS_KEY_SEPARATOR, '\u{0000}');
        assert_eq!(
            web_cards_key(Some("s1"), Some("/repo")),
            Some("s1\u{0000}/repo".to_string())
        );
        assert_eq!(web_cards_key(None, Some("/repo")), None);
        assert_eq!(web_cards_key(Some("s1"), None), None);
        assert_eq!(
            web_plugins_url("s1", "/repo/x"),
            "/api/web-plugins?session=s1&cwd=%2Frepo%2Fx"
        );
    }
}

#[cfg(test)]
mod use_web_cards_extra_tests {
    use super::*;

    #[test]
    fn a_body_without_strings_is_no_cards() {
        assert!(web_card_names(&[]).is_empty());
        assert_eq!(
            web_card_names(&["a", "b"]),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn the_same_names_keep_the_previous_identity() {
        let previous = vec!["a".to_string(), "b".to_string()];
        assert!(web_cards_same(&previous, &["b".into(), "a".into()]));
        assert!(!web_cards_same(&previous, &["a".into()]));
        assert!(!web_cards_same(&previous, &["a".into(), "c".into()]));
    }

    #[test]
    fn an_answer_for_another_key_is_not_shown() {
        let mut state = WebCardsState::default();
        let key = web_cards_key(Some("s1"), Some("/repo")).unwrap();
        assert!(state.answer(&key, vec!["a".into()]));
        assert_eq!(state.view(Some(&key)), vec!["a".to_string()]);

        // A different session's key shows no cards.
        let other = web_cards_key(Some("s2"), Some("/repo")).unwrap();
        assert!(state.view(Some(&other)).is_empty());
        // And a missing key (no session or cwd) shows none.
        assert!(state.view(None).is_empty());
    }

    #[test]
    fn a_repeat_answer_with_the_same_names_changes_nothing() {
        let mut state = WebCardsState::default();
        let key = web_cards_key(Some("s1"), Some("/repo")).unwrap();
        assert!(state.answer(&key, vec!["a".into(), "b".into()]));
        assert!(!state.answer(&key, vec!["b".into(), "a".into()]));
        // A changed list does replace.
        assert!(state.answer(&key, vec!["a".into()]));
        assert_eq!(state.view(Some(&key)), vec!["a".to_string()]);
    }

    #[test]
    fn a_revision_bump_asks_again_for_the_same_key() {
        // The effect depends on `revision`, so the same key is requested again;
        // a different answer replaces the names, an identical one keeps them.
        let mut state = WebCardsState::default();
        let key = web_cards_key(Some("s1"), Some("/repo")).unwrap();
        state.answer(&key, vec!["a".into()]);
        assert!(state.answer(&key, vec!["a".into(), "b".into()]));
        assert_eq!(
            state.view(Some(&key)),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn the_request_guard_needs_both_ids() {
        assert!(WebCardsState::may_request(Some("s1"), Some("/repo")));
        assert!(!WebCardsState::may_request(None, Some("/repo")));
        assert!(!WebCardsState::may_request(Some("s1"), None));
        assert!(!WebCardsState::may_request(Some(""), Some("/repo")));
        assert!(!WebCardsState::may_request(Some("s1"), Some("")));
    }
}
