//! Translated from pi-web app/api/models/enabled/route.ts
//! (route core).
//!
//! GET lists which models are enabled;
//! PUT edits the enabled set (clear,
//! prune, resync, or per-model/provider
//! switches).

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models/enabled/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MODELS_ENABLED_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const DIRECTORY_MISSING: &str = "Directory does not exist: ";
pub const NOT_A_DIRECTORY: &str = "Not a directory: ";
pub const ACCESS_DENIED: &str = "Access denied";
pub const INVALID_JSON_BODY: &str = "Invalid JSON body";
pub const INVALID_OP: &str = "Invalid op";
pub const ENABLED_TYPE: &str = "enabled must be a boolean";
pub const INVALID_CWD: &str = "Invalid cwd";
pub const PROJECT_OVERRIDE: &str = "Project settings override enabledModels";
pub const PROJECT_OVERRIDE_REASON: &str = "project-scope";
pub const INVALID_RESYNC: &str = "Invalid resync payload";
pub const PROVIDER_REQUIRED: &str = "provider is required";
pub const REFS_ARRAY: &str = "refs must be an array of strings";
pub const AT_LEAST_ONE: &str = "At least one model must stay enabled";

/// The ops the PUT accepts, in the
/// source's order.
pub const ENABLED_OPS: [&str; 5] = [
    "models",
    "provider",
    "clear",
    "prune",
    "resync",
];

/// The ops that need `enabled: boolean`.
pub const ENABLED_BOOL_OPS: [&str; 2] = ["models", "provider"];

/// The PUT answer statuses.
pub const ENABLED_BAD_REQUEST: u16 = 400;
pub const ENABLED_CONFLICT: u16 = 409;
pub const ENABLED_ERROR: u16 = 500;

/// `resolveCwd`: no cwd → process.cwd();
/// a resolved, existing, allowed directory
/// → the cwd; otherwise 400/403.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedCwd {
    Cwd(String),
    Error(u16, String),
}

/// `!raw` — the empty or missing cwd.
pub fn cwd_blank(raw: Option<&str>) -> bool {
    raw.map(|raw| raw.is_empty()).unwrap_or(true)
}

/// `stat(cwd)` failing → 400 Directory
/// does not exist; not a directory →
/// 400 Not a directory; not allowed →
/// 403 Access denied.
pub fn resolve_cwd(
    raw: Option<&str>,
    process_cwd: &str,
    stat_found: bool,
    stat_directory: bool,
    path_allowed: bool,
) -> ResolvedCwd {
    let raw = match raw {
        None | Some("") => return ResolvedCwd::Cwd(process_cwd.to_string()),
        Some(raw) => raw,
    };
    let cwd = raw.to_string();
    if !stat_found {
        return ResolvedCwd::Error(
            400,
            format!("{}{}", DIRECTORY_MISSING, cwd),
        );
    }
    if !stat_directory {
        return ResolvedCwd::Error(400, format!("{}{}", NOT_A_DIRECTORY, cwd));
    }
    if !path_allowed {
        return ResolvedCwd::Error(403, ACCESS_DENIED.to_string());
    }
    ResolvedCwd::Cwd(cwd)
}

/// `renamePairs`: an array of
/// `{ from, to }` string records,
/// both non-blank.
pub fn rename_pairs(entries: &[(Option<String>, Option<String>)]) -> Option<Vec<(String, String)>> {
    let mut renames = Vec::new();
    for (from, to) in entries {
        let from = from.as_ref()?;
        let to = to.as_ref()?;
        if from.is_empty() || to.is_empty() {
            return None;
        }
        renames.push((from.clone(), to.clone()));
    }
    Some(renames)
}

/// `stringArray`: an array of strings.
pub fn string_array(values: Option<&[Option<String>]>) -> Option<Vec<String>> {
    let values = values?;
    let mut out = Vec::new();
    for value in values {
        out.push(value.clone()?);
    }
    Some(out)
}

/// `samePatternList`.
pub fn same_pattern_list(a: Option<&[String]>, b: Option<&[String]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y),
        _ => false,
    }
}

/// The op checks, in source order:
/// a known op, `enabled` a boolean for
/// models/provider, `cwd` a string when
/// present.
pub fn op_invalid(op: &str) -> bool {
    !ENABLED_OPS.contains(&op)
}

pub fn op_needs_enabled(op: &str) -> bool {
    ENABLED_BOOL_OPS.contains(&op)
}

/// `body.cwd !== undefined && typeof
/// body.cwd !== "string"`.
pub fn cwd_invalid(cwd_present: bool, cwd_is_string: bool) -> bool {
    cwd_present && !cwd_is_string
}

/// The op branch, in source order:
/// RefusedOp, EnabledType, CwdType,
/// Resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutGuard {
    RefusedOp,
    EnabledType,
    CwdType,
    Resolved,
}

