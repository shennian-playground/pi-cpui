//! Translated from pi-web
//! app/api/skills/content/route.ts
//! (route core).
//!
//! GET /api/skills/content —
//! one loaded skill's
//! markdown (or another
//! Markdown document in its
//! folder). The resource
//! loader is the allow-list:
//! accepting any readable
//! Markdown path here would
//! turn the Skills panel into
//! a general filesystem
//! reader. `document` is
//! another Markdown file
//! under that skill's folder,
//! where pi resolves the
//! skill's relative links;
//! its refusals name no
//! filesystem path.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/content/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILL_CONTENT_DYNAMIC: &str = "force-dynamic";

/// `const SKILL_CONTENT_MAX_BYTES =
/// 1024 * 1024`.
pub const SKILL_CONTENT_MAX_BYTES: usize = 1024 * 1024;

/// The query parameters
/// the route reads.
pub const SKILL_CONTENT_QUERY_PARAMS: [&str; 3] = ["cwd", "filePath", "document"];

/// The error bodies, in
/// source order.
pub const SKILL_CONTENT_CWD_REQUIRED: &str = "cwd required";
pub const SKILL_CONTENT_FILE_REQUIRED: &str = "filePath required";
pub const SKILL_CONTENT_ACCESS_DENIED: &str = "Access denied";
pub const SKILL_CONTENT_NOT_FOUND: &str = "Skill not found";
pub const SKILL_CONTENT_DOC_OUTSIDE: &str = "Document path must stay inside the skill folder";
pub const SKILL_CONTENT_MARKDOWN_ONLY: &str = "Only Markdown documents can be opened";
pub const SKILL_CONTENT_DOC_NOT_FOUND: &str = "Skill document not found";
pub const SKILL_CONTENT_DOC_OUTSIDE_FOLDER: &str = "Document is outside the skill folder";
pub const SKILL_CONTENT_DOC_NOT_REGULAR: &str = "Skill document is not a regular file";
pub const SKILL_CONTENT_DOC_TOO_LARGE: &str = "Skill document is larger than 1 MiB";
pub const SKILL_CONTENT_FILE_NOT_FOUND: &str = "Skill file not found";
pub const SKILL_CONTENT_DOC_READ_ERROR: &str = "Skill document could not be read";

/// `MARKDOWN_FILE =
/// /\.(md|markdown)$/i`.
pub fn is_markdown_file(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

/// `path.isAbsolute(document)
/// || /[\\:\0]/.test(document)
/// || document.split("/")
/// .includes("..")` — the
/// client sends a normalized
/// path; a `..` after a link
/// names one file to
/// path.join() and realpath,
/// another to the
/// filesystem (#748).
pub fn document_path_rejected(document: &str) -> bool {
    document.starts_with('/')
        || document.contains('\\')
        || document.contains(':')
        || document.contains('\0')
        || document.split('/').any(|segment| segment == "..")
}

/// The document checks, in
/// source order: path form
/// (400), Markdown extension
/// (415), exists (404), within
/// the skill folder (403),
/// realpath is Markdown (415),
/// a regular file (400), size
/// (413).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentDecision {
    BadPath,
    NotMarkdown,
    NotFound,
    Outside,
    RealpathNotMarkdown,
    NotRegularFile,
    TooLarge,
    Ok,
}

pub fn document_decision(
    bad_path: bool,
    markdown: bool,
    exists: bool,
    within_roots: bool,
    realpath_markdown: bool,
    is_file: bool,
    size: usize,
) -> DocumentDecision {
    if bad_path {
        return DocumentDecision::BadPath;
    }
    if !markdown {
        return DocumentDecision::NotMarkdown;
    }
    if !exists {
        return DocumentDecision::NotFound;
    }
    if !within_roots {
        return DocumentDecision::Outside;
    }
    if !realpath_markdown {
        return DocumentDecision::RealpathNotMarkdown;
    }
    if !is_file {
        return DocumentDecision::NotRegularFile;
    }
    if size > SKILL_CONTENT_MAX_BYTES {
        return DocumentDecision::TooLarge;
    }
    DocumentDecision::Ok
}

/// `let target = skill.filePath;
/// if (document !== null) {
/// target = path.join(skill.baseDir,
/// document); }`.
pub fn skill_target(file_path: &str, base_dir: &str, document: Option<&str>) -> String {
    match document {
        None => file_path.to_string(),
        Some(document) => {
            if base_dir.ends_with('/') {
                format!("{}{}", base_dir, document)
            } else {
                format!("{}/{}", base_dir, document)
            }
        }
    }
}

/// `readRegularFileText(target,
/// SKILL_CONTENT_MAX_BYTES)
/// === undefined` → 404 `Skill
/// file not found`.
pub fn skill_content_missing(content: Option<&str>) -> bool {
    content.is_none()
}

/// The GET flow, in source
/// order: NoCwd (400),
/// NoFile (400), AccessDenied
/// (403), SkillNotFound (404),
/// BadDocument (the document
/// refusal), Content,
/// ReadFailed (500: a
/// document's answer stays
/// without a path).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillContentDecision {
    NoCwd,
    NoFile,
    AccessDenied,
    SkillNotFound,
    BadDocument,
    Content,
    FileNotFound,
    ReadFailed,
}

