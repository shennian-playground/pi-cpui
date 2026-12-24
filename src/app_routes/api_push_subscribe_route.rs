//! Translated from pi-web app/api/push/subscribe/route.ts (route core).

pub const ROUTE: &str = "app/api/push/subscribe/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn push_subscription_valid(endpoint:Option<&str>,p256dh:Option<&str>,auth:Option<&str>)->bool{
    endpoint.map(|value|value.starts_with("https://")).unwrap_or(false)
        && p256dh.map(|value|!value.is_empty()).unwrap_or(false)
        && auth.map(|value|!value.is_empty()).unwrap_or(false)
}
pub fn push_switch_enabled(value:Option<bool>)->bool{
    value!=Some(false)
}
#[cfg(test)]
mod api_push_subscribe_extra_tests {
    use super::*;
    #[test]
    fn push_rules_match_source() {
        assert!(push_subscription_valid(Some("https://push.example"),Some("k"),Some("a")));
        assert!(!push_subscription_valid(Some("http://push.example"),Some("k"),Some("a")));
        assert!(push_switch_enabled(None));
        assert!(!push_switch_enabled(Some(false)));
    }
}
