//! Translated from pi-web hooks/usePrismLanguages.ts, function by function:
//! `usePrismLanguage(lang, enabled = true)` — a `rerender` reducer
//! (`(count) => count + 1`), `ready = prismLanguageReady(lang)`, and the
//! effect keyed on `[enabled, lang, ready]`: when `ready` or `!enabled` it
//! returns; otherwise it sets `active = true` and calls
//! `loadPrismLanguage(lang)`, re-rendering when the promise resolves and doing
//! nothing (staying plain text, the next highlighter to mount retries) when it
//! rejects; the cleanup sets `active = false` so a late settle cannot re-render
//! a gone highlighter. The hook returns `ready`.
//!
//! TODO(untranslated): `useReducer`/`useEffect` and the dynamic
//! `loadPrismLanguage` import — React/Prism; the load-once-per-mount latch, the
//! `active` guard and the ready rule are below.
//! Integration: `loadPrismLanguage` and `prismLanguageReady` live in
//! lib/prism-languages.ts (another line); the ready predicate is the parameter
//! here.

pub const MODULE: &str = "hooks/usePrismLanguages.ts";

/// `loadPrismLanguage` is called only while enabled and not yet ready.
pub fn should_load_prism_language(ready: bool, enabled: bool) -> bool {
    !ready && !enabled_is_false(enabled)
}

fn enabled_is_false(enabled: bool) -> bool {
    !enabled
}

/// The reducer's step: `(count) => count + 1`.
pub fn rerender_count(count: u64) -> u64 {
    count + 1
}

/// The hook's state: the rerender counter, whether the load is in flight and
/// whether the component is still mounted (`active`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PrismLanguageState {
    pub renders: u64,
    pub loading: bool,
    pub active: bool,
}

impl PrismLanguageState {
    /// The effect body: sets `active = true` and starts the load. Returns
    /// whether the load was started (and so whether a settle can do anything).
    pub fn begin(&mut self, ready: bool, enabled: bool) -> bool {
        if !should_load_prism_language(ready, enabled) {
            return false;
        }
        self.active = true;
        self.loading = true;
        true
    }

    /// The promise resolved: re-render only while still active.
    pub fn on_loaded(&mut self) -> bool {
        self.loading = false;
        if !self.active {
            return false;
        }
        self.renders = rerender_count(self.renders);
        true
    }

    /// The promise rejected: stay plain text; the next highlighter to mount
    /// retries. Nothing is dispatched.
    pub fn on_failed(&mut self) {
        self.loading = false;
    }

    /// The effect cleanup: a late settle cannot re-render.
    pub fn on_cleanup(&mut self) {
        self.active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_load_rule_matches_source() {
        assert!(should_load_prism_language(false, true));
        assert!(!should_load_prism_language(true, true));
        assert!(!should_load_prism_language(false, false));
        assert!(!should_load_prism_language(true, false));
        assert_eq!(rerender_count(0), 1);
        assert_eq!(rerender_count(3), 4);
    }
}

#[cfg(test)]
mod use_prism_languages_extra_tests {
    use super::*;

    #[test]
    fn a_ready_language_never_loads() {
        let mut state = PrismLanguageState::default();
        assert!(!state.begin(true, true));
        assert!(!state.active);
        assert!(!state.loading);
    }

    #[test]
    fn a_disabled_highlighter_never_loads() {
        let mut state = PrismLanguageState::default();
        assert!(!state.begin(false, false));
        assert!(!state.active);
    }

    #[test]
    fn a_resolved_load_rerenders_once() {
        let mut state = PrismLanguageState::default();
        assert!(state.begin(false, true));
        assert!(state.loading);
        assert!(state.on_loaded());
        assert_eq!(state.renders, 1);
        assert!(!state.loading);
    }

    #[test]
    fn a_late_settle_does_not_rerender() {
        let mut state = PrismLanguageState::default();
        state.begin(false, true);
        state.on_cleanup();
        assert!(!state.on_loaded());
        assert_eq!(state.renders, 0);
    }

    #[test]
    fn a_failed_load_stays_plain_text() {
        let mut state = PrismLanguageState::default();
        state.begin(false, true);
        state.on_failed();
        assert!(!state.loading);
        assert_eq!(state.renders, 0);
        // The next highlighter to mount retries with a fresh state.
        let mut next = PrismLanguageState::default();
        assert!(next.begin(false, true));
    }
}
