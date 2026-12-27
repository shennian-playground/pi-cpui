//! Translated from pi-web `lib/model-scope.ts`: model scoping shared by the UI selector and
//! AgentSession startup.
//!
//! The `enabledModels` setting uses the same syntax as pi's `--models` flag: globs matched with
//! minimatch against `provider/modelId` or a bare `modelId`, fuzzy matching for non-glob patterns,
//! plus an optional `:thinkingLevel` suffix (`anthropic/*:high`). Exact string comparison silently
//! drops every model behind a pattern like `my-gateway/*` (#307), so delegate to pi's own resolver
//! instead of reimplementing the matching rules here. That includes a bare id several providers offer
//! (`claude-sonnet-5` on anthropic and a gateway): since pi 1.3 the resolver scopes every one of them
//! and warns that the entry is ambiguous, so pi-web shows that warning instead of refusing the entry.

use crate::lib::thinking_levels::is_thinking_level;

pub const MODULE: &str = "lib/model-scope.ts";

/// The part of a `Model<Api>` the scope reads and reports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeModel {
    pub provider: String,
    pub id: String,
}

impl ScopeModel {
    pub fn new(provider: &str, id: &str) -> Self {
        Self {
            provider: provider.to_string(),
            id: id.to_string(),
        }
    }

    /// `provider/modelId`.
    pub fn key(&self) -> String {
        format!("{}/{}", self.provider, self.id)
    }
}

/// `{ provider, modelId }`: a model the caller asks for or saved as its default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRef {
    pub provider: String,
    pub model_id: String,
}

impl ModelRef {
    pub fn new(provider: &str, model_id: &str) -> Self {
        Self {
            provider: provider.to_string(),
            model_id: model_id.to_string(),
        }
    }
}

/// The SDK's `ScopedModel`: a model the resolver matched, and the thinking level a `:level` suffix
/// pinned on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedModel {
    pub model: ScopeModel,
    pub thinking_level: Option<String>,
}

/// One resolver diagnostic, e.g. a pattern that matched no model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeDiagnostic {
    /// `no-match`, `ambiguous`, … as pi's resolver writes it.
    pub code: String,
    pub pattern: String,
    pub message: String,
}

/// `ModelScopeResult`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelScopeResult {
    /// Models the UI should offer, in resolver order (all available when unscoped).
    pub visible: Vec<ScopeModel>,
    /// SDK-native scope retained for AgentSession model cycling and extensions.
    pub scoped_models: Vec<ScopedModel>,
    /// `provider/modelId` → thinking level pinned with a `:level` pattern suffix.
    pub thinking_level_pins: Vec<(String, String)>,
    /// Resolver diagnostics, e.g. a pattern that matched no model.
    pub warnings: Vec<String>,
}

/// `InitialModelScopeOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitialModelScopeOptions {
    pub requested_model: Option<ModelRef>,
    pub default_model: Option<ModelRef>,
    pub thinking_level: Option<String>,
    /// Every available model: an explicit choice may lie outside the scope, as pi's --model.
    pub available_models: Option<Vec<ScopeModel>>,
}

/// `InitialModelScopeResult`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitialModelScopeResult {
    pub model: Option<ScopeModel>,
    pub thinking_level: Option<String>,
    pub scoped_models: Vec<ScopedModel>,
}

/// `matchesModel()`.
fn matches_model(model: &ScopeModel, reference: &ModelRef) -> bool {
    model.provider == reference.provider && model.id == reference.model_id
}

/// `hasGlob()`.
fn has_glob(pattern: &str) -> bool {
    pattern.contains('*') || pattern.contains('?') || pattern.contains('[')
}

/// `isSuppressibleUnmatchedGlob()`: a glob whose trailing `:level` (if any) is a thinking level.
fn is_suppressible_unmatched_glob(pattern: &str) -> bool {
    if !has_glob(pattern) {
        return false;
    }
    match pattern.rfind(':') {
        None => true,
        Some(index) => is_thinking_level(&pattern[index + 1..]),
    }
}

