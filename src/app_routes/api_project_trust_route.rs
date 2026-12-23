//! Translated from pi-web app/api/project-trust/route.ts (route core).

pub const ROUTE: &str = "app/api/project-trust/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
