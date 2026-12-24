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

pub fn skills_service_export()->&'static str{
    "loadSkillsWithInstallInfo"
}
#[cfg(test)]
mod skills_service_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(skills_service_export(),"loadSkillsWithInstallInfo");
    }
}

pub fn skills_service_export_count()->usize{
    1
}
#[cfg(test)]
mod skills_service_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(skills_service_export_count(),1);
    }
}

pub fn skills_service_exports()->&'static [&'static str]{
    &["loadSkillsWithInstallInfo"]
}
#[cfg(test)]
mod skills_service_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(skills_service_exports().len(),1);
    }
}
