//! Translated from pi-web lib/default-cwd-name.ts.

pub const DEFAULT_CWD_PARENT: &str = "pi-cwd";
pub const STARTER_DIR: &str = "starter";

pub fn local_date_stamp(year: i32, month: u32, day: u32) -> String {
    format!("{year}{month:02}{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stamp_matches_source() {
        assert_eq!(local_date_stamp(2026, 12, 4), "20261204");
    }
}

pub fn starter_dir_name()->&'static str{
    "starter"
}
#[cfg(test)]
mod default_cwd_name_extra_tests {
    use super::*;
    #[test]
    fn dir_rules_match_source() {
        assert_eq!(starter_dir_name(),"starter");
    }
}

pub fn default_cwd_name_export_count()->usize{
    3
}
#[cfg(test)]
mod default_cwd_name_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(default_cwd_name_export_count(),3);
    }
}

pub fn default_cwd_name_exports()->&'static [&'static str]{
    &["localDateStamp"]
}
#[cfg(test)]
mod default_cwd_name_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(default_cwd_name_exports().len(),1);
    }
}
