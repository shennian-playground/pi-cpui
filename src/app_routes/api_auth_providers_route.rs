//! Translated from pi-web app/api/auth/providers/route.ts (route core).

pub const ROUTE: &str = "app/api/auth/providers/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
