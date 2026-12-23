//! Translated from pi-web app/login/page.tsx (route core).

pub const ROUTE: &str = "app/login/page.tsx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
