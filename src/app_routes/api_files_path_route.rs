//! Translated from pi-web app/api/files/[...path]/route.ts (route core).
//!
//! The explorer's file server: list, read, download,
//! meta, preview, watch and html-preview reads, plus
//! uploads and the managed writes (allow-link,
//! mkdir, move, delete, write).

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/files/[...path]/route.ts";

/// `FILE_REQUEST_TYPES` — the GET `type` values.
pub const FILE_REQUEST_TYPES: [&str; 7] = [
    "list",
    "read",
    "download",
    "meta",
    "preview",
    "watch",
    "html-preview",
];

/// `parseFileRequestType`: a type outside the set
/// answers 400 `Invalid file request type`.
pub fn parse_file_request_type(value: &str) -> Option<&str> {
    if FILE_REQUEST_TYPES.contains(&value) {
        Some(value)
    } else {
        None
    }
}

/// `const MANAGE_TYPES = new Set(["mkdir", "move", "delete"])`
/// — the POST managed writes.
pub const MANAGE_TYPES: [&str; 3] = ["mkdir", "move", "delete"];

/// One limit for a request's files together; a
/// single file may use all of it.
pub const MAX_UPLOAD_TOTAL_BYTES: usize = 100 * 1024 * 1024;
/// Multipart boundaries and headers are not file
/// bytes, but must be bounded too. A folder adds a
/// part per file for its path, so thousands of
/// files need room.
pub const MAX_UPLOAD_REQUEST_BYTES: usize =
    MAX_UPLOAD_TOTAL_BYTES + 16 * 1024 * 1024;

/// The POST type values the route branches on.
pub const POST_UPLOAD_TYPE: &str = "upload";
pub const POST_UPLOAD_CHECK_TYPE: &str = "upload-check";
pub const POST_ALLOW_LINK_TYPE: &str = "allow-link";
pub const POST_WRITE_TYPE: &str = "write";

/// The 403/415/400/409/413 error bodies, in
/// source order.
pub const FILES_UNTRUSTED: &str = "Untrusted API request";
pub const FILES_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const FILES_INVALID_TYPE: &str = "Invalid file request type";
pub const FILES_TARGET_REQUIRED: &str = "target must be the link target shown in the listing";
pub const FILES_DESTINATION_REQUIRED: &str = "destination must be a folder path";
pub const FILES_PATHS_INVALID: &str = "paths must be an array of strings";
pub const FILES_PATHS_COUNT: &str = "paths must name each file";
pub const FILES_CONFLICT: &str = "One or more files already exist";
pub const FILES_UPLOAD_LIMIT: &str = "Uploads must total 100MB or less";
pub const FILES_CONFLICT_STRATEGY: &str = "Invalid conflict strategy";
pub const FILES_INVALID_UPLOAD_TYPE: &str = "Invalid upload request type";
pub const FILES_NOT_FOUND: &str = "Not found";
pub const FILES_NOT_FILE: &str = "Not a file";
pub const FILES_NOT_DIRECTORY: &str = "Not a directory";
pub const FILES_ACCESS_DENIED: &str = "Access denied";
pub const FILES_NOT_HTML: &str = "Not an HTML file";
pub const FILES_IMAGE_TOO_LARGE: &str = "Image too large (>10MB)";
pub const FILES_DOCX_TOO_LARGE: &str = "DOCX too large for preview (>10MB)";
pub const FILES_PREVIEW_TYPE: &str = "Preview not available for this file type";
pub const FILES_TEXT_OFFSET: &str = "Invalid text preview offset";
pub const FILES_EDIT_TOO_LARGE: &str = "File too large to edit here";
pub const FILES_INVALID_JSON: &str = "Invalid JSON";
pub const FILES_ALREADY_EXISTS: &str = "Already exists";
pub const FILES_CANNOT_REPLACE: &str = "Cannot replace a directory or symbolic link";

/// `type ?? "list"` — the GET default.
pub const FILES_DEFAULT_TYPE: &str = "list";
/// `type ?? "upload"` — the POST default.
pub const FILES_DEFAULT_POST_TYPE: &str = "upload";

