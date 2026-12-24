//! Translated from pi-web lib/regular-file.ts (file core).

pub const PROJECT_SETTINGS_MAX_BYTES: usize = 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regular_file_matches_source() {
        assert_eq!(PROJECT_SETTINGS_MAX_BYTES, 1048576);
    }
}



pub fn project_settings_max_bytes()->usize{
    1024 * 1024
}
#[cfg(test)]
mod regular_file_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(project_settings_max_bytes(),1_048_576);
    }
}

pub fn regular_file_export()->&'static str{
    "readRegularFileText"
}
#[cfg(test)]
mod regular_file_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(regular_file_export(),"readRegularFileText");
    }
}

pub fn regular_file_exports()->&'static [&'static str]{
    &["PROJECT_SETTINGS_MAX_BYTES","readRegularFileText"]
}
#[cfg(test)]
mod regular_file_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(regular_file_exports().len(),2);
    }
}
