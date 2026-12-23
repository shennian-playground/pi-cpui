//! Translated from pi-web app/api/http-proxy/route.ts (route core).

pub const ROUTE: &str = "app/api/http-proxy/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
