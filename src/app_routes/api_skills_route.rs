//! Translated from pi-web
//! app/api/skills/route.ts
//! (route core).
//!
//! GET /api/skills?cwd=<path> —
//! the skills the resource
//! loader finds for the
//! folder (settings.json
//! skill paths, package
//! skills, and .agents/skills
//! included).
//!
//! PATCH /api/skills — toggle
//! `disable-model-invocation`
//! on SKILL.md files. Body:
//! `{ cwd, filePath,
//! disableModelInvocation }`
//! for one skill, or
//! `{ cwd, filePaths,
//! disableModelInvocation }`
//! for the panel's "Enable
//! all" / "Disable all".
//! `cwd` is the folder the
//! panel lists skills for. A
//! batch edits each file on
//! its own and reports every
//! one, so a skill the route
//! refuses does not stop the
//! rest.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_DYNAMIC: &str = "force-dynamic";

/// `const READ_ONLY_CODES`.
pub const SKILLS_READ_ONLY_CODES: [&str; 3] = ["EACCES", "EPERM", "EROFS"];

/// The error bodies, in source
/// order.
pub const SKILLS_CWD_PATH: &str = "cwd must be a path";
pub const SKILLS_DISABLE_BOOL: &str = "disableModelInvocation must be a boolean";
pub const SKILLS_FILE_PATHS: &str = "filePaths must be a list of paths";
pub const SKILLS_FILE_PATH_REQUIRED: &str = "filePath required";
pub const SKILLS_NOT_FOUND: &str = "Skill not found";
pub const SKILLS_READ_ONLY: &str = "Skill file is read-only";
pub const SKILLS_READ_ONLY_CODE: &str = "read_only";

/// The answer keys.
pub const SKILLS_RESULTS_KEY: &str = "results";
pub const SKILLS_SUCCESS_KEY: &str = "success";
pub const SKILLS_SUCCESS_VALUE: &str = "true";
pub const SKILLS_FILE_PATH_KEY: &str = "filePath";
pub const SKILLS_ERROR_KEY: &str = "error";
pub const SKILLS_CODE_KEY: &str = "code";

/// `cwd =
/// searchParams.get("cwd") ?? ""`.
pub fn skills_cwd(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `cwd !== undefined &&
/// typeof cwd !== "string"` →
/// 400 `cwd must be a path`.
pub fn skills_cwd_invalid(cwd_present: bool, cwd_is_string: bool) -> bool {
    cwd_present && !cwd_is_string
}

/// `filePaths !== undefined &&
/// (!Array.isArray(filePaths) ||
/// !filePaths.every(item =>
/// typeof item === "string" &&
/// item))` → 400
/// `filePaths must be a list
/// of paths`. A blank path
/// fails the check.
pub fn skills_file_paths_invalid(paths: &[String]) -> bool {
    paths.iter().any(|path| path.is_empty())
}

/// `typeof filePath !== "string"
/// || !filePath`.
pub fn skills_file_path_missing(file_path: Option<&str>) -> bool {
    file_path.map(|path| path.is_empty()).unwrap_or(true)
}

/// `new Set(filePaths)` — the
/// batch dedupes targets.
pub fn unique_targets(paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for path in paths {
        if !out.contains(path) {
            out.push(path.clone());
        }
    }
    out
}

/// `toggleSkillFile`'s
/// refusals, in source order:
/// not loaded for this cwd or
/// missing on disk → 404
/// `Skill not found`, an
/// unchanged file → None (a
/// skill already in the
/// requested state keeps its
/// file and mtime), a
/// read-only write → 409
/// `Skill file is read-only`
/// with code `read_only`, and
/// any other write error is
/// rethrown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToggleOutcome {
    Updated,
    Unchanged,
    NotFound,
    ReadOnly,
    Rethrown,
}

pub fn toggle_skill_outcome(
    known_skill: bool,
    exists: bool,
    changed: bool,
    write_ok: bool,
    write_error_code: Option<&str>,
) -> ToggleOutcome {
    if !known_skill || !exists {
        return ToggleOutcome::NotFound;
    }
    if !changed {
        return ToggleOutcome::Unchanged;
    }
    if write_ok {
        return ToggleOutcome::Updated;
    }
    match write_error_code {
        Some(code) if SKILLS_READ_ONLY_CODES.contains(&code) => ToggleOutcome::ReadOnly,
        _ => ToggleOutcome::Rethrown,
    }
}

/// The PATCH flow, in source
/// order: BadCwd, BadDisable,
/// Batch (filePaths present),
/// SingleFile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsPatchBranch {
    BadCwd,
    BadDisable,
    Batch,
    Single,
}

