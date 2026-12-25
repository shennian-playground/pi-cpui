//! Translated from pi-web `lib/enabled-models-runtime.ts`: the SDK adapter for the pure
//! `enabledModels` editor in `lib/enabled-models.ts`.
//!
//! Pattern matching lives in the SDK resolver, so each configured pattern is resolved on
//! its own here to learn which models it covers and which thinking level it pins.
//! Resolving them one by one — instead of all at once, like `lib/model-scope.ts` does for
//! the selector — is what lets an edit touch only the pattern responsible for a given
//! model.
//!
//! TODO(untranslated): `resolveModelScopeWithDiagnostics()` — the SDK's minimatch/fuzzy
//! resolver; every function here takes the resolution as a callback (`resolve`) so the
//! matching rules stay the SDK's.
//! TODO(untranslated): `SettingsManager` — `createEnabledModelsSettingsManager`,
//! `getProjectSettings`, `getEnabledModels`, `setEnabledModels`, `flush` and
//! `drainErrors` have no counterpart here; the read/write helpers take the values.

use crate::lib::enabled_models::{
    compute_enabled_models_state, EnabledModelsInput, EnabledModelsModelView, EnabledModelsProviderView,
    EnabledModelsView, PatternResolution, ProviderKind,
};

pub use crate::lib::enabled_models::model_ref_provider;

pub const MODULE: &str = "lib/enabled-models-runtime.ts";

/// `new Intl.Collator(undefined, { numeric: true, sensitivity: "base" })`.
pub const MODEL_NAME_COLLATOR_NUMERIC: bool = true;
pub const MODEL_NAME_COLLATOR_SENSITIVITY: &str = "base";

/// Glob shapes tried for a provider, shortest first.
pub const PROVIDER_GLOB_CANDIDATES: [&str; 2] = ["*", "**"];

/// The part of pi's `Model` this module reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    pub provider: String,
    pub id: String,
    pub name: String,
    pub context_window: Option<u64>,
}

impl ModelInfo {
    pub fn new(provider: &str, id: &str, name: &str) -> Self {
        Self {
            provider: provider.to_string(),
            id: id.to_string(),
            name: name.to_string(),
            context_window: None,
        }
    }

    pub fn model_ref(&self) -> String {
        model_ref(&self.provider, &self.id)
    }
}

/// One model the SDK's resolver returned for a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedScopedModel {
    pub provider: String,
    pub id: String,
    pub thinking_level: Option<String>,
}

impl ResolvedScopedModel {
    pub fn new(provider: &str, id: &str) -> Self {
        Self {
            provider: provider.to_string(),
            id: id.to_string(),
            thinking_level: None,
        }
    }

    pub fn model_ref(&self) -> String {
        model_ref(&self.provider, &self.id)
    }
}

pub fn model_ref(provider: &str, id: &str) -> String {
    format!("{provider}/{id}")
}

/// Resolve every configured pattern separately, keeping the input order.
///
/// `resolveModelScopeWithDiagnostics()` wants a `ModelRuntime`; the callback is that
/// runtime's answer for one pattern. A malformed entry still belongs to the user's config,
/// so it is treated as matching nothing and preserved verbatim.
pub fn resolve_pattern_matches(
    patterns: &[String],
    resolve: impl Fn(&str) -> Result<Vec<ResolvedScopedModel>, ()>,
) -> Vec<PatternResolution> {
    let mut resolutions = Vec::new();
    for pattern in patterns {
        let scoped = match resolve(pattern) {
            Ok(scoped) => scoped,
            Err(()) => Vec::new(),
        };
        let pin = scoped
            .iter()
            .find(|scoped| scoped.thinking_level.is_some())
            .and_then(|scoped| scoped.thinking_level.clone());
        resolutions.push(PatternResolution {
            pattern: pattern.clone(),
            matched: scoped.iter().map(|scoped| scoped.model_ref()).collect(),
            pin,
        });
    }
    resolutions
}

