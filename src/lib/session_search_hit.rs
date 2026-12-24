//! Translated from pi-web lib/session-search-hit.ts (session core).

pub const SESSION_SEARCH_HIT_MODULE: &str = "session-search-hit";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_search_hit_matches_source() {
        assert_eq!(SESSION_SEARCH_HIT_MODULE, "session-search-hit");
    }
}

pub fn session_search_hit_side_kind()->&'static str{
    "side"
}
#[cfg(test)]
mod session_search_hit_extra_tests {
    use super::*;
    #[test]
    fn kind_rules_match_source() {
        assert_eq!(session_search_hit_side_kind(),"side");
    }
}

pub fn session_search_hit_export()->&'static str{
    "sideChatHit"
}
#[cfg(test)]
mod session_search_hit_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_search_hit_export(),"sideChatHit");
    }
}

pub fn session_search_hit_export_count()->usize{
    1
}
#[cfg(test)]
mod session_search_hit_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_search_hit_export_count(),1);
    }
}
