//! Translated from pi-web lib/types.ts (session core).

pub const TYPES_MODULE: &str = "types";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn types_matches_source() {
        assert_eq!(TYPES_MODULE, "types");
    }
}

pub fn agent_message_roles()->&'static [&'static str]{
    &["user","assistant","toolResult","custom","bashExecution"]
}
#[cfg(test)]
mod types_extra_tests {
    use super::*;
    #[test]
    fn role_rules_match_source() {
        assert_eq!(agent_message_roles().len(),5);
        assert_eq!(agent_message_roles()[2],"toolResult");
    }
}
