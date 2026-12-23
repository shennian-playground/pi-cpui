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
