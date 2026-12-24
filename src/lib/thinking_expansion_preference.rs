//! Translated from pi-web lib/thinking-expansion-preference.ts:
//! `STORAGE_KEY = "pi-thinking-expanded"`, `THINKING_EXPANDED_EVENT =
//! "pi-thinking-expanded-changed"` (broadcast so already-mounted ThinkingBlock
//! instances update when the preference changes in the settings panel),
//! `isThinkingExpandedByDefault()` — no `window` → false; a `localStorage`
//! read that throws → false; else `getItem(STORAGE_KEY) === "true"`; and
//! `setThinkingExpandedByDefault(expanded)` — writes `String(expanded)`; a
//! write that throws returns without announcing ("nothing was saved, so there
//! is no change to announce"); otherwise dispatches `new Event(
//! THINKING_EXPANDED_EVENT)`.
//!
//! TODO(untranslated): `window.localStorage` and `window.dispatchEvent(new
//! Event(...))` — the browser; the storage key, the exact `=== "true"` test,
//! the write-failure rule and the event name are here.

pub const MODULE: &str = "lib/thinking-expansion-preference.ts";

/// The storage key the preference lives under.
pub const STORAGE_KEY: &str = "pi-thinking-expanded";
/// The window event announced when the preference changes.
pub const THINKING_EXPANDED_EVENT: &str = "pi-thinking-expanded-changed";
/// The only stored value that reads as expanded: the string `"true"`.
pub const EXPANDED_VALUE: &str = "true";

/// `isThinkingExpandedByDefault()` with the browser parts as callbacks:
/// `has_window` is `typeof window !== "undefined"`, `read` is
/// `window.localStorage.getItem(STORAGE_KEY)` (Err when it throws).
pub fn is_thinking_expanded_by_default(
    has_window: bool,
    read: impl Fn(&str) -> Result<Option<String>, ()>,
) -> bool {
    if !has_window {
        return false;
    }
    match read(STORAGE_KEY) {
        Ok(Some(value)) => value == EXPANDED_VALUE,
        // A read that throws, or nothing stored: not expanded.
        Ok(None) | Err(()) => false,
    }
}

/// What `setThinkingExpandedByDefault` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetExpandedOutcome {
    /// The value was saved and the change event announced.
    SavedAndAnnounced,
    /// The write threw: nothing saved, so nothing announced.
    NotSaved,
}

/// `setThinkingExpandedByDefault(expanded)`: the stored text is `true` or
/// `false`; an unchanged read is not consulted (the source always announces
/// after a successful write).
pub fn set_thinking_expanded_by_default(
    expanded: bool,
    mut write: impl FnMut(&str, &str) -> Result<(), ()>,
    announce: impl FnOnce(&str),
) -> SetExpandedOutcome {
    let value = if expanded { "true" } else { "false" };
    if write(STORAGE_KEY, value).is_err() {
        // Nothing was saved, so there is no change to announce.
        return SetExpandedOutcome::NotSaved;
    }
    announce(THINKING_EXPANDED_EVENT);
    SetExpandedOutcome::SavedAndAnnounced
}

/// `String(expanded)`: the text JavaScript writes for a boolean.
pub fn stored_text(expanded: bool) -> &'static str {
    if expanded {
        "true"
    } else {
        "false"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(STORAGE_KEY, "pi-thinking-expanded");
        assert_eq!(THINKING_EXPANDED_EVENT, "pi-thinking-expanded-changed");
        assert_eq!(EXPANDED_VALUE, "true");
    }

    #[test]
    fn without_a_window_it_is_not_expanded() {
        assert!(!is_thinking_expanded_by_default(false, |_| {
            panic!("no window: localStorage is not touched")
        }));
    }

    #[test]
    fn only_the_literal_true_expands() {
        assert!(is_thinking_expanded_by_default(true, |key| {
            assert_eq!(key, STORAGE_KEY);
            Ok(Some("true".to_string()))
        }));
        // "1" and "TRUE" do not.
        assert!(!is_thinking_expanded_by_default(true, |_| {
            Ok(Some("1".to_string()))
        }));
        assert!(!is_thinking_expanded_by_default(true, |_| {
            Ok(Some("TRUE".to_string()))
        }));
        // Nothing stored, or a read that throws: false.
        assert!(!is_thinking_expanded_by_default(true, |_| Ok(None)));
        assert!(!is_thinking_expanded_by_default(true, |_| Err(())));
    }

    #[test]
    fn a_saved_value_announces_the_event() {
        let mut announced: Vec<String> = Vec::new();
        let mut writes: Vec<(String, String)> = Vec::new();
        let outcome = set_thinking_expanded_by_default(
            true,
            |key, value| {
                writes.push((key.to_string(), value.to_string()));
                Ok(())
            },
            |event| announced.push(event.to_string()),
        );
        assert_eq!(outcome, SetExpandedOutcome::SavedAndAnnounced);
        assert_eq!(
            writes,
            vec![(STORAGE_KEY.to_string(), "true".to_string())]
        );
        assert_eq!(announced, vec![THINKING_EXPANDED_EVENT.to_string()]);

        // false is stored as "false" and still announced.
        let mut stored = String::new();
        let mut announced_false = Vec::new();
        set_thinking_expanded_by_default(
            false,
            |_, value| {
                stored = value.to_string();
                Ok(())
            },
            |event| announced_false.push(event.to_string()),
        );
        assert_eq!(stored, "false");
        assert_eq!(announced_false, vec![THINKING_EXPANDED_EVENT.to_string()]);
    }

    #[test]
    fn a_failed_write_does_not_announce() {
        let outcome = set_thinking_expanded_by_default(
            true,
            |_, _| Err(()),
            |_| panic!("nothing saved: no change to announce"),
        );
        assert_eq!(outcome, SetExpandedOutcome::NotSaved);
        assert_eq!(stored_text(true), "true");
        assert_eq!(stored_text(false), "false");
    }
}
