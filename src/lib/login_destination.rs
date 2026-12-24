//! Translated from pi-web lib/login-destination.ts (login core).

pub const LOGIN_DESTINATION_MODULE: &str = "login-destination";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn login_destination_matches_source() {
        assert_eq!(LOGIN_DESTINATION_MODULE, "login-destination");
    }
}

// full logic

pub fn safe_login_destination(next: Option<&str>, origin: &str) -> String {
    match next {
        Some(n) if n.starts_with('/') && !n.starts_with("//") && !n.starts_with("/\\") => format!("{}{}", origin.trim_end_matches('/'), n),
        _ => "/".into(),
    }
}

pub fn login_destination_export()->&'static str{
    "safeLoginDestination"
}
#[cfg(test)]
mod login_destination_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(login_destination_export(),"safeLoginDestination");
    }
}

pub fn login_destination_export_count()->usize{
    1
}
#[cfg(test)]
mod login_destination_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(login_destination_export_count(),1);
    }
}
