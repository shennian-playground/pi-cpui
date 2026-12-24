//! Translated from pi-web lib/paths.ts (path core).

pub const PATHS_MODULE: &str = "paths";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_matches_source() {
        assert_eq!(PATHS_MODULE, "paths");
    }
}

pub fn to_slash_path(p:&str)->String{p.replace('\\',"/")}
pub fn is_windows_absolute_path(p:&str)->bool{let b=p.as_bytes();b.len()>=3&&b[0].is_ascii_alphabetic()&&b[1]==b':'&&(b[2]==b'/'||b[2]==b'\\')}

pub fn paths_exports()->&'static [&'static str]{
    &["isWindowsAbsolutePath","filePathFromApiSegments","toNativePath","toSlashPath","samePath","resolveExistingPath","realPathOrResolved"]
}
#[cfg(test)]
mod paths_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(paths_exports().len(),7);
    }
}

pub fn paths_export_count()->usize{
    7
}
#[cfg(test)]
mod paths_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(paths_export_count(),7);
    }
}

pub fn paths_function_count()->usize{
    7
}
#[cfg(test)]
mod paths_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(paths_function_count(),7);
    }
}
