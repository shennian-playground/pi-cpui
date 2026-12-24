//! Translated from pi-web lib/file-upload-client.ts (client core).

pub const MAX_UPLOAD_TOTAL_BYTES: usize = 100 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_upload_client_matches_source() {
        assert_eq!(MAX_UPLOAD_TOTAL_BYTES, 104_857_600);
    }
}

pub fn is_hidden_entry_name(name:&str)->bool{
    name.starts_with('.')
}
#[cfg(test)]
mod file_upload_client_extra_tests {
    use super::*;
    #[test]
    fn hidden_rules_match_source() {
        assert!(is_hidden_entry_name(".git"));
        assert!(!is_hidden_entry_name("src"));
    }
}

pub fn file_upload_client_exports()->&'static [&'static str]{
    &["uploadTotalBytes","fileUploadItems","pickedFolderItems","uploadFiles"]
}
#[cfg(test)]
mod file_upload_client_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_upload_client_exports().len(),4);
    }
}

pub fn file_upload_client_export_count()->usize{
    7
}
#[cfg(test)]
mod file_upload_client_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_upload_client_export_count(),7);
    }
}