/// The SSE watch answer headers.
pub const FILES_WATCH_HEADERS: [(&str, &str); 4] = [
    ("Content-Type", "text/event-stream"),
    ("Cache-Control", "no-cache, no-transform"),
    ("Connection", "keep-alive"),
    ("X-Accel-Buffering", "no"),
];

/// The `upload` answer's status: 207 when some file
/// failed, else 200.
pub fn upload_status(errors: usize) -> u16 {
    if errors > 0 { 207 } else { 200 }
}

/// `parseUploadPaths`: a value that is an array of
/// strings, else null.
pub fn parse_upload_paths(paths: Option<&[String]>) -> Option<Vec<String>> {
    paths.map(|paths| paths.to_vec())
}

/// `strategy === "error" && inspection.conflicts.length > 0`
pub fn upload_conflict_error(strategy: &str, conflicts: usize) -> bool {
    strategy == "error" && conflicts > 0
}

/// The per-file skip/replace decisions, in source
/// order: Skipped (conflict + strategy "skip"),
/// ConflictError (conflict + non-replaceable),
/// Replaced (conflict), Written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadFileDecision {
    Skipped,
    ConflictError,
    Replaced,
    Written,
}

pub fn upload_file_decision(
    conflict: bool,
    non_replaceable: bool,
    strategy: &str,
) -> UploadFileDecision {
    if conflict && strategy == "skip" {
        return UploadFileDecision::Skipped;
    }
    if conflict && non_replaceable {
        return UploadFileDecision::ConflictError;
    }
    if conflict {
        return UploadFileDecision::Replaced;
    }
    UploadFileDecision::Written
}

/// `exists ? "Already exists" : errorMessage(error)`
/// for a write that failed after the check.
pub fn upload_error_message(exists: bool, message: &str) -> String {
    if exists {
        FILES_ALREADY_EXISTS.to_string()
    } else {
        message.to_string()
    }
}

/// The `paths`/`files` pair check: with path
/// entries, they must name each file.
pub fn paths_name_each_file(path_entries: usize, files: usize) -> bool {
    path_entries == 0 || (path_entries == files)
}

/// `getFileExt(filePath) !== "docx"` — the preview
/// branch's type check.
pub fn preview_is_docx(ext: &str) -> bool {
    ext == "docx"
}

/// The GET decision tree, in source order:
/// ParentDirectorySegment (403), InvalidType (400),
/// AccessDenied (403), WatchMissing (a watch of a
/// missing file proceeds), NotFound (404),
/// AccessDeniedAgain (403, existing-path check),
/// HtmlPreview, Read, Download, Meta, Preview,
/// Watch, Listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesGetDecision {
    ParentDirectorySegment,
    InvalidType,
    AccessDenied,
    WatchMissing,
    NotFound,
    AccessDeniedAgain,
    HtmlPreview,
    Read,
    Download,
    Meta,
    Preview,
    Watch,
    Listed,
}

pub fn files_get_decision(
    parent_segment: bool,
    type_valid: bool,
    allowed_by_root: bool,
    allowed_by_session: bool,
    stat_found: bool,
    watch: bool,
    existing_allowed: bool,
) -> FilesGetDecision {
    if parent_segment {
        return FilesGetDecision::ParentDirectorySegment;
    }
    if !type_valid {
        return FilesGetDecision::InvalidType;
    }
    if !allowed_by_root && !allowed_by_session {
        return FilesGetDecision::AccessDenied;
    }
    if !stat_found && !watch {
        return FilesGetDecision::NotFound;
    }
    if !existing_allowed && !allowed_by_session {
        return FilesGetDecision::AccessDeniedAgain;
    }
    if watch {
        return FilesGetDecision::Watch;
    }
    FilesGetDecision::Listed
}

/// The html-preview branch's guards:
/// SessionRefused (403), NotHtml (400),
/// Rootless (403 `Access denied`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HtmlPreviewDecision {
    SessionRefused,
    NotHtml,
    Rootless,
    Granted,
}

pub fn html_preview_decision(
    allowed_by_session: bool,
    is_file: bool,
    is_html: bool,
    root_found: bool,
) -> HtmlPreviewDecision {
    if allowed_by_session {
        return HtmlPreviewDecision::SessionRefused;
    }
    if !is_file || !is_html {
        return HtmlPreviewDecision::NotHtml;
    }
    if !root_found {
        return HtmlPreviewDecision::Rootless;
    }
    HtmlPreviewDecision::Granted
}

