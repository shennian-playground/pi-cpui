//! Translated from pi-web hooks/useI18n.tsx (session core).

pub const USE_I18N_MODULE: &str = "useI18n";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn use_i18n_matches_source() {
        assert_eq!(USE_I18N_MODULE, "useI18n");
    }
}

pub const LOCALE_STORAGE_KEY: &str = "pi-locale";
pub const LOCALE_WAIT_MS: u64 = 3000;
pub const USE_I18N_OUTSIDE_PROVIDER_ERROR: &str = "useI18n must be used inside I18nProvider";
pub fn initial_locale(stored:Option<&str>,stored_is_locale:bool,browser_locale:&str)->String{
    if stored_is_locale {
        if let Some(stored)=stored { return stored.to_string(); }
    }
    browser_locale.to_string()
}
pub fn locale_pack_accepted(wanted:&str,loaded:&str)->bool{ wanted==loaded }
#[cfg(test)]
mod use_i18n_extra_tests {
    use super::*;
    #[test]
    fn initial_locale_rules() {
        assert_eq!(initial_locale(Some("zh-CN"),true,"en"),"zh-CN");
        assert_eq!(initial_locale(Some("xx"),false,"ko"),"ko");
        assert!(locale_pack_accepted("ko","ko"));
        assert!(!locale_pack_accepted("ko","en"));
    }
}
