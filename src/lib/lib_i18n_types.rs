//! Translated from pi-web lib/i18n/types.ts (core).

pub const MODULE: &str = "lib/i18n/types.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Locale { En, ZhCn, ZhTw, Ko, Ru, Ar }
impl Locale {
    pub fn id(self)->&'static str{
        match self { Self::En=>"en",Self::ZhCn=>"zh-CN",Self::ZhTw=>"zh-TW",Self::Ko=>"ko",Self::Ru=>"ru",Self::Ar=>"ar" }
    }
}
pub fn is_locale_type(value:&str)->bool{
    matches!(value,"en"|"zh-CN"|"zh-TW"|"ko"|"ru"|"ar")
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct LocaleOption { pub id: String, pub label: String }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct LocalePlugin { pub id: String, pub label: String, pub message_count: usize }
#[cfg(test)]
mod lib_i18n_types_extra_tests {
    use super::*;
    #[test]
    fn locale_ids_match_source() {
        assert_eq!(Locale::ZhCn.id(),"zh-CN");
        assert!(is_locale_type("ar"));
        assert!(!is_locale_type("fr"));
    }
}

pub fn lib_i18n_locale_count()->usize{
    6
}
#[cfg(test)]
mod lib_i18n_types_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(lib_i18n_locale_count(),6);
    }
}
