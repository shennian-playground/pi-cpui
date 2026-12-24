//! Translated from pi-web app/api/default-cwd/route.ts (route core).
//!
//! POST /api/default-cwd
//! Creates ~/pi-cwd/<YYYYMMDD> (local date) if it
//! doesn't exist and returns the path. The client
//! then selects it through /api/cwd/validate like
//! any other directory.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/default-cwd/route.ts";

/// The answer body key: `{ cwd: dir }`.
pub const DEFAULT_CWD_RESPONSE_KEY: &str = "cwd";

/// `mkdirSync(dir, { recursive: true })` — the
/// directory is created if missing.
pub const DEFAULT_CWD_RECURSIVE: bool = true;

/// The catch branch: `{ error: String(error) }` with
/// status 500.
pub const DEFAULT_CWD_ERROR_STATUS: u16 = 500;

/// The `~/pi-cwd/<YYYYMMDD>` local-date path from
/// lib/default-cwd.ts's defaultCwdPath().
/// TODO(untranslated): defaultCwdPath() — another
/// line's file; the date part is the local date.
pub fn default_cwd_dir(base: &str, local_date: &str) -> String {
    format!("{}/{}", base.trim_end_matches('/'), local_date)
}

/// The date format: `<YYYYMMDD>`.
pub const DEFAULT_CWD_DATE_FORMAT: &str = "YYYYMMDD";

// TODO(untranslated): `mkdirSync` (node:fs) and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn dir_shape() {
        assert_eq!(default_cwd_dir("/home/u/pi-cwd", "20240102"), "/home/u/pi-cwd/20240102");
        assert_eq!(default_cwd_dir("/home/u/pi-cwd/", "20240102"), "/home/u/pi-cwd/20240102");
        assert_eq!(DEFAULT_CWD_RESPONSE_KEY, "cwd");
        assert!(DEFAULT_CWD_RECURSIVE);
        assert_eq!(DEFAULT_CWD_ERROR_STATUS, 500);
        assert_eq!(DEFAULT_CWD_DATE_FORMAT, "YYYYMMDD");
    }
}
