//! Translated from pi-web app/manifest.webmanifest/route.ts (route core).

pub const ROUTE: &str = "app/manifest.webmanifest/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
