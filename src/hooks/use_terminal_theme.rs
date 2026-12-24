//! Translated from pi-web hooks/useTerminalTheme.ts, function by function:
//! the one `createStoredChoice` store behind every open terminal —
//! `createStoredChoice(TERMINAL_THEME_STORAGE_KEY, parseTerminalTheme,
//! TERMINAL_THEME_DEFAULT)` — `setTerminalTheme(next)` writing the choice, and
//! `useTerminalTheme()` reading it: "every open terminal shares one choice,
//! kept per browser."
//!
//! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and
//! `localStorage` — React/DOM; the shared-store contract (one value per
//! browser, every component and tab follows a change) is in
//! hooks/useStoredChoice.ts, this same line's file.
//! Integration: `parseTerminalTheme`, `TERMINAL_THEME_DEFAULT`,
//! `TERMINAL_THEME_STORAGE_KEY` and `TerminalTheme` live in
//! lib/terminal-theme.ts (another line); this module only wires them to the
//! store, so they are parameters in `terminal_theme_store_contract`.

pub const MODULE: &str = "hooks/useTerminalTheme.ts";

/// The store's three inputs, as the module-level `createStoredChoice` call
/// passes them: the storage key, the parser and the default. A terminal theme
/// is a string value in the stored-choice sense.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalThemeStoreSpec {
    pub storage_key: String,
    pub fallback: String,
}

/// The setter's contract: a terminal theme is a string choice, and every open
/// terminal sees the same value because there is exactly one store per
/// storage key.
pub fn terminal_theme_store_spec(
    storage_key: &str,
    default_theme: &str,
) -> TerminalThemeStoreSpec {
    TerminalThemeStoreSpec {
        storage_key: storage_key.to_string(),
        fallback: default_theme.to_string(),
    }
}

/// The parse rule the store applies: a stored raw value parses to a theme, and
/// anything the parser rejects (`None`) falls back to the default — the
/// `readStored` contract of `createStoredChoice`.
pub fn terminal_theme_from_storage(
    raw: Option<&str>,
    parse: impl Fn(Option<&str>) -> Option<String>,
    fallback: &str,
) -> String {
    parse(raw).unwrap_or_else(|| fallback.to_string())
}

/// The write's round-trip: the theme the setter stores is the string the
/// parser reads back. A terminal theme is *not* the parse of `"on"`/`"off"` —
/// the parser decides, and a theme the parser normalises comes back normalised.
pub fn terminal_theme_round_trips(
    theme: &str,
    parse: impl Fn(Option<&str>) -> Option<String>,
) -> bool {
    parse(Some(theme)).as_deref() == Some(theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: Option<&str>) -> Option<String> {
        match raw {
            Some("dark") | Some("light") => Some(raw.unwrap().to_string()),
            _ => None,
        }
    }

    #[test]
    fn the_store_spec_carries_the_key_and_default() {
        let spec = terminal_theme_store_spec("pi-terminal-theme", "system");
        assert_eq!(spec.storage_key, "pi-terminal-theme");
        assert_eq!(spec.fallback, "system");
    }

    #[test]
    fn the_parse_falls_back_to_the_default() {
        assert_eq!(
            terminal_theme_from_storage(Some("dark"), parse, "system"),
            "dark"
        );
        assert_eq!(
            terminal_theme_from_storage(Some("junk"), parse, "system"),
            "system"
        );
        assert_eq!(
            terminal_theme_from_storage(None, parse, "system"),
            "system"
        );
    }

    #[test]
    fn a_set_theme_reads_back() {
        assert!(terminal_theme_round_trips("dark", parse));
        assert!(terminal_theme_round_trips("light", parse));
        assert!(!terminal_theme_round_trips("junk", parse));
    }
}
