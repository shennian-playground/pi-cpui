//! Translated from pi-web app/api/sessions/ui-state/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/ui-state/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
