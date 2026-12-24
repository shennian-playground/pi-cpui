//! Translated from pi-web hooks/useEnterSendMode.ts, function by function:
//! the `EnterSendMode` / `EnterSendChoice` unions, the
//! `"pi-enter-send-mode"` storage key, the parser behind `createStoredChoice`
//! (`"enter"` and `"ctrlEnter"` keep their value, everything else — a missing
//! key, an old value, junk — is `"unset"`), `effectiveEnterSendMode` (a stored
//! choice wins; `"unset"` falls to `"ctrlEnter"` on a phone and `"enter"` on a
//! desktop keyboard, because a phone's Enter is its only way to break a line
//! and the Send button sends there), `setEnterSendMode` (writes the choice to
//! storage) and `useEnterSendMode` (the stored choice through the external
//! store, then `effectiveEnterSendMode` against `useIsMobile()`).
//!
//! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and the
//! `localStorage` read/write — React/DOM; the parse, the storage write and the
//! effective-mode decision are below.
//! Integration: `createStoredChoice` lives in hooks/useStoredChoice.ts and
//! `useIsMobile` in hooks/useIsMobile.ts, both in this line; only their
//! contracts are restated here (`stored` defaults to `"unset"`).

pub const MODULE: &str = "hooks/useEnterSendMode.ts";

/// The Send key chosen in Settings on this browser, or `unset`: then the
/// device decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterSendMode {
    Enter,
    CtrlEnter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterSendChoice {
    Enter,
    CtrlEnter,
    Unset,
}

pub const ENTER_SEND_MODE_STORAGE_KEY: &str = "pi-enter-send-mode";
/// `createStoredChoice(..., "unset")`: the default when nothing is stored.
pub const ENTER_SEND_MODE_DEFAULT: EnterSendChoice = EnterSendChoice::Unset;

/// The two strings the parser accepts, in its own order.
pub const ENTER_SEND_MODE_ENTER_RAW: &str = "enter";
pub const ENTER_SEND_MODE_CTRL_ENTER_RAW: &str = "ctrlEnter";

/// What `setEnterSendMode` writes: the mode's own string, which the parser
/// reads back unchanged. (`"unset"` is never written — the setter only takes
/// a mode.)
pub fn enter_send_mode_raw(mode: EnterSendMode) -> &'static str {
    match mode {
        EnterSendMode::Enter => ENTER_SEND_MODE_ENTER_RAW,
        EnterSendMode::CtrlEnter => ENTER_SEND_MODE_CTRL_ENTER_RAW,
    }
}

/// The mode written back as a choice: `setEnterSendMode(next)` stores `next`,
/// which the store then reports as that choice, not as `Unset`.
pub fn choice_of_mode(mode: EnterSendMode) -> EnterSendChoice {
    match mode {
        EnterSendMode::Enter => EnterSendChoice::Enter,
        EnterSendMode::CtrlEnter => EnterSendChoice::CtrlEnter,
    }
}

/// `(raw) => (raw === "enter" || raw === "ctrlEnter" ? raw : "unset")`.
pub fn parse_enter_send_choice(raw: Option<&str>) -> EnterSendChoice {
    match raw {
        Some(ENTER_SEND_MODE_ENTER_RAW) => EnterSendChoice::Enter,
        Some(ENTER_SEND_MODE_CTRL_ENTER_RAW) => EnterSendChoice::CtrlEnter,
        _ => EnterSendChoice::Unset,
    }
}

/// `effectiveEnterSendMode(stored, isMobile)`.
pub fn effective_enter_send_mode(stored: EnterSendChoice, is_mobile: bool) -> EnterSendMode {
    match stored {
        EnterSendChoice::Enter => EnterSendMode::Enter,
        EnterSendChoice::CtrlEnter => EnterSendMode::CtrlEnter,
        EnterSendChoice::Unset => {
            if is_mobile {
                EnterSendMode::CtrlEnter
            } else {
                EnterSendMode::Enter
            }
        }
    }
}

/// `useEnterSendMode()`: the storage read (a throw or a missing key is the
/// `"unset"` default) and then the effective mode against the device.
pub fn enter_send_mode_from_storage(stored: Option<&str>, is_mobile: bool) -> EnterSendMode {
    effective_enter_send_mode(parse_enter_send_choice(stored), is_mobile)
}

/// Whether a plain Enter sends: only the effective `enter` mode does. In
/// `ctrlEnter` mode Enter breaks the line and Ctrl/Cmd+Enter sends.
pub fn enter_sends(mode: EnterSendMode) -> bool {
    mode == EnterSendMode::Enter
}

/// Whether an Enter with Ctrl or Cmd held sends.
pub fn ctrl_enter_sends(mode: EnterSendMode) -> bool {
    mode == EnterSendMode::CtrlEnter
}

/// Whether the effective shortcut requires Ctrl/Cmd+Enter (`ctrlEnter`).
pub fn enter_send_mode_uses_ctrl(stored: EnterSendChoice, is_mobile: bool) -> bool {
    effective_enter_send_mode(stored, is_mobile) == EnterSendMode::CtrlEnter
}

/// `setEnterSendMode(next)`: the raw string the choice store writes — the
/// store then holds `choice_of_mode(next)`, and `parse(stored)` is that same
/// choice.
pub fn enter_send_mode_stored_raw(next: EnterSendMode) -> &'static str {
    enter_send_mode_raw(next)
}

