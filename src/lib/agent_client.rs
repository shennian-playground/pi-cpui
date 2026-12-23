//! Translated from pi-web lib/agent-client.ts (client core).

pub const EXTENSION_REPORTED_CODE: &str = "extension_reported";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_client_matches_source() {
        assert_eq!(EXTENSION_REPORTED_CODE, "extension_reported");
    }
}

pub fn agent_status_url(session_id:&str)->String{format!("/api/agent/{}?systemPrompt=0",session_id)}
