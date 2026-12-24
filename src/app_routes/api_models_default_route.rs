//! Translated from pi-web app/api/models/default/route.ts
//! (route core).
//!
//! PUT /api/models/default — save
//! the model and/or reasoning level
//! new sessions start with.
//!
//! Picking a model for one chat is
//! session-scoped, as in the TUI;
//! this is the explicit "save as
//! default" behind the selectors'
//! star. The cwd decides which
//! project settings could shadow
//! the global value and which
//! models are in scope, so it goes
//! through the same allow-list as
//! /api/models.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models/default/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const DEFAULT_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const DEFAULT_INVALID_JSON: &str = "Invalid JSON body";
pub const DEFAULT_PARSE: &str =
    "Expected provider and modelId, or a valid thinkingLevel";
pub const DEFAULT_NOT_A_DIRECTORY_PREFIX: &str = "Not a directory: ";
pub const DEFAULT_DIRECTORY_MISSING_PREFIX: &str = "Directory does not exist: ";
pub const DEFAULT_ACCESS_DENIED: &str = "Access denied";
pub const DEFAULT_MODEL_NOT_AVAILABLE_PREFIX: &str = "Model not available: ";
pub const DEFAULT_PROJECT_SCOPE: &str = "project-scope";

/// The answer body's keys.
pub const DEFAULT_OK_KEY: &str = "ok";
pub const DEFAULT_MODEL_KEY: &str = "defaultModel";
pub const DEFAULT_THINKING_LEVEL_KEY: &str = "defaultThinkingLevel";

/// `parseEdit`'s answer: the edit,
/// or None when it is unusable.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DefaultPreferencesEdit {
    pub model: Option<(String, String)>,
    pub thinking_level: Option<String>,
}

/// `parseEdit`, in source order:
/// `provider`/`modelId` together and
/// non-blank, `thinkingLevel` a valid
/// level, and at least one field set.
pub fn parse_edit(
    provider: Option<&str>,
    model_id: Option<&str>,
    thinking_level: Option<&str>,
    thinking_level_valid: bool,
) -> Option<DefaultPreferencesEdit> {
    let mut edit = DefaultPreferencesEdit::default();
    if provider.is_some() || model_id.is_some() {
        let provider = provider?;
        let model_id = model_id?;
        if provider.is_empty() || model_id.is_empty() {
            return None;
        }
        edit.model = Some((provider.to_string(), model_id.to_string()));
    }
    if thinking_level.is_some() {
        if !thinking_level_valid {
            return None;
        }
        edit.thinking_level = thinking_level.map(|level| level.to_string());
    }
    if edit.model.is_none() && edit.thinking_level.is_none() {
        return None;
    }
    Some(edit)
}

/// `typeof body.cwd === "string"
/// && body.cwd ? body.cwd :
/// process.cwd()`.
pub fn default_cwd(raw: Option<&str>, process_cwd: &str) -> String {
    raw.filter(|cwd| !cwd.is_empty())
        .unwrap_or(process_cwd)
        .to_string()
}

/// The PUT flow, in source order:
/// InvalidJson (400), BadEdit (400),
/// StatMissing (400), NotDirectory
/// (400), AccessDenied (403),
/// ProjectScope (409),
/// ModelUnavailable (404), Saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultDecision {
    InvalidJson,
    BadEdit,
    StatMissing,
    NotDirectory,
    AccessDenied,
    ProjectScope,
    ModelUnavailable,
    Saved,
}

pub fn default_decision(
    json_valid: bool,
    edit_ok: bool,
    stat_found: bool,
    is_directory: bool,
    path_allowed: bool,
    shadowed: bool,
    model_available: bool,
) -> DefaultDecision {
    if !json_valid {
        return DefaultDecision::InvalidJson;
    }
    if !edit_ok {
        return DefaultDecision::BadEdit;
    }
    if !stat_found {
        return DefaultDecision::StatMissing;
    }
    if !is_directory {
        return DefaultDecision::NotDirectory;
    }
    if !path_allowed {
        return DefaultDecision::AccessDenied;
    }
    if shadowed {
        return DefaultDecision::ProjectScope;
    }
    if !model_available {
        return DefaultDecision::ModelUnavailable;
    }
    DefaultDecision::Saved
}

/// The project-scope answer:
/// `${settingsPath} sets ${shadowed.join(", ")}
/// for this project, so a global
/// default would not apply here.`
pub fn project_scope_error(settings_path: &str, shadowed: &[String]) -> String {
    format!(
        "{} sets {} for this project, so a global default would not apply here.",
        settings_path,
        shadowed.join(", ")
    )
}

/// The 404 answer:
/// `Model not available: ${provider}/${modelId}`.
pub fn model_unavailable_error(provider: &str, model_id: &str) -> String {
    format!("{}{}/{}", DEFAULT_MODEL_NOT_AVAILABLE_PREFIX, provider, model_id)
}

