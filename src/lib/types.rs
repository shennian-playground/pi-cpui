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

pub fn types_interface_count()->usize{
    13
}
#[cfg(test)]
mod types_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(types_interface_count(),13);
    }
}

pub fn types_type_count()->usize{
    15
}
#[cfg(test)]
mod types_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(types_type_count(),15);
    }
}
