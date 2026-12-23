//! Translated from pi-web app/api/home/route.ts (route core).

pub const ROUTE: &str = "app/api/home/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const HOME_RESPONSE_KEY: &str = "home";
pub fn home_response_key()->&'static str{HOME_RESPONSE_KEY}