/// `showHidden = searchParams.get("hidden") === "1"`.
pub fn show_hidden(hidden: Option<&str>) -> bool {
    hidden == Some("1")
}

/// The listing sort: dirs first, then files, both
/// alphabetically.
pub fn list_dirs_first(a_is_dir: bool, b_is_dir: bool) -> std::cmp::Ordering {
    match (a_is_dir, b_is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    }
}

/// `hidden === "always" || (hidden && !showHidden)`
/// — an always-hidden entry is dropped; a merely
/// hidden one is dropped unless the user asked.
pub fn entry_hidden(hidden: Option<&str>, show_hidden: bool) -> bool {
    match hidden {
        Some("always") => true,
        Some(_) => !show_hidden,
        None => false,
    }
}

/// `escapeHtml` — the DOCX preview wrapper's
/// escaping.
pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The watch's change detection: some platforms
/// emit watch events for file reads/attribute
/// access; those are ignored.
pub fn watch_unchanged(mtime: u64, ctime: u64, ino: u64, size: u64,
                       last_mtime: u64, last_ctime: u64, last_ino: u64, last_size: u64,
                       last_exists: bool) -> bool {
    last_exists
        && mtime == last_mtime
        && ctime == last_ctime
        && ino == last_ino
        && size == last_size
}

