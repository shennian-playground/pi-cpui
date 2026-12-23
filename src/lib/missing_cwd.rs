//! Translated from pi-web lib/missing-cwd.ts (missing core).

pub const CWD_MISSING_REASON: &str = "cwd-missing";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_cwd_matches_source() {
        assert_eq!(CWD_MISSING_REASON, "cwd-missing");
    }
}