/// For each provider, the shortest glob that resolves to exactly its models.
///
/// `provider/*` is not that glob whenever a model id contains a slash: pi matches patterns
/// with minimatch, whose `*` stops at `/`, so `commandcode/*` misses
/// `commandcode/sakana/fugu-ultra` and every other nested id. Writing an assumed glob would
/// silently disable those models, so each candidate is resolved and kept only when its
/// match set is exactly the provider's model set.
pub fn resolve_provider_globs(
    models: &[ModelInfo],
    resolve: &dyn Fn(&str) -> Result<Vec<ResolvedScopedModel>, ()>,
) -> Vec<(String, String)> {
    let mut providers: Vec<(String, Vec<String>)> = Vec::new();
    for model in models {
        match providers.iter_mut().find(|(provider, _)| *provider == model.provider) {
            Some((_, refs)) => refs.push(model.model_ref()),
            None => providers.push((model.provider.clone(), vec![model.model_ref()])),
        }
    }

    let mut globs = Vec::new();
    for (provider, refs) in providers {
        let candidates: Vec<String> = PROVIDER_GLOB_CANDIDATES
            .iter()
            .map(|suffix| format!("{provider}/{suffix}"))
            .collect();
        for resolution in resolve_pattern_matches(&candidates, resolve) {
            if resolution.matched.len() != refs.len() {
                continue;
            }
            if !resolution.matched.iter().all(|reference| refs.contains(reference)) {
                continue;
            }
            globs.push((provider.clone(), resolution.pattern.clone()));
            break;
        }
    }
    globs
}

pub fn build_enabled_models_input(
    patterns: Option<Vec<String>>,
    models: &[ModelInfo],
    with_provider_globs: bool,
    resolve: &dyn Fn(&str) -> Result<Vec<ResolvedScopedModel>, ()>,
) -> EnabledModelsInput {
    let mut input = EnabledModelsInput::new(
        patterns.clone(),
        models.iter().map(|model| model.model_ref()).collect(),
        resolve_pattern_matches(&patterns.unwrap_or_default(), resolve),
    );
    if with_provider_globs {
        input.provider_globs = resolve_provider_globs(models, resolve);
    }
    input
}

/// Provider ids whose models pi-web must not offer to edit one by one.
///
/// A provider is built in when pi ships it or an extension registered it at runtime;
/// everything else is defined by models.json.
pub fn custom_provider_ids(
    provider_ids: &[String],
    builtin_providers: &[String],
    registered_providers: &[String],
) -> Vec<String> {
    provider_ids
        .iter()
        .filter(|id| !builtin_providers.contains(id) && !registered_providers.contains(id))
        .cloned()
        .collect()
}

/// `Intl.Collator({ numeric: true, sensitivity: "base" })`: numbers compare by value and
/// case is ignored.
pub fn compare_model_names(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    let mut left = 0;
    let mut right = 0;
    let a_bytes: Vec<char> = a.chars().collect();
    let b_bytes: Vec<char> = b.chars().collect();
    while left < a_bytes.len() && right < b_bytes.len() {
        if a_bytes[left].is_ascii_digit() && b_bytes[right].is_ascii_digit() {
            let a_end = digit_run(&a_bytes, left);
            let b_end = digit_run(&b_bytes, right);
            let a_number: String = a_bytes[left..a_end].iter().collect();
            let b_number: String = b_bytes[right..b_end].iter().collect();
            let a_trim = a_number.trim_start_matches('0');
            let b_trim = b_number.trim_start_matches('0');
            let order = a_trim
                .len()
                .cmp(&b_trim.len())
                .then_with(|| a_trim.cmp(b_trim));
            if order != Ordering::Equal {
                return order;
            }
            left = a_end;
            right = b_end;
            continue;
        }
        if a_bytes[left] != b_bytes[right] {
            return a_bytes[left].cmp(&b_bytes[right]);
        }
        left += 1;
        right += 1;
    }
    // Leading zeros of a numeric run were compared as numbers already.
    match (left == a_bytes.len(), right == b_bytes.len()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a_bytes[left..].cmp(&b_bytes[right..]),
    }
}

