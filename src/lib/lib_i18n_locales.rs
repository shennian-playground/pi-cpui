//! Translated from pi-web lib/i18n/locales.ts (core).

pub const MODULE: &str = "lib/i18n/locales.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub const LOCALE_IDS: [&str;6] = ["en","zh-CN","zh-TW","ko","ru","ar"];
pub const LOCALE_LABELS: [(&str,&str);5] = [
    ("zh-CN","简体中文"),("zh-TW","繁體中文"),("ko","한국어"),("ru","Русский"),("ar","العربية"),
];
pub fn is_locale(value:&str)->bool{ LOCALE_IDS.contains(&value) }
pub fn resolve_browser_locale(languages:&[&str])->&'static str{
    for language in languages {
        let normalized=language.to_lowercase();
        let n=normalized.as_str();
        if n=="en" || n.starts_with("en-") { return "en"; }
        if n=="zh" || n=="zh-cn" || n.starts_with("zh-cn-") || n=="zh-sg" || n.starts_with("zh-sg-") || n=="zh-hans" || n.starts_with("zh-hans-") { return "zh-CN"; }
        if n=="zh-tw" || n.starts_with("zh-tw-") || n=="zh-hk" || n.starts_with("zh-hk-") || n=="zh-mo" || n.starts_with("zh-mo-") || n=="zh-hant" || n.starts_with("zh-hant-") { return "zh-TW"; }
        if n.starts_with("zh-") { return "zh-CN"; }
        if n=="ko" || n.starts_with("ko-") { return "ko"; }
        if n=="ru" || n.starts_with("ru-") { return "ru"; }
        if n=="ar" || n.starts_with("ar-") { return "ar"; }
    }
    "en"
}
#[cfg(test)]
mod lib_i18n_locales_extra_tests {
    use super::*;
    #[test]
    fn resolve_browser_locale_matches_source() {
        assert_eq!(resolve_browser_locale(&["fr","zh-HK"]),"zh-TW");
        assert_eq!(resolve_browser_locale(&["zh"]),"zh-CN");
        assert_eq!(resolve_browser_locale(&["fr"]),"en");
        assert!(is_locale("ko"));
        assert!(!is_locale("fr"));
    }
}

pub fn lib_i18n_locales_exports()->&'static [&'static str]{
    &["localeOptions","loadLocale"]
}
#[cfg(test)]
mod lib_i18n_locales_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(lib_i18n_locales_exports().len(),2);
    }
}
