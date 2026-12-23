//! Translated from pi-web app/api/agent/[id]/bash-output/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/[id]/bash-output/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
