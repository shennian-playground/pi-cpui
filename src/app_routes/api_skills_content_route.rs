//! Translated from pi-web app/api/skills/content/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/content/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_CONTENT_DYNAMIC: &str = "force-dynamic";

/// `SKILL_CONTENT_MAX_BYTES = 1024 * 1024`.
pub const SKILL_CONTENT_MAX_BYTES: usize = 1024 * 1024;

/// `MARKDOWN_FILE = /\.(md|markdown)$/i`.
pub fn is_markdown_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

/// The error bodies, in source order.
pub const SKILLS_CONTENT_CWD_REQUIRED: &str = "cwd required";
pub const SKILLS_CONTENT_FILE_REQUIRED: &str = "filePath required";
pub const SKILLS_CONTENT_ACCESS_DENIED: &str = "Access denied";
pub const SKILLS_CONTENT_SKILL_NOT_FOUND: &str = "Skill not found";
pub const SKILLS_CONTENT_DOCUMENT_OUTSIDE: &str =
    "Document path must stay inside the skill folder";
pub const SKILLS_CONTENT_DOCUMENT_MARKDOWN: &str =
    "Only Markdown documents can be opened";
pub const SKILLS_CONTENT_DOCUMENT_NOT_FOUND: &str = "Skill document not found";
pub const SKILLS_CONTENT_DOCUMENT_OUTSIDE_FOLDER: &str =
    "Document is outside the skill folder";
pub const SKILLS_CONTENT_DOCUMENT_NOT_FILE: &str =
    "Skill document is not a regular file";
pub const SKILLS_CONTENT_DOCUMENT_TOO_LARGE: &str =
    "Skill document is larger than 1 MiB";
pub const SKILLS_CONTENT_FILE_NOT_FOUND: &str = "Skill file not found";
pub const SKILLS_CONTENT_DOCUMENT_READ_FAILED: &str =
    "Skill document could not be read";

/// The statuses.
pub const SKILLS_CONTENT_BAD_REQUEST: u16 = 400;
pub const SKILLS_CONTENT_FORBIDDEN: u16 = 403;
pub const SKILLS_CONTENT_NOT_FOUND_STATUS: u16 = 404;
pub const SKILLS_CONTENT_TOO_LARGE_STATUS: u16 = 413;
pub const SKILLS_CONTENT_UNSUPPORTED_STATUS: u16 = 415;
pub const SKILLS_CONTENT_ERROR_STATUS: u16 = 500;

/// `path.isAbsolute(document) || /[\\:\0]/.test(document) ||
/// document.split("/").includes("..")`.
pub fn document_path_refused(document: &str) -> bool {
    document.starts_with('/')
        || document.contains('\\')
        || document.contains(':')
        || document.contains('\0')
        || document.split('/').any(|part| part == "..")
}