/// The success answer:
/// `{ ok: true,
/// ...(edit.model ? { defaultModel } : {}),
/// ...(edit.thinkingLevel ? { defaultThinkingLevel } : {}) }`.
pub fn default_saved_body(edit: &DefaultPreferencesEdit) -> Vec<(String, String)> {
    let mut body = vec![(DEFAULT_OK_KEY.to_string(), "true".to_string())];
    if let Some((provider, model_id)) = &edit.model {
        body.push((
            DEFAULT_MODEL_KEY.to_string(),
            format!("{{\"provider\":\"{}\",\"modelId\":\"{}\"}}", provider, model_id),
        ));
    }
    if let Some(level) = &edit.thinking_level {
        body.push((DEFAULT_THINKING_LEVEL_KEY.to_string(), level.clone()));
    }
    body
}

// TODO(untranslated): the settings
// reads/writes (lib/default-preferences.ts),
// lib/model-scope.ts, lib/model-runtime.ts,
// lib/deferred-provider-models.ts,
// lib/thinking-levels.ts, lib/missing-cwd.ts,
// fs.stat/path.resolve, and
// Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn parse_edit_rules() {
        assert!(parse_edit(Some("openai"), Some("gpt-4"), None, true).is_some());
        assert!(parse_edit(Some("openai"), None, None, true).is_none());
        assert!(parse_edit(None, None, Some("high"), true).is_some());
        assert!(parse_edit(None, None, Some("high"), false).is_none());
        assert!(parse_edit(None, None, None, true).is_none());
        assert!(parse_edit(Some(""), Some("gpt-4"), None, true).is_none());
        assert!(parse_edit(Some("openai"), Some(""), None, true).is_none());
    }
    #[test]
    fn cwd_rule() {
        assert_eq!(default_cwd(Some("/p"), "/home"), "/p");
        assert_eq!(default_cwd(Some(""), "/home"), "/home");
        assert_eq!(default_cwd(None, "/home"), "/home");
    }
    #[test]
    fn decision_order() {
        assert_eq!(default_decision(false, true, true, true, true, false, true), DefaultDecision::InvalidJson);
        assert_eq!(default_decision(true, false, true, true, true, false, true), DefaultDecision::BadEdit);
        assert_eq!(default_decision(true, true, false, true, true, false, true), DefaultDecision::StatMissing);
        assert_eq!(default_decision(true, true, true, false, true, false, true), DefaultDecision::NotDirectory);
        assert_eq!(default_decision(true, true, true, true, false, false, true), DefaultDecision::AccessDenied);
        assert_eq!(default_decision(true, true, true, true, true, true, true), DefaultDecision::ProjectScope);
        assert_eq!(default_decision(true, true, true, true, true, false, false), DefaultDecision::ModelUnavailable);
        assert_eq!(default_decision(true, true, true, true, true, false, true), DefaultDecision::Saved);
    }
    #[test]
    fn errors_and_body() {
        assert_eq!(
            project_scope_error("/p/.pi/settings.json", &["provider".into()]),
            "/p/.pi/settings.json sets provider for this project, so a global default would not apply here."
        );
        assert_eq!(model_unavailable_error("openai", "gpt-4"), "Model not available: openai/gpt-4");
        let edit = DefaultPreferencesEdit { model: Some(("openai".into(), "gpt-4".into())), thinking_level: Some("high".into()) };
        let body = default_saved_body(&edit);
        assert_eq!(body[0], (DEFAULT_OK_KEY.to_string(), "true".to_string()));
        assert_eq!(body.len(), 3);
        let model_only = DefaultPreferencesEdit { model: edit.model.clone(), thinking_level: None };
        assert_eq!(default_saved_body(&model_only).len(), 2);
        let level_only = DefaultPreferencesEdit { model: None, thinking_level: Some("high".into()) };
        assert_eq!(default_saved_body(&level_only).len(), 2);
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(DEFAULT_INVALID_JSON, "Invalid JSON body");
        assert_eq!(DEFAULT_PARSE, "Expected provider and modelId, or a valid thinkingLevel");
        assert_eq!(DEFAULT_ACCESS_DENIED, "Access denied");
        assert_eq!(DEFAULT_PROJECT_SCOPE, "project-scope");
        assert_eq!(DEFAULT_NOT_A_DIRECTORY_PREFIX, "Not a directory: ");
        assert_eq!(DEFAULT_DIRECTORY_MISSING_PREFIX, "Directory does not exist: ");
        assert_eq!(DEFAULT_MODEL_NOT_AVAILABLE_PREFIX, "Model not available: ");
        assert_eq!(DEFAULT_DYNAMIC, "force-dynamic");
    }
}
