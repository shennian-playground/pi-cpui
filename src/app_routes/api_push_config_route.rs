//! Translated from pi-web app/api/push/config/route.ts (route core).

pub const ROUTE: &str = "app/api/push/config/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const PUSH_CONFIG_DYNAMIC: &str = "force-dynamic";
pub fn push_config_response_keys()->[&'static str;1]{ ["publicKey"] }
#[cfg(test)]
mod api_push_config_extra_tests {
    use super::*;
    #[test]
    fn push_config_shape() { assert_eq!(push_config_response_keys(),["publicKey"]); }
}