pub fn skill_content_decision(
    cwd_present: bool,
    file_present: bool,
    allowed: bool,
    skill_found: bool,
    document_refused: bool,
    content_found: bool,
    read_ok: bool,
) -> SkillContentDecision {
    if !cwd_present {
        return SkillContentDecision::NoCwd;
    }
    if !file_present {
        return SkillContentDecision::NoFile;
    }
    if !allowed {
        return SkillContentDecision::AccessDenied;
    }
    if !skill_found {
        return SkillContentDecision::SkillNotFound;
    }
    if document_refused {
        return SkillContentDecision::BadDocument;
    }
    if content_found {
        return SkillContentDecision::Content;
    }
    if read_ok {
        SkillContentDecision::FileNotFound
    } else {
        SkillContentDecision::ReadFailed
    }
}

// TODO(untranslated): getAllowedFileRoots/
// isExistingFilePathAllowed
// (lib/file-access.ts),
// isExistingPathWithinRoots
// (lib/path-security.ts),
// readRegularFileText
// (lib/regular-file.ts),
// loadSkillsWithInstallInfo
// (lib/skills-service.ts),
// existsSync/realpathSync/statSync,
// path.join/isAbsolute,
// errorMessage (lib/errors.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn markdown_and_paths() {
        assert!(is_markdown_file("a.md"));
        assert!(is_markdown_file("a.MD"));
        assert!(is_markdown_file("a.markdown"));
        assert!(!is_markdown_file("a.txt"));
        assert!(document_path_rejected("/abs"));
        assert!(document_path_rejected("a\\b"));
        assert!(document_path_rejected("c:"));
        assert!(document_path_rejected("x\0y"));
        assert!(document_path_rejected("../x"));
        assert!(document_path_rejected("a/../b"));
        assert!(!document_path_rejected("a/b.md"));
        assert!(!document_path_rejected("..x"));
    }
    #[test]
    fn document_decisions() {
        assert_eq!(document_decision(true, true, true, true, true, true, 1), DocumentDecision::BadPath);
        assert_eq!(document_decision(false, false, true, true, true, true, 1), DocumentDecision::NotMarkdown);
        assert_eq!(document_decision(false, true, false, true, true, true, 1), DocumentDecision::NotFound);
        assert_eq!(document_decision(false, true, true, false, true, true, 1), DocumentDecision::Outside);
        assert_eq!(document_decision(false, true, true, true, false, true, 1), DocumentDecision::RealpathNotMarkdown);
        assert_eq!(document_decision(false, true, true, true, true, false, 1), DocumentDecision::NotRegularFile);
        assert_eq!(document_decision(false, true, true, true, true, true, SKILL_CONTENT_MAX_BYTES + 1), DocumentDecision::TooLarge);
        assert_eq!(document_decision(false, true, true, true, true, true, 1), DocumentDecision::Ok);
    }
    #[test]
    fn target_and_decision() {
        assert_eq!(skill_target("/s/SKILL.md", "/s", None), "/s/SKILL.md");
        assert_eq!(skill_target("/s/SKILL.md", "/s", Some("doc.md")), "/s/doc.md");
        assert_eq!(skill_target("/s/SKILL.md", "/s/", Some("doc.md")), "/s/doc.md");
        assert!(skill_content_missing(None));
        assert!(!skill_content_missing(Some("x")));
        assert_eq!(skill_content_decision(false, true, true, true, false, true, true), SkillContentDecision::NoCwd);
        assert_eq!(skill_content_decision(true, false, true, true, false, true, true), SkillContentDecision::NoFile);
        assert_eq!(skill_content_decision(true, true, false, true, false, true, true), SkillContentDecision::AccessDenied);
        assert_eq!(skill_content_decision(true, true, true, false, false, true, true), SkillContentDecision::SkillNotFound);
        assert_eq!(skill_content_decision(true, true, true, true, true, true, true), SkillContentDecision::BadDocument);
        assert_eq!(skill_content_decision(true, true, true, true, false, true, true), SkillContentDecision::Content);
        assert_eq!(skill_content_decision(true, true, true, true, false, false, true), SkillContentDecision::FileNotFound);
        assert_eq!(skill_content_decision(true, true, true, true, false, false, false), SkillContentDecision::ReadFailed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(SKILL_CONTENT_MAX_BYTES, 1024 * 1024);
        assert_eq!(SKILL_CONTENT_QUERY_PARAMS, ["cwd", "filePath", "document"]);
        assert_eq!(SKILL_CONTENT_CWD_REQUIRED, "cwd required");
        assert_eq!(SKILL_CONTENT_FILE_REQUIRED, "filePath required");
        assert_eq!(SKILL_CONTENT_ACCESS_DENIED, "Access denied");
        assert_eq!(SKILL_CONTENT_NOT_FOUND, "Skill not found");
        assert_eq!(SKILL_CONTENT_DOC_OUTSIDE, "Document path must stay inside the skill folder");
        assert_eq!(SKILL_CONTENT_MARKDOWN_ONLY, "Only Markdown documents can be opened");
        assert_eq!(SKILL_CONTENT_DOC_NOT_FOUND, "Skill document not found");
        assert_eq!(SKILL_CONTENT_DOC_OUTSIDE_FOLDER, "Document is outside the skill folder");
        assert_eq!(SKILL_CONTENT_DOC_NOT_REGULAR, "Skill document is not a regular file");
        assert_eq!(SKILL_CONTENT_DOC_TOO_LARGE, "Skill document is larger than 1 MiB");
        assert_eq!(SKILL_CONTENT_FILE_NOT_FOUND, "Skill file not found");
        assert_eq!(SKILL_CONTENT_DOC_READ_ERROR, "Skill document could not be read");
        assert_eq!(SKILL_CONTENT_DYNAMIC, "force-dynamic");
    }
}
