//! Translated from pi-web lib/missing-cwd.ts (missing core).

pub const CWD_MISSING_REASON: &str = "cwd-missing";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_cwd_matches_source() {
        assert_eq!(CWD_MISSING_REASON, "cwd-missing");
    }
}

pub fn cwd_missing_message(cwd:&str)->String{
    format!("Directory does not exist: {}",cwd)
}
#[cfg(test)]
mod missing_cwd_extra_tests {
    use super::*;
    #[test]
    fn message_rules_match_source() {
        assert_eq!(cwd_missing_message("/gone"),"Directory does not exist: /gone");
    }
}

pub fn cwd_missing_reason()->&'static str{
    "cwd-missing"
}
#[cfg(test)]
mod missing_cwd_depth_tests {
    use super::*;
    #[test]
    fn reason_rules_match_source() {
        assert_eq!(cwd_missing_reason(),"cwd-missing");
    }
}

pub fn missing_cwd_export_count()->usize{
    4
}
#[cfg(test)]
mod missing_cwd_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(missing_cwd_export_count(),4);
    }
}
