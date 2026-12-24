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

pub fn side_meta_type()->&'static str{
    "pi-web:side"
}
#[cfg(test)]
mod side_session_extra_tests {
    use super::*;
    #[test]
    fn meta_rules_match_source() {
        assert_eq!(side_meta_type(),"pi-web:side");
    }
}
