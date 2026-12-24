//! Translated from pi-web app/api/cwd/browse/route.ts (route core).
//!
//! GET /api/cwd/browse?path=...：列出文件系统中的可读子目录。
//! POST /api/cwd/browse  body: { path: string, name: string }
//! Creates one direct child of the currently browsed directory.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/cwd/browse/route.ts";

/// The 404 GET error: `Directory does not exist`.
pub const BROWSE_GET_NOT_FOUND: &str = "Directory does not exist";
/// The 400 GET error: `Path is not a directory`.
pub const BROWSE_GET_NOT_DIRECTORY: &str = "Path is not a directory";
/// The 403 POST error: `Untrusted API request`.
pub const BROWSE_POST_UNTRUSTED: &str = "Untrusted API request";
/// The 415 POST error: `Content-Type must be application/json`.
pub const BROWSE_POST_CONTENT_TYPE: &str = "Content-Type must be application/json";
/// The 400 POST error: `Parent path is required`.
pub const BROWSE_POST_PARENT_REQUIRED: &str = "Parent path is required";
/// The 400 POST error: `Directory name is required`.
pub const BROWSE_POST_NAME_REQUIRED: &str = "Directory name is required";
/// The 409 POST error: `A file or directory with this name already exists`.
pub const BROWSE_POST_EXISTS: &str = "A file or directory with this name already exists";
/// The 404 POST error: `Parent directory does not exist`.
pub const BROWSE_POST_PARENT_MISSING: &str = "Parent directory does not exist";
/// The 403 POST error: `Permission denied`.
pub const BROWSE_POST_PERMISSION: &str = "Permission denied";
/// The 400 POST error: `Directory name is invalid`.
pub const BROWSE_POST_INVALID_NAME: &str = "Directory name is invalid";
/// The two messages answered with their own text and 400.
pub const BROWSE_POST_MESSAGE_ERRORS: [&str; 2] = [
    "Directory name must be a single folder name",
    "Parent path is not a directory",
];

/// `body.path`/`body.name` are trimmed before use.
pub fn trimmed(value: Option<&str>) -> String {
    value.unwrap_or_default().trim().to_string()
}

/// The POST guard order: untrusted request → 403, non-JSON
/// content type → 415.
pub fn browse_post_guard(allowed: bool, json_content_type: bool) -> Option<&'static str> {
    if !allowed {
        return Some(BROWSE_POST_UNTRUSTED);
    }
    if !json_content_type {
        return Some(BROWSE_POST_CONTENT_TYPE);
    }
    None
}

/// The POST body checks, in source order:
/// ParentMissing (400 `Parent path is required`),
/// NameMissing (400 `Directory name is required`),
/// Ok.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowsePostBodyDecision {
    ParentMissing,
    NameMissing,
    Ok,
}

pub fn browse_post_body_decision(parent_path: &str, name: &str) -> BrowsePostBodyDecision {
    if parent_path.is_empty() {
        return BrowsePostBodyDecision::ParentMissing;
    }
    if name.is_empty() {
        return BrowsePostBodyDecision::NameMissing;
    }
    BrowsePostBodyDecision::Ok
}

/// The catch branch's mapping from a Node error `code`
/// (or the message) to a status and body, in source order:
/// EEXIST → 409, ENOENT → 404, EACCES/EPERM → 403,
/// EINVAL/ENAMETOOLONG → 400, a known message → 400,
/// else 500 with `String(error)`.
pub fn browse_post_error(code: Option<&str>, message: &str) -> (u16, String) {
    match code {
        Some("EEXIST") => (409, BROWSE_POST_EXISTS.to_string()),
        Some("ENOENT") => (404, BROWSE_POST_PARENT_MISSING.to_string()),
        Some("EACCES") | Some("EPERM") => (403, BROWSE_POST_PERMISSION.to_string()),
        Some("EINVAL") | Some("ENAMETOOLONG") => (400, BROWSE_POST_INVALID_NAME.to_string()),
        _ => {
            if BROWSE_POST_MESSAGE_ERRORS.contains(&message) {
                (400, message.to_string())
            } else {
                (500, message.to_string())
            }
        }
    }
}

