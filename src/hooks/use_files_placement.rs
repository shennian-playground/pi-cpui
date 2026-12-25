//! Translated from pi-web hooks/useFilesPlacement.ts, function by function:
//! the `FilesPlacement` union (`"below" | "tab"`), the
//! `"pi-web:sidebar-files-placement"` storage key, the `"below"` default,
//! `parseFilesPlacement` (`"tab"` stays `"tab"`, everything else — a missing
//! key, junk, a stale value — is the default `"below"`), the
//! `createStoredChoice(key, parse, default)` store behind `setFilesPlacement`
//! and `useFilesPlacement`, and the comment's rule that phones always use
//! tabs: on a phone the sidebar's file browser is a tab whatever is stored.
//!
//! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and
//! `localStorage` — React/DOM; the parse, the write value and the phone rule
//! are below.
//! Integration: `createStoredChoice` lives in hooks/useStoredChoice.ts (this
//! line); a write stores the mode's own string and the parse reads it back.

pub const MODULE: &str = "hooks/useFilesPlacement.ts";

/// Where the desktop sidebar shows the file browser: under the sessions, or
/// behind its own tab. Phones always use tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilesPlacement {
    Below,
    Tab,
}

pub const FILES_PLACEMENT_STORAGE_KEY: &str = "pi-web:sidebar-files-placement";
pub const FILES_PLACEMENT_DEFAULT: FilesPlacement = FilesPlacement::Below;

/// The two raw strings: `"below"` (the default's own value) and `"tab"`.
pub const FILES_PLACEMENT_BELOW_RAW: &str = "below";
pub const FILES_PLACEMENT_TAB_RAW: &str = "tab";

/// `parseFilesPlacement(raw)`: `raw === "tab" ? "tab" : "below"`.
pub fn parse_files_placement(raw: Option<&str>) -> FilesPlacement {
    if raw == Some(FILES_PLACEMENT_TAB_RAW) {
        FilesPlacement::Tab
    } else {
        FILES_PLACEMENT_DEFAULT
    }
}

/// What `setFilesPlacement(next)` writes: the choice's own string, which the
/// parser reads back unchanged.
pub fn files_placement_raw(placement: FilesPlacement) -> &'static str {
    match placement {
        FilesPlacement::Below => FILES_PLACEMENT_BELOW_RAW,
        FilesPlacement::Tab => FILES_PLACEMENT_TAB_RAW,
    }
}

/// The placement `useFilesPlacement` reports on a given device: a phone always
/// gets the tab form ("Phones always use tabs"), a desktop gets whatever the
/// stored choice says (missing or junk → `below`).
pub fn files_placement_for_device(stored: Option<&str>, is_mobile: bool) -> FilesPlacement {
    if is_mobile {
        return FilesPlacement::Tab;
    }
    parse_files_placement(stored)
}

/// Whether the files tab is the active surface: the tab placement, or any
/// phone.
pub fn files_are_in_tab(placement: FilesPlacement, is_mobile: bool) -> bool {
    is_mobile || placement == FilesPlacement::Tab
}

/// Whether the files tab shows under the session list (desktop, `below`).
pub fn files_are_below_sessions(placement: FilesPlacement, is_mobile: bool) -> bool {
    !files_are_in_tab(placement, is_mobile)
}

/// The store round-trip: a write's raw string parses back to the same value.
pub fn files_placement_round_trips(next: FilesPlacement) -> bool {
    parse_files_placement(Some(files_placement_raw(next))) == next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_matches_source() {
        assert_eq!(parse_files_placement(Some("tab")), FilesPlacement::Tab);
        assert_eq!(parse_files_placement(None), FilesPlacement::Below);
        assert_eq!(FILES_PLACEMENT_STORAGE_KEY, "pi-web:sidebar-files-placement");
    }
}

#[cfg(test)]
mod use_files_placement_extra_tests {
    use super::*;

    #[test]
    fn the_parser_defaults_to_below() {
        assert_eq!(parse_files_placement(Some("below")), FilesPlacement::Below);
        assert_eq!(parse_files_placement(Some("Tab")), FilesPlacement::Below);
        assert_eq!(parse_files_placement(Some("")), FilesPlacement::Below);
        assert_eq!(parse_files_placement(Some("junk")), FilesPlacement::Below);
    }

    #[test]
    fn writing_round_trips() {
        assert!(files_placement_round_trips(FilesPlacement::Below));
        assert!(files_placement_round_trips(FilesPlacement::Tab));
        assert_eq!(files_placement_raw(FilesPlacement::Below), "below");
        assert_eq!(files_placement_raw(FilesPlacement::Tab), "tab");
    }

    #[test]
    fn phones_always_use_tabs() {
        assert_eq!(
            files_placement_for_device(Some("below"), true),
            FilesPlacement::Tab
        );
        assert_eq!(
            files_placement_for_device(None, true),
            FilesPlacement::Tab
        );
        assert_eq!(
            files_placement_for_device(Some("below"), false),
            FilesPlacement::Below
        );
        assert_eq!(
            files_placement_for_device(Some("tab"), false),
            FilesPlacement::Tab
        );
        assert_eq!(
            files_placement_for_device(None, false),
            FilesPlacement::Below
        );
    }

    #[test]
    fn the_two_surfaces_are_exclusive() {
        assert!(files_are_in_tab(FilesPlacement::Tab, false));
        assert!(!files_are_in_tab(FilesPlacement::Below, false));
        assert!(files_are_in_tab(FilesPlacement::Below, true));
        assert!(files_are_below_sessions(FilesPlacement::Below, false));
        assert!(!files_are_below_sessions(FilesPlacement::Below, true));
        assert!(!files_are_below_sessions(FilesPlacement::Tab, false));
    }
}

#[cfg(test)]
mod use_files_placement_depth_tests {
    use super::*;

    #[test]
    fn parse_is_strict_and_case_sensitive() {
        assert_eq!(parse_files_placement(Some("tab")), FilesPlacement::Tab);
        assert_eq!(parse_files_placement(Some(" tab ")), FilesPlacement::Below);
        assert_eq!(parse_files_placement(Some("below")), FilesPlacement::Below);
        assert_eq!(parse_files_placement(Some("TAB")), FilesPlacement::Below);
        assert_eq!(FILES_PLACEMENT_DEFAULT, FilesPlacement::Below);
    }

    #[test]
    fn device_rule_overrides_every_stored_value_on_phones() {
        for stored in [None, Some("tab"), Some("below"), Some("junk")] {
            assert_eq!(files_placement_for_device(stored, true), FilesPlacement::Tab);
            assert!(files_are_in_tab(FilesPlacement::Below, true));
            assert!(!files_are_below_sessions(FilesPlacement::Below, true));
        }
        assert_eq!(files_placement_for_device(Some("tab"), false), FilesPlacement::Tab);
        assert_eq!(files_placement_for_device(Some("junk"), false), FilesPlacement::Below);
    }

    #[test]
    fn every_choice_round_trips_and_matches_its_raw() {
        assert_eq!(files_placement_raw(FilesPlacement::Below), "below");
        assert_eq!(files_placement_raw(FilesPlacement::Tab), "tab");
        assert!(files_placement_round_trips(FilesPlacement::Below));
        assert!(files_placement_round_trips(FilesPlacement::Tab));
        assert_eq!(parse_files_placement(None), FILES_PLACEMENT_DEFAULT);
    }
}
