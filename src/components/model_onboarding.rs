//! Translated from pi-web components/ModelOnboarding.tsx.
//!
//! The "Get started" page's model step (GetStarted) while no model is
//! available: each provider opens its own sign-in or API-key pane in
//! Settings › Models, where every sign-in already runs.
//!
//! TODO(untranslated): ModelOnboarding the React list (`ProviderIcon`, the
//! buttons) and the `useEffect` that fetches `/api/auth/providers`. The fetch
//! decisions, the row shapes and `useNoModelsAvailable`'s state machine are
//! translated.

use crate::lib::lib_i18n_messages_en::message;
use crate::lib::model_onboarding::{onboarding_providers, shows_model_onboarding, AuthProvidersResponse as LibAuthProvidersResponse, ModelOnboardingState, OnboardingProvider};

/// The list the rows come from.
pub const AUTH_PROVIDERS_ENDPOINT: &str = "/api/auth/providers";
/// The count the no-project page asks for.
pub const ENABLED_MODELS_ENDPOINT: &str = "/api/models/enabled";
pub const ONBOARDING_CLASS: &str = "model-onboarding";
pub const ONBOARDING_GRID_CLASS: &str = "model-onboarding-grid";
pub const ONBOARDING_PROVIDER_CLASS: &str = "model-onboarding-provider";
pub const ONBOARDING_HEAD_CLASS: &str = "model-onboarding-head";
pub const ONBOARDING_ICON_CLASS: &str = "model-onboarding-icon";
pub const ONBOARDING_NAME_CLASS: &str = "model-onboarding-name";
pub const ONBOARDING_ACTIONS_CLASS: &str = "model-onboarding-actions";
pub const ONBOARDING_ACTION_CLASS: &str = "model-onboarding-action";
pub const ONBOARDING_MORE_CELL_CLASS: &str = "model-onboarding-more-cell";
pub const ONBOARDING_MORE_CLASS: &str = "model-onboarding-more";
/// `ProviderIcon id={provider.id} size={22}`.
pub const ONBOARDING_ICON_SIZE: f32 = 22.0;
/// The "all providers" plus icon: `16x16` on a 24 grid, `strokeWidth 2`.
pub const MORE_ICON_SIZE: f32 = 16.0;
pub const MORE_ICON_VIEWBOX: f32 = 24.0;
pub const MORE_ICON_STROKE: f32 = 2.0;
/// `<line x1="12" y1="5" x2="12" y2="19" />` and `<line x1="5" y1="12" x2="19" y2="12" />`.
pub const MORE_ICON_LINES: [(f32, f32, f32, f32); 2] = [(12.0, 5.0, 12.0, 19.0), (5.0, 12.0, 19.0, 12.0)];
pub const LOGIN_KEY: &str = "i18n.login";
pub const ALL_PROVIDERS_KEY: &str = "chat.modelOnboardingAll";
/// The API-key button's own words: `API key`, not a message.
pub const API_KEY_LABEL: &str = "API key";

/// What the rows render from (`useState<OnboardingProvider[] | null>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OnboardingRows {
    /// `null`: the list has not answered, so the step renders nothing.
    Loading,
    Listed(Vec<OnboardingProvider>),
}

impl OnboardingRows {
    pub fn providers(&self) -> &[OnboardingProvider] {
        match self {
            OnboardingRows::Loading => &[],
            OnboardingRows::Listed(providers) => providers,
        }
    }

    pub fn renders(&self) -> bool {
        matches!(self, OnboardingRows::Listed(_))
    }
}

/// The response the effect reads; `{}` when the request was not ok.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AuthProvidersResponse {
    pub oauth_ids: Vec<String>,
    pub api_key_ids: Vec<String>,
    pub provider_names: Vec<(String, String)>,
}

/// The rows after a fetch: not-ok answers count as `{}`, a rejection as `[]`
/// (a failed list still leaves Add provider, which loads its own).
pub fn rows_after_response(response: Option<&AuthProvidersResponse>) -> OnboardingRows {
    let response = match response {
        Some(response) => response.clone(),
        None => AuthProvidersResponse::default(),
    };
    let lib_response = LibAuthProvidersResponse {
        oauth_providers: response.oauth_ids.clone(),
        api_key_providers: response.api_key_ids.clone(),
        provider_names: response.provider_names.clone(),
    };
    OnboardingRows::Listed(onboarding_providers(&lib_response))
}

/// What the fetch failure branch sets: `setProviders([])` — but not after the
/// effect was cleaned up (`if (!controller.signal.aborted)`).
pub fn rows_after_failure(aborted: bool) -> Option<OnboardingRows> {
    if aborted {
        None
    } else {
        Some(OnboardingRows::Listed(Vec::new()))
    }
}

/// One button of a provider row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OnboardingAction {
    /// `onOpenModelsSettings({ type: "oauth", providerId })`.
    OAuth { provider_id: String, label: String, aria_label: String },
    /// `onOpenModelsSettings({ type: "apikey", providerId })`.
    ApiKey { provider_id: String, label: String, aria_label: String },
}

/// The actions a provider row shows: OAuth when it has one, then API key.
pub fn onboarding_actions(provider: &OnboardingProvider) -> Vec<OnboardingAction> {
    let login = message(LOGIN_KEY).unwrap_or(LOGIN_KEY);
    let mut actions = Vec::new();
    if provider.oauth {
        actions.push(OnboardingAction::OAuth {
            provider_id: provider.id.clone(),
            label: login.to_string(),
            aria_label: format!("{}: {}", provider.name, login),
        });
    }
    if provider.api_key {
        actions.push(OnboardingAction::ApiKey {
            provider_id: provider.id.clone(),
            label: API_KEY_LABEL.to_string(),
            aria_label: format!("{}: {}", provider.name, API_KEY_LABEL),
        });
    }
    actions
}

