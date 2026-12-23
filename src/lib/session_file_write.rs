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
