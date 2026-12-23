//! Translated from pi-web hooks/useKeyboardShortcuts.ts (core).

pub fn is_new_session_shortcut(key: &str, code: Option<&str>, ctrl: bool, alt: bool) -> bool {
    if !ctrl || !alt {
        return false;
    }
    if key.eq_ignore_ascii_case("n") {
        return true;
    }
    key == "Dead" && code == Some("KeyN")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_matches_source() {
        assert!(is_new_session_shortcut("n", None, true, true));
        assert!(is_new_session_shortcut("Dead", Some("KeyN"), true, true));
        assert!(!is_new_session_shortcut("n", None, true, false));
    }
}
