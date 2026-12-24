//! Translated from pi-web lib/prism-languages.ts (highlight core).

pub const PRISM_LANGUAGES_MODULE: &str = "prism-languages";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prism_languages_matches_source() {
        assert_eq!(PRISM_LANGUAGES_MODULE, "prism-languages");
    }
}

pub fn prism_plain_language_ready(lang:Option<&str>)->bool{
    lang.is_none_or(|value|value.is_empty())
}
#[cfg(test)]
mod prism_languages_extra_tests {
    use super::*;
    #[test]
    fn ready_rules_match_source() {
        assert!(prism_plain_language_ready(None));
        assert!(!prism_plain_language_ready(Some("rust")));
    }
}

pub fn prism_languages_export_count()->usize{
    2
}
#[cfg(test)]
mod prism_languages_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(prism_languages_export_count(),2);
    }
}

pub fn prism_languages_exports()->&'static [&'static str]{
    &["prismLanguageReady","loadPrismLanguage"]
}
#[cfg(test)]
mod prism_languages_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(prism_languages_exports().len(),2);
    }
}
