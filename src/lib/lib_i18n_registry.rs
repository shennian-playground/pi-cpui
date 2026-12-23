//! Translated from pi-web lib/i18n/registry.ts (core).

pub const MODULE: &str = "lib/i18n/registry.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub const LOCALE_PLUGIN_IDS: [&str;6] = ["en","zh-CN","zh-TW","ko","ru","ar"];
pub fn get_supported_locales()->Vec<&'static str>{ LOCALE_PLUGIN_IDS.to_vec() }
pub fn get_locale_plugin_index(id:&str)->Option<usize>{
    LOCALE_PLUGIN_IDS.iter().position(|plugin|*plugin==id)
}
#[cfg(test)]
mod lib_i18n_registry_extra_tests {
    use super::*;
    #[test]
    fn registry_order_matches_source() {
        assert_eq!(get_supported_locales(),vec!["en","zh-CN","zh-TW","ko","ru","ar"]);
        assert_eq!(get_locale_plugin_index("ko"),Some(3));
        assert_eq!(get_locale_plugin_index("fr"),None);
    }
}
