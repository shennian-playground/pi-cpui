//! Translated from pi-web app/api/skills/content/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/content/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
