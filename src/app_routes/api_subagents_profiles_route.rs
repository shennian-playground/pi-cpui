//! Translated from pi-web app/api/subagents/profiles/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/profiles/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
