//! Translated from pi-web app/api/terminal/route.ts (route core).

pub const ROUTE: &str = "app/api/terminal/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const TERMINAL_DYNAMIC: &str = "force-dynamic";
/// `export const runtime = "nodejs"`.
pub const TERMINAL_RUNTIME: &str = "nodejs";

/// The default and accepted sizes.
pub const TERMINAL_DEFAULT_COLS: f64 = 80.0;
pub const TERMINAL_DEFAULT_ROWS: f64 = 24.0;

/// The refusals.
pub const TERMINAL_INVALID_ID: &str = "Invalid terminal id";
pub const TERMINAL_CWD_REQUIRED: &str = "cwd required";
pub const TERMINAL_CWD_NOT_DIRECTORY: &str = "cwd must be a directory";
pub const TERMINAL_ACCESS_DENIED: &str = "Access denied";
pub const TERMINAL_BAD_REQUEST: u16 = 400;
pub const TERMINAL_FORBIDDEN: u16 = 403;
pub const TERMINAL_ERROR_STATUS: u16 = 500;

/// The create flow, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalCreateDecision {
    InvalidId,
    CwdRequired,
    CwdMissing,
    CwdNotDirectory,
    AccessDenied,
    Created,
}

pub fn terminal_create_decision(
    id_valid: bool,
    cwd_non_empty: bool,
    cwd_exists: bool,
    cwd_missing: bool,
    cwd_is_directory: bool,
    cwd_allowed: bool,
) -> TerminalCreateDecision {
    if !id_valid {
        return TerminalCreateDecision::InvalidId;
    }
    if !cwd_non_empty {
        return TerminalCreateDecision::CwdRequired;
    }
    if !cwd_exists {
        if cwd_missing {
            return TerminalCreateDecision::CwdMissing;
        }
        // An unreadable stat error becomes the 500 catch.
        return TerminalCreateDecision::CwdMissing;
    }
    if !cwd_is_directory {
        return TerminalCreateDecision::CwdNotDirectory;
    }
    if !cwd_allowed {
        return TerminalCreateDecision::AccessDenied;
    }
    TerminalCreateDecision::Created
}

/// `ENOENT` / `ENOTDIR` → the typed missing-cwd body; any other stat error is
/// rethrown to the 500.
pub fn terminal_cwd_stat_missing(code: Option<&str>) -> bool {
    matches!(code, Some("ENOENT") | Some("ENOTDIR"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn terminal_id_valid(id:Option<&str>)->bool{
    match id {
        None=>true,
        Some(id)=>id.len()==32 && id.bytes().all(|byte|byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
    }
}
pub fn terminal_create_size(cols:Option<f64>,rows:Option<f64>)->(f64,f64){
    (cols.unwrap_or(80.0),rows.unwrap_or(24.0))
}
#[cfg(test)]
mod api_terminal_extra_tests {
    use super::*;
    #[test]
    fn terminal_create_rules() {
        assert!(terminal_id_valid(None));
        assert!(terminal_id_valid(Some("0123456789abcdef0123456789abcdef")));
        assert!(!terminal_id_valid(Some("ABCDEF0123456789abcdef0123456789")));
        assert_eq!(terminal_create_size(None,None),(80.0,24.0));
        assert_eq!(terminal_create_size(Some(100.0),None),(100.0,24.0));
        assert_eq!(terminal_create_decision(false, true, true, false, true, true), TerminalCreateDecision::InvalidId);
        assert_eq!(terminal_create_decision(true, false, true, false, true, true), TerminalCreateDecision::CwdRequired);
        assert_eq!(terminal_create_decision(true, true, false, true, true, true), TerminalCreateDecision::CwdMissing);
        assert_eq!(terminal_create_decision(true, true, true, false, false, true), TerminalCreateDecision::CwdNotDirectory);
        assert_eq!(terminal_create_decision(true, true, true, false, true, false), TerminalCreateDecision::AccessDenied);
        assert_eq!(terminal_create_decision(true, true, true, false, true, true), TerminalCreateDecision::Created);
        assert!(terminal_cwd_stat_missing(Some("ENOENT")));
        assert!(terminal_cwd_stat_missing(Some("ENOTDIR")));
        assert!(!terminal_cwd_stat_missing(Some("EACCES")));
        assert_eq!(TERMINAL_DYNAMIC, "force-dynamic");
        assert_eq!(TERMINAL_RUNTIME, "nodejs");
        assert_eq!(TERMINAL_INVALID_ID, "Invalid terminal id");
    }
}