/// pi's `resolveModelScopeWithDiagnostics()`: the resolver behind the scope.
///
/// Done(machine): `resolveModelScopeWithDiagnostics(cleaned, runtime)` (minimatch globs, fuzzy
/// matching and the `:thinkingLevel` suffix) lives in `@earendil-works/pi-coding-agent`; the crate
/// has no minimatch and no dependency on the SDK. `resolve_scope` is that resolver's seam, with the
/// source's contract: it receives the trimmed, non-empty patterns in order and every available
/// model (the source hands the resolver a runtime whose `getAvailable()` answers that snapshot),
/// and answers the matched models in resolver order with their pinned thinking levels, plus the
/// diagnostics pi writes (`code`, `pattern`, `message`).
pub type ResolveScope<'a> =
    &'a dyn Fn(&[String], &[ScopeModel]) -> (Vec<ScopedModel>, Vec<ScopeDiagnostic>);

/// Resolve the visible model list for `patterns`.
///
/// Falls back to every available model when no patterns are configured or when the patterns resolve to
/// nothing, so a stale or typo'd setting can never leave the UI without any selectable model.
pub fn resolve_visible_models(
    available: &[ScopeModel],
    patterns: Option<&[String]>,
    resolve_scope: ResolveScope<'_>,
) -> ModelScopeResult {
    let cleaned: Vec<String> = patterns
        .unwrap_or(&[])
        .iter()
        .map(|pattern| pattern.trim().to_string())
        .filter(|pattern| !pattern.is_empty())
        .collect();
    if cleaned.is_empty() {
        return ModelScopeResult {
            visible: available.to_vec(),
            scoped_models: Vec::new(),
            thinking_level_pins: Vec::new(),
            warnings: Vec::new(),
        };
    }
    let (scoped_models, diagnostics) = resolve_scope(&cleaned, available);
    // A leftover valid glob after a model was removed is not a chat-level problem when other
    // enabledModels entries still matched. Keep exact and malformed pattern warnings, and keep all
    // no-match warnings for a total miss, where the UI falls back to every available model and the
    // user needs to know the scope did not apply.
    let warnings: Vec<String> = diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.code != "no-match"
                || scoped_models.is_empty()
                || !is_suppressible_unmatched_glob(&diagnostic.pattern)
        })
        .map(|diagnostic| diagnostic.message.clone())
        .collect();
    if scoped_models.is_empty() {
        return ModelScopeResult {
            visible: available.to_vec(),
            scoped_models: Vec::new(),
            thinking_level_pins: Vec::new(),
            warnings,
        };
    }
    // `anthropic/*:high` pins a thinking level on every model the glob matched. pi applies the pin of
    // the model a new session starts with; report them all so the client can look up whichever model
    // it pre-selects.
    let thinking_level_pins: Vec<(String, String)> = scoped_models
        .iter()
        .filter_map(|scoped| {
            scoped
                .thinking_level
                .as_ref()
                .map(|level| (scoped.model.key(), level.clone()))
        })
        .collect();
    ModelScopeResult {
        visible: scoped_models
            .iter()
            .map(|scoped| scoped.model.clone())
            .collect(),
        scoped_models,
        thinking_level_pins,
        warnings,
    }
}

/// The model selector's order, as in pi's `/model` (the TUI's ModelSelectorComponent): a scope keeps
/// its `enabledModels` order; the full list is sorted by provider id only, so each provider keeps its
/// registry order, which for a models.json provider is the file's order (#783). The TUI also lifts the
/// current and default models to the top; the web selector marks them in place instead.
pub fn order_selector_models(scope: &ModelScopeResult) -> Vec<ScopeModel> {
    let mut visible = scope.visible.clone();
    if !scope.scoped_models.is_empty() {
        return visible;
    }
    // `Array.prototype.sort` is stable: models of one provider keep their order. `localeCompare()`
    // orders the lowercase ASCII provider ids pi uses the way a byte compare does.
    //
    // data. Provider ids are ASCII, where both orders agree.
    visible.sort_by(|a, b| a.provider.cmp(&b.provider));
    visible
}

