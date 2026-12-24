//! Translated from pi-web app/api/skills/install/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/install/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn skills_install_is_global(scope:Option<&str>)->bool{ scope!=Some("project") }
pub fn skills_install_args(package:&str,scope:Option<&str>)->Vec<String>{
    let mut args=vec!["skills".into(),"add".into(),package.trim().into(),"-y".into(),"--agent".into(),"pi".into()];
    if skills_install_is_global(scope) { args.push("-g".into()); }
    args
}
pub fn skills_install_success(output:&str)->bool{
    if output.contains("Installation complete") { return true; }
    if let Some(rest)=output.split("Installed ").nth(1) {
        let digits:usize=rest.bytes().take_while(|byte|byte.is_ascii_digit()).count();
        return digits>0 && rest[digits..].starts_with(" skill");
    }
    false
}
#[cfg(test)]
mod api_skills_install_extra_tests {
    use super::*;
    #[test]
    fn install_rules_match_source() {
        assert!(skills_install_is_global(None));
        assert!(!skills_install_is_global(Some("project")));
        assert_eq!(skills_install_args(" pkg ",Some("project")).last().map(String::as_str),Some("pi"));
        assert!(skills_install_args("pkg",None).contains(&"-g".into()));
        assert!(skills_install_success("Installed 2 skills"));
        assert!(!skills_install_success("failed"));
    }
}
