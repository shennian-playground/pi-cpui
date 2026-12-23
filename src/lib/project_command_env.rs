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
