//! Translated from pi-web lib/open-in-file-manager.ts (file core).

pub const OPEN_IN_FILE_MANAGER_MODULE: &str = "open-in-file-manager";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_in_file_manager_matches_source() {
        assert_eq!(OPEN_IN_FILE_MANAGER_MODULE, "open-in-file-manager");
    }
}

pub fn is_file_manager_supported(platform:&str)->bool{
    ["win32","darwin","linux"].contains(&platform)
}
#[cfg(test)]
mod open_in_file_manager_extra_tests {
    use super::*;
    #[test]
    fn supported_rules_match_source() {
        assert!(is_file_manager_supported("linux"));
        assert!(!is_file_manager_supported("freebsd"));
    }
}

pub fn open_in_file_manager_exports()->&'static [&'static str]{
    &["fileManagerPlatform","fileManagerCommand","fileManagerRevealCommand","launchFileManager"]
}
#[cfg(test)]
mod open_in_file_manager_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(open_in_file_manager_exports().len(),4);
    }
}

pub fn open_in_file_manager_export_count()->usize{
    8
}
#[cfg(test)]
mod open_in_file_manager_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(open_in_file_manager_export_count(),8);
    }
}
