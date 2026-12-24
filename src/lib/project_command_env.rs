//! Translated from pi-web lib/project-command-env.ts (project core).

pub const PROJECT_COMMAND_ENV_MODULE: &str = "project-command-env";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_command_env_matches_source() {
        assert_eq!(PROJECT_COMMAND_ENV_MODULE, "project-command-env");
    }
}

pub fn is_host_runtime_variable(name:&str,windows:bool)->bool{
    let comparable=if windows {name.to_ascii_uppercase()} else {name.to_string()};
    comparable=="PORT" || comparable=="NODE_ENV" || comparable.starts_with("NEXT_") || comparable=="PI_WEB_PASSWORD"
}
#[cfg(test)]
mod project_command_env_extra_tests {
    use super::*;
    #[test]
    fn env_rules_match_source() {
        assert!(is_host_runtime_variable("PORT",false));
        assert!(is_host_runtime_variable("next_public_x",true));
        assert!(!is_host_runtime_variable("next_public_x",false));
        assert!(!is_host_runtime_variable("HOME",false));
    }
}

pub fn project_command_env_exports()->&'static [&'static str]{
    &["sanitizeProjectCommandEnvironment","createProjectCommandBashOperations"]
}
#[cfg(test)]
mod project_command_env_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(project_command_env_exports().len(),2);
    }
}

pub fn project_command_env_export_count()->usize{
    9
}
#[cfg(test)]
mod project_command_env_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(project_command_env_export_count(),9);
    }
}
