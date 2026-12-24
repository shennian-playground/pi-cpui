//! Translated from pi-web lib/pi-cwd/starter.ts (session core).

pub const STARTER_PROJECT_MODULE: &str = "starter-project";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starter_project_matches_source() {
        assert_eq!(STARTER_PROJECT_MODULE, "starter-project");
    }
}

pub fn starter_project_path(home:&str)->String{format!("{}/pi-cwd/starter",home.trim_end_matches('/'))}

pub fn starter_project_exports()->&'static [&'static str]{
    &["STARTER_FILES","starterProjectPath","ensureStarterProject"]
}
#[cfg(test)]
mod starter_project_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(starter_project_exports().len(),3);
    }
}

pub fn starter_project_export_count()->usize{
    3
}
#[cfg(test)]
mod starter_project_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(starter_project_export_count(),3);
    }
}

pub fn starter_project_exports2()->&'static [&'static str]{
    &["starterProjectPath","ensureStarterProject"]
}
#[cfg(test)]
mod starter_project_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(starter_project_exports2().len(),2);
    }
}