pub fn put_guard(op: &str, enabled_is_bool: bool, cwd_present: bool, cwd_is_string: bool) -> PutGuard {
    if op_invalid(op) {
        return PutGuard::RefusedOp;
    }
    if op_needs_enabled(op) && !enabled_is_bool {
        return PutGuard::EnabledType;
    }
    if cwd_present && !cwd_is_string {
        return PutGuard::CwdType;
    }
    PutGuard::Resolved
}

/// The edit outcome: `edit.ok` and
/// `edit.changed`, then the write and
/// cache invalidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOutcome {
    /// 409 `At least one model must stay
    /// enabled` with the edit's reason.
    Refused,
    /// Written (invalidateModelsCache
    /// follows).
    Written,
    /// No change to write.
    Unchanged,
}

pub fn edit_outcome(ok: bool, changed: bool) -> EditOutcome {
    if !ok {
        return EditOutcome::Refused;
    }
    if changed {
        return EditOutcome::Written;
    }
    EditOutcome::Unchanged
}

// TODO(untranslated): the whole edit
// machinery (lib/enabled-models.ts,
// lib/enabled-models-runtime.ts), the
// model catalog (lib/model-runtime.ts,
// lib/deferred-provider-models.ts),
// fs.stat/path.resolve, and
// Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn ops_and_constants() {
        assert_eq!(ENABLED_OPS, ["models", "provider", "clear", "prune", "resync"]);
        assert!(op_invalid("bogus"));
        assert!(!op_invalid("clear"));
        assert!(op_needs_enabled("models"));
        assert!(op_needs_enabled("provider"));
        assert!(!op_needs_enabled("prune"));
        assert!(cwd_invalid(true, false));
        assert!(!cwd_invalid(true, true));
        assert!(!cwd_invalid(false, false));
    }
    #[test]
    fn resolve_cwd_rules() {
        assert_eq!(resolve_cwd(None, "/here", true, true, true), ResolvedCwd::Cwd("/here".into()));
        assert_eq!(resolve_cwd(Some(""), "/here", true, true, true), ResolvedCwd::Cwd("/here".into()));
        let missing = resolve_cwd(Some("/gone"), "/here", false, true, true);
        assert!(matches!(missing, ResolvedCwd::Error(400, body) if body.starts_with(DIRECTORY_MISSING)));
        let file = resolve_cwd(Some("/f"), "/here", true, false, true);
        assert!(matches!(file, ResolvedCwd::Error(400, body) if body.starts_with(NOT_A_DIRECTORY)));
        let denied = resolve_cwd(Some("/d"), "/here", true, true, false);
        assert!(matches!(denied, ResolvedCwd::Error(403, body) if body == ACCESS_DENIED));
        assert_eq!(resolve_cwd(Some("/ok"), "/here", true, true, true), ResolvedCwd::Cwd("/ok".into()));
    }
    #[test]
    fn pairs_and_arrays() {
        assert_eq!(
            rename_pairs(&[(Some("a".into()), Some("b".into()))]),
            Some(vec![("a".to_string(), "b".to_string())])
        );
        assert_eq!(rename_pairs(&[(None, Some("b".into()))]), None);
        assert_eq!(rename_pairs(&[(Some("".into()), Some("b".into()))]), None);
        assert_eq!(string_array(Some(&[Some("a".into()), None])), None);
        assert_eq!(string_array(Some(&[Some("a".into())])), Some(vec!["a".to_string()]));
        assert_eq!(string_array(None), None);
    }
    #[test]
    fn same_pattern_list_rules() {
        assert!(same_pattern_list(None, None));
        assert!(!same_pattern_list(None, Some(&[])));
        assert!(same_pattern_list(Some(&[]), Some(&[])));
        assert!(!same_pattern_list(Some(&["a".into()]), Some(&["b".into()])));
        assert!(same_pattern_list(Some(&["a".into()]), Some(&["a".into()])));
    }
    #[test]
    fn put_guard_order() {
        assert_eq!(put_guard("bogus", true, false, true), PutGuard::RefusedOp);
        assert_eq!(put_guard("models", false, false, true), PutGuard::EnabledType);
        assert_eq!(put_guard("models", true, true, false), PutGuard::CwdType);
        assert_eq!(put_guard("clear", true, false, true), PutGuard::Resolved);
    }
    #[test]
    fn edit_outcome_and_statuses() {
        assert_eq!(edit_outcome(false, true), EditOutcome::Refused);
        assert_eq!(edit_outcome(true, true), EditOutcome::Written);
        assert_eq!(edit_outcome(true, false), EditOutcome::Unchanged);
        assert_eq!(ENABLED_BAD_REQUEST, 400);
        assert_eq!(ENABLED_CONFLICT, 409);
        assert_eq!(ENABLED_ERROR, 500);
        assert_eq!(PROJECT_OVERRIDE_REASON, "project-scope");
        assert_eq!(MODELS_ENABLED_DYNAMIC, "force-dynamic");
    }
}