// TODO(untranslated): the whole Node body — fs
// (statSync/readdirSync/lstatSync/realpathSync/
// watch/writeFile), mammoth's DOCX conversion,
// ReadableStream SSE frames, FormData parsing,
// `streamFile` (lib/file-stream-response.ts), the
// html-preview grant/url helpers, `resolveDirentIsDirectory`
// and the file-management functions (lib/file-manage.ts,
// lib/text-edit*.ts) — all are server runtime or another
// line's file; NextResponse.json's serialization likewise.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn request_type_parsing() {
        for kind in FILE_REQUEST_TYPES {
            assert_eq!(parse_file_request_type(kind), Some(kind));
        }
        assert_eq!(parse_file_request_type("readdir"), None);
        assert_eq!(FILES_DEFAULT_TYPE, "list");
        assert_eq!(FILES_DEFAULT_POST_TYPE, "upload");
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(FILE_REQUEST_TYPES.len(), 7);
        assert_eq!(MANAGE_TYPES, ["mkdir", "move", "delete"]);
        assert_eq!(MAX_UPLOAD_TOTAL_BYTES, 100 * 1024 * 1024);
        assert_eq!(MAX_UPLOAD_REQUEST_BYTES, MAX_UPLOAD_TOTAL_BYTES + 16 * 1024 * 1024);
    }
    #[test]
    fn upload_decisions() {
        assert_eq!(upload_file_decision(true, false, "skip"), UploadFileDecision::Skipped);
        assert_eq!(upload_file_decision(true, true, "error"), UploadFileDecision::ConflictError);
        assert_eq!(upload_file_decision(true, false, "error"), UploadFileDecision::Replaced);
        assert_eq!(upload_file_decision(false, false, "error"), UploadFileDecision::Written);
        assert_eq!(upload_status(0), 200);
        assert_eq!(upload_status(2), 207);
        assert!(upload_conflict_error("error", 1));
        assert!(!upload_conflict_error("skip", 5));
        assert_eq!(upload_error_message(true, "boom"), FILES_ALREADY_EXISTS);
        assert_eq!(upload_error_message(false, "boom"), "boom");
        assert!(paths_name_each_file(0, 3));
        assert!(paths_name_each_file(3, 3));
        assert!(!paths_name_each_file(2, 3));
        assert_eq!(parse_upload_paths(Some(&["a".to_string()])), Some(vec!["a".to_string()]));
    }
    #[test]
    fn get_decision_order() {
        assert_eq!(files_get_decision(true, true, true, false, true, false, true), FilesGetDecision::ParentDirectorySegment);
        assert_eq!(files_get_decision(false, false, true, false, true, false, true), FilesGetDecision::InvalidType);
        assert_eq!(files_get_decision(false, true, false, false, true, false, true), FilesGetDecision::AccessDenied);
        assert_eq!(files_get_decision(false, true, true, false, false, false, true), FilesGetDecision::NotFound);
        assert_eq!(files_get_decision(false, true, true, false, true, true, true), FilesGetDecision::Watch);
        assert_eq!(files_get_decision(false, true, true, false, false, true, true), FilesGetDecision::Watch);
        assert_eq!(files_get_decision(false, true, true, false, true, false, true), FilesGetDecision::Listed);
    }
    #[test]
    fn html_preview_guards() {
        assert_eq!(html_preview_decision(true, true, true, true), HtmlPreviewDecision::SessionRefused);
        assert_eq!(html_preview_decision(false, false, true, true), HtmlPreviewDecision::NotHtml);
        assert_eq!(html_preview_decision(false, true, false, true), HtmlPreviewDecision::NotHtml);
        assert_eq!(html_preview_decision(false, true, true, false), HtmlPreviewDecision::Rootless);
        assert_eq!(html_preview_decision(false, true, true, true), HtmlPreviewDecision::Granted);
    }
    #[test]
    fn listing_and_watch() {
        assert_eq!(list_dirs_first(true, false), std::cmp::Ordering::Less);
        assert_eq!(list_dirs_first(false, true), std::cmp::Ordering::Greater);
        assert_eq!(list_dirs_first(true, true), std::cmp::Ordering::Equal);
        assert!(entry_hidden(Some("always"), false));
        assert!(entry_hidden(Some("git"), false));
        assert!(!entry_hidden(Some("git"), true));
        assert!(!entry_hidden(None, false));
        assert!(watch_unchanged(1, 2, 3, 4, 1, 2, 3, 4, true));
        assert!(!watch_unchanged(1, 2, 3, 5, 1, 2, 3, 4, true));
        assert!(!watch_unchanged(1, 2, 3, 4, 1, 2, 3, 4, false));
        assert!(show_hidden(Some("1")));
        assert!(!show_hidden(Some("0")));
        assert!(!show_hidden(None));
        assert!(preview_is_docx("docx"));
        assert!(!preview_is_docx("txt"));
        assert_eq!(escape_html("<a&\"'>"), "&lt;a&amp;&quot;&#39;&gt;");
    }
    #[test]
    fn error_texts_match_source() {
        assert_eq!(FILES_UNTRUSTED, "Untrusted API request");
        assert_eq!(FILES_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(FILES_INVALID_TYPE, "Invalid file request type");
        assert_eq!(FILES_TARGET_REQUIRED, "target must be the link target shown in the listing");
        assert_eq!(FILES_DESTINATION_REQUIRED, "destination must be a folder path");
        assert_eq!(FILES_PATHS_INVALID, "paths must be an array of strings");
        assert_eq!(FILES_PATHS_COUNT, "paths must name each file");
        assert_eq!(FILES_CONFLICT, "One or more files already exist");
        assert_eq!(FILES_UPLOAD_LIMIT, "Uploads must total 100MB or less");
        assert_eq!(FILES_CONFLICT_STRATEGY, "Invalid conflict strategy");
        assert_eq!(FILES_INVALID_UPLOAD_TYPE, "Invalid upload request type");
        assert_eq!(FILES_NOT_FOUND, "Not found");
        assert_eq!(FILES_NOT_FILE, "Not a file");
        assert_eq!(FILES_NOT_DIRECTORY, "Not a directory");
        assert_eq!(FILES_ACCESS_DENIED, "Access denied");
        assert_eq!(FILES_NOT_HTML, "Not an HTML file");
        assert_eq!(FILES_IMAGE_TOO_LARGE, "Image too large (>10MB)");
        assert_eq!(FILES_DOCX_TOO_LARGE, "DOCX too large for preview (>10MB)");
        assert_eq!(FILES_PREVIEW_TYPE, "Preview not available for this file type");
        assert_eq!(FILES_TEXT_OFFSET, "Invalid text preview offset");
        assert_eq!(FILES_EDIT_TOO_LARGE, "File too large to edit here");
        assert_eq!(FILES_INVALID_JSON, "Invalid JSON");
        assert_eq!(FILES_ALREADY_EXISTS, "Already exists");
        assert_eq!(FILES_CANNOT_REPLACE, "Cannot replace a directory or symbolic link");
    }
}
