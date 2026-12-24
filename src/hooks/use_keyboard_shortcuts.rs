//! Translated from pi-web hooks/useKeyboardShortcuts.ts, function by function:
//! `registerAbortHandler` (the module-level `globalAbortHandler`, set to the
//! handler or cleared with `null`), `handleGlobalEscape` (returns false on a
//! non-Escape key, on `event.defaultPrevented` — something nearer, on
//! `document` or below, already handled it and closing it must not stop a run
//! as well — and when no handler is registered; reads the target's `tagName`
//! and lets `TEXTAREA` and `INPUT` keep their own Esc (ChatInput's menus and
//! stop); otherwise `preventDefault()` and calls the handler, returning true),
//! `isNewSessionShortcut` (both Ctrl and Alt required; the letter decides, so
//! the shortcut follows the layout; macOS's Option+N is a dead key reported as
//! `key === "Dead"` and then the physical `code === "KeyN"` decides; on
//! Windows AltGr arrives as Ctrl+Alt and when it types a character (Polish
//! AltGr+N is `ń`) that key is the user's text, so matching `code` alone would
//! swallow it) and `useGlobalKeyboardShortcuts`'s single `keydown` listener:
//! an Escape goes to `handleGlobalEscape` and stops there; a new-session
//! shortcut needs `activeCwd` and `onNewSession`, and then calls
//! `preventDefault` and `onNewSession(activeCwd)`.
//!
//! TODO(untranslated): `window.addEventListener("keydown", …)`, `KeyboardEvent`
//! targets and `tagName` — DOM; the guards, the tag names and the shortcut
//! rule are below.
//! TODO(untranslated): `useEffect` — React; the listener registration is the
//! caller's.

pub const MODULE: &str = "hooks/useKeyboardShortcuts.ts";

/// The two tags whose own Esc logic wins (ChatInput's menus and stop).
pub const ESCAPE_PASSTHROUGH_TAGS: [&str; 2] = ["TEXTAREA", "INPUT"];
/// The key that means "stop the running agent" globally.
pub const GLOBAL_ESCAPE_KEY: &str = "Escape";
/// The letter of the new-session shortcut: Ctrl+Alt+N.
pub const NEW_SESSION_SHORTCUT_KEY: &str = "n";
pub const NEW_SESSION_SHORTCUT_CODE: &str = "KeyN";
/// The event key a macOS dead key reports (Option+N in the U.S., ABC and
/// British layouts, Chrome reporting `key === "Dead"` with Ctrl/Alt intact).
pub const DEAD_KEY: &str = "Dead";
/// The event the hook listens for.
pub const KEYDOWN_EVENT: &str = "keydown";

/// A keydown event as `handleGlobalEscape` sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapeEvent {
    pub key: &'static str,
    pub default_prevented: bool,
    pub target_tag: Option<&'static str>,
}

/// `handleGlobalEscape`: true only when it stopped the agent. The order of the
/// guards matters — a prevented Escape is never retried, and a textarea/input
/// one never reaches the handler.
pub fn handle_global_escape(event: EscapeEvent, has_handler: bool) -> bool {
    if event.key != GLOBAL_ESCAPE_KEY || event.default_prevented || !has_handler {
        return false;
    }
    if let Some(tag) = event.target_tag {
        if ESCAPE_PASSTHROUGH_TAGS.contains(&tag) {
            return false;
        }
    }
    true
}

/// `isNewSessionShortcut`: Ctrl and Alt both down; `n` in any case, or a dead
/// key whose physical code is `KeyN` (macOS Option+N).
pub fn is_new_session_shortcut(key: &str, code: Option<&str>, ctrl_key: bool, alt_key: bool) -> bool {
    if !ctrl_key || !alt_key {
        return false;
    }
    if key.to_lowercase() == NEW_SESSION_SHORTCUT_KEY {
        return true;
    }
    key == DEAD_KEY && code == Some(NEW_SESSION_SHORTCUT_CODE)
}

/// The two shortcuts the hook handles, and what the listener does about an
/// event: nothing, stop the agent, or open a new session in the active cwd.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutAction {
    None,
    AbortAgent,
    NewSession(String),
}

/// The whole `keydown` listener, in the source's order: an Escape is answered
/// by `handleGlobalEscape` and returns (a prevented or input-owned Escape
/// never falls through to the new-session check — which would not match
/// anyway, since it needs Ctrl+Alt); a new-session shortcut with no
/// `activeCwd` or no `onNewSession` is ignored, and otherwise opens a session
/// in the active cwd.
pub fn shortcut_action(
    key: &str,
    code: Option<&str>,
    ctrl_key: bool,
    alt_key: bool,
    default_prevented: bool,
    target_tag: Option<&'static str>,
    has_handler: bool,
    active_cwd: Option<&str>,
    has_on_new_session: bool,
) -> ShortcutAction {
    if key == GLOBAL_ESCAPE_KEY {
        let handled = handle_global_escape(
            EscapeEvent {
                key: GLOBAL_ESCAPE_KEY,
                default_prevented,
                target_tag,
            },
            has_handler,
        );
        return if handled {
            ShortcutAction::AbortAgent
        } else {
            ShortcutAction::None
        };
    }
    if is_new_session_shortcut(key, code, ctrl_key, alt_key) {
        return match (active_cwd, has_on_new_session) {
            (Some(cwd), true) => ShortcutAction::NewSession(cwd.to_string()),
            _ => ShortcutAction::None,
        };
    }
    ShortcutAction::None
}

/// The module-level registry: `globalAbortHandler` is a single slot the
/// ChatWindow registers through, so AppShell's global listener can call it
/// without prop-drilling. Registering `None` clears it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AbortHandlerRegistry {
    pub handler_name: Option<String>,
}