/// The guard's exact answer, with the source's status and message.
pub fn skills_content_refusal(
    guard: SkillsContentGuard,
) -> Option<(u16, &'static str)> {
    match guard {
        SkillsContentGuard::Ok => None,
        SkillsContentGuard::CwdRequired => {
            Some((SKILLS_CONTENT_BAD_REQUEST, SKILLS_CONTENT_CWD_REQUIRED))
        }
        SkillsContentGuard::FilePathRequired => {
            Some((SKILLS_CONTENT_BAD_REQUEST, SKILLS_CONTENT_FILE_REQUIRED))
        }
        SkillsContentGuard::AccessDenied => {
            Some((SKILLS_CONTENT_FORBIDDEN, SKILLS_CONTENT_ACCESS_DENIED))
        }
        SkillsContentGuard::SkillNotFound => {
            Some((SKILLS_CONTENT_NOT_FOUND_STATUS, SKILLS_CONTENT_SKILL_NOT_FOUND))
        }
        SkillsContentGuard::DocumentOutside => Some((
            SKILLS_CONTENT_BAD_REQUEST,
            SKILLS_CONTENT_DOCUMENT_OUTSIDE,
        )),
        SkillsContentGuard::DocumentNotMarkdown => Some((
            SKILLS_CONTENT_UNSUPPORTED_STATUS,
            SKILLS_CONTENT_DOCUMENT_MARKDOWN,
        )),
        SkillsContentGuard::DocumentNotFound => Some((
            SKILLS_CONTENT_NOT_FOUND_STATUS,
            SKILLS_CONTENT_DOCUMENT_NOT_FOUND,
        )),
        SkillsContentGuard::DocumentNotFile => Some((
            SKILLS_CONTENT_BAD_REQUEST,
            SKILLS_CONTENT_DOCUMENT_NOT_FILE,
        )),
        SkillsContentGuard::DocumentTooLarge => Some((
            SKILLS_CONTENT_TOO_LARGE_STATUS,
            SKILLS_CONTENT_DOCUMENT_TOO_LARGE,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SkillsContentGuard { Ok, CwdRequired, FilePathRequired, AccessDenied, SkillNotFound, DocumentOutside, DocumentNotMarkdown, DocumentNotFound, DocumentNotFile, DocumentTooLarge }
pub fn skills_content_guard(cwd:Option<&str>,file_path:Option<&str>,cwd_allowed:bool,skill_found:bool,document:Option<&str>,document_exists:bool,document_within:bool,document_is_file:bool,document_size:usize)->SkillsContentGuard{
    if cwd.is_none() || cwd==Some("") { return SkillsContentGuard::CwdRequired; }
    if file_path.is_none() || file_path==Some("") { return SkillsContentGuard::FilePathRequired; }
    if !cwd_allowed { return SkillsContentGuard::AccessDenied; }
    if !skill_found { return SkillsContentGuard::SkillNotFound; }
    if let Some(document)=document {
        if document.starts_with('/') || document.contains('\\') || document.contains(':') || document.split('/').any(|part|part=="..") {
            return SkillsContentGuard::DocumentOutside;
        }
        let lower=document.to_lowercase();
        if !(lower.ends_with(".md") || lower.ends_with(".markdown")) { return SkillsContentGuard::DocumentNotMarkdown; }
        if !document_exists { return SkillsContentGuard::DocumentNotFound; }
        if !document_within { return SkillsContentGuard::DocumentOutside; }
        if !document_is_file { return SkillsContentGuard::DocumentNotFile; }
        if document_size>1048576 { return SkillsContentGuard::DocumentTooLarge; }
    }
    SkillsContentGuard::Ok
}
#[cfg(test)]
mod api_skills_content_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(skills_content_guard(None,None,false,false,None,false,false,false,0),SkillsContentGuard::CwdRequired);
        assert_eq!(skills_content_guard(Some("/x"),Some("/x/SKILL.md"),true,true,Some("../secret.md"),true,true,true,1),SkillsContentGuard::DocumentOutside);
        assert_eq!(skills_content_guard(Some("/x"),Some("/x/SKILL.md"),true,true,Some("doc.txt"),true,true,true,1),SkillsContentGuard::DocumentNotMarkdown);
        assert_eq!(skills_content_guard(Some("/x"),Some("/x/SKILL.md"),true,true,Some("doc.md"),true,true,true,1048577),SkillsContentGuard::DocumentTooLarge);
    }
    #[test]
    fn markdown_and_refusals_match_source() {
        assert!(is_markdown_file("A.MD"));
        assert!(is_markdown_file("a.markdown"));
        assert!(!is_markdown_file("a.txt"));
        assert!(document_path_refused("/abs.md"));
        assert!(document_path_refused("a\\b.md"));
        assert!(document_path_refused("C:doc.md"));
        assert!(document_path_refused("a/../b.md"));
        assert!(!document_path_refused("a/b.md"));
        assert_eq!(SKILL_CONTENT_MAX_BYTES, 1_048_576);
        assert_eq!(skills_content_refusal(SkillsContentGuard::Ok), None);
        assert_eq!(skills_content_refusal(SkillsContentGuard::CwdRequired), Some((400, "cwd required")));
        assert_eq!(skills_content_refusal(SkillsContentGuard::SkillNotFound), Some((404, "Skill not found")));
        assert_eq!(skills_content_refusal(SkillsContentGuard::DocumentTooLarge), Some((413, "Skill document is larger than 1 MiB")));
        assert_eq!(SKILLS_CONTENT_DYNAMIC, "force-dynamic");
    }
}