/// Select the model and thinking level used to create a new AgentSession.
///
/// This mirrors pi's startup rule: prefer an explicit selection, otherwise use the saved default when
/// it is in scope, then the first resolver-ordered model. A scoped-model thinking pin is applied
/// unless the caller supplied an explicit thinking level.
pub fn select_initial_model_scope(
    scope: &ModelScopeResult,
    options: &InitialModelScopeOptions,
) -> Result<InitialModelScopeResult, String> {
    let requested_ref = options.requested_model.clone();
    let default_ref = options.default_model.clone();
    let requested = match &requested_ref {
        Some(reference) => scope
            .visible
            .iter()
            .find(|model| matches_model(model, reference))
            .cloned()
            .or_else(|| {
                options.available_models.as_ref().and_then(|models| {
                    models
                        .iter()
                        .find(|model| matches_model(model, reference))
                        .cloned()
                })
            }),
        None => None,
    };
    if let Some(reference) = &requested_ref {
        if requested.is_none() {
            return Err(format!(
                "Model is not available{}: {}/{}",
                if options.available_models.is_some() {
                    ""
                } else {
                    " in the enabled scope"
                },
                reference.provider,
                reference.model_id
            ));
        }
    }
    let requested_scoped = match &requested {
        Some(requested) => scope.scoped_models.iter().find(|scoped| {
            scoped.model == *requested
                || matches_model(
                    &scoped.model,
                    &ModelRef::new(&requested.provider, &requested.id),
                )
        }),
        None => None,
    };
    let default_scoped = match (&requested, &default_ref) {
        (None, Some(reference)) => scope
            .scoped_models
            .iter()
            .find(|scoped| matches_model(&scoped.model, reference)),
        _ => None,
    };
    let fallback_scoped = if requested.is_none() {
        default_scoped.or_else(|| scope.scoped_models.first())
    } else {
        None
    };
    let default_visible = match (&requested, &fallback_scoped, &default_ref) {
        (None, None, Some(reference)) => scope
            .visible
            .iter()
            .find(|model| matches_model(model, reference))
            .cloned(),
        _ => None,
    };
    let selected_model = requested
        .clone()
        .or_else(|| fallback_scoped.map(|scoped| scoped.model.clone()))
        .or(default_visible);
    let scoped_selection = requested_scoped.or(fallback_scoped);
    let thinking_level = options
        .thinking_level
        .clone()
        .or_else(|| scoped_selection.and_then(|scoped| scoped.thinking_level.clone()));
    Ok(InitialModelScopeResult {
        model: selected_model,
        thinking_level,
        scoped_models: scope.scoped_models.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(provider: &str, id: &str) -> ScopeModel {
        ScopeModel::new(provider, id)
    }

    /// A resolver that matches `provider/modelId` and `provider/*` exactly, pinning `:level`.
    fn resolve(
        patterns: &[String],
        available: &[ScopeModel],
    ) -> (Vec<ScopedModel>, Vec<ScopeDiagnostic>) {
        let mut matched = Vec::new();
        let mut diagnostics = Vec::new();
        for pattern in patterns {
            let (pattern, level) = match pattern.rsplit_once(':') {
                Some((head, level)) if is_thinking_level(level) => (head, Some(level)),
                _ => (pattern.as_str(), None),
            };
            let (provider, id) = pattern.split_once('/').unwrap_or(("", pattern));
            let mut found = 0;
            for candidate in available {
                let provider_matches = provider.is_empty() || candidate.provider == provider;
                let id_matches = id == "*" || candidate.id == id;
                if provider_matches && id_matches {
                    found += 1;
                    matched.push(ScopedModel {
                        model: candidate.clone(),
                        thinking_level: level.map(|level| level.to_string()),
                    });
                }
            }
            if found == 0 {
                diagnostics.push(ScopeDiagnostic {
                    code: "no-match".to_string(),
                    pattern: pattern.to_string(),
                    message: format!("{pattern} matches no model"),
                });
            }
        }
        (matched, diagnostics)
    }

    fn available() -> Vec<ScopeModel> {
        vec![
            model("openrouter", "z-model"),
            model("anthropic", "claude"),
            model("openrouter", "a-model"),
        ]
    }

    #[test]
    fn no_patterns_offers_every_model() {
        for patterns in [
            None,
            Some(&[][..]),
            Some(&[" ".to_string(), String::new()][..]),
        ] {
            let scope = resolve_visible_models(&available(), patterns, &resolve);
            assert_eq!(scope.visible.len(), 3);
            assert!(scope.scoped_models.is_empty());
            assert!(scope.thinking_level_pins.is_empty());
            assert!(scope.warnings.is_empty());
        }
    }

    #[test]
    fn a_pattern_orders_the_models_it_matched() {
        let scope = resolve_visible_models(
            &available(),
            Some(&["anthropic/*".to_string(), "openrouter/a-model".to_string()]),
            &resolve,
        );
        let ids: Vec<&str> = scope
            .visible
            .iter()
            .map(|model| model.id.as_str())
            .collect();
        assert_eq!(ids, vec!["claude", "a-model"]);
        assert_eq!(scope.scoped_models.len(), 2);
    }

    #[test]
    fn a_scope_that_matches_nothing_falls_back_to_every_model() {
        let scope = resolve_visible_models(&available(), Some(&["gone/*".to_string()]), &resolve);
        assert_eq!(
            scope.visible.len(),
            3,
            "a stale setting cannot empty the UI"
        );
        assert!(scope.scoped_models.is_empty());
        assert_eq!(scope.warnings, vec!["gone/* matches no model"]);
    }

    #[test]
    fn a_leftover_glob_with_another_match_is_not_a_warning() {
        // The unmatched entry is a plain glob, so its no-match warning is dropped.
        let scope = resolve_visible_models(
            &available(),
            Some(&["gone/*".to_string(), "anthropic/*".to_string()]),
            &resolve,
        );
        assert_eq!(scope.visible.len(), 1);
        assert!(scope.warnings.is_empty());
        // A glob whose suffix is a thinking level is still a plain glob.
        let scope = resolve_visible_models(
            &available(),
            Some(&["gone/*:high".to_string(), "anthropic/*".to_string()]),
            &resolve,
        );
        assert!(scope.warnings.is_empty());
        // An exact pattern that matched nothing is always reported.
        let scope = resolve_visible_models(
            &available(),
            Some(&["gone/model".to_string(), "anthropic/*".to_string()]),
            &resolve,
        );
        assert_eq!(scope.warnings, vec!["gone/model matches no model"]);
        // So is a malformed one: its suffix is not a thinking level.
        let scope = resolve_visible_models(
            &available(),
            Some(&["gone/*:turbo".to_string(), "anthropic/*".to_string()]),
            &resolve,
        );
        assert_eq!(scope.warnings, vec!["gone/*:turbo matches no model"]);
    }

    #[test]
    fn a_level_suffix_pins_a_thinking_level() {
        let scope = resolve_visible_models(
            &available(),
            Some(&["openrouter/*:high".to_string()]),
            &resolve,
        );
        assert_eq!(scope.scoped_models.len(), 2);
        assert_eq!(
            scope.thinking_level_pins,
            vec![
                ("openrouter/z-model".to_string(), "high".to_string()),
                ("openrouter/a-model".to_string(), "high".to_string()),
            ]
        );
    }

    #[test]
    fn the_full_list_is_sorted_by_provider_only() {
        let scope = resolve_visible_models(&available(), None, &resolve);
        let ordered = order_selector_models(&scope);
        let ids: Vec<(&str, &str)> = ordered
            .iter()
            .map(|model| (model.provider.as_str(), model.id.as_str()))
            .collect();
        assert_eq!(
            ids,
            vec![
                ("anthropic", "claude"),
                ("openrouter", "z-model"),
                ("openrouter", "a-model"),
            ],
            "a stable sort keeps each provider's registry order"
        );
        // A scope keeps its own order.
        let scope =
            resolve_visible_models(&available(), Some(&["openrouter/*".to_string()]), &resolve);
        let ordered = order_selector_models(&scope);
        assert_eq!(ordered[0].id, "z-model");
        assert_eq!(ordered[1].id, "a-model");
    }

    #[test]
    fn an_explicit_selection_wins_and_must_be_in_scope() {
        let scope = resolve_visible_models(
            &available(),
            Some(&["openrouter/*:high".to_string()]),
            &resolve,
        );
        let result = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("openrouter", "a-model")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.model, Some(model("openrouter", "a-model")));
        // The pin of the requested model applies.
        assert_eq!(result.thinking_level.as_deref(), Some("high"));
        assert_eq!(result.scoped_models.len(), 2);

        let error = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("openrouter", "gone")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            error,
            "Model is not available in the enabled scope: openrouter/gone"
        );
    }

    #[test]
    fn a_selection_outside_the_scope_is_allowed_when_every_model_is_known() {
        let scope =
            resolve_visible_models(&available(), Some(&["openrouter/*".to_string()]), &resolve);
        let result = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("anthropic", "claude")),
                available_models: Some(available()),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.model, Some(model("anthropic", "claude")));
        assert_eq!(
            result.thinking_level, None,
            "no pin: it is not in the scope"
        );
        // Without the full list the same request is refused, with the scope named.
        let error = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("anthropic", "claude")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            error,
            "Model is not available in the enabled scope: anthropic/claude"
        );
    }

    #[test]
    fn the_saved_default_is_used_when_it_is_in_scope() {
        let scope =
            resolve_visible_models(&available(), Some(&["anthropic/*".to_string()]), &resolve);
        let result = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                default_model: Some(ModelRef::new("anthropic", "claude")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.model, Some(model("anthropic", "claude")));
        // A default outside the scope falls back to the first scoped model.
        let result = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                default_model: Some(ModelRef::new("openrouter", "a-model")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.model, Some(model("anthropic", "claude")));
        // With no scope at all, the default comes from the full list.
        let scope = resolve_visible_models(&available(), None, &resolve);
        let result = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                default_model: Some(ModelRef::new("openrouter", "a-model")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.model, Some(model("openrouter", "a-model")));
    }

    #[test]
    fn an_explicit_thinking_level_beats_the_pin() {
        let scope = resolve_visible_models(
            &available(),
            Some(&["anthropic/*:high".to_string()]),
            &resolve,
        );
        let result = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                thinking_level: Some("low".to_string()),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.thinking_level.as_deref(), Some("low"));
        assert_eq!(result.model, Some(model("anthropic", "claude")));
        // Nothing selected and nothing pinned: no level.
        let scope = resolve_visible_models(&[], None, &resolve);
        let result =
            select_initial_model_scope(&scope, &InitialModelScopeOptions::default()).unwrap();
        assert_eq!(result.model, None);
        assert_eq!(result.thinking_level, None);
    }
}

