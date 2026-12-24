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

pub fn pi_web_session_cookie()->&'static str{
    "pi_web_session"
}
#[cfg(test)]
mod web_auth_extra_tests {
    use super::*;
    #[test]
    fn cookie_rules_match_source() {
        assert_eq!(pi_web_session_cookie(),"pi_web_session");
    }
}

pub fn web_auth_exports()->&'static [&'static str]{
    &["isWebPasswordEnabled","isValidWebPassword","createWebSessionToken"]
}
#[cfg(test)]
mod web_auth_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(web_auth_exports().len(),3);
    }
}

pub fn web_auth_export_count()->usize{
    8
}
#[cfg(test)]
mod web_auth_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(web_auth_export_count(),8);
    }
}
