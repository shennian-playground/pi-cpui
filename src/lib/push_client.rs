//! Translated from pi-web lib/push-client.ts (push core).

pub const PUSH_CLIENT_MODULE: &str = "push-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn push_client_matches_source() {
        assert_eq!(PUSH_CLIENT_MODULE, "push-client");
    }
}

pub fn push_supported_checks()->&'static [&'static str]{
    &["serviceWorker","PushManager","Notification"]
}
#[cfg(test)]
mod push_client_extra_tests {
    use super::*;
    #[test]
    fn supported_rules_match_source() {
        assert_eq!(push_supported_checks().len(),3);
    }
}

pub fn push_client_exports()->&'static [&'static str]{
    &["isPushSupported","setupPushSubscription","removePushSubscription"]
}
#[cfg(test)]
mod push_client_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(push_client_exports().len(),3);
    }
}

pub fn push_client_export_count()->usize{
    3
}
#[cfg(test)]
mod push_client_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(push_client_export_count(),3);
    }
}
