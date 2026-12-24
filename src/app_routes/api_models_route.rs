//! Translated from pi-web app/api/models/route.ts (route core).
//!
//! GET /api/models — the models a
//! composer in `cwd` can pick, plus
//! the saved default.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MODELS_DYNAMIC: &str = "force-dynamic";

/// The query parameters the route
/// reads.
pub const MODELS_QUERY_PARAMS: [&str; 2] = ["cwd", "scope"];

/// `scopeAll = url.searchParams.get("scope") === "all"`.
pub fn scope_all_query(raw: Option<&str>) -> bool {
    raw == Some("all")
}

/// The cache key:
/// `scopeAll ? `${cwd}#all` : cwd`.
pub fn models_cache_key(cwd: &str, scope_all: bool) -> String {
    if scope_all {
        format!("{}#all", cwd)
    } else {
        cwd.to_string()
    }
}

/// One entry of `modelList`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorModel {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub provider_name: String,
    pub input: u64,
}

/// `providerNames.get(m.provider) ??
/// m.provider` — the group label.
pub fn provider_display_name(provider_names: &[(String, String)], provider: &str) -> String {
    provider_names
        .iter()
        .find(|(id, _)| id == provider)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| provider.to_string())
}

/// The `${provider}:${id}` key of the
/// name map, thinking levels and pins.
pub fn model_key(provider: &str, id: &str) -> String {
    format!("{}:{}", provider, id)
}

/// The `defaultThinkingLevel` chain:
/// `initial.thinkingLevel ??
/// (initial.model ?
/// settings.getModelThinkingLevel(...) : undefined) ??
/// settings.getDefaultThinkingLevel() ?? null`.
pub fn default_thinking_level(
    initial_thinking_level: Option<&str>,
    initial_model: Option<&str>,
    model_level: Option<&str>,
    default_level: Option<&str>,
) -> Option<String> {
    initial_thinking_level
        .map(|level| level.to_string())
        .or_else(|| {
            initial_model.and_then(|_| model_level.map(|level| level.to_string()))
        })
        .or_else(|| default_level.map(|level| level.to_string()))
}

/// `savedDefaultThinkingLevel:
/// settings.getDefaultThinkingLevel() ?? null`.
pub fn saved_default_thinking_level(level: Option<&str>) -> Option<String> {
    level.map(|level| level.to_string())
}

/// `isScoped: scopeAll ? false :
/// scope.scopedModels.length > 0`.
pub fn models_is_scoped(scope_all: bool, scoped_count: usize) -> bool {
    if scope_all {
        false
    } else {
        scoped_count > 0
    }
}

/// `...(warnings.length > 0 ?
/// { modelScopeWarnings: warnings } : {})`.
pub fn models_warnings(warnings: &[String]) -> Option<Vec<String>> {
    if warnings.is_empty() {
        None
    } else {
        Some(warnings.to_vec())
    }
}

/// `defaultModel`, set when the
/// initial scope picked one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultModel {
    pub provider: String,
    pub model_id: String,
}

/// The GET flow, in source order:
/// StatMissing (400, the typed
/// missing-cwd body), NotDirectory
/// (400), AccessDenied (403), Loaded
/// (the cache hit), LoadFailure
/// (the safe-empty answer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelsDecision {
    StatMissing,
    NotDirectory,
    AccessDenied,
    Loaded,
    LoadFailure,
}

/// `existsSync(requestedCwd) ?
/// requestedCwd :
/// inferRemovedWorktree(requestedCwd)
/// ?.projectRoot ?? requestedCwd` —
/// the answered cwd, and whether the
/// asked folder is gone.
pub fn resolved_cwd(
    requested: &str,
    exists: bool,
    worktree_root: Option<&str>,
) -> (String, Option<String>) {
    if exists {
        return (requested.to_string(), None);
    }
    let cwd = worktree_root.unwrap_or(requested).to_string();
    let missing = requested.to_string();
    (cwd, Some(missing))
}

/// The stat branch:
/// `cwdMissingBody(cwd)` with status
/// 400, `Not a directory: ${cwd}`
/// with 400, `Access denied` with 403.
pub const MODELS_NOT_A_DIRECTORY_PREFIX: &str = "Not a directory: ";
pub const MODELS_ACCESS_DENIED: &str = "Access denied";

/// `missingCwd ? { ...data,
/// missingCwd } : data`.
pub fn models_body<T: Clone>(data: T, missing_cwd: Option<&str>) -> (T, Option<String>) {
    (data, missing_cwd.map(|cwd| cwd.to_string()))
}