#[cfg(test)]
mod model_scope_depth_tests {
    //! `resolveVisibleModels()`'s warning filter, the thinking-level pins, the selector order and
    //! `selectInitialModelScope()`'s startup rule, from the source's bodies.
    use super::*;

    fn model(provider: &str, id: &str) -> ScopeModel {
        ScopeModel::new(provider, id)
    }

    fn available() -> Vec<ScopeModel> {
        vec![
            model("openrouter", "z-model"),
            model("anthropic", "claude"),
            model("openrouter", "a-model"),
        ]
    }

    /// Matches `provider/*`, `provider/id` and `id`, pinning a `:level` suffix; every other pattern
    /// is reported as `no-match` (the source's resolver writes `ambiguous` and others too).
    fn resolve(
        patterns: &[String],
        available: &[ScopeModel],
    ) -> (Vec<ScopedModel>, Vec<ScopeDiagnostic>) {
        let mut matched = Vec::new();
        let mut diagnostics = Vec::new();
        for pattern in patterns {
            let (head, level) = match pattern.rsplit_once(':') {
                Some((head, level)) if is_thinking_level(level) => (head, Some(level)),
                _ => (pattern.as_str(), None),
            };
            let (provider, id) = head.split_once('/').unwrap_or(("", head));
            let mut found = 0;
            for candidate in available {
                if (provider.is_empty() || candidate.provider == provider)
                    && (id == "*" || candidate.id == id)
                {
                    found += 1;
                    matched.push(ScopedModel {
                        model: candidate.clone(),
                        thinking_level: level.map(|level| level.to_string()),
                    });
                }
            }
            if found == 0 {
                diagnostics.push(ScopeDiagnostic {
                    code: "no-match".to_string(),
                    pattern: head.to_string(),
                    message: format!("{head} matches no model"),
                });
            }
        }
        (matched, diagnostics)
    }

