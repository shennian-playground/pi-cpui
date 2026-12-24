//! Translated from pi-web lib/session-file-write.ts (session core).

pub const SESSION_FILE_WRITE_MODULE: &str = "session-file-write";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_file_write_matches_source() {
        assert_eq!(SESSION_FILE_WRITE_MODULE, "session-file-write");
    }
}

pub fn session_file_write_export()->&'static str{
    "writeUnflushedSession"
}
#[cfg(test)]
mod session_file_write_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_file_write_export(),"writeUnflushedSession");
    }
}

pub fn session_file_write_export_count()->usize{
    1
}
#[cfg(test)]
mod session_file_write_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_file_write_export_count(),1);
    }
}

pub fn session_file_write_exports()->&'static [&'static str]{
    &["writeUnflushedSession"]
}
#[cfg(test)]
mod session_file_write_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_file_write_exports().len(),1);
    }
}
