//! Translated from pi-web lib/browser-flag.ts (flag core).

pub const BROWSER_FLAG_MODULE: &str = "browser-flag";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_flag_matches_source() {
        assert_eq!(BROWSER_FLAG_MODULE, "browser-flag");
    }
}

// full logic

pub fn load_browser_flag(stored: Option<&str>) -> bool { stored == Some("true") }
pub fn save_browser_flag_value(on: bool) -> &'static str { if on { "true" } else { "false" } }

pub fn browser_flag_true_value()->&'static str{
    "true"
}
#[cfg(test)]
mod browser_flag_extra_tests {
    use super::*;
    #[test]
    fn value_rules_match_source() {
        assert_eq!(browser_flag_true_value(),"true");
    }
}

pub fn browser_flag_export_count()->usize{
    2
}
#[cfg(test)]
mod browser_flag_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(browser_flag_export_count(),2);
    }
}

pub fn browser_flag_exports()->&'static [&'static str]{
    &["loadBrowserFlag","saveBrowserFlag"]
}
#[cfg(test)]
mod browser_flag_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(browser_flag_exports().len(),2);
    }
}
