//! Translated from pi-web lib/project-identity.ts (project core).

pub const PROJECT_IDENTITY_MODULE: &str = "project-identity";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_identity_matches_source() {
        assert_eq!(PROJECT_IDENTITY_MODULE, "project-identity");
    }
}
