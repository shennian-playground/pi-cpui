//! Translated from pi-web components/enabled-models-helpers.ts, function by
//! function: `filterEnabledModels`, `enabledModelsBulkActions`,
//! `enabledModelsProviderToggle`, `isLastEnabledModel`, `findProviderView`,
//! `providerBadgeLabel`.
//!
//! The `EnabledModels*View` shapes live in pi-web `lib/enabled-models.ts`,
//! which pi-cpui's `lib/enabled_models.rs` has not grown yet; they are
//! declared here for these functions and belong in that lib file after
//! integration.

pub const MODULE: &str = "components/enabled-models-helpers.ts";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnabledModelsModelView {
    /// The reference the server takes in a mutation (`provider/model`).
    pub r#ref: String,
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// The thinking level a `:level` pattern pins, shown as a chip.
    pub thinking_pin: Option<String>,
    /// The model's own context window, for the override control.
    pub context_window: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnabledModelsProviderView {
    pub id: String,
    pub name: String,
    /// `builtin` owns its model list (models can only be hidden);
    /// `custom` comes from models.json and is switched as a whole.
    pub kind: String,
    pub models: Vec<EnabledModelsModelView>,
    pub enabled_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnabledModelsView {
    pub editable: bool,
    pub all_enabled: bool,
    /// The stored patterns; `None` means every model is enabled.
    pub patterns: Option<Vec<String>>,
    pub enabled_total: usize,
    pub available_total: usize,
    pub providers: Vec<EnabledModelsProviderView>,
    /// `global` or `project`: which settings file the value comes from.
    pub scope: String,
    pub settings_path: String,
    pub stale_patterns: Vec<String>,
    /// The model runtime's own error, when it had one.
    pub model_error: Option<String>,
}

/// Rows shown for the current filter, matched on model name and id.
pub fn filter_enabled_models(
    models: &[EnabledModelsModelView],
    query: &str,
) -> Vec<EnabledModelsModelView> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return models.to_vec();
    }
    models
        .iter()
        .filter(|model| {
            model.id.to_lowercase().contains(&needle) || model.name.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnabledModelsBulkActions {
    /// References the "enable" action would send.
    pub enable_refs: Vec<String>,
    /// References the "disable" action would send.
    pub disable_refs: Vec<String>,
    pub can_enable: bool,
    pub can_disable: bool,
}

/// Bulk actions for the rows currently shown.
///
/// Mirrors the server guard: pi reads an empty scope as "no scope" and shows
/// every model again, so the UI never offers a bulk disable that would switch
/// off the last enabled model anywhere.
pub fn enabled_models_bulk_actions(
    view: Option<&EnabledModelsView>,
    shown: &[EnabledModelsModelView],
) -> EnabledModelsBulkActions {
    let enable_refs: Vec<String> = shown
        .iter()
        .filter(|model| !model.enabled)
        .map(|model| model.r#ref.clone())
        .collect();
    let disable_refs: Vec<String> = shown
        .iter()
        .filter(|model| model.enabled)
        .map(|model| model.r#ref.clone())
        .collect();
    let editable = view.is_some_and(|view| view.editable);
    let enabled_total = view.map(|view| view.enabled_total).unwrap_or(0);
    EnabledModelsBulkActions {
        can_enable: editable && !enable_refs.is_empty(),
        // `(view?.enabledTotal ?? 0) - disableRefs.length >= 1` in usize:
        // saturating_sub keeps a view that already went to zero at zero.
        can_disable: editable
            && !disable_refs.is_empty()
            && enabled_total.saturating_sub(disable_refs.len()) >= 1,
        enable_refs,
        disable_refs,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsProviderToggle {
    /// True when every model this provider offers is enabled.
    pub checked: bool,
    /// True when the switch cannot move in the direction it would go.
    pub blocked: bool,
    /// Why it cannot move, as a refusal reason, or None while it can.
    pub reason: Option<EnabledModelsToggleBlock>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnabledModelsToggleBlock {
    LastModel,
    ProjectScope,
}

impl EnabledModelsToggleBlock {
    /// The refusal reason the server answers with.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LastModel => "last-model",
            Self::ProjectScope => "project-scope",
        }
    }
}

/// The single switch a models.json provider gets instead of per-model rows.
///
/// Its two positions are "all of this provider's models" and "none of them",
/// so it reads `checked` from the full count rather than from "any enabled":
/// a partial selection left by the TUI or a hand-edited settings file shows as
/// off, next to the `1/2 enabled` count, and one click completes it. Reading it
/// the other way would make the partial state unreachable in both directions
/// whenever the last-enabled-model guard blocks the way down.
pub fn enabled_models_provider_toggle(
    view: Option<&EnabledModelsView>,
    provider: &EnabledModelsProviderView,
) -> EnabledModelsProviderToggle {
    let bulk = enabled_models_bulk_actions(view, &provider.models);
    let checked = !provider.models.is_empty() && provider.enabled_count == provider.models.len();
    let blocked = if checked {
        !bulk.can_disable
    } else {
        !bulk.can_enable
    };
    let reason = if !blocked {
        None
    } else if view.is_some_and(|view| view.editable) {
        Some(EnabledModelsToggleBlock::LastModel)
    } else {
        Some(EnabledModelsToggleBlock::ProjectScope)
    };
    EnabledModelsProviderToggle {
        checked,
        blocked,
        reason,
    }
}

/// True when switching this single model off would empty the scope.
pub fn is_last_enabled_model(
    view: Option<&EnabledModelsView>,
    model: &EnabledModelsModelView,
) -> bool {
    model.enabled && view.map(|view| view.enabled_total).unwrap_or(0) <= 1
}

pub fn find_provider_view<'a>(
    view: Option<&'a EnabledModelsView>,
    provider_id: &str,
) -> Option<&'a EnabledModelsProviderView> {
    view?
        .providers
        .iter()
        .find(|provider| provider.id == provider_id)
}

/// `12/40` style badge for a provider row, or None while nothing is scoped.
pub fn provider_badge_label(view: Option<&EnabledModelsView>, provider_id: &str) -> Option<String> {
    let view = view?;
    if view.all_enabled {
        return None;
    }
    let provider = find_provider_view(Some(view), provider_id)?;
    Some(format!(
        "{}/{}",
        provider.enabled_count,
        provider.models.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str, name: &str, enabled: bool) -> EnabledModelsModelView {
        EnabledModelsModelView {
            r#ref: format!("p/{id}"),
            id: id.to_string(),
            name: name.to_string(),
            enabled,
            ..Default::default()
        }
    }

    fn view(
        editable: bool,
        enabled_total: usize,
        models: Vec<EnabledModelsModelView>,
    ) -> EnabledModelsView {
        EnabledModelsView {
            editable,
            enabled_total,
            available_total: models.len(),
            providers: vec![EnabledModelsProviderView {
                id: "p".into(),
                name: "Provider".into(),
                kind: "builtin".into(),
                enabled_count: models.iter().filter(|m| m.enabled).count(),
                models,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn module_matches_source() {
        assert!(MODULE.contains('/'));
    }

    #[test]
    fn filter_matches_id_and_name() {
        let models = vec![
            model("gpt-5", "GPT Five", true),
            model("claude", "Claude", false),
        ];
        assert_eq!(filter_enabled_models(&models, "GPT Five").len(), 1);
        assert_eq!(filter_enabled_models(&models, "claude")[0].id, "claude");
        // A blank needle keeps every row, as a copy.
        let all = filter_enabled_models(&models, "   ");
        assert_eq!(all.len(), 2);
        assert_eq!(filter_enabled_models(&models, "nothing").len(), 0);
    }

    #[test]
    fn bulk_actions_guard_the_last_model() {
        let v = view(true, 1, vec![model("a", "A", true), model("b", "B", false)]);
        let shown = v.providers[0].models.clone();
        let bulk = enabled_models_bulk_actions(Some(&v), &shown);
        assert_eq!(bulk.enable_refs, vec!["p/b"]);
        assert_eq!(bulk.disable_refs, vec!["p/a"]);
        assert!(bulk.can_enable);
        // 1 - 1 = 0, below the guard's 1.
        assert!(!bulk.can_disable);
    }

    #[test]
    fn bulk_actions_need_an_editable_view() {
        let v = view(false, 5, vec![model("a", "A", false)]);
        let bulk = enabled_models_bulk_actions(Some(&v), &v.providers[0].models);
        assert!(!bulk.can_enable);
        assert!(!bulk.can_disable);
        // No view at all: every count reads 0.
        let none = enabled_models_bulk_actions(None, &v.providers[0].models);
        assert!(!none.can_enable);
    }

    #[test]
    fn provider_toggle_reads_the_full_count() {
        // Partial selection: unchecked, next click enables the rest.
        let partial = view(true, 1, vec![model("a", "A", true), model("b", "B", false)]);
        let toggle = enabled_models_provider_toggle(Some(&partial), &partial.providers[0]);
        assert!(!toggle.checked);
        assert!(!toggle.blocked);
        assert_eq!(toggle.reason, None);

        // All enabled with more than one elsewhere: can go down.
        let full = view(true, 3, vec![model("a", "A", true)]);
        let toggle = enabled_models_provider_toggle(Some(&full), &full.providers[0]);
        assert!(toggle.checked);
        assert!(!toggle.blocked);
    }

    #[test]
    fn provider_toggle_reasons() {
        // The only enabled model: the way down is blocked, editable ⇒ last-model.
        let last = view(true, 1, vec![model("a", "A", true)]);
        let toggle = enabled_models_provider_toggle(Some(&last), &last.providers[0]);
        assert!(toggle.blocked);
        assert_eq!(toggle.reason, Some(EnabledModelsToggleBlock::LastModel));

        // Read-only settings: nothing may move, and the reason is the scope.
        let fixed = view(false, 0, vec![model("a", "A", false)]);
        let toggle = enabled_models_provider_toggle(Some(&fixed), &fixed.providers[0]);
        assert!(!toggle.checked);
        assert!(toggle.blocked);
        assert_eq!(toggle.reason, Some(EnabledModelsToggleBlock::ProjectScope));
    }

    #[test]
    fn last_enabled_model_rules() {
        let v = view(true, 1, vec![model("a", "A", true)]);
        assert!(is_last_enabled_model(Some(&v), &v.providers[0].models[0]));
        let v = view(true, 2, vec![model("a", "A", true)]);
        assert!(!is_last_enabled_model(Some(&v), &v.providers[0].models[0]));
        let off = model("b", "B", false);
        assert!(!is_last_enabled_model(Some(&v), &off));
        assert!(!is_last_enabled_model(None, &off));
    }

    #[test]
    fn badge_label_hides_when_everything_is_enabled() {
        let mut v = view(true, 1, vec![model("a", "A", true), model("b", "B", false)]);
        assert_eq!(provider_badge_label(Some(&v), "p").as_deref(), Some("1/2"));
        assert_eq!(provider_badge_label(Some(&v), "missing"), None);
        assert_eq!(provider_badge_label(None, "p"), None);
        v.all_enabled = true;
        assert_eq!(provider_badge_label(Some(&v), "p"), None);
    }
}
