//! Translated from pi-web lib/i18n/locales.ts.
//!
//! The languages as the browser knows them before it has their packs: English
//! is the fallback, and each other pack loads on demand.
//!
//! TODO(untranslated): loadLocale's dynamic `import()` chunks — lazy module
//! loading is a browser/bundler host feature; `load_locale` returns the
//! registered pack synchronously.

use crate::lib::lib_i18n_types::{Locale, LocaleOption, LocalePlugin};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocaleEntry {
    pub id: &'static str,
    pub label: &'static str,
}

/// `LOCALES`, in registry order.
pub const LOCALES: [LocaleEntry; 6] = [
    LocaleEntry { id: "en", label: "English" },
    LocaleEntry { id: "zh-CN", label: "简体中文" },
    LocaleEntry { id: "zh-TW", label: "繁體中文" },
    LocaleEntry { id: "ko", label: "한국어" },
    LocaleEntry { id: "ru", label: "Русский" },
    LocaleEntry { id: "ar", label: "العربية" },
];

/// `localeOptions`: the language menu's rows, in registry order.
pub fn locale_options() -> Vec<LocaleOption> {
    LOCALES.iter().map(|entry| LocaleOption { id: entry.id, label: entry.label }).collect()
}

/// `isLocale`: one of the built-in ids.
pub fn is_locale(value: &str) -> bool {
    LOCALES.iter().any(|entry| entry.id == value)
}

/// One language's pack.
pub fn load_locale(id: Locale) -> LocalePlugin {
    match id {
        Locale::En => crate::lib::lib_i18n_messages_en::LOCALE,
        Locale::ZhCn => crate::lib::lib_i18n_messages_zh_cn::LOCALE,
        Locale::ZhTw => crate::lib::lib_i18n_messages_zh_tw::LOCALE,
        Locale::Ko => crate::lib::lib_i18n_messages_ko::LOCALE,
        Locale::Ru => crate::lib::lib_i18n_messages_ru::LOCALE,
        Locale::Ar => crate::lib::lib_i18n_messages_ar::LOCALE,
    }
}

/// `resolveBrowserLocale`: the browser's ordered languages to a built-in
/// locale, English when none matches.
pub fn resolve_browser_locale(languages: &[String]) -> Locale {
    for language in languages {
        let normalized = language.to_lowercase();
        let matches = |prefix: &str| normalized == prefix || normalized.starts_with(&format!("{prefix}-"));
        if matches("en") {
            return Locale::En;
        }
        if normalized == "zh" || matches("zh-cn") || matches("zh-sg") || matches("zh-hans") {
            return Locale::ZhCn;
        }
        if matches("zh-tw") || matches("zh-hk") || matches("zh-mo") || matches("zh-hant") {
            return Locale::ZhTw;
        }
        if normalized.starts_with("zh-") {
            return Locale::ZhCn;
        }
        if matches("ko") {
            return Locale::Ko;
        }
        if matches("ru") {
            return Locale::Ru;
        }
        if matches("ar") {
            return Locale::Ar;
        }
    }
    Locale::En
}

#[cfg(test)]
mod tests {
    use super::*;

    fn languages(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn options_follow_registry_order() {
        let options = locale_options();
        let ids: Vec<&str> = options.iter().map(|option| option.id).collect();
        assert_eq!(ids, vec!["en", "zh-CN", "zh-TW", "ko", "ru", "ar"]);
        assert_eq!(options[1].label, "简体中文");
        assert_eq!(options[5].label, "العربية");
    }

    #[test]
    fn locale_predicate_matches_registry() {
        assert!(is_locale("en"));
        assert!(is_locale("zh-CN"));
        assert!(!is_locale("fr"));
        assert!(!is_locale("en-US"));
    }

    #[test]
    fn loading_returns_the_registered_pack() {
        assert_eq!(load_locale(Locale::En).label, "English");
        assert_eq!(load_locale(Locale::ZhTw).id, "zh-TW");
        assert_eq!(load_locale(Locale::Ar).messages.len(), 1917);
    }

    #[test]
    fn browser_languages_resolve_like_source() {
        assert_eq!(resolve_browser_locale(&languages(&["fr", "en-US"])), Locale::En);
        assert_eq!(resolve_browser_locale(&languages(&["zh"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["zh-Hans-CN"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["zh-SG"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["zh-TW"])), Locale::ZhTw);
        assert_eq!(resolve_browser_locale(&languages(&["zh-HK"])), Locale::ZhTw);
        assert_eq!(resolve_browser_locale(&languages(&["zh-Hant"])), Locale::ZhTw);
        assert_eq!(resolve_browser_locale(&languages(&["zh-XX"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["ko-KR"])), Locale::Ko);
        assert_eq!(resolve_browser_locale(&languages(&["ru"])), Locale::Ru);
        assert_eq!(resolve_browser_locale(&languages(&["ar-EG"])), Locale::Ar);
        assert_eq!(resolve_browser_locale(&[]), Locale::En);
        assert_eq!(resolve_browser_locale(&languages(&["de", "ja"])), Locale::En);
    }
}

#[cfg(test)]
mod lib_i18n_locales_depth_tests {
    use super::*;

    fn languages(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn the_registry_order_matches_source() {
        let options = locale_options();
        let ids: Vec<&str> = options.iter().map(|option| option.id).collect();
        assert_eq!(ids, vec!["en", "zh-CN", "zh-TW", "ko", "ru", "ar"]);
        assert_eq!(options[1].label, "简体中文");
        assert_eq!(options[5].label, "العربية");
    }

    #[test]
    fn the_locale_predicate_matches_the_registry() {
        assert!(is_locale("en"));
        assert!(is_locale("zh-CN"));
        assert!(!is_locale("fr"));
        assert!(!is_locale("en-US"));
    }

    #[test]
    fn the_browser_languages_resolve_like_source() {
        assert_eq!(resolve_browser_locale(&languages(&["fr", "en-US"])), Locale::En);
        assert_eq!(resolve_browser_locale(&languages(&["en-GB"])), Locale::En);
        assert_eq!(resolve_browser_locale(&languages(&["zh"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["zh-Hans-CN"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["zh-SG"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["zh-TW"])), Locale::ZhTw);
        assert_eq!(resolve_browser_locale(&languages(&["zh-HK"])), Locale::ZhTw);
        assert_eq!(resolve_browser_locale(&languages(&["zh-Hant"])), Locale::ZhTw);
        assert_eq!(resolve_browser_locale(&languages(&["zh-XX"])), Locale::ZhCn);
        assert_eq!(resolve_browser_locale(&languages(&["ko-KR"])), Locale::Ko);
        assert_eq!(resolve_browser_locale(&languages(&["ru"])), Locale::Ru);
        assert_eq!(resolve_browser_locale(&languages(&["ar-EG"])), Locale::Ar);
        assert_eq!(resolve_browser_locale(&languages(&["de", "ja"])), Locale::En);
        assert_eq!(resolve_browser_locale(&[]), Locale::En);
    }

    #[test]
    fn the_packs_load_from_the_registry() {
        assert_eq!(load_locale(Locale::En).label, "English");
        assert_eq!(load_locale(Locale::ZhTw).id, "zh-TW");
        assert_eq!(load_locale(Locale::Ar).messages.len(), 1917);
    }
}
