//! Translated from pi-web lib/project-trust.ts (limits core).

pub const NESTED_PROJECT_SCAN_DEPTH: usize = 4;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_trust_matches_source() {
        assert_eq!(NESTED_PROJECT_SCAN_DEPTH, 4);
    }
}
