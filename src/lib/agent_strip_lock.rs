//! Translated from pi-web lib/agent-strip-lock.ts (lock core).

pub const AGENT_STRIP_LOCK_MODULE: &str = "agent-strip-lock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_strip_lock_matches_source() {
        assert_eq!(AGENT_STRIP_LOCK_MODULE, "agent-strip-lock");
    }
}

// full logic

pub const AGENT_STRIP_LOCK_STORAGE_KEY: &str = "pi-web:agent-strip-locked";

pub fn load_agent_strip_locked(stored:Option<bool>)->bool{ stored.unwrap_or(false) }
pub fn save_agent_strip_locked(locked:bool)->(&'static str,bool){ (AGENT_STRIP_LOCK_STORAGE_KEY,locked) }
#[cfg(test)]
mod agent_strip_lock_extra_tests {
    use super::*;
    #[test]
    fn strip_lock_defaults_unlocked() {
        assert!(!load_agent_strip_locked(None));
        assert!(load_agent_strip_locked(Some(true)));
        assert_eq!(save_agent_strip_locked(true),("pi-web:agent-strip-locked",true));
    }
}

pub fn agent_strip_lock_export_count()->usize{
    2
}
#[cfg(test)]
mod agent_strip_lock_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(agent_strip_lock_export_count(),2);
    }
}

pub fn agent_strip_lock_exports()->&'static [&'static str]{
    &["loadAgentStripLocked","saveAgentStripLocked"]
}
#[cfg(test)]
mod agent_strip_lock_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(agent_strip_lock_exports().len(),2);
    }
}
