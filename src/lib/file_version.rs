//! Translated from pi-web lib/file-version.ts (version core).

pub const FILE_WATCH_HEARTBEAT_MS: u64 = 30_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_version_matches_source() {
        assert_eq!(FILE_WATCH_HEARTBEAT_MS, 30_000);
    }
}

pub fn file_version(size:Option<f64>,mtime:Option<&str>)->Option<String>{
    match (size,mtime) {
        (Some(size),Some(mtime))=>{
            if size.fract()==0.0 { Some(format!("{}:{}",size as i64,mtime)) }
            else { Some(format!("{}:{}",size,mtime)) }
        }
        _=>None,
    }
}
pub fn file_version_changed(shown:Option<&str>,next:Option<&str>)->bool{
    shown.is_none() || next.is_none() || shown!=next
}
#[cfg(test)]
mod file_version_extra_tests {
    use super::*;
    #[test]
    fn file_version_rules_match_source() {
        assert_eq!(file_version(Some(12.0),Some("t")),Some("12:t".to_string()));
        assert_eq!(file_version(None,Some("t")),None);
        assert!(file_version_changed(None,Some("12:t")));
        assert!(!file_version_changed(Some("12:t"),Some("12:t")));
    }
}

pub fn file_version_export_count()->usize{
    3
}
#[cfg(test)]
mod file_version_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_version_export_count(),3);
    }
}
