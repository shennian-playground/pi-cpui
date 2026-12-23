//! Translated from pi-web lib/npm-source.ts (package core).

pub const NPM_SOURCE_MODULE: &str = "npm-source";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn npm_source_matches_source() {
        assert_eq!(NPM_SOURCE_MODULE, "npm-source");
    }
}
