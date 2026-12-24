//! Translated from pi-web app/api/home/route.ts (route core).
//!
//! GET /api/home — the user's home directory.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/home/route.ts";

/// The answer body's single key: `{ home }`.
pub const HOME_RESPONSE_KEY: &str = "home";

/// `homedir()` from node:os.
/// TODO(untranslated): os.homedir() itself.
pub fn home_path(homedir: &str) -> String {
    homedir.to_string()
}

/// The answer body.
pub fn home_response(home: &str) -> (String, String) {
    (HOME_RESPONSE_KEY.to_string(), home.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn home_body() {
        assert_eq!(home_path("/home/u"), "/home/u");
        let (key, value) = home_response("/home/u");
        assert_eq!(key, "home");
        assert_eq!(value, "/home/u");
        assert_eq!(HOME_RESPONSE_KEY, "home");
    }
}
