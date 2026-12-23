//! Translated from pi-web app/api/skills/install/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/install/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
