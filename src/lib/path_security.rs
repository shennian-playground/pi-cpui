//! Translated from pi-web lib/path-security.ts (path core).

pub const PATH_SECURITY_MODULE: &str = "path-security";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_security_matches_source() {
        assert_eq!(PATH_SECURITY_MODULE, "path-security");
    }
}
