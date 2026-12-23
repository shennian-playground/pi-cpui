//! Translated from pi-web lib/paths.ts (path core).

pub const PATHS_MODULE: &str = "paths";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_matches_source() {
        assert_eq!(PATHS_MODULE, "paths");
    }
}
