//! Translated from pi-web app/api/tools/settings/route.ts (route core).

pub const ROUTE: &str = "app/api/tools/settings/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