/// Round-trip check the store relies on: writing a mode and reading it back
/// gives the same mode.
pub fn enter_send_mode_round_trips(next: EnterSendMode) -> bool {
    effective_enter_send_mode(parse_enter_send_choice(Some(enter_send_mode_raw(next))), false)
        == next
        && effective_enter_send_mode(parse_enter_send_choice(Some(enter_send_mode_raw(next))), true)
            == next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_matches_source() {
        assert_eq!(
            effective_enter_send_mode(EnterSendChoice::Unset, true),
            EnterSendMode::CtrlEnter
        );
        assert_eq!(
            effective_enter_send_mode(EnterSendChoice::Unset, false),
            EnterSendMode::Enter
        );
        assert_eq!(
            effective_enter_send_mode(EnterSendChoice::Enter, true),
            EnterSendMode::Enter
        );
        assert_eq!(ENTER_SEND_MODE_STORAGE_KEY, "pi-enter-send-mode");
    }
}

#[cfg(test)]
mod use_enter_send_mode_extra_tests {
    use super::*;

    #[test]
    fn the_parser_defaults_to_unset() {
        assert_eq!(parse_enter_send_choice(Some("enter")), EnterSendChoice::Enter);
        assert_eq!(
            parse_enter_send_choice(Some("ctrlEnter")),
            EnterSendChoice::CtrlEnter
        );
        assert_eq!(parse_enter_send_choice(None), EnterSendChoice::Unset);
        assert_eq!(parse_enter_send_choice(Some("unset")), EnterSendChoice::Unset);
        assert_eq!(parse_enter_send_choice(Some("Enter")), EnterSendChoice::Unset);
        assert_eq!(parse_enter_send_choice(Some("")), EnterSendChoice::Unset);
        assert_eq!(
            enter_send_mode_from_storage(None, true),
            EnterSendMode::CtrlEnter
        );
        assert_eq!(
            enter_send_mode_from_storage(None, false),
            EnterSendMode::Enter
        );
    }

    #[test]
    fn a_stored_choice_beats_the_device() {
        assert_eq!(
            enter_send_mode_from_storage(Some("ctrlEnter"), false),
            EnterSendMode::CtrlEnter
        );
        assert_eq!(
            enter_send_mode_from_storage(Some("enter"), true),
            EnterSendMode::Enter
        );
    }

    #[test]
    fn storing_a_mode_round_trips() {
        for mode in [EnterSendMode::Enter, EnterSendMode::CtrlEnter] {
            assert!(enter_send_mode_round_trips(mode));
            assert_eq!(enter_send_mode_stored_raw(mode), enter_send_mode_raw(mode));
            assert_eq!(
                parse_enter_send_choice(Some(enter_send_mode_stored_raw(mode))),
                choice_of_mode(mode)
            );
        }
    }

    #[test]
    fn which_enter_sends() {
        assert!(enter_sends(EnterSendMode::Enter));
        assert!(!enter_sends(EnterSendMode::CtrlEnter));
        assert!(ctrl_enter_sends(EnterSendMode::CtrlEnter));
        assert!(!ctrl_enter_sends(EnterSendMode::Enter));
    }
}

#[cfg(test)]
mod use_enter_send_mode_depth_tests {
    use super::*;

    #[test]
    fn every_stored_choice_decides_by_device() {
        assert!(enter_send_mode_uses_ctrl(EnterSendChoice::Unset, true));
        assert!(!enter_send_mode_uses_ctrl(EnterSendChoice::Unset, false));
        assert!(enter_send_mode_uses_ctrl(EnterSendChoice::CtrlEnter, false));
        assert!(!enter_send_mode_uses_ctrl(EnterSendChoice::Enter, true));
    }

    #[test]
    fn parser_is_exact_case_and_whitespace_sensitive() {
        assert_eq!(
            parse_enter_send_choice(Some(" ctrlEnter ")),
            EnterSendChoice::Unset
        );
        assert_eq!(
            parse_enter_send_choice(Some("ctrlenter")),
            EnterSendChoice::Unset
        );
        assert_eq!(parse_enter_send_choice(Some("enter")), EnterSendChoice::Enter);
        assert_eq!(
            parse_enter_send_choice(Some("ctrlEnter")),
            EnterSendChoice::CtrlEnter
        );
        assert_eq!(parse_enter_send_choice(Some("unset")), EnterSendChoice::Unset);
    }

    #[test]
    fn storage_override_wins_on_both_devices() {
        for mobile in [true, false] {
            assert_eq!(
                enter_send_mode_from_storage(Some("enter"), mobile),
                EnterSendMode::Enter
            );
            assert_eq!(
                enter_send_mode_from_storage(Some("ctrlEnter"), mobile),
                EnterSendMode::CtrlEnter
            );
            assert_eq!(
                enter_send_mode_from_storage(Some("bogus"), mobile),
                effective_enter_send_mode(EnterSendChoice::Unset, mobile)
            );
        }
    }

    #[test]
    fn only_modes_are_written_and_they_round_trip() {
        assert_eq!(
            choice_of_mode(EnterSendMode::Enter),
            EnterSendChoice::Enter
        );
        assert_eq!(
            choice_of_mode(EnterSendMode::CtrlEnter),
            EnterSendChoice::CtrlEnter
        );
        assert_eq!(
            parse_enter_send_choice(Some(enter_send_mode_stored_raw(EnterSendMode::CtrlEnter))),
            EnterSendChoice::CtrlEnter
        );
    }
}