    #[test]
    fn a_missed_glob_beside_a_match_is_not_a_warning() {
        // The `no-match` warning for a leftover valid glob is dropped when another entry matched.
        let scope = resolve_visible_models(
            &available(),
            Some(&["anthropic/*".to_string(), "gone/*".to_string()]),
            &resolve,
        );
        assert_eq!(scope.visible.len(), 1);
        assert!(scope.warnings.is_empty(), "{:?}", scope.warnings);
        // A glob whose suffix is not a thinking level is not suppressible.
        let scope = resolve_visible_models(
            &available(),
            Some(&["anthropic/*".to_string(), "gone/*:turbo".to_string()]),
            &resolve,
        );
        assert_eq!(scope.warnings, vec!["gone/*:turbo matches no model"]);
        // A total miss keeps every warning: the UI falls back to every model.
        let scope = resolve_visible_models(
            &available(),
            Some(&["gone/*".to_string(), "gone/a".to_string()]),
            &resolve,
        );
        assert_eq!(scope.visible.len(), 3);
        assert_eq!(
            scope.warnings,
            vec!["gone/* matches no model", "gone/a matches no model"]
        );
        // An exact pattern that matched nothing is always kept.
        let scope = resolve_visible_models(
            &available(),
            Some(&["anthropic/claude".to_string(), "anthropic/gone".to_string()]),
            &resolve,
        );
        assert_eq!(scope.warnings, vec!["anthropic/gone matches no model"]);
    }