/// `EMPTY_MODELS`, the answer of a
/// failed load: every field at its
/// empty value, `isScoped` false.
pub fn empty_models() -> (
    Vec<SelectorModel>,
    Option<DefaultModel>,
    Option<String>,
    Option<String>,
    bool,
) {
    (
        Vec::new(),
        None,
        None,
        None,
        false,
    )
}

pub fn models_decision(
    stat_found: bool,
    is_directory: bool,
    path_allowed: bool,
    load_ok: bool,
) -> ModelsDecision {
    if !stat_found {
        return ModelsDecision::StatMissing;
    }
    if !is_directory {
        return ModelsDecision::NotDirectory;
    }
    if !path_allowed {
        return ModelsDecision::AccessDenied;
    }
    if load_ok {
        ModelsDecision::Loaded
    } else {
        ModelsDecision::LoadFailure
    }
}

// TODO(untranslated): loadModels'
// runtime (lib/models-cache.ts,
// lib/model-scope.ts,
// lib/model-runtime.ts,
// lib/deferred-provider-models.ts,
// lib/worktree.ts, lib/missing-cwd.ts),
// getSupportedThinkingLevels, and
// Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn scope_and_cache_key() {
        assert!(scope_all_query(Some("all")));
        assert!(!scope_all_query(Some("project")));
        assert!(!scope_all_query(None));
        assert_eq!(models_cache_key("/a", true), "/a#all");
        assert_eq!(models_cache_key("/a", false), "/a");
    }
    #[test]
    fn provider_label_and_model_key() {
        let names = vec![("openai".to_string(), "OpenAI".to_string())];
        assert_eq!(provider_display_name(&names, "openai"), "OpenAI");
        assert_eq!(provider_display_name(&names, "anthropic"), "anthropic");
        assert_eq!(model_key("openai", "gpt-4"), "openai:gpt-4");
    }
    #[test]
    fn thinking_level_chain() {
        assert_eq!(
            default_thinking_level(Some("high"), Some("m"), Some("low"), Some("off")),
            Some("high".to_string())
        );
        assert_eq!(
            default_thinking_level(None, Some("m"), Some("low"), Some("off")),
            Some("low".to_string())
        );
        assert_eq!(
            default_thinking_level(None, None, Some("low"), Some("off")),
            Some("off".to_string())
        );
        assert_eq!(default_thinking_level(None, None, None, None), None);
    }
    #[test]
    fn saved_level_scope_and_warnings() {
        assert_eq!(saved_default_thinking_level(Some("high")), Some("high".to_string()));
        assert_eq!(saved_default_thinking_level(None), None);
        assert!(!models_is_scoped(true, 3));
        assert!(models_is_scoped(false, 1));
        assert!(!models_is_scoped(false, 0));
        assert_eq!(models_warnings(&[]), None);
        assert_eq!(models_warnings(&["w".into()]), Some(vec!["w".to_string()]));
    }
    #[test]
    fn cwd_resolution_and_decision() {
        assert_eq!(resolved_cwd("/gone", false, Some("/repo")), ("/repo".to_string(), Some("/gone".to_string())));
        assert_eq!(resolved_cwd("/here", true, None), ("/here".to_string(), None));
        assert_eq!(resolved_cwd("/gone", false, None), ("/gone".to_string(), Some("/gone".to_string())));
        assert_eq!(models_decision(false, true, true, true), ModelsDecision::StatMissing);
        assert_eq!(models_decision(true, false, true, true), ModelsDecision::NotDirectory);
        assert_eq!(models_decision(true, true, false, true), ModelsDecision::AccessDenied);
        assert_eq!(models_decision(true, true, true, true), ModelsDecision::Loaded);
        assert_eq!(models_decision(true, true, true, false), ModelsDecision::LoadFailure);
    }
    #[test]
    fn body_and_constants() {
        let data = 1;
        assert_eq!(models_body(data, None).1, None);
        assert_eq!(models_body(data, Some("/gone")).1, Some("/gone".to_string()));
        assert_eq!(empty_models().1, None);
        assert_eq!(MODELS_NOT_A_DIRECTORY_PREFIX, "Not a directory: ");
        assert_eq!(MODELS_ACCESS_DENIED, "Access denied");
        assert_eq!(MODELS_QUERY_PARAMS, ["cwd", "scope"]);
        assert_eq!(MODELS_DYNAMIC, "force-dynamic");
    }
}
