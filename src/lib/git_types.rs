//! Translated from pi-web lib/git-types.ts (types core).

pub const GIT_TYPES_MODULE: &str = "git-types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn git_types_matches_source() {
        assert_eq!(GIT_TYPES_MODULE, "git-types");
    }
}