fn digit_run(chars: &[char], from: usize) -> usize {
    let mut end = from;
    while end < chars.len() && chars[end].is_ascii_digit() {
        end += 1;
    }
    end
}

pub struct EnabledModelsViewOptions<'a> {
    pub input: &'a EnabledModelsInput,
    pub models: &'a [ModelInfo],
    pub provider_names: &'a [(String, String)],
    pub custom_providers: &'a [String],
    pub scope: &'static str,
    pub settings_path: String,
    pub model_error: Option<String>,
}

pub fn build_enabled_models_view(options: EnabledModelsViewOptions<'_>) -> EnabledModelsView {
    let state = compute_enabled_models_state(options.input);
    let enabled = &state.enabled;

    let mut by_provider: Vec<(String, Vec<EnabledModelsModelView>)> = Vec::new();
    for model in options.models {
        let reference = model.model_ref();
        let pin = state.pin(&reference);
        let entry = EnabledModelsModelView {
            id: model.id.clone(),
            name: if model.name.is_empty() {
                model.id.clone()
            } else {
                model.name.clone()
            },
            reference: reference.clone(),
            enabled: enabled.contains(&reference),
            context_window: model.context_window,
            thinking_pin: pin.map(|pin| pin.to_string()),
        };
        match by_provider
            .iter_mut()
            .find(|(provider, _)| *provider == model.provider)
        {
            Some((_, entries)) => entries.push(entry),
            None => by_provider.push((model.provider.clone(), vec![entry])),
        }
    }

    let mut providers: Vec<EnabledModelsProviderView> = by_provider
        .into_iter()
        .map(|(id, mut entries)| {
            entries.sort_by(|a, b| {
                compare_model_names(&a.name, &b.name).then_with(|| compare_model_names(&a.id, &b.id))
            });
            EnabledModelsProviderView {
                name: options
                    .provider_names
                    .iter()
                    .find(|(name_id, _)| *name_id == id)
                    .map(|(_, name)| name.clone())
                    .unwrap_or_else(|| id.clone()),
                kind: if options.custom_providers.contains(&id) {
                    ProviderKind::Custom
                } else {
                    ProviderKind::Builtin
                },
                enabled_count: entries.iter().filter(|entry| entry.enabled).count(),
                models: entries,
                id,
            }
        })
        .collect();
    providers.sort_by(|a, b| {
        compare_model_names(&a.name, &b.name).then_with(|| compare_model_names(&a.id, &b.id))
    });

    EnabledModelsView {
        all_enabled: state.all_enabled,
        patterns: options.input.patterns.clone(),
        stale_patterns: state.stale_patterns,
        enabled_total: state.enabled.len(),
        available_total: options.input.available_refs.len(),
        providers,
        scope: options.scope,
        settings_path: options.settings_path,
        editable: options.scope == "global",
        model_error: options.model_error,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsSettings {
    /// Effective value, i.e. what the model selector actually applies.
    pub patterns: Option<Vec<String>>,
    pub scope: &'static str,
    /// The file that value came from, with the home directory shortened to `~`.
    pub path: String,
}

/// `~/.pi/agent/settings.json` reads better in a banner than the full path.
pub fn display_settings_path(path: &str, home: Option<&str>) -> String {
    let Some(home) = home.filter(|home| !home.is_empty()) else {
        return path.to_string();
    };
    let Some(rest) = path.strip_prefix(home) else {
        return path.to_string();
    };
    if rest.is_empty() || rest.starts_with('/') {
        format!("~{rest}")
    } else {
        path.to_string()
    }
}

/// Read the effective `enabledModels` and say where it comes from.
///
/// `SettingsManager.setEnabledModels()` only ever writes the global file, and a project
/// array replaces the global one instead of merging, so a project-level value makes every
/// toggle a no-op. The route reports that instead of writing something the user would never
/// see take effect.
pub fn read_enabled_models_settings(
    project_patterns: Option<Vec<String>>,
    effective_patterns: Option<Vec<String>>,
    cwd: &str,
    agent_dir: &str,
    home: Option<&str>,
) -> EnabledModelsSettings {
    let scope = if project_patterns.is_none() {
        "global"
    } else {
        "project"
    };
    let path = if scope == "project" {
        format!("{}/{}/settings.json", cwd.trim_end_matches('/'), ".pi")
    } else {
        format!("{}/settings.json", agent_dir.trim_end_matches('/'))
    };
    EnabledModelsSettings {
        patterns: effective_patterns,
        scope,
        path: display_settings_path(&path, home),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteEnabledModelsError {
    /// The global settings file could not be loaded, so `SettingsManager` skips the write.
    GlobalLoad(String),
    /// A storage failure collected after the flush.
    Storage(String),
}

/// Persist a new global `enabledModels`, merging into whatever is on disk now.
///
/// `SettingsManager` skips the write when it could not load the settings file, and it
/// collects storage failures instead of throwing, so the queue is drained here: a toggle
/// that did not reach disk must not report success.
pub fn check_enabled_models_write(
    load_errors: &[(String, String)],
    storage_errors: &[String],
) -> Result<(), WriteEnabledModelsError> {
    if let Some((_, error)) = load_errors.iter().find(|(scope, _)| scope == "global") {
        return Err(WriteEnabledModelsError::GlobalLoad(error.clone()));
    }
    if let Some(error) = storage_errors.first() {
        return Err(WriteEnabledModelsError::Storage(error.clone()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::enabled_models::EnabledModelsEdit;

    fn resolver(table: Vec<(&'static str, Vec<ResolvedScopedModel>)>) -> impl Fn(&str) -> Result<Vec<ResolvedScopedModel>, ()> {
        move |pattern: &str| {
            table
                .iter()
                .find(|(name, _)| *name == pattern)
                .map(|(_, models)| models.clone())
                .ok_or(())
        }
    }

    #[test]
    fn a_reference_is_provider_then_id() {
        assert_eq!(model_ref("openai", "gpt-5"), "openai/gpt-5");
        assert_eq!(ModelInfo::new("openai", "gpt-5", "GPT-5").model_ref(), "openai/gpt-5");
        assert_eq!(MODEL_NAME_COLLATOR_NUMERIC, true);
        assert_eq!(MODEL_NAME_COLLATOR_SENSITIVITY, "base");
        assert_eq!(PROVIDER_GLOB_CANDIDATES, ["*", "**"]);
    }

    #[test]
    fn each_pattern_is_resolved_on_its_own() {
        let resolutions = resolve_pattern_matches(
            &["openai/*".to_string(), "bad[".to_string(), "x/y:high".to_string()],
            resolver(vec![
                (
                    "openai/*",
                    vec![ResolvedScopedModel::new("openai", "a"), ResolvedScopedModel::new("openai", "b")],
                ),
                (
                    "x/y:high",
                    vec![ResolvedScopedModel {
                        provider: "x".to_string(),
                        id: "y".to_string(),
                        thinking_level: Some("high".to_string()),
                    }],
                ),
            ]),
        );
        assert_eq!(resolutions[0].matched, vec!["openai/a", "openai/b"]);
        assert_eq!(resolutions[0].pin, None);
        // A malformed entry matches nothing and is preserved verbatim.
        assert!(resolutions[1].matched.is_empty());
        assert_eq!(resolutions[1].pattern, "bad[");
        assert_eq!(resolutions[2].pin, Some("high".to_string()));
    }

    #[test]
    fn a_provider_glob_must_cover_exactly_its_models() {
        let models = vec![
            ModelInfo::new("commandcode", "sakana/fugu-ultra", "Fugu"),
            ModelInfo::new("commandcode", "plain", "Plain"),
            ModelInfo::new("simple", "one", "One"),
        ];
        let resolve = resolver(vec![
            (
                "commandcode/*",
                vec![ResolvedScopedModel::new("commandcode", "plain")],
            ),
            (
                "commandcode/**",
                vec![
                    ResolvedScopedModel::new("commandcode", "sakana/fugu-ultra"),
                    ResolvedScopedModel::new("commandcode", "plain"),
                ],
            ),
            (
                "simple/*",
                vec![ResolvedScopedModel::new("simple", "one")],
            ),
        ]);
        let globs = resolve_provider_globs(&models, &resolve);
        assert_eq!(
            globs,
            vec![
                ("commandcode".to_string(), "commandcode/**".to_string()),
                ("simple".to_string(), "simple/*".to_string())
            ]
        );
    }

    #[test]
    fn the_input_is_built_from_the_models() {
        let models = vec![ModelInfo::new("a", "one", "One")];
        let resolve = resolver(vec![("a/*", vec![ResolvedScopedModel::new("a", "one")])]);
        let input = build_enabled_models_input(
            Some(vec!["a/*".to_string()]),
            &models,
            true,
            &resolve,
        );
        assert_eq!(input.available_refs, vec!["a/one"]);
        assert_eq!(input.resolutions.len(), 1);
        assert_eq!(input.provider_globs, vec![("a".to_string(), "a/*".to_string())]);
        // The read-only view never writes a pattern, so it asks for no globs.
        let none = |_: &str| Ok(Vec::new());
        let plain = build_enabled_models_input(None, &models, false, &none);
        assert!(plain.provider_globs.is_empty());
        assert_eq!(plain.patterns, None);
    }

    #[test]
    fn only_models_json_providers_are_custom() {
        let ids = vec!["openai".to_string(), "ext".to_string(), "mine".to_string()];
        assert_eq!(
            custom_provider_ids(
                &ids,
                &["openai".to_string()],
                &["ext".to_string()]
            ),
            vec!["mine"]
        );
    }

    #[test]
    fn names_compare_numerically_and_case_insensitively() {
        use std::cmp::Ordering;
        assert_eq!(compare_model_names("GPT-5", "gpt-5"), Ordering::Equal);
        assert_eq!(compare_model_names("model-2", "model-10"), Ordering::Less);
        assert_eq!(compare_model_names("model-10", "model-2"), Ordering::Greater);
        assert_eq!(compare_model_names("model-02", "model-2"), Ordering::Equal);
        assert_eq!(compare_model_names("alpha", "beta"), Ordering::Less);
        assert_eq!(compare_model_names("beta", "alpha"), Ordering::Greater);
    }

    fn view_input() -> EnabledModelsInput {
        EnabledModelsInput::new(
            Some(vec!["openai/*".to_string()]),
            vec![
                "openai/zeta".to_string(),
                "openai/alpha".to_string(),
                "custom/one".to_string(),
            ],
            vec![PatternResolution {
                pattern: "openai/*".to_string(),
                matched: vec!["openai/zeta".to_string(), "openai/alpha".to_string()],
                pin: Some("high".to_string()),
            }],
        )
    }

    #[test]
    fn the_view_sorts_models_and_providers_by_name() {
        let mut models = vec![
            ModelInfo::new("openai", "zeta", "Zeta"),
            ModelInfo::new("openai", "alpha", "alpha"),
            ModelInfo::new("custom", "one", ""),
        ];
        models[1].context_window = Some(200_000);
        let input = view_input();
        let names = vec![
            ("openai".to_string(), "OpenAI".to_string()),
            ("custom".to_string(), "My provider".to_string()),
        ];
        let view = build_enabled_models_view(EnabledModelsViewOptions {
            input: &input,
            models: &models,
            provider_names: &names,
            custom_providers: &["custom".to_string()],
            scope: "global",
            settings_path: "~/.pi/agent/settings.json".to_string(),
            model_error: None,
        });
        assert!(!view.all_enabled);
        assert_eq!(view.patterns, Some(vec!["openai/*".to_string()]));
        assert_eq!(view.enabled_total, 2);
        assert_eq!(view.available_total, 3);
        assert!(view.editable);
        assert_eq!(view.providers.len(), 2);
        assert_eq!(view.providers[0].id, "custom");
        assert_eq!(view.providers[0].kind, ProviderKind::Custom);
        assert_eq!(view.providers[0].name, "My provider");
        assert_eq!(view.providers[0].models[0].name, "one", "an unnamed model shows its id");
        assert!(!view.providers[0].models[0].enabled);
        let openai = &view.providers[1];
        assert_eq!(openai.kind, ProviderKind::Builtin);
        assert_eq!(openai.enabled_count, 2);
        assert_eq!(openai.models[0].id, "alpha");
        assert_eq!(openai.models[0].context_window, Some(200_000));
        assert_eq!(openai.models[0].thinking_pin, Some("high".to_string()));
        assert_eq!(openai.models[1].id, "zeta");
    }

    #[test]
    fn a_project_scope_is_not_editable() {
        let input = view_input();
        let view = build_enabled_models_view(EnabledModelsViewOptions {
            input: &input,
            models: &[ModelInfo::new("openai", "alpha", "alpha")],
            provider_names: &[],
            custom_providers: &[],
            scope: "project",
            settings_path: "/repo/.pi/settings.json".to_string(),
            model_error: Some("model runtime unavailable".to_string()),
        });
        assert!(!view.editable);
        assert_eq!(view.model_error, Some("model runtime unavailable".to_string()));
        assert_eq!(view.providers[0].name, "openai", "an unknown provider shows its id");
    }

    #[test]
    fn the_settings_path_is_shortened_to_the_home_directory() {
        assert_eq!(
            display_settings_path("/home/u/.pi/agent/settings.json", Some("/home/u")),
            "~/.pi/agent/settings.json"
        );
        assert_eq!(display_settings_path("/home/u", Some("/home/u")), "~");
        assert_eq!(
            display_settings_path("/home/user2/x", Some("/home/u")),
            "/home/user2/x"
        );
        assert_eq!(display_settings_path("/etc/settings.json", None), "/etc/settings.json");
        assert_eq!(display_settings_path("/etc/settings.json", Some("")), "/etc/settings.json");
    }

    #[test]
    fn a_project_value_wins_and_says_so() {
        let global = read_enabled_models_settings(None, Some(vec!["a/*".to_string()]), "/repo", "/agent", None);
        assert_eq!(global.scope, "global");
        assert_eq!(global.path, "/agent/settings.json");
        assert_eq!(global.patterns, Some(vec!["a/*".to_string()]));
        let project = read_enabled_models_settings(
            Some(vec!["b/*".to_string()]),
            Some(vec!["b/*".to_string()]),
            "/repo",
            "/agent",
            None,
        );
        assert_eq!(project.scope, "project");
        assert_eq!(project.path, "/repo/.pi/settings.json");
    }

    #[test]
    fn a_write_that_did_not_reach_disk_fails() {
        assert_eq!(check_enabled_models_write(&[], &[]), Ok(()));
        assert_eq!(
            check_enabled_models_write(&[("global".to_string(), "bad json".to_string())], &[]),
            Err(WriteEnabledModelsError::GlobalLoad("bad json".to_string()))
        );
        assert_eq!(
            check_enabled_models_write(&[("project".to_string(), "bad json".to_string())], &["disk full".to_string()]),
            Err(WriteEnabledModelsError::Storage("disk full".to_string()))
        );
        let edit = EnabledModelsEdit::ok(Some(vec!["a/*".to_string()]), true);
        assert_eq!(edit.patterns(), Some(&["a/*".to_string()][..]));
    }
}


#[cfg(test)]
mod enabled_models_runtime_depth_tests {
    use super::*;

    fn scoped(provider: &str, id: &str, level: Option<&str>) -> ResolvedScopedModel {
        ResolvedScopedModel {
            provider: provider.to_string(),
            id: id.to_string(),
            thinking_level: level.map(|value| value.to_string()),
        }
    }

    #[test]
    fn provider_globs_prefer_the_shortest_full_coverage() {
        let models = vec![
            ModelInfo::new("openai", "a", "A"),
            ModelInfo::new("openai", "b", "B"),
            ModelInfo::new("nested", "x/y", "XY"),
        ];
        let resolve = |pattern: &str| match pattern {
            "openai/*" => Ok(vec![scoped("openai", "a", None), scoped("openai", "b", None)]),
            "nested/*" => Ok(Vec::new()),
            "nested/**" => Ok(vec![scoped("nested", "x/y", None)]),
            _ => Ok(Vec::new()),
        };
        let globs = resolve_provider_globs(&models, &resolve);
        assert_eq!(
            globs,
            vec![
                ("openai".to_string(), "openai/*".to_string()),
                ("nested".to_string(), "nested/**".to_string())
            ]
        );
    }

    #[test]
    fn a_provider_glob_cannot_miss_or_add_a_model() {
        let models = vec![
            ModelInfo::new("p", "a", "A"),
            ModelInfo::new("p", "b", "B"),
        ];
        let only_one = |_pattern: &str| Ok(vec![scoped("p", "a", None)]);
        assert!(resolve_provider_globs(&models, &only_one).is_empty());
        let with_extra = |_pattern: &str| {
            Ok(vec![
                scoped("p", "a", None),
                scoped("p", "b", None),
                scoped("p", "c", None),
            ])
        };
        assert!(resolve_provider_globs(&models, &with_extra).is_empty());
    }

    #[test]
    fn the_first_thinking_pin_of_a_pattern_wins() {
        let resolutions = resolve_pattern_matches(
            &["p/*".to_string()],
            |_pattern| {
                Ok(vec![
                    scoped("p", "a", Some("low")),
                    scoped("p", "b", Some("high")),
                ])
            },
        );
        assert_eq!(resolutions[0].matched, vec!["p/a", "p/b"]);
        assert_eq!(resolutions[0].pin.as_deref(), Some("low"));
    }

    #[test]
    fn custom_provider_ids_exclude_builtin_and_registered_providers() {
        let ids = custom_provider_ids(
            &["custom".to_string(), "builtin".to_string(), "registered".to_string()],
            &["builtin".to_string()],
            &["registered".to_string()],
        );
        assert_eq!(ids, vec!["custom".to_string()]);
    }

    #[test]
    fn a_project_settings_path_points_at_the_project_file() {
        let settings = read_enabled_models_settings(
            Some(vec!["p/*".to_string()]),
            Some(vec!["p/*".to_string()]),
            "/home/u/repo",
            "/home/u/.pi/agent",
            Some("/home/u"),
        );
        assert_eq!(settings.scope, "project");
        assert_eq!(settings.path, "~/repo/.pi/settings.json");
        assert_eq!(settings.patterns, Some(vec!["p/*".to_string()]));
    }

    #[test]
    fn write_errors_pick_global_load_before_storage_errors() {
        assert_eq!(
            check_enabled_models_write(
                &[
                    ("project".to_string(), "project bad".to_string()),
                    ("global".to_string(), "global bad".to_string()),
                ],
                &["disk full".to_string()],
            ),
            Err(WriteEnabledModelsError::GlobalLoad("global bad".to_string()))
        );
        assert_eq!(
            check_enabled_models_write(
                &[("project".to_string(), "ignored".to_string())],
                &[],
            ),
            Ok(())
        );
    }
}

/// `writeEnabledModels`'s composition: run the host write, then drain the
/// collected load/storage errors so a toggle that did not reach disk does
/// not report success.
pub fn write_enabled_models(
    write: impl FnOnce(),
    load_errors: &[(String, String)],
    storage_errors: &[String],
) -> Result<(), WriteEnabledModelsError> {
    write();
    check_enabled_models_write(load_errors, storage_errors)
}

