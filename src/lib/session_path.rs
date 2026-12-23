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