impl AbortHandlerRegistry {
    /// `registerAbortHandler(handler)` — the newest registration wins.
    pub fn register(&mut self, handler: Option<&str>) {
        self.handler_name = handler.map(|name| name.to_string());
    }

    /// Because it is one slot, a second ChatWindow's registration replaces the
    /// first, and only the last one's abort runs. Clearing on unmount must be
    /// conditional on still being the registered one for the provider's
    /// cleanup to be safe; `clear_if` is that guard.
    pub fn clear_if(&mut self, handler: &str) {
        if self.handler_name.as_deref() == Some(handler) {
            self.handler_name = None;
        }
    }

    pub fn has_handler(&self) -> bool {
        self.handler_name.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(GLOBAL_ESCAPE_KEY, "Escape");
        assert_eq!(NEW_SESSION_SHORTCUT_KEY, "n");
        assert_eq!(NEW_SESSION_SHORTCUT_CODE, "KeyN");
        assert_eq!(DEAD_KEY, "Dead");
        assert_eq!(ESCAPE_PASSTHROUGH_TAGS, ["TEXTAREA", "INPUT"]);
        assert_eq!(KEYDOWN_EVENT, "keydown");
    }
}

#[cfg(test)]
mod use_keyboard_shortcuts_extra_tests {
    use super::*;

    fn escape(target: Option<&'static str>, prevented: bool) -> EscapeEvent {
        EscapeEvent {
            key: GLOBAL_ESCAPE_KEY,
            default_prevented: prevented,
            target_tag: target,
        }
    }

    #[test]
    fn escape_stops_the_agent_only_when_it_owns_the_key() {
        assert!(handle_global_escape(escape(Some("DIV"), false), true));
        assert!(handle_global_escape(escape(Some("BODY"), false), true));
        // No target at all is still handled.
        assert!(handle_global_escape(escape(None, false), true));
        // TEXTAREA and INPUT keep their own Esc.
        assert!(!handle_global_escape(escape(Some("TEXTAREA"), false), true));
        assert!(!handle_global_escape(escape(Some("INPUT"), false), true));
        // Something nearer already handled it.
        assert!(!handle_global_escape(escape(Some("DIV"), true), true));
        // No handler registered.
        assert!(!handle_global_escape(escape(Some("DIV"), false), false));
        // Another key.
        assert!(!handle_global_escape(
            EscapeEvent {
                key: "Enter",
                default_prevented: false,
                target_tag: Some("DIV")
            },
            true
        ));
    }

    #[test]
    fn the_new_session_shortcut_needs_ctrl_and_alt() {
        assert!(is_new_session_shortcut("n", None, true, true));
        assert!(is_new_session_shortcut("N", None, true, true));
        assert!(!is_new_session_shortcut("n", None, true, false));
        assert!(!is_new_session_shortcut("n", None, false, true));
        assert!(!is_new_session_shortcut("m", None, true, true));
    }

    #[test]
    fn macos_dead_key_uses_the_physical_code() {
        assert!(is_new_session_shortcut("Dead", Some("KeyN"), true, true));
        assert!(!is_new_session_shortcut("Dead", Some("KeyM"), true, true));
        assert!(!is_new_session_shortcut("Dead", None, true, true));
    }

    #[test]
    fn an_altgr_character_is_not_the_shortcut() {
        // Polish AltGr+N types `ń`; Windows reports it as Ctrl+Alt.
        assert!(!is_new_session_shortcut("ń", Some("KeyN"), true, true));
    }

    #[test]
    fn the_listener_order_matches_source() {
        // Escape first.
        assert_eq!(
            shortcut_action(
                "Escape",
                None,
                false,
                false,
                false,
                Some("DIV"),
                true,
                Some("/repo"),
                true
            ),
            ShortcutAction::AbortAgent
        );
        // A textarea Escape does nothing at all.
        assert_eq!(
            shortcut_action(
                "Escape",
                None,
                false,
                false,
                false,
                Some("TEXTAREA"),
                true,
                Some("/repo"),
                true
            ),
            ShortcutAction::None
        );
        // Ctrl+Alt+N needs both the cwd and the callback.
        assert_eq!(
            shortcut_action(
                "n",
                None,
                true,
                true,
                false,
                Some("DIV"),
                true,
                Some("/repo"),
                true
            ),
            ShortcutAction::NewSession("/repo".to_string())
        );
        assert_eq!(
            shortcut_action(
                "n",
                None,
                true,
                true,
                false,
                Some("DIV"),
                true,
                None,
                true
            ),
            ShortcutAction::None
        );
        assert_eq!(
            shortcut_action(
                "n",
                None,
                true,
                true,
                false,
                Some("DIV"),
                true,
                Some("/repo"),
                false
            ),
            ShortcutAction::None
        );
        // Any other key is ignored.
        assert_eq!(
            shortcut_action(
                "a",
                None,
                true,
                true,
                false,
                Some("DIV"),
                true,
                Some("/repo"),
                true
            ),
            ShortcutAction::None
        );
    }

    #[test]
    fn the_registry_holds_one_handler() {
        let mut registry = AbortHandlerRegistry::default();
        assert!(!registry.has_handler());
        registry.register(Some("chat-window-a"));
        assert!(registry.has_handler());
        registry.register(Some("chat-window-b"));
        // A stale window's cleanup must not clear the newer handler.
        registry.clear_if("chat-window-a");
        assert_eq!(registry.handler_name.as_deref(), Some("chat-window-b"));
        registry.clear_if("chat-window-b");
        assert!(!registry.has_handler());
        registry.register(Some("x"));
        registry.register(None);
        assert!(!registry.has_handler());
    }
}
