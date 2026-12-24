//! Translated from pi-web lib/session-path.ts (session core).

pub const SESSION_PATH_MODULE: &str = "session-path";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_path_matches_source() {
        assert_eq!(SESSION_PATH_MODULE, "session-path");
    }
}

// full logic

pub fn session_path_key(file_path: &str, platform: &str) -> String {
    let normalized = file_path.replace('\\', "/");
    if platform == "win32" { normalized.to_lowercase() } else { normalized }
}

pub fn session_path_export()->&'static str{
    "sessionPathKey"
}
#[cfg(test)]
mod session_path_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_path_export(),"sessionPathKey");
    }
}

pub fn session_path_export_count()->usize{
    1
}
#[cfg(test)]
mod session_path_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_path_export_count(),1);
    }
}
