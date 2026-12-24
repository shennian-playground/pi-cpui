//! Translated from pi-web app/api/plugins/route.ts (route core).

pub const ROUTE: &str = "app/api/plugins/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn is_local_package_source(source:&str)->bool{
    let source=source.trim();
    !["npm:","git:","github:","http:","https:","ssh:","builtin:"].iter().any(|prefix|source.starts_with(prefix))
}
#[cfg(test)]
mod api_plugins_extra_tests {
    use super::*;
    #[test]
    fn source_rules_match_source() {
        assert!(is_local_package_source("./plugin"));
        assert!(!is_local_package_source(" npm:pkg"));
        assert!(!is_local_package_source("github:user/repo"));
    }
}
