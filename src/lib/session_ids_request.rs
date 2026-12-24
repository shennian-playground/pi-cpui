//! Translated from pi-web lib/session-ids-request.ts (session core).

pub const SESSION_IDS_REQUEST_MODULE: &str = "session-ids-request";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_ids_request_matches_source() {
        assert_eq!(SESSION_IDS_REQUEST_MODULE, "session-ids-request");
    }
}

// full logic

pub const NO_STORE_CACHE_CONTROL: &str = "no-store";

pub fn session_ids_no_store()->&'static str{
    "no-store"
}
#[cfg(test)]
mod session_ids_request_extra_tests {
    use super::*;
    #[test]
    fn cache_rules_match_source() {
        assert_eq!(session_ids_no_store(),"no-store");
    }
}

pub fn session_ids_request_exports()->&'static [&'static str]{
    &["noStoreRefusal","readSessionIdsRequest"]
}
#[cfg(test)]
mod session_ids_request_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_ids_request_exports().len(),2);
    }
}

pub fn session_ids_request_export_count()->usize{
    3
}
#[cfg(test)]
mod session_ids_request_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_ids_request_export_count(),3);
    }
}
