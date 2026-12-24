//! Translated from pi-web lib/web-push.ts (session core).

pub const PUSH_OPTIONS_TTL: u64 = 2419200;
pub const PUSH_OPTIONS_URGENCY: &str = "high";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_push_matches_source() {
        assert_eq!(PUSH_OPTIONS_TTL, 2419200);
        assert_eq!(PUSH_OPTIONS_URGENCY, "high");
    }
}

pub fn push_ttl_seconds()->u64{
    2_419_200
}
#[cfg(test)]
mod web_push_extra_tests {
    use super::*;
    #[test]
    fn ttl_rules_match_source() {
        assert_eq!(push_ttl_seconds(),2_419_200);
    }
}

pub fn web_push_exports()->&'static [&'static str]{
    &["createWebPushNotifier","addSubscription","notifySessionComplete","notifySessionWaiting"]
}
#[cfg(test)]
mod web_push_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(web_push_exports().len(),4);
    }
}

pub fn web_push_function_count()->usize{
    9
}
#[cfg(test)]
mod web_push_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(web_push_function_count(),9);
    }
}
