//! Translated from pi-web components/ProjectTrustDialog.tsx (numeric layout).

pub const PROJECT_TRUST_ICON_SIZE: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trust_matches_source() {
        assert_eq!(PROJECT_TRUST_ICON_SIZE, 20.0);
    }
}

pub fn settled_trust_notice_key(has_status:bool,requires_trust:bool,trusted:bool)->Option<&'static str>{
    if !has_status {return None;}
    if !requires_trust {return Some("mcp.reason.trust-not-required");}
    if trusted {return Some("trust.alreadyTrusted");}
    None
}
#[cfg(test)]
mod project_trust_dialog_extra_tests {
    use super::*;
    #[test]
    fn notice_rules_match_source() {
        assert_eq!(settled_trust_notice_key(false,false,false),None);
        assert_eq!(settled_trust_notice_key(true,false,false),Some("mcp.reason.trust-not-required"));
        assert_eq!(settled_trust_notice_key(true,true,true),Some("trust.alreadyTrusted"));
        assert_eq!(settled_trust_notice_key(true,true,false),None);
    }
}
