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
