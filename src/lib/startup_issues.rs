//! Translated from pi-web lib/startup-issues.ts (session core).

pub const STARTUP_ISSUE_LIMIT: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_issues_matches_source() {
        assert_eq!(STARTUP_ISSUE_LIMIT, 8);
    }
}
