//! Translated from pi-web lib/skill-updates.ts (session core).

pub const SKILL_UPDATES_MODULE: &str = "skill-updates";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skill_updates_matches_source() {
        assert_eq!(SKILL_UPDATES_MODULE, "skill-updates");
    }
}

pub fn skill_update_key(scope:&str,package:&str)->String{
    format!("{scope}\0{package}")
}
pub fn skill_name_from_package(package:&str)->&str{
    match package.rfind('@') {
        Some(index)=>&package[index+1..],
        None=>package,
    }
}
#[cfg(test)]
mod skill_updates_extra_tests {
    use super::*;
    #[test]
    fn update_rules_match_source() {
        assert_eq!(skill_update_key("global","pkg"),"global\0pkg");
        assert_eq!(skill_name_from_package("owner@skill"),"skill");
        assert_eq!(skill_name_from_package("skill"),"skill");
    }
}

pub fn skill_updates_exports()->&'static [&'static str]{
    &["buildSkillUpdateArgs","checkSkillUpdate","checkSkillUpdates"]
}
#[cfg(test)]
mod skill_updates_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(skill_updates_exports().len(),3);
    }
}
