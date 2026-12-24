//! Translated from pi-web `lib/model-onboarding.ts`: the providers the empty new-session page offers,
//! and the decisions that page and AppShell make about showing them.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/model-onboarding.ts";

/// `ONBOARDING_PROVIDER_IDS`: the providers the empty new-session page offers when no model is
/// available, in this order. A short list of the common ones; Settings › Models › Add provider lists
/// every one.
pub const ONBOARDING_PROVIDER_IDS: [&str; 7] = [
    "openrouter",
    "openai",
    "google",
    "opencode-go",
    "deepseek",
    "kimi-coding",
    "zai-coding-cn",
];

/// `OnboardingProvider`: one offered provider and the ways it signs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnboardingProvider {
    pub id: String,
    pub name: String,
    /// Sign-in through Settings › Models' OAuth pane.
    pub oauth: bool,
    /// An API key through its API-key pane.
    pub api_key: bool,
}

/// The part of `/api/auth/providers` the list reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthProvidersResponse {
    pub oauth_providers: Vec<String>,
    pub api_key_providers: Vec<String>,
    pub provider_names: Vec<(String, String)>,
}

/// `onboardingProviders()`: the listed providers this pi registers, with the ways each signs in, as
/// the Models panel lists them (`lib/provider-listing.ts`); a provider a pi upgrade dropped is left
/// out.
pub fn onboarding_providers(response: &AuthProvidersResponse) -> Vec<OnboardingProvider> {
    let mut result = Vec::new();
    for id in ONBOARDING_PROVIDER_IDS {
        let oauth = response.oauth_providers.iter().any(|listed| listed == id);
        let api_key = response.api_key_providers.iter().any(|listed| listed == id);
        if !oauth && !api_key {
            continue;
        }
        let name = response
            .provider_names
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, name)| name.clone())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| id.to_string());
        result.push(OnboardingProvider {
            id: id.to_string(),
            name,
            oauth,
            api_key,
        });
    }
    result
}

/// The state `showsModelOnboarding()` reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelOnboardingState {
    pub models_listed: bool,
    pub model_count: usize,
    pub model_error: Option<String>,
    pub missing_cwd: Option<String>,
    /// What the page last learned (`last_seen_no_models()`).
    pub expects_none: bool,
}

/// Whether the new-session page offers the providers: once the model list has loaded and is empty. A
/// models.json error or a missing folder has its own banner, which names the cause. Before the list
/// answers, `expects_none` decides: what the page last learned (`last_seen_no_models()`), so a user
/// with no model does not see the composer flash first.
pub fn shows_model_onboarding(state: &ModelOnboardingState) -> bool {
    // A failed load sets these without listing: its banner wins over the guess too.
    if state.model_error.as_deref().is_some_and(js_truthy) || state.missing_cwd.as_deref().is_some_and(js_truthy) {
        return false;
    }
    if !state.models_listed {
        return state.expects_none;
    }
    state.model_count == 0
}

fn js_truthy(text: &str) -> bool {
    !text.is_empty()
}

/// The page's last answer to "is no model available?": the no-project page's check, then each
/// new-session page's list. A new-session page opens on it while its own list loads, so picking a
/// folder with no model goes straight to the providers. Page memory only: a wrong guess lasts one
/// load.
static NO_MODELS_SEEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn record_model_availability(no_models: bool) {
    NO_MODELS_SEEN.store(no_models, std::sync::atomic::Ordering::SeqCst);
}

pub fn last_seen_no_models() -> bool {
    NO_MODELS_SEEN.load(std::sync::atomic::Ordering::SeqCst)
}

/// The state `showsProjectPlaceholder()` reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectPlaceholderState {
    pub initial_session_restored: bool,
    pub show_chat: bool,
    pub catalog_loaded: bool,
    pub active_cwd: Option<String>,
    pub requested_cwd: Option<String>,
    pub has_recent_projects: bool,
}

/// Whether AppShell shows the no-project placeholder ("Get started"): wait until the initial session
/// list has settled and any auto-selected project has landed, so returning users do not see the
/// onboarding cards flash before their project opens.
pub fn shows_project_placeholder(state: &ProjectPlaceholderState) -> bool {
    if !state.initial_session_restored || state.show_chat || !state.catalog_loaded {
        return false;
    }
    let no_active = state.active_cwd.as_deref().map(js_truthy) != Some(true);
    let no_requested = state.requested_cwd.is_none();
    if no_active && no_requested && state.has_recent_projects {
        return false;
    }
    true
}

