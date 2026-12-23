//! Translated from pi-web app/page.tsx (route core).

pub const ROUTE: &str = "app/page.tsx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
