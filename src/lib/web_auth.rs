//! Translated from pi-web lib/web-auth.ts (session core).

pub const PI_WEB_AUTH_USERNAME: &str = "pi";
pub const PI_WEB_SESSION_COOKIE: &str = "pi_web_session";
pub const PI_WEB_SESSION_MAX_AGE: u64 = 60 * 60 * 24 * 30;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_auth_matches_source() {
        assert_eq!(PI_WEB_AUTH_USERNAME, "pi");
        assert_eq!(PI_WEB_SESSION_MAX_AGE, 2592000);
    }
}
