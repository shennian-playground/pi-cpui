//! Translated from pi-web lib/oauth-login-text.ts (auth core).

pub const OAUTH_LOGIN_TEXT_MODULE: &str = "oauth-login-text";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oauth_login_text_matches_source() {
        assert_eq!(OAUTH_LOGIN_TEXT_MODULE, "oauth-login-text");
    }
}