pub fn skills_patch_branch(
    cwd_present: bool,
    cwd_is_string: bool,
    disable_is_bool: bool,
    file_paths_present: bool,
) -> SkillsPatchBranch {
    if cwd_present && !cwd_is_string {
        return SkillsPatchBranch::BadCwd;
    }
    if !disable_is_bool {
        return SkillsPatchBranch::BadDisable;
    }
    if file_paths_present {
        SkillsPatchBranch::Batch
    } else {
        SkillsPatchBranch::Single
    }
}

/// A batch result entry:
/// `{ filePath }` on
/// success, `{ filePath,
/// error, code? }` on
/// refusal.
pub fn batch_result(
    file_path: &str,
    error: Option<&str>,
    code: Option<&str>,
) -> Vec<(String, String)> {
    let mut entry = vec![(SKILLS_FILE_PATH_KEY.to_string(), file_path.to_string())];
    if let Some(error) = error {
        entry.push((SKILLS_ERROR_KEY.to_string(), error.to_string()));
        if let Some(code) = code {
            entry.push((SKILLS_CODE_KEY.to_string(), code.to_string()));
        }
    }
    entry
}

// TODO(untranslated): loadSkillsWithInstallInfo
// (lib/skills-service.ts),
// setDisableModelInvocation
// (lib/skill-frontmatter.ts),
// cwdAccessRefusal (lib/file-access.ts),
// readFileSync/writeFileSync/existsSync,
// errorCode/errorMessage (lib/errors.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn cwd_and_paths() {
        assert_eq!(skills_cwd(None), "");
        assert_eq!(skills_cwd(Some("/p")), "/p");
        assert!(skills_cwd_invalid(true, false));
        assert!(!skills_cwd_invalid(true, true));
        assert!(!skills_cwd_invalid(false, false));
        assert!(skills_file_paths_invalid(&["".to_string()]));
        assert!(!skills_file_paths_invalid(&["/a".to_string()]));
        assert!(skills_file_path_missing(None));
        assert!(skills_file_path_missing(Some("")));
        assert!(!skills_file_path_missing(Some("/a")));
        assert_eq!(unique_targets(&["a".into(), "b".into(), "a".into()]), vec!["a".to_string(), "b".to_string()]);
    }
    #[test]
    fn toggle_outcomes() {
        assert_eq!(toggle_skill_outcome(false, true, true, true, None), ToggleOutcome::NotFound);
        assert_eq!(toggle_skill_outcome(true, false, true, true, None), ToggleOutcome::NotFound);
        assert_eq!(toggle_skill_outcome(true, true, false, false, None), ToggleOutcome::Unchanged);
        assert_eq!(toggle_skill_outcome(true, true, true, true, None), ToggleOutcome::Updated);
        assert_eq!(toggle_skill_outcome(true, true, true, false, Some("EACCES")), ToggleOutcome::ReadOnly);
        assert_eq!(toggle_skill_outcome(true, true, true, false, Some("ENOENT")), ToggleOutcome::Rethrown);
        assert_eq!(toggle_skill_outcome(true, true, true, false, None), ToggleOutcome::Rethrown);
    }
    #[test]
    fn patch_branch_order() {
        assert_eq!(skills_patch_branch(true, false, true, false), SkillsPatchBranch::BadCwd);
        assert_eq!(skills_patch_branch(true, true, false, false), SkillsPatchBranch::BadDisable);
        assert_eq!(skills_patch_branch(true, true, true, true), SkillsPatchBranch::Batch);
        assert_eq!(skills_patch_branch(false, false, true, false), SkillsPatchBranch::Single);
    }
    #[test]
    fn result_entries_and_constants() {
        assert_eq!(
            batch_result("/a", None, None),
            vec![(SKILLS_FILE_PATH_KEY.to_string(), "/a".to_string())]
        );
        assert_eq!(batch_result("/a", Some("Skill not found"), None).len(), 2);
        assert_eq!(batch_result("/a", Some("Skill file is read-only"), Some("read_only")).len(), 3);
        assert_eq!(SKILLS_READ_ONLY_CODES, ["EACCES", "EPERM", "EROFS"]);
        assert_eq!(SKILLS_CWD_PATH, "cwd must be a path");
        assert_eq!(SKILLS_DISABLE_BOOL, "disableModelInvocation must be a boolean");
        assert_eq!(SKILLS_FILE_PATHS, "filePaths must be a list of paths");
        assert_eq!(SKILLS_FILE_PATH_REQUIRED, "filePath required");
        assert_eq!(SKILLS_NOT_FOUND, "Skill not found");
        assert_eq!(SKILLS_READ_ONLY, "Skill file is read-only");
        assert_eq!(SKILLS_READ_ONLY_CODE, "read_only");
        assert_eq!(SKILLS_SUCCESS_KEY, "success");
        assert_eq!(SKILLS_DYNAMIC, "force-dynamic");
    }
}
