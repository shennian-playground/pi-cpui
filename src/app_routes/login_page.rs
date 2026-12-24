//! Translated from pi-web app/login/page.tsx (route core).

pub const ROUTE: &str = "app/login/page.tsx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn login_failure_key(status:u16)->&'static str{
    match status {
        401=>"auth.invalidPassword",
        429=>"auth.tooManyAttempts",
        _=>"auth.loginFailed",
    }
}
pub fn login_retry_seconds(value:Option<f64>)->f64{
    match value {
        Some(seconds) if seconds.is_finite() && seconds>0.0=>seconds,
        _=>1.0,
    }
}
#[cfg(test)]
mod login_page_extra_tests {
    use super::*;
    #[test]
    fn login_rules_match_source() {
        assert_eq!(login_failure_key(401),"auth.invalidPassword");
        assert_eq!(login_failure_key(500),"auth.loginFailed");
        assert_eq!(login_retry_seconds(Some(0.0)),1.0);
        assert_eq!(login_retry_seconds(Some(30.0)),30.0);
    }
}
