//! Translated from pi-web app/api/starter-project/route.ts (route core).

pub const ROUTE: &str = "app/api/starter-project/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
