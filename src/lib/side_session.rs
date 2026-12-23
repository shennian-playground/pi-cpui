//! Translated from pi-web lib/side-session.ts (session core).

pub const SIDE_META_TYPE: &str = "pi-web:side";
pub const SIDE_TOOLS: [&str; 6] = ["read", "bash", "powershell", "grep", "find", "ls"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn side_session_matches_source() {
        assert_eq!(SIDE_META_TYPE, "pi-web:side");
        assert_eq!(SIDE_TOOLS.len(), 6);
    }
}
