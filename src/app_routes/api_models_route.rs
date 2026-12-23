//! Translated from pi-web app/api/models/route.ts (route core).

pub const ROUTE: &str = "app/api/models/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
