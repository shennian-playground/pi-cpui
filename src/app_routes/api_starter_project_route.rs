//! Translated from pi-web
//! app/api/starter-project/route.ts
//! (route core).
//!
//! POST /api/starter-project —
//! creates ~/pi-cwd/starter with
//! its sample files if it
//! doesn't exist and returns
//! the path. As for
//! /api/default-cwd, the
//! client then selects it
//! through /api/cwd/validate
//! like any other directory.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/starter-project/route.ts";

/// The answer's key.
pub const STARTER_CWD_KEY: &str = "cwd";

/// The 500 branch:
/// `{ error: String(error) }`.
pub const STARTER_ERROR_STATUS: u16 = 500;

/// The answer body:
/// `{ cwd: ensureStarterProject() }`.
pub fn starter_body(cwd: &str) -> (String, String) {
    (STARTER_CWD_KEY.to_string(), cwd.to_string())
}

/// The flow: Created, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarterDecision {
    Created,
    Failed,
}

pub fn starter_decision(ok: bool) -> StarterDecision {
    if ok {
        StarterDecision::Created
    } else {
        StarterDecision::Failed
    }
}

// TODO(untranslated): ensureStarterProject
// (lib/starter-project.ts), and
// NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn body_and_decision() {
        assert_eq!(starter_body("/p"), (STARTER_CWD_KEY.to_string(), "/p".to_string()));
        assert_eq!(starter_decision(true), StarterDecision::Created);
        assert_eq!(starter_decision(false), StarterDecision::Failed);
        assert_eq!(STARTER_ERROR_STATUS, 500);
    }
}
