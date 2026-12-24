//! Translated from pi-web hooks/useI18n.tsx, function by function:
//! `LOCALE_STORAGE_KEY = "pi-locale"`, `LOCALE_WAIT_MS = 3_000` (how long
//! `waitForLocale` holds the page back for its pack before it shows in
//! English), `readInitialLocale` (the stored locale when `isLocale` accepts
//! it, a storage throw silently falls through; otherwise
//! `resolveBrowserLocale(navigator.languages.length ? navigator.languages :
//! [navigator.language])`), `I18nProvider`'s state (`pack` starting at
//! `enLocale`, `ready` starting at `!waitForLocale`, `wantedRef` starting at
//! `"en"`), `showLocale` (set `wantedRef` first, `await loadLocale(next)`, and
//! drop the pack when `wantedRef !== next` — a slower pack that arrives after
//! another choice is dropped; otherwise set the pack and
//! `document.documentElement.lang = next`; a failed fetch leaves the text as
//! it is), the mount effect (set `lang = "en"`, return ready at once when the
//! initial locale is `"en"`, else arm the `LOCALE_WAIT_MS` timer and let
//! `showLocale` clear it and set ready), `setLocale` (fire `showLocale`, store
//! `next` under `"pi-locale"`), the memoised context value (`locale` is
//! `pack.id`, `messages` is `{ en: enLocale.messages, [locale]: pack.messages }`,
//! `t` is `translateMessage(locale, key, messages, params)`,
//! `supportedLocales` is `localeOptions`) and `useI18n`, which throws
//! `useI18n must be used inside I18nProvider` outside the provider.
//!
//! TODO(untranslated): the React context, `useMemo`/`useCallback`/`useEffect`
//! and rendering `children` or `null` while `ready` is false — React; the
//! state machine, the race guard and the strings are below.
//! TODO(untranslated): `document.documentElement.lang` and
//! `localStorage` — DOM; the values are `locale_lang_attr` and the storage key.
//! Integration: `isLocale`, `loadLocale`, `localeOptions`, `resolveBrowserLocale`
//! (lib/i18n/locales.ts), `enLocale` (lib/i18n/messages/en.ts),
//! `translateMessage` (lib/i18n/format.ts) and the `Locale`/`LocaleOption`/
//! `LocalePlugin`/`Translate`/`TranslationParams` types (lib/i18n/types.ts)
//! are other lines' files; this module only restates their contract.

pub const MODULE: &str = "hooks/useI18n.tsx";

pub const LOCALE_STORAGE_KEY: &str = "pi-locale";
/// How long `waitForLocale` holds the page back for its pack before it shows
/// in English.
pub const LOCALE_WAIT_MS: u64 = 3_000;
/// The locale the page comes with, and the one `wantedRef` starts at.
pub const DEFAULT_LOCALE: &str = "en";
/// The thrown message when the hook is used outside the provider.
pub const I18N_OUTSIDE_PROVIDER_ERROR: &str = "useI18n must be used inside I18nProvider";

/// The `document.documentElement.lang` value for a locale — the locale id
/// itself, as `showLocale` assigns `` `${next}` `` and the mount effect
/// starts at `"en"`.
pub fn locale_lang_attr(locale: &str) -> &str {
    locale
}

/// `readInitialLocale` given the stored value and the browser's language list.
/// A stored value only wins when `is_locale` accepts it; a storage throw (`None`
/// stored) and an unacceptable value both fall to the browser resolution.
pub fn read_initial_locale(
    stored: Option<&str>,
    browser_languages: &[&str],
    navigator_language: &str,
    is_locale: impl Fn(&str) -> bool,
    resolve_browser_locale: impl Fn(&[&str]) -> String,
) -> String {
    if let Some(value) = stored {
        if is_locale(value) {
            return value.to_string();
        }
    }
    // `navigator.languages.length ? navigator.languages : [navigator.language]`
    if !browser_languages.is_empty() {
        resolve_browser_locale(browser_languages)
    } else {
        resolve_browser_locale(&[navigator_language])
    }
}

