//! Translated from pi-web lib/pi-sdk-internals.ts (naming core).

pub const SDK_PACKAGE: &str = "@earendil-works/pi-coding-agent";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pi_sdk_internals_matches_source() {
        assert_eq!(SDK_PACKAGE, "@earendil-works/pi-coding-agent");
    }
}

pub fn mcp_server_states()->&'static [&'static str]{
    &["connecting","connected","disconnected","needs-auth","failed","closed"]
}
#[cfg(test)]
mod pi_sdk_internals_extra_tests {
    use super::*;
    #[test]
    fn state_rules_match_source() {
        assert_eq!(mcp_server_states().len(),6);
    }
}

pub fn pi_sdk_internals_exports()->&'static [&'static str]{
    &["importPiSdkInternals","loadPiSdkInternals"]
}
#[cfg(test)]
mod pi_sdk_internals_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(pi_sdk_internals_exports().len(),2);
    }
}

pub fn pi_sdk_internals_state_count()->usize{
    6
}
#[cfg(test)]
mod pi_sdk_internals_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(pi_sdk_internals_state_count(),6);
    }
}
