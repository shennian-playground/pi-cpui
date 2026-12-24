//! Translated from pi-web lib/i18n/types.ts.
//!
//! The built-in locales, message keys and the `Translate` shape.

use std::collections::HashMap;

/// The built-in UI languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    ZhCn,
    ZhTw,
    Ko,
    Ru,
    Ar,
}

impl Locale {
    pub fn id(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::Ko => "ko",
            Self::Ru => "ru",
            Self::Ar => "ar",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "en" => Some(Self::En),
            "zh-CN" => Some(Self::ZhCn),
            "zh-TW" => Some(Self::ZhTw),
            "ko" => Some(Self::Ko),
            "ru" => Some(Self::Ru),
            "ar" => Some(Self::Ar),
            _ => None,
        }
    }

    pub fn all() -> [Locale; 6] {
        [Self::En, Self::ZhCn, Self::ZhTw, Self::Ko, Self::Ru, Self::Ar]
    }
}

/// `MessageKey`: one of the English pack's keys; Rust keeps it as a string and
/// the message tables own the authoritative set.
pub type MessageKey = &'static str;

/// `TranslationParams`: string or number interpolation values.
pub type TranslationParams = HashMap<String, String>;

/// `LocaleOption`: a language menu row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocaleOption {
    pub id: &'static str,
    pub label: &'static str,
}

/// `LocalePlugin`: a registered language pack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalePlugin {
    pub id: &'static str,
    pub label: &'static str,
    pub messages: &'static [(&'static str, &'static str)],
}

impl LocalePlugin {
    pub fn message(&self, key: &str) -> Option<&'static str> {
        self.messages
            .iter()
            .find(|(existing, _)| *existing == key)
            .map(|(_, value)| *value)
    }
}

/// `Translate`: a message key and params to the text in the current locale.
pub type Translate<'a> = dyn Fn(MessageKey, Option<&TranslationParams>) -> String + 'a;

/// `isLocale` for a string id.
pub fn is_locale_type(value: &str) -> bool {
    Locale::from_id(value).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_ids_match_source() {
        assert_eq!(Locale::En.id(), "en");
        assert_eq!(Locale::ZhCn.id(), "zh-CN");
        assert_eq!(Locale::ZhTw.id(), "zh-TW");
        assert_eq!(Locale::Ko.id(), "ko");
        assert_eq!(Locale::Ru.id(), "ru");
        assert_eq!(Locale::Ar.id(), "ar");
        assert!(is_locale_type("ar"));
        assert!(!is_locale_type("fr"));
        assert_eq!(Locale::from_id("zh-TW"), Some(Locale::ZhTw));
        assert_eq!(Locale::all().len(), 6);
    }

    #[test]
    fn plugin_looks_up_messages() {
        let plugin = LocalePlugin {
            id: "x",
            label: "X",
            messages: &[("a", "A"), ("b", "B")],
        };
        assert_eq!(plugin.message("b"), Some("B"));
        assert_eq!(plugin.message("c"), None);
    }

    #[test]
    fn locale_options_carry_id_and_label() {
        let option = LocaleOption { id: "zh-CN", label: "简体中文" };
        assert_eq!(option.id, "zh-CN");
        assert_eq!(option.label, "简体中文");
    }
}
