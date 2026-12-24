//! Translated from pi-web app/api/skills/route.ts.
//!
//! GET /api/skills lists the cwd's skills with install info. PATCH toggles
//! `disable-model-invocation` in one skill file or a batch ("Enable all" /
//! "Disable all"). The resource loader and the frontmatter edit are
//! integration work; the validation, per-file result rules, and read-only
//! mapping are translated below.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_DYNAMIC: &str = "force-dynamic";

/// The PATCH validation errors, in source order.
pub const SKILLS_CWD_INVALID: &str = "cwd must be a path";
pub const SKILLS_DISABLE_INVALID: &str = "disableModelInvocation must be a boolean";
pub const SKILLS_PATHS_INVALID: &str = "filePaths must be a list of paths";
pub const SKILLS_FILE_PATH_REQUIRED: &str = "filePath required";
pub const SKILLS_NOT_FOUND: &str = "Skill not found";
pub const SKILLS_READ_ONLY: &str = "Skill file is read-only";
pub const SKILLS_READ_ONLY_CODE: &str = "read_only";
pub const SKILLS_ERROR_STATUS: u16 = 500;

/// `READ_ONLY_CODES = new Set(["EACCES", "EPERM", "EROFS"])`.
pub const SKILLS_READ_ONLY_CODES: [&str; 3] = ["EACCES", "EPERM", "EROFS"];

/// The statuses.
pub const SKILLS_BAD_REQUEST: u16 = 400;
pub const SKILLS_NOT_FOUND_STATUS: u16 = 404;
pub const SKILLS_READ_ONLY_STATUS: u16 = 409;

/// The PATCH guard: `cwd !== undefined && typeof cwd !== "string"` → 400,
/// then a non-boolean switch → 400.
pub fn skills_patch_guard(cwd_valid: bool, disable_is_boolean: bool) -> &'static str {
    if !cwd_valid {
        return "cwd-invalid";
    }
    if !disable_is_boolean {
        return "disable-not-boolean";
    }
    "ok"
}

/// `filePaths !== undefined`: an array whose every item is a non-empty string.
pub fn file_paths_valid(items: Option<&[Option<&str>]>) -> bool {
    match items {
        None => true,
        Some(items) => items
            .iter()
            .all(|item| item.filter(|value| !value.is_empty()).is_some()),
    }
}

/// `for (const target of new Set(filePaths))` — first occurrence order kept.
pub fn unique_paths(paths: &[String]) -> Vec<String> {
    let mut unique = Vec::new();
    for path in paths {
        if !unique.iter().any(|seen| seen == path) {
            unique.push(path.clone());
        }
    }
    unique
}

/// Whether the read-only write failure maps to the 409 answer.
pub fn is_read_only_code(code: Option<&str>) -> bool {
    code.map(|code| SKILLS_READ_ONLY_CODES.contains(&code))
        .unwrap_or(false)
}

/// `toggleSkillFile()`'s result: only an unrefused edit or a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToggleSkillOutcome {
    /// The skill is missing or its file does not exist.
    NotFound,
    /// The file already has the requested state: keep its bytes and mtime.
    Unchanged,
    /// Written successfully.
    Written,
    /// A read-only filesystem error.
    ReadOnly,
    /// Any other write error (rethrown by the source).
    WriteFailed(String),
}

pub fn toggle_skill_outcome(
    skill_known: bool,
    file_exists: bool,
    content_changed: bool,
    write_error_code: Option<&str>,
) -> ToggleSkillOutcome {
    if !skill_known || !file_exists {
        return ToggleSkillOutcome::NotFound;
    }
    if !content_changed {
        return ToggleSkillOutcome::Unchanged;
    }
    match write_error_code {
        None => ToggleSkillOutcome::Written,
        Some(code) if is_read_only_code(Some(code)) => ToggleSkillOutcome::ReadOnly,
        Some(code) => ToggleSkillOutcome::WriteFailed(code.to_string()),
    }
}

/// One batch result: `{ filePath }` on success, or `{ filePath, error, code? }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillToggleResult {
    pub file_path: String,
    pub error: Option<String>,
    pub code: Option<String>,
}

pub fn toggle_result_success(file_path: &str) -> SkillToggleResult {
    SkillToggleResult {
        file_path: file_path.to_string(),
        error: None,
        code: None,
    }
}

pub fn toggle_result_error(
    file_path: &str,
    error: String,
    code: Option<String>,
) -> SkillToggleResult {
    SkillToggleResult {
        file_path: file_path.to_string(),
        error: Some(error),
        code,
    }
}

/// The outcome of one file in the batch, using the source's messages.
pub fn toggle_result_of(file_path: &str, outcome: &ToggleSkillOutcome) -> Option<SkillToggleResult> {
    match outcome {
        ToggleSkillOutcome::Unchanged | ToggleSkillOutcome::Written => None,
        ToggleSkillOutcome::NotFound => Some(toggle_result_error(
            file_path,
            SKILLS_NOT_FOUND.to_string(),
            None,
        )),
        ToggleSkillOutcome::ReadOnly => Some(toggle_result_error(
            file_path,
            SKILLS_READ_ONLY.to_string(),
            Some(SKILLS_READ_ONLY_CODE.to_string()),
        )),
        ToggleSkillOutcome::WriteFailed(message) => {
            Some(toggle_result_error(file_path, message.clone(), None))
        }
    }
}

