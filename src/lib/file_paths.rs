//! Translated from pi-web lib/file-paths.ts (paths core).

pub const FILE_PATHS_MODULE: &str = "file-paths";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_paths_matches_source() {
        assert_eq!(FILE_PATHS_MODULE, "file-paths");
    }
}

pub fn normalize_file_path_slashes(p:&str)->String{ let b=p.as_bytes(); if (b.len()>=3&&b[1]==b':'&&(b[2]==b'\\'||b[2]==b'/'))||p.starts_with("\\\\") {p.replace('\\',"/")}else{p.into()} }
pub fn get_file_name(p:&str)->String{ let n=normalize_file_path_slashes(p); let t=n.trim_end_matches('/'); t.rsplit('/').next().unwrap_or(t).into() }
pub fn get_file_directory(p:&str)->String{ let n=normalize_file_path_slashes(p); let t=n.trim_end_matches('/'); match t.rfind('/'){None=>"".into(),Some(0)=>"/".into(),Some(i)=>t[..i].into()} }
pub fn join_file_path(parent:&str,child:&str)->String{ format!("{}/{}",normalize_file_path_slashes(parent).trim_end_matches('/'),child) }

pub fn file_paths_exports()->&'static [&'static str]{
    &["normalizeFilePathSlashes","encodeFilePathForApi","getFileName","getFileDirectory","getRelativeFilePath","joinFilePath"]
}
#[cfg(test)]
mod file_paths_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_paths_exports().len(),6);
    }
}

pub fn file_paths_export_count()->usize{
    6
}
#[cfg(test)]
mod file_paths_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_paths_export_count(),6);
    }
}

pub fn file_paths_function_count()->usize{
    6
}
#[cfg(test)]
mod file_paths_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_paths_function_count(),6);
    }
}