/// The GET flow, in source order:
/// DrivePicker (Windows drive list, empty path),
/// DirectoryMissing (404), NotDirectory (400),
/// Listed (path, parentPath, directories).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowseGetDecision {
    DrivePicker,
    DirectoryMissing,
    NotDirectory,
    Listed,
}

pub fn browse_get_decision(windows_drive_picker: bool, resolved: bool, is_directory: bool) -> BrowseGetDecision {
    if windows_drive_picker {
        return BrowseGetDecision::DrivePicker;
    }
    if !resolved {
        return BrowseGetDecision::DirectoryMissing;
    }
    if !is_directory {
        return BrowseGetDecision::NotDirectory;
    }
    BrowseGetDecision::Listed
}

/// The drive-picker body: `path: ""`, `parentPath: null`,
/// `drives`, `directories: []`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowseResponse {
    pub path: String,
    pub parent_path: Option<String>,
    pub drives: Vec<String>,
    pub directories: Vec<String>,
}

/// The GET catch branch: `{ error: String(error) }` with
/// status 500.
pub const BROWSE_GET_ERROR_STATUS: u16 = 500;

/// The query parameter name.
pub const BROWSE_QUERY_PARAMS: [&str; 1] = ["path"];

// TODO(untranslated): `stat`/`createDirectory`/`listWindowsDrives`/
// `resolveDirectory`/`listDirectories`/`getParentDirectory`/
// `getBrowseStartDirectory`/`shouldShowWindowsDrivePicker`
// (lib/directory-browser.ts) and Node's fs, plus
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn post_guard_order() {
        assert_eq!(browse_post_guard(false, true), Some(BROWSE_POST_UNTRUSTED));
        assert_eq!(browse_post_guard(true, false), Some(BROWSE_POST_CONTENT_TYPE));
        assert_eq!(browse_post_guard(true, true), None);
    }
    #[test]
    fn body_checks_and_errors() {
        assert_eq!(browse_post_body_decision("", "x"), BrowsePostBodyDecision::ParentMissing);
        assert_eq!(browse_post_body_decision("/p", ""), BrowsePostBodyDecision::NameMissing);
        assert_eq!(browse_post_body_decision("/p", "x"), BrowsePostBodyDecision::Ok);
        assert_eq!(browse_post_error(Some("EEXIST"), ""), (409, BROWSE_POST_EXISTS.to_string()));
        assert_eq!(browse_post_error(Some("ENOENT"), ""), (404, BROWSE_POST_PARENT_MISSING.to_string()));
        assert_eq!(browse_post_error(Some("EACCES"), ""), (403, BROWSE_POST_PERMISSION.to_string()));
        assert_eq!(browse_post_error(Some("EPERM"), ""), (403, BROWSE_POST_PERMISSION.to_string()));
        assert_eq!(browse_post_error(Some("EINVAL"), ""), (400, BROWSE_POST_INVALID_NAME.to_string()));
        assert_eq!(browse_post_error(Some("ENAMETOOLONG"), ""), (400, BROWSE_POST_INVALID_NAME.to_string()));
        assert_eq!(browse_post_error(None, "Directory name must be a single folder name"), (400, "Directory name must be a single folder name".to_string()));
        assert_eq!(browse_post_error(None, "boom"), (500, "boom".to_string()));
    }
    #[test]
    fn get_decision_order() {
        assert_eq!(browse_get_decision(true, false, false), BrowseGetDecision::DrivePicker);
        assert_eq!(browse_get_decision(false, false, true), BrowseGetDecision::DirectoryMissing);
        assert_eq!(browse_get_decision(false, true, false), BrowseGetDecision::NotDirectory);
        assert_eq!(browse_get_decision(false, true, true), BrowseGetDecision::Listed);
    }
    #[test]
    fn trims_and_bodies() {
        assert_eq!(trimmed(Some("  /tmp  ")), "/tmp");
        assert_eq!(trimmed(None), "");
        let mut drives = BrowseResponse::default();
        drives.drives.push("C:".to_string());
        assert_eq!(drives.path, "");
        assert_eq!(BROWSE_GET_ERROR_STATUS, 500);
        assert_eq!(BROWSE_QUERY_PARAMS, ["path"]);
    }
}
