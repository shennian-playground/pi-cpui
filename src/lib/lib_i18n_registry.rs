//! Translated from pi-web lib/i18n/registry.ts.
//!
//! Every pack at once, for the server and tests; the browser loads one.

use crate::lib::lib_i18n_types::LocalePlugin;

pub use crate::lib::lib_i18n_locales::resolve_browser_locale;

/// `localePlugins`, in registration order.
pub fn locale_plugins() -> Vec<&'static LocalePlugin> {
    vec![
        &crate::lib::lib_i18n_messages_en::LOCALE,
        &crate::lib::lib_i18n_messages_zh_cn::LOCALE,
        &crate::lib::lib_i18n_messages_zh_tw::LOCALE,
        &crate::lib::lib_i18n_messages_ko::LOCALE,
        &crate::lib::lib_i18n_messages_ru::LOCALE,
        &crate::lib::lib_i18n_messages_ar::LOCALE,
    ]
}

/// `getLocalePlugin(id)`: the registered pack, if any.
pub fn get_locale_plugin(id: &str) -> Option<&'static LocalePlugin> {
    locale_plugins().into_iter().find(|plugin| plugin.id == id)
}

/// `getSupportedLocales`: ids in stable registration order.
pub fn get_supported_locales() -> Vec<&'static str> {
    locale_plugins().iter().map(|plugin| plugin.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugins_are_registered_in_source_order() {
        assert_eq!(get_supported_locales(), vec!["en", "zh-CN", "zh-TW", "ko", "ru", "ar"]);
        assert_eq!(get_locale_plugin("ko").unwrap().label, "한국어");
        assert!(get_locale_plugin("fr").is_none());
    }

    #[test]
    fn every_pack_has_the_english_key_set() {
        let english: Vec<&str> = get_locale_plugin("en").unwrap().messages.iter().map(|(key, _)| *key).collect();
        for plugin in locale_plugins() {
            let keys: Vec<&str> = plugin.messages.iter().map(|(key, _)| *key).collect();
            assert_eq!(keys, english, "{}", plugin.id);
        }
    }

    #[test]
    fn reexported_browser_resolution_works() {
        assert_eq!(resolve_browser_locale(&["zh-TW".to_string()]).id(), "zh-TW");
    }
}
