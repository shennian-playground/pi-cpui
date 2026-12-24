//! Translated from pi-web
//! app/api/sessions/[id]
//! /export/route.ts
//! (route core).
//!
//! GET /api/sessions/[id]
//! /export — one session as
//! an HTML file, streamed
//! back with a private
//! Content-Disposition.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/[id]/export/route.ts";

/// `export const runtime = "nodejs"`.
pub const EXPORT_RUNTIME: &str = "nodejs";

/// The query parameters
/// the route reads.
pub const EXPORT_QUERY_PARAMS: [&str; 1] = ["inline"];

/// `inline =
/// searchParams.get("inline") === "1"`.
pub fn export_inline(raw: Option<&str>) -> bool {
    raw == Some("1")
}

/// `contentDisposition(inline
/// ? "inline" : "attachment",
/// fileName, "session.html")`.
pub const EXPORT_DISPOSITION_INLINE: &str = "inline";
pub const EXPORT_DISPOSITION_ATTACHMENT: &str = "attachment";
pub const EXPORT_FALLBACK_NAME: &str = "session.html";

/// `const sessionBase =
/// basename(filePath, ".jsonl");
/// const fileName =
/// `pi-session-${sessionBase}.html`;`.
pub fn export_file_name(file_path: &str) -> String {
    let base = file_path
        .rsplit('/')
        .next()
        .unwrap_or(file_path)
        .strip_suffix(".jsonl")
        .unwrap_or_else(|| file_path.rsplit('/').next().unwrap_or(file_path));
    format!("pi-session-{}.html", base)
}

/// The response headers, in
/// source order.
pub const EXPORT_HEADERS: [(&str, &str); 6] = [
    ("Content-Type", "text/html; charset=utf-8"),
    ("Content-Disposition", ""),
    ("Cache-Control", "no-cache"),
    ("Content-Security-Policy", "frame-ancestors 'none'"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
];

/// The 404 body.
pub const EXPORT_NOT_FOUND: &str = "Session not found";

/// `execFileAsync(
/// process.execPath,
/// [cliPath, "--export",
/// filePath, outputPath],
/// { cwd: process.cwd(),
/// timeout: 30_000,
/// env: { ...process.env,
/// PI_OFFLINE: "1",
/// PI_SKIP_VERSION_CHECK:
/// "1" },
/// maxBuffer: 1024 * 1024
/// })`.
pub const EXPORT_TIMEOUT_MS: u64 = 30_000;
pub const EXPORT_MAX_BUFFER: usize = 1024 * 1024;
pub const EXPORT_ENV_PI_OFFLINE: &str = "1";
pub const EXPORT_ENV_PI_SKIP_VERSION_CHECK: &str = "1";

/// `mkdtempSync(join(tmpdir(),
/// "pi-web-export-"))`.
pub const EXPORT_TEMP_PREFIX: &str = "pi-web-export-";

/// `outputPath = join(tempDir,
/// `${randomUUID()}.html`)`.
pub fn export_output_path(temp_dir: &str, uuid: &str) -> String {
    format!("{}/{}.html", temp_dir.trim_end_matches('/'), uuid)
}

/// `getPiCliPath`'s
/// candidates, in source
/// order.
pub const EXPORT_CLI_SUFFIX: &str = "dist/cli.js";

/// The flow, in source
/// order: NotFound, Exported,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportDecision {
    NotFound,
    Exported,
    Failed,
}

pub fn export_decision(path_resolved: bool, ok: bool) -> ExportDecision {
    if !path_resolved {
        return ExportDecision::NotFound;
    }
    if ok {
        ExportDecision::Exported
    } else {
        ExportDecision::Failed
    }
}

// TODO(untranslated): exportSession,
// getPiPackageDir/getPiCliPath
// (dynamic import of
// @earendil-works/pi-coding-agent
// and the export-html
// module), randomUUID,
// execFile, mkdtempSync/
// readFileSync/rmSync,
// tmpdir/basename/dirname/join,
// fileURLToPath/
// pathToFileURL, contentDisposition
// (lib/content-disposition.ts),
// resolveSessionPath
// (lib/session-reader.ts),
// and the Response headers.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn inline_and_file_name() {
        assert!(export_inline(Some("1")));
        assert!(!export_inline(Some("0")));
        assert_eq!(export_file_name("/a/b/session.jsonl"), "pi-session-session.html");
        assert_eq!(
            export_file_name("C:\\sessions\\s.jsonl"),
            "pi-session-C:\\sessions\\s.html"
        );
    }
    #[test]
    fn output_path() {
        assert_eq!(export_output_path("/tmp/x", "uuid"), "/tmp/x/uuid.html");
        assert_eq!(export_output_path("/tmp/x/", "uuid"), "/tmp/x/uuid.html");
    }
    #[test]
    fn decision_and_constants() {
        assert_eq!(export_decision(false, true), ExportDecision::NotFound);
        assert_eq!(export_decision(true, true), ExportDecision::Exported);
        assert_eq!(export_decision(true, false), ExportDecision::Failed);
        assert_eq!(EXPORT_RUNTIME, "nodejs");
        assert_eq!(EXPORT_TIMEOUT_MS, 30_000);
        assert_eq!(EXPORT_MAX_BUFFER, 1024 * 1024);
        assert_eq!(EXPORT_ENV_PI_OFFLINE, "1");
        assert_eq!(EXPORT_ENV_PI_SKIP_VERSION_CHECK, "1");
        assert_eq!(EXPORT_TEMP_PREFIX, "pi-web-export-");
        assert_eq!(EXPORT_FALLBACK_NAME, "session.html");
        assert_eq!(EXPORT_HEADERS[0].0, "Content-Type");
        assert_eq!(EXPORT_HEADERS[3].1, "frame-ancestors 'none'");
        assert_eq!(EXPORT_DISPOSITION_INLINE, "inline");
        assert_eq!(EXPORT_DISPOSITION_ATTACHMENT, "attachment");
        assert_eq!(EXPORT_NOT_FOUND, "Session not found");
    }
}