/// The single-file PATCH answer's refusal: `(status, error, code?)`.
pub fn single_toggle_refusal(
    outcome: &ToggleSkillOutcome,
) -> Option<(u16, &str, Option<&'static str>)> {
    match outcome {
        ToggleSkillOutcome::Unchanged | ToggleSkillOutcome::Written => None,
        ToggleSkillOutcome::NotFound => {
            Some((SKILLS_NOT_FOUND_STATUS, SKILLS_NOT_FOUND, None))
        }
        ToggleSkillOutcome::ReadOnly => {
            Some((SKILLS_READ_ONLY_STATUS, SKILLS_READ_ONLY, Some(SKILLS_READ_ONLY_CODE)))
        }
        ToggleSkillOutcome::WriteFailed(_) => None,
    }
}

// TODO(untranslated): loadSkillsWithInstallInfo (lib/skills-service.ts),
// setDisableModelInvocation (lib/skill-frontmatter.ts), cwdAccessRefusal
// (lib/file-access.ts), existsSync/readFileSync/writeFileSync, errorCode/
// errorMessage (lib/errors.ts), Request.json(), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn patch_guards_match_source() {
        assert_eq!(skills_patch_guard(false, true), "cwd-invalid");
        assert_eq!(skills_patch_guard(true, false), "disable-not-boolean");
        assert_eq!(skills_patch_guard(true, true), "ok");
        assert!(file_paths_valid(None));
        assert!(file_paths_valid(Some(&[Some("a"), Some("b")])));
        assert!(!file_paths_valid(Some(&[Some("a"), Some("")])));
        assert!(!file_paths_valid(Some(&[Some("a"), None])));
        assert_eq!(
            unique_paths(&["a".into(), "b".into(), "a".into()]),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn toggle_outcomes_match_source() {
        assert_eq!(
            toggle_skill_outcome(false, true, true, None),
            ToggleSkillOutcome::NotFound
        );
        assert_eq!(
            toggle_skill_outcome(true, false, true, None),
            ToggleSkillOutcome::NotFound
        );
        assert_eq!(
            toggle_skill_outcome(true, true, false, None),
            ToggleSkillOutcome::Unchanged
        );
        assert_eq!(
            toggle_skill_outcome(true, true, true, None),
            ToggleSkillOutcome::Written
        );
        assert_eq!(
            toggle_skill_outcome(true, true, true, Some("EACCES")),
            ToggleSkillOutcome::ReadOnly
        );
        assert_eq!(
            toggle_skill_outcome(true, true, true, Some("EPERM")),
            ToggleSkillOutcome::ReadOnly
        );
        assert_eq!(
            toggle_skill_outcome(true, true, true, Some("EROFS")),
            ToggleSkillOutcome::ReadOnly
        );
        assert_eq!(
            toggle_skill_outcome(true, true, true, Some("EIO")),
            ToggleSkillOutcome::WriteFailed("EIO".into())
        );
        assert!(is_read_only_code(Some("EPERM")));
        assert!(!is_read_only_code(Some("EIO")));
        assert!(!is_read_only_code(None));
    }

    #[test]
    fn results_match_source() {
        assert_eq!(
            toggle_result_of("a", &ToggleSkillOutcome::Written),
            None
        );
        assert_eq!(
            toggle_result_of("a", &ToggleSkillOutcome::NotFound),
            Some(SkillToggleResult {
                file_path: "a".into(),
                error: Some("Skill not found".into()),
                code: None
            })
        );
        assert_eq!(
            toggle_result_of("a", &ToggleSkillOutcome::ReadOnly),
            Some(SkillToggleResult {
                file_path: "a".into(),
                error: Some("Skill file is read-only".into()),
                code: Some("read_only".into())
            })
        );
        assert_eq!(
            single_toggle_refusal(&ToggleSkillOutcome::NotFound),
            Some((404, "Skill not found", None))
        );
        assert_eq!(
            single_toggle_refusal(&ToggleSkillOutcome::ReadOnly),
            Some((409, "Skill file is read-only", Some("read_only")))
        );
        assert_eq!(single_toggle_refusal(&ToggleSkillOutcome::Written), None);
        assert_eq!(SKILLS_DYNAMIC, "force-dynamic");
        assert_eq!(SKILLS_CWD_INVALID, "cwd must be a path");
        assert_eq!(SKILLS_PATHS_INVALID, "filePaths must be a list of paths");
        assert_eq!(SKILLS_FILE_PATH_REQUIRED, "filePath required");
        assert_eq!(SKILLS_ERROR_STATUS, 500);
    }
}
