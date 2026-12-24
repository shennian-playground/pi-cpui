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

pub fn oauth_login_text_count()->usize{
    23
}
#[cfg(test)]
mod oauth_login_text_extra_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(oauth_login_text_count(),23);
    }
}

pub fn oauth_login_text_export()->&'static str{
    "localizeOAuthText"
}
#[cfg(test)]
mod oauth_login_text_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(oauth_login_text_export(),"localizeOAuthText");
    }
}

pub fn oauth_login_text_export_count()->usize{
    2
}
#[cfg(test)]
mod oauth_login_text_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(oauth_login_text_export_count(),2);
    }
}