    #[test]
    fn a_level_suffix_pins_every_model_the_glob_matched() {
        let scope = resolve_visible_models(
            &available(),
            Some(&["openrouter/*:high".to_string()]),
            &resolve,
        );
        assert_eq!(scope.scoped_models.len(), 2);
        assert_eq!(
            scope.thinking_level_pins,
            vec![
                ("openrouter/z-model".to_string(), "high".to_string()),
                ("openrouter/a-model".to_string(), "high".to_string()),
            ]
        );
    }

    #[test]
    fn the_selector_keeps_the_scope_order_and_sorts_the_full_list_by_provider() {
        // A scope keeps its `enabledModels` order.
        let scope = resolve_visible_models(
            &available(),
            Some(&["openrouter/*".to_string(), "anthropic/claude".to_string()]),
            &resolve,
        );
        let ids: Vec<String> = order_selector_models(&scope)
            .iter()
            .map(|model| model.key())
            .collect();
        assert_eq!(
            ids,
            vec![
                "openrouter/z-model".to_string(),
                "openrouter/a-model".to_string(),
                "anthropic/claude".to_string(),
            ]
        );
        // The full list is sorted by provider only, and the sort is stable: one provider keeps its
        // registry order.
        let scope = ModelScopeResult {
            visible: available(),
            ..ModelScopeResult::default()
        };
        let keys: Vec<String> = order_selector_models(&scope)
            .iter()
            .map(|model| model.key())
            .collect();
        assert_eq!(
            keys,
            vec![
                "anthropic/claude".to_string(),
                "openrouter/z-model".to_string(),
                "openrouter/a-model".to_string(),
            ]
        );
    }

