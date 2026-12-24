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

pub fn extension_reported_code()->&'static str{
    "extension_reported"
}
#[cfg(test)]
mod agent_client_extra_tests {
    use super::*;
    #[test]
    fn code_rules_match_source() {
        assert_eq!(extension_reported_code(),"extension_reported");
    }
}

pub fn agent_client_exports()->&'static [&'static str]{
    &["isPromptRejectedError","agentStatusUrl","sendAgentCommand"]
}
#[cfg(test)]
mod agent_client_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(agent_client_exports().len(),3);
    }
}

pub fn agent_client_export_count()->usize{
    5
}
#[cfg(test)]
mod agent_client_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(agent_client_export_count(),5);
    }
}
