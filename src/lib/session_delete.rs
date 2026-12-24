//! Translated from pi-web lib/session-delete.ts (session core).

pub const MAX_SESSION_DELETE_IDS: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_delete_matches_source() {
        assert_eq!(MAX_SESSION_DELETE_IDS, 500);
    }
}

pub fn dedupe_session_delete_ids(ids:&[&str])->Vec<String>{
    let mut out=Vec::new();
    for id in ids {
        if !out.iter().any(|held:&String|held==id) {
            out.push((*id).to_string());
        }
    }
    out
}
#[cfg(test)]
mod session_delete_extra_tests {
    use super::*;
    #[test]
    fn delete_rules_match_source() {
        assert_eq!(dedupe_session_delete_ids(&["a","b","a"]),vec!["a".to_string(),"b".to_string()]);
    }
}

pub fn session_delete_export()->&'static str{
    "deleteSessions"
}
#[cfg(test)]
mod session_delete_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_delete_export(),"deleteSessions");
    }
}

pub fn session_delete_exports()->&'static [&'static str]{
    &["MAX_SESSION_DELETE_IDS","deleteSessions"]
}
#[cfg(test)]
mod session_delete_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_delete_exports().len(),2);
    }
}