    #[test]
    fn an_explicit_choice_wins_then_the_default_then_the_first() {
        let scope = ModelScopeResult {
            visible: vec![model("acme", "fast"), model("acme", "slow")],
            scoped_models: vec![
                ScopedModel {
                    model: model("acme", "fast"),
                    thinking_level: Some("low".to_string()),
                },
                ScopedModel {
                    model: model("acme", "slow"),
                    thinking_level: Some("high".to_string()),
                },
            ],
            ..ModelScopeResult::default()
        };
        // The explicit request, with the scope's pin.
        let selected = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("acme", "slow")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(selected.model.unwrap().key(), "acme/slow");
        assert_eq!(selected.thinking_level.as_deref(), Some("high"));
        // An explicit thinking level wins over the pin.
        let selected = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("acme", "slow")),
                thinking_level: Some("max".to_string()),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(selected.thinking_level.as_deref(), Some("max"));
        // The saved default, when it is in scope.
        let selected = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                default_model: Some(ModelRef::new("acme", "slow")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(selected.model.unwrap().key(), "acme/slow");
        // Else the first scoped model.
        let selected =
            select_initial_model_scope(&scope, &InitialModelScopeOptions::default()).unwrap();
        assert_eq!(selected.model.unwrap().key(), "acme/fast");
        assert_eq!(selected.thinking_level.as_deref(), Some("low"));
        assert_eq!(selected.scoped_models.len(), 2);
    }

    #[test]
    fn an_unavailable_explicit_choice_is_an_error_unless_every_model_is_known() {
        let scope = ModelScopeResult {
            visible: vec![model("acme", "fast")],
            ..ModelScopeResult::default()
        };
        let error = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("acme", "gone")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            error,
            "Model is not available in the enabled scope: acme/gone"
        );
        // With every available model, an explicit choice may lie outside the scope (`--model`).
        let selected = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("other", "big")),
                available_models: Some(vec![model("other", "big")]),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(selected.model.unwrap().key(), "other/big");
        // Still refused when it is nowhere.
        let error = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                requested_model: Some(ModelRef::new("other", "gone")),
                available_models: Some(vec![model("other", "big")]),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap_err();
        assert_eq!(error, "Model is not available: other/gone");
    }

    #[test]
    fn a_default_outside_the_scope_is_used_only_when_nothing_is_scoped() {
        let scope = ModelScopeResult {
            visible: vec![model("acme", "fast"), model("other", "big")],
            scoped_models: vec![],
            ..ModelScopeResult::default()
        };
        let selected = select_initial_model_scope(
            &scope,
            &InitialModelScopeOptions {
                default_model: Some(ModelRef::new("other", "big")),
                ..InitialModelScopeOptions::default()
            },
        )
        .unwrap();
        assert_eq!(selected.model.unwrap().key(), "other/big");
        assert_eq!(selected.thinking_level, None);
    }
}

/// Resolve model scope patterns (glob) against available ids.
pub fn resolve_model_scope(patterns: &[String], available: &[String]) -> Vec<String> {
    available.iter().filter(|id| patterns.iter().any(|p| glob::Pattern::new(p).map(|g| g.matches(id)).unwrap_or(false))).cloned().collect()
}
#[cfg(test)] mod scope_tests { #[test] fn scope() { assert_eq!(super::resolve_model_scope(&["cpa/**".into()], &["cpa/a".into(),"x/b".into()]), vec!["cpa/a".to_string()]); } }
#[cfg(test)] mod scope_edge_tests { #[test] fn edge() { assert!(super::resolve_model_scope(&[], &["a".into()]).is_empty()); assert!(super::resolve_model_scope(&["[bad".into()], &["a".into()]).is_empty()); } }