/// The "all providers" row: its label and the target it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingMore {
    pub label: String,
    /// `{ type: "add-provider" }`.
    pub target: &'static str,
}

pub fn onboarding_more() -> OnboardingMore {
    OnboardingMore {
        label: message(ALL_PROVIDERS_KEY).unwrap_or(ALL_PROVIDERS_KEY).to_string(),
        target: "add-provider",
    }
}

/// `useNoModelsAvailable`'s state: the flag, and what the effect decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoModelsAvailableState {
    pub no_models: bool,
}

/// The hook's answer: `enabled && noModels`.
pub fn no_models_available(state: NoModelsAvailableState, enabled: bool) -> bool {
    enabled && state.no_models
}

/// The effect body: disabled, or a request without a numeric `availableTotal`,
/// leaves the flag false; otherwise `showsModelOnboarding` decides and the page
/// remembers the answer (`recordModelAvailability`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoModelsDecision {
    pub no_models: bool,
    /// Whether to record it for the new-session page (`lastSeenNoModels()`).
    pub record: bool,
}

pub fn no_models_decision(enabled: bool, available_total: Option<f64>, model_error: bool) -> NoModelsDecision {
    if !enabled {
        return NoModelsDecision { no_models: false, record: false };
    }
    let total = match available_total {
        Some(total) if total.is_finite() => total,
        _ => return NoModelsDecision { no_models: false, record: false },
    };
    let none = shows_model_onboarding(&ModelOnboardingState { models_listed: true, model_count: total.max(0.0) as usize, model_error: model_error.then(|| "error".to_string()), missing_cwd: None, expects_none: false });
    NoModelsDecision { no_models: none, record: true }
}

/// The fetch's rejection branch: `setNoModels(false)`, unless aborted.
pub fn no_models_after_failure(aborted: bool) -> bool {
    let _ = aborted;
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_onboarding_matches_source() {
        assert_eq!(AUTH_PROVIDERS_ENDPOINT, "/api/auth/providers");
        assert_eq!(ENABLED_MODELS_ENDPOINT, "/api/models/enabled");
        assert_eq!(ONBOARDING_ICON_SIZE, 22.0);
        assert_eq!(MORE_ICON_LINES[0], (12.0, 5.0, 12.0, 19.0));
    }

    #[test]
    fn rows_are_loading_until_the_list_answers() {
        let loading = OnboardingRows::Loading;
        assert!(!loading.renders());
        assert!(loading.providers().is_empty());
        let empty = rows_after_response(None);
        assert!(empty.renders());
        assert!(empty.providers().is_empty());
        assert_eq!(rows_after_failure(true), None);
        assert_eq!(rows_after_failure(false), Some(OnboardingRows::Listed(Vec::new())));
    }

    #[test]
    fn listed_providers_follow_the_source_order() {
        let response = AuthProvidersResponse {
            oauth_ids: vec!["openai".into(), "google".into()],
            api_key_ids: vec!["openai".into()],
            provider_names: vec![("openai".into(), "OpenAI".into())],
        };
        let rows = rows_after_response(Some(&response));
        let providers = rows.providers();
        assert_eq!(providers.len(), 2);
        assert_eq!(providers[0].id, "openai");
        assert_eq!(providers[0].name, "OpenAI");
        assert!(providers[0].oauth && providers[0].api_key);
        assert_eq!(providers[1].id, "google");
        assert_eq!(providers[1].name, "google");
    }

    #[test]
    fn actions_and_labels() {
        let both = OnboardingProvider { id: "openai".into(), name: "OpenAI".into(), oauth: true, api_key: true };
        let actions = onboarding_actions(&both);
        assert_eq!(actions.len(), 2);
        match &actions[0] {
            OnboardingAction::OAuth { provider_id, label, aria_label } => {
                assert_eq!(provider_id, "openai");
                assert_eq!(label, "Login");
                assert_eq!(aria_label, "OpenAI: Login");
            }
            other => panic!("oauth action expected, got {:?}", other),
        }
        match &actions[1] {
            OnboardingAction::ApiKey { label, aria_label, .. } => {
                assert_eq!(label, "API key");
                assert_eq!(aria_label, "OpenAI: API key");
            }
            other => panic!("api key action expected, got {:?}", other),
        }
        let oauth_only = OnboardingProvider { id: "x".into(), name: "x".into(), oauth: true, api_key: false };
        assert_eq!(onboarding_actions(&oauth_only).len(), 1);
        let more = onboarding_more();
        assert_eq!(more.target, "add-provider");
        assert_eq!(more.label, "More providers…");
    }

    #[test]
    fn no_models_decision_follows_the_source() {
        assert!(!no_models_available(NoModelsAvailableState { no_models: true }, false));
        assert!(no_models_available(NoModelsAvailableState { no_models: true }, true));
        assert_eq!(
            no_models_decision(false, Some(0.0), false),
            NoModelsDecision { no_models: false, record: false }
        );
        assert_eq!(
            no_models_decision(true, None, false),
            NoModelsDecision { no_models: false, record: false }
        );
        assert_eq!(
            no_models_decision(true, Some(0.0), false),
            NoModelsDecision { no_models: true, record: true }
        );
        assert_eq!(
            no_models_decision(true, Some(3.0), false),
            NoModelsDecision { no_models: false, record: true }
        );
        // A model error wins over the count, as its own banner shows.
        assert_eq!(
            no_models_decision(true, Some(0.0), true),
            NoModelsDecision { no_models: false, record: true }
        );
        assert!(!no_models_after_failure(false));
    }
}
