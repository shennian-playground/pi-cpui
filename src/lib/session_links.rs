//! Translated from pi-web lib/session-links.ts, function by function.
//!
//! Links that open a session or a fresh composer of this Pi Web, and the click
//! rule that keeps an ordinary session-link click inside the page.
//!
//! `?session=<id>` alone, resolved against the page the link sits on: the origin
//! and path stay (a sub-path deployment keeps its prefix), and every other query
//! parameter and the hash go. A stale `?cwd=` must go: it wins over `session` in
//! getInitialNavigation() and would open a fresh composer instead. The explicit
//! `session` also wins over a tab's remembered session (withTabOpen()), so a new
//! tab opens the linked session whatever it inherits.

use crate::lib::agent_client::encode_uri_component;

/// `sessionDeepLink()`: a same-instance link to one session; the id is encoded,
/// never a URL of its own.
pub fn session_deep_link(session_id: &str) -> String {
    format!("?session={}", encode_uri_component(session_id))
}

/// `newSessionDeepLink()`: a same-instance fresh-composer link; cwd wins over any
/// remembered session.
pub fn new_session_deep_link(cwd: &str) -> String {
    format!("?cwd={}", encode_uri_component(cwd))
}

/// `interface ActivationEvent`, as far as `isPlainActivation()` reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivationEvent {
    pub button: u8,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub default_prevented: bool,
}

/// `isPlainActivation()`: a primary-button click (or Enter on a focused link)
/// without modifiers — the page handles it in place. Anything else (Ctrl/Cmd,
/// Shift, Alt, another button) is the browser's: a new tab, a new window, a
/// download, as the user and the browser decide.
pub fn is_plain_activation(event: &ActivationEvent) -> bool {
    !event.default_prevented
        && event.button == 0
        && !event.ctrl_key
        && !event.meta_key
        && !event.shift_key
        && !event.alt_key
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain() -> ActivationEvent {
        ActivationEvent::default()
    }

    #[test]
    fn links_carry_one_encoded_parameter() {
        assert_eq!(
            session_deep_link("550e8400-e29b-41d4-a716-446655440000"),
            "?session=550e8400-e29b-41d4-a716-446655440000"
        );
        assert_eq!(session_deep_link("a/b"), "?session=a%2Fb");
        assert_eq!(new_session_deep_link("/home/me/project"), "?cwd=%2Fhome%2Fme%2Fproject");
        assert_eq!(new_session_deep_link("C:\\a b"), "?cwd=C%3A%5Ca%20b");
    }

    #[test]
    fn only_a_plain_primary_activation_stays_in_the_page() {
        assert!(is_plain_activation(&plain()));
        for modified in [
            ActivationEvent { ctrl_key: true, ..plain() },
            ActivationEvent { meta_key: true, ..plain() },
            ActivationEvent { shift_key: true, ..plain() },
            ActivationEvent { alt_key: true, ..plain() },
            ActivationEvent { button: 1, ..plain() },
            ActivationEvent { default_prevented: true, ..plain() },
        ] {
            assert!(!is_plain_activation(&modified), "{:?}", modified);
        }
    }
}
