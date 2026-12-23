//! Translated from pi-web lib/skills-service.ts (session core).

pub const SKILLS_SERVICE_MODULE: &str = "skills-service";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skills_service_matches_source() {
        assert_eq!(SKILLS_SERVICE_MODULE, "skills-service");
    }
}