/// A `/api/auth/providers` answer, as far as the list reads it.
pub fn auth_providers_response(value: &ConfigValue) -> AuthProvidersResponse {
    fn ids(value: Option<&ConfigValue>) -> Vec<String> {
        match value {
            Some(ConfigValue::Array(items)) => items
                .iter()
                .filter_map(|item| match item.get("id") {
                    Some(ConfigValue::String(id)) => Some(id.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }
    let names = match value.get("providerNames") {
        Some(ConfigValue::Object(entries)) => entries
            .iter()
            .filter_map(|(key, value)| match value {
                ConfigValue::String(name) => Some((key.clone(), name.clone())),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    AuthProvidersResponse {
        oauth_providers: ids(value.get("oauthProviders")),
        api_key_providers: ids(value.get("apiKeyProviders")),
        provider_names: names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(oauth: &[&str], api_key: &[&str], names: &[(&str, &str)]) -> AuthProvidersResponse {
        AuthProvidersResponse {
            oauth_providers: oauth.iter().map(|id| (*id).to_string()).collect(),
            api_key_providers: api_key.iter().map(|id| (*id).to_string()).collect(),
            provider_names: names
                .iter()
                .map(|(id, name)| ((*id).to_string(), (*name).to_string()))
                .collect(),
        }
    }

    fn state() -> ModelOnboardingState {
        ModelOnboardingState {
            models_listed: true,
            model_count: 0,
            ..ModelOnboardingState::default()
        }
    }

    #[test]
    fn only_the_listed_providers_this_pi_registers_are_offered() {
        let providers = onboarding_providers(&response(
            &["openai", "google", "anthropic"],
            &["openai", "deepseek"],
            &[("openai", "OpenAI")],
        ));
        let ids: Vec<&str> = providers.iter().map(|provider| provider.id.as_str()).collect();
        assert_eq!(ids, vec!["openai", "google", "deepseek"], "in the source order");
        assert_eq!(providers[0].name, "OpenAI");
        assert_eq!(providers[1].name, "google", "the id stands in for a missing name");
        assert_eq!(providers[2].name, "deepseek");
        assert!(providers[0].oauth && providers[0].api_key);
        assert!(providers[1].oauth && !providers[1].api_key);
        assert!(!providers[2].oauth && providers[2].api_key);
    }

    #[test]
    fn a_provider_pi_upgrade_dropped_is_left_out() {
        let providers = onboarding_providers(&response(&[], &["kimi-coding"], &[]));
        assert_eq!(providers.len(), 1);
        assert_eq!(providers[0].id, "kimi-coding");
        assert!(onboarding_providers(&response(&[], &[], &[])).is_empty());
        assert_eq!(ONBOARDING_PROVIDER_IDS.len(), 7);
    }

    #[test]
    fn a_blank_name_falls_back_to_the_id() {
        let providers = onboarding_providers(&response(&["google"], &[], &[("google", "")]));
        assert_eq!(providers[0].name, "google");
    }

    #[test]
    fn the_providers_show_once_the_list_is_empty() {
        assert!(shows_model_onboarding(&state()));
        let listed = ModelOnboardingState {
            model_count: 3,
            ..state()
        };
        assert!(!shows_model_onboarding(&listed));
    }

    #[test]
    fn before_the_list_answers_the_last_answer_decides() {
        let loading = ModelOnboardingState {
            models_listed: false,
            model_count: 0,
            expects_none: true,
            ..state()
        };
        assert!(shows_model_onboarding(&loading));
        let loading = ModelOnboardingState {
            expects_none: false,
            ..loading
        };
        assert!(!shows_model_onboarding(&loading));
        // A list that has not loaded yet counts its (empty) models as nothing.
        let loading = ModelOnboardingState {
            models_listed: false,
            model_count: 5,
            ..state()
        };
        assert!(!shows_model_onboarding(&loading));
    }

    #[test]
    fn an_error_or_a_missing_folder_has_its_own_banner() {
        for state in [
            ModelOnboardingState {
                model_error: Some("models.json is not valid JSON".to_string()),
                expects_none: true,
                ..state()
            },
            ModelOnboardingState {
                missing_cwd: Some("/gone".to_string()),
                ..state()
            },
        ] {
            assert!(!shows_model_onboarding(&state));
        }
    }

    #[test]
    fn the_page_remembers_whether_no_model_was_available() {
        record_model_availability(true);
        assert!(last_seen_no_models());
        record_model_availability(false);
        assert!(!last_seen_no_models());
    }

    #[test]
    fn the_placeholder_waits_for_the_session_list_and_the_project() {
        let ready = ProjectPlaceholderState {
            initial_session_restored: true,
            catalog_loaded: true,
            ..ProjectPlaceholderState::default()
        };
        assert!(shows_project_placeholder(&ready));
        for state in [
            ProjectPlaceholderState {
                initial_session_restored: false,
                ..ready.clone()
            },
            ProjectPlaceholderState {
                show_chat: true,
                ..ready.clone()
            },
            ProjectPlaceholderState {
                catalog_loaded: false,
                ..ready.clone()
            },
            ProjectPlaceholderState {
                has_recent_projects: true,
                ..ready.clone()
            },
        ] {
            assert!(!shows_project_placeholder(&state));
        }
        // A project that is already open, or about to open, keeps the chat.
        for state in [
            ProjectPlaceholderState {
                active_cwd: Some("/work".to_string()),
                ..ready.clone()
            },
            ProjectPlaceholderState {
                requested_cwd: Some("/work".to_string()),
                ..ready.clone()
            },
            ProjectPlaceholderState {
                active_cwd: Some(String::new()),
                ..ready.clone()
            },
        ] {
            assert!(shows_project_placeholder(&state));
        }
    }

    #[test]
    fn the_auth_response_is_read_as_far_as_the_list_needs() {
        let value = ConfigValue::object(vec![
            (
                "oauthProviders",
                ConfigValue::Array(vec![
                    ConfigValue::object(vec![("id", ConfigValue::String("openai".to_string()))]),
                    ConfigValue::Object(Vec::new()),
                ]),
            ),
            (
                "providerNames",
                ConfigValue::object(vec![(
                    "openai",
                    ConfigValue::String("OpenAI".to_string()),
                )]),
            ),
        ]);
        let response = auth_providers_response(&value);
        assert_eq!(response.oauth_providers, vec!["openai"]);
        assert!(response.api_key_providers.is_empty());
        assert_eq!(
            response.provider_names,
            vec![("openai".to_string(), "OpenAI".to_string())]
        );
    }
}