/// What `loadLocale(next)` answers when the chunk is fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalePack {
    /// `pack.id as Locale`.
    pub id: String,
    /// Whether the pack carries messages (a failed fetch produces none).
    pub loaded: bool,
}

/// The provider's state: the pack on show, whether the children render, the
/// language asked for last, and the `LOCALE_WAIT_MS` timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I18nState {
    pub pack_id: String,
    pub ready: bool,
    /// `wantedRef.current`.
    pub wanted: String,
    /// Whether the wait timer is armed.
    pub wait_timer_armed: bool,
    /// Whether the loader has not yet answered (`showLocale` in flight).
    pub loading: bool,
}

impl Default for I18nState {
    fn default() -> Self {
        Self {
            pack_id: DEFAULT_LOCALE.to_string(),
            ready: true,
            wanted: DEFAULT_LOCALE.to_string(),
            wait_timer_armed: false,
            loading: false,
        }
    }
}

impl I18nState {
    /// The provider's initial state for `waitForLocale`.
    pub fn for_provider(wait_for_locale: bool) -> Self {
        Self {
            pack_id: DEFAULT_LOCALE.to_string(),
            ready: !wait_for_locale,
            wanted: DEFAULT_LOCALE.to_string(),
            wait_timer_armed: false,
            loading: false,
        }
    }

    /// `showLocale(next)` up to the `await`: `wantedRef.current = next`.
    pub fn begin_show(&mut self, next: &str) {
        self.wanted = next.to_string();
        self.loading = true;
    }

    /// The awaited load settling. A pack for a locale other than the one
    /// wanted last is dropped; a failed load leaves the text as it is. Returns
    /// whether the pack was applied.
    pub fn settle_show(&mut self, next: &str, pack: Option<&LocalePack>) -> bool {
        if self.wanted != next {
            return false;
        }
        self.loading = false;
        match pack {
            Some(pack) if pack.loaded => {
                self.pack_id = pack.id.clone();
                true
            }
            _ => false,
        }
    }

    /// The mount effect: an `"en"` initial locale is ready at once (nothing
    /// waits); any other initial locale arms the wait timer.
    pub fn mount(&mut self, initial_locale: &str) {
        if initial_locale == DEFAULT_LOCALE {
            self.ready = true;
            self.wait_timer_armed = false;
            return;
        }
        self.wait_timer_armed = true;
    }

    /// `showLocale(initial).then(() => { clearTimeout(timer); setReady(true) })`:
    /// whatever the loader does — a applied pack, a dropped pack (`None`) or a
    /// failed fetch — the page becomes ready and the timer is cleared.
    pub fn show_locale_settled(&mut self) {
        self.wait_timer_armed = false;
        self.ready = true;
    }

    /// The wait timer firing on its own: the page shows in English.
    pub fn wait_timer_fired(&mut self) {
        self.wait_timer_armed = false;
        self.ready = true;
    }

    /// Whether the children render: `ready ? children : null`.
    pub fn renders_children(&self) -> bool {
        self.ready
    }
}

/// `setLocale`: the locale switches optimistically — `showLocale` is fired
/// without awaiting and the value is persisted at once, so the stored choice
/// is the latest even if the pack fails to load.
pub fn locale_storage_value(next: &str) -> &str {
    next
}

/// The memoised messages map: `{ en: enLocale.messages, [locale]: pack.messages }`
/// — English is always present, and the shown locale's pack overrides it (for
/// `"en"` that is the same entry).
pub fn messages_for(locale: &str, pack_id: &str) -> Vec<String> {
    let mut ids = vec![DEFAULT_LOCALE.to_string()];
    let shown = if pack_id.is_empty() { locale } else { pack_id };
    if shown != DEFAULT_LOCALE {
        ids.push(shown.to_string());
    }
    ids
}

