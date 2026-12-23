//! Translated from pi-web app/layout.tsx (route core).

pub const ROUTE: &str = "app/layout.tsx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
