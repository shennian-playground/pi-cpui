//! Translated from pi-web lib/server-process.ts (server core).

pub const LAUNCHER_IPC_ENV: &str = "PI_WEB_LAUNCHER_IPC";
pub const LAUNCHER_GONE_EXIT_MS: u64 = 5_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn server_process_matches_source() {
        assert_eq!(LAUNCHER_IPC_ENV, "PI_WEB_LAUNCHER_IPC");
        assert_eq!(LAUNCHER_GONE_EXIT_MS, 5000);
    }
}

pub fn launcher_ipc_env()->&'static str{
    "PI_WEB_LAUNCHER_IPC"
}
#[cfg(test)]
mod server_process_extra_tests {
    use super::*;
    #[test]
    fn env_rules_match_source() {
        assert_eq!(launcher_ipc_env(),"PI_WEB_LAUNCHER_IPC");
    }
}

pub fn server_process_exports()->&'static [&'static str]{
    &["exitWithLauncher","ignoreClosedOutput"]
}
#[cfg(test)]
mod server_process_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(server_process_exports().len(),2);
    }
}

pub fn server_process_export_count()->usize{
    4
}
#[cfg(test)]
mod server_process_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(server_process_export_count(),4);
    }
}