/// The error `useI18n` throws outside the provider: `Error("useI18n must be
/// used inside I18nProvider")`. Returns the message when the context is
/// absent.
pub fn i18n_context_error(has_context: bool) -> Option<&'static str> {
    if has_context {
        None
    } else {
        Some(I18N_OUTSIDE_PROVIDER_ERROR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i18n_constants_match_source() {
        assert_eq!(LOCALE_STORAGE_KEY, "pi-locale");
        assert_eq!(LOCALE_WAIT_MS, 3_000);
        assert_eq!(DEFAULT_LOCALE, "en");
        assert_eq!(
            I18N_OUTSIDE_PROVIDER_ERROR,
            "useI18n must be used inside I18nProvider"
        );
    }

    #[test]
    fn the_context_error_matches_source() {
        assert_eq!(i18n_context_error(true), None);
        assert_eq!(
            i18n_context_error(false),
            Some("useI18n must be used inside I18nProvider")
        );
    }
}

#[cfg(test)]
mod use_i18n_extra_tests {
    use super::*;

    fn locale_list(list: &[&str]) -> String {
        list.first().copied().unwrap_or("en").to_string()
    }

    #[test]
    fn a_stored_locale_wins_when_supported() {
        let ready = read_initial_locale(
            Some("ja"),
            &["zh-CN"],
            "zh-CN",
            |code| code == "ja" || code == "zh-CN",
            locale_list,
        );
        assert_eq!(ready, "ja");
    }

    #[test]
    fn an_unsupported_stored_locale_falls_to_the_browser() {
        let ready = read_initial_locale(
            Some("xx"),
            &["zh-CN", "en"],
            "en",
            |code| code == "ja" || code == "zh-CN",
            locale_list,
        );
        assert_eq!(ready, "zh-CN");
        // No stored value (a storage throw) is the same fall-through.
        let ready = read_initial_locale(None, &[], "zh-CN", |code| code == "zh-CN", locale_list);
        assert_eq!(ready, "zh-CN");
    }

    #[test]
    fn english_page_is_ready_at_once() {
        let mut state = I18nState::for_provider(true);
        assert!(!state.ready);
        state.mount("en");
        assert!(state.ready);
        assert!(!state.wait_timer_armed);
        assert!(state.renders_children());
    }

    #[test]
    fn another_locale_waits_for_its_pack() {
        let mut state = I18nState::for_provider(true);
        state.mount("ja");
        assert!(!state.ready);
        assert!(state.wait_timer_armed);
        state.begin_show("ja");
        assert!(state.settle_show(
            "ja",
            Some(&LocalePack {
                id: "ja".into(),
                loaded: true
            })
        ));
        assert_eq!(state.pack_id, "ja");
        state.show_locale_settled();
        assert!(state.ready);
        assert!(!state.wait_timer_armed);
    }

    #[test]
    fn the_wait_timer_shows_english() {
        let mut state = I18nState::for_provider(true);
        state.mount("ja");
        state.wait_timer_fired();
        assert!(state.ready);
        assert_eq!(state.pack_id, "en");
    }

    #[test]
    fn a_slow_pack_is_dropped() {
        let mut state = I18nState::for_provider(false);
        state.begin_show("ja");
        state.begin_show("zh-CN");
        // The Japanese pack lands after the Chinese choice was made.
        assert!(!state.settle_show(
            "ja",
            Some(&LocalePack {
                id: "ja".into(),
                loaded: true
            })
        ));
        assert_eq!(state.pack_id, "en");
        assert!(state.settle_show(
            "zh-CN",
            Some(&LocalePack {
                id: "zh-CN".into(),
                loaded: true
            })
        ));
        assert_eq!(state.pack_id, "zh-CN");
    }

    #[test]
    fn a_failed_load_leaves_the_text_alone() {
        let mut state = I18nState::for_provider(false);
        state.begin_show("ja");
        assert!(!state.settle_show(
            "ja",
            Some(&LocalePack {
                id: "ja".into(),
                loaded: false
            })
        ));
        assert_eq!(state.pack_id, "en");
        state.show_locale_settled();
        assert!(state.ready);
    }

    #[test]
    fn messages_always_carry_english() {
        assert_eq!(messages_for("en", "en"), vec!["en"]);
        assert_eq!(
            messages_for("ja", "ja"),
            vec!["en".to_string(), "ja".to_string()]
        );
        assert_eq!(locale_storage_value("ja"), "ja");
        assert_eq!(locale_lang_attr("ja"), "ja");
    }
}
