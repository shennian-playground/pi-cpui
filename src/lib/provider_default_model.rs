//! Translated from pi-web `lib/provider-default-model.ts`: the model pi's `/login` selects for a
//! provider, and saving it as Pi Web's default after a first sign-in.

use crate::lib::deferred_provider_models::RuntimeModel;

pub const MODULE: &str = "lib/provider-default-model.ts";

/// pi's `defaultModelPerProvider` (`core/model-resolver.js`), the model its `/login` selects for a
/// provider. pi does not export it; `provider-default-model.test.mjs` fails once the pinned pi's table
/// differs from this copy, so a pi upgrade replaces it.
pub const PI_DEFAULT_MODEL_PER_PROVIDER: [(&str, &str); 43] = [
    ("amazon-bedrock", "us.anthropic.claude-opus-5-5"),
    ("ant-ling", "Ling-3.1-flash"),
    ("anthropic", "claude-opus-5-5"),
    ("openai", "gpt-6.2-sol"),
    ("azure", "gpt-6.2-sol"),
    ("openai-codex", "gpt-6.2-sol"),
    ("radius", "deepseek-v4.1-flash"),
    ("nvidia", "nvidia/nemotron-3.5-super-vl-120b-a12b"),
    ("deepseek", "deepseek-v4-pro"),
    ("google", "gemini-4-argon"),
    ("google-vertex", "gemini-4-argon"),
    ("google-ai-ultra", "gemini-helium"),
    ("github-copilot", "gpt-6.1-sol"),
    ("openrouter", "moonshotai/kimi-k2.7-code"),
    ("vercel-ai-gateway", "zai/glm-5.3"),
    ("xai", "grok-4.7"),
    ("groq", "openai/gpt-oss-120b"),
    ("cerebras", "gpt-oss-120b"),
    ("zai", "glm-5.3"),
    ("zai-coding-cn", "glm-5.3"),
    ("mistral", "mistral-medium-latest"),
    ("minimax", "MiniMax-M3"),
    ("minimax-cn", "MiniMax-M3"),
    ("moonshotai", "kimi-k2.7-code"),
    ("moonshotai-cn", "kimi-k2.7-code"),
    ("huggingface", "moonshotai/Kimi-K2.7-Code"),
    ("fireworks", "accounts/fireworks/models/kimi-k3"),
    ("together", "moonshotai/Kimi-K3"),
    ("baseten", "zai-org/GLM-5.3"),
    ("opencode", "kimi-k3.1-pro"),
    ("opencode-go", "kimi-k3.1-pro"),
    ("kimi-coding", "kimi-for-coding"),
    ("meta", "muse-spark-1.3"),
    ("cloudflare-workers-ai", "@cf/zai-org/glm-5.3"),
    ("cloudflare-ai-gateway", "workers-ai/@cf/zai-org/glm-5.3"),
    ("qwen-token-plan", "qwen3.8-max"),
    ("qwen-token-plan-cn", "qwen3.8-max"),
    ("qwen-token-plan-individual", "qwen3.8-max"),
    ("qwen-token-plan-individual-cn", "qwen3.8-max"),
    ("xiaomi", "mimo-v2.6-pro"),
    ("xiaomi-token-plan-cn", "mimo-v2.6-pro"),
    ("xiaomi-token-plan-ams", "mimo-v2.6-pro"),
    ("xiaomi-token-plan-sgp", "mimo-v2.6-pro"),
];

/// The model a sign-in can leave as the default: `{ provider, modelId }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderDefaultModel {
    pub provider: String,
    pub model_id: String,
}

/// Whether a session could start on any model, deferred extension providers included. A failed read
/// counts as yes: the sign-in then leaves the default model alone.
///
/// `available` is `withDeferredProviderModels(runtime).getAvailable()`, i.e. `available_with_deferred()`
/// in `lib/deferred_provider_models.rs`.
pub fn has_available_model(available: &dyn Fn() -> Result<Vec<RuntimeModel>, String>) -> bool {
    match available() {
        Ok(models) => !models.is_empty(),
        Err(_) => true,
    }
}

/// The model pi's `/login` selects for `provider` when there was no model before the sign-in
/// (`completeProviderAuthentication()`): the provider's entry in pi's table, once it is available.
/// Otherwise pi selects nothing and says to use `/model`.
pub fn provider_default_model(
    provider: &str,
    available: &[RuntimeModel],
) -> Option<ProviderDefaultModel> {
    let default_id = PI_DEFAULT_MODEL_PER_PROVIDER
        .iter()
        .find(|(id, _)| *id == provider)
        .map(|(_, model_id)| *model_id)?;
    if default_id.is_empty() {
        return None;
    }
    let listed = available
        .iter()
        .any(|model| model.provider == provider && model.id == default_id);
    if listed {
        Some(ProviderDefaultModel {
            provider: provider.to_string(),
            model_id: default_id.to_string(),
        })
    } else {
        None
    }
}

/// What a sign-in saved as the default model, if anything.
///
/// After a sign-in or a saved key that gave Pi Web its first model, save the provider's pi default as
/// the default model, as pi's `/login` does (`setModel(model, { persist: true })`), so a new user
/// starts chatting without picking one. `had_model` is availability read before the credential was
/// stored. A failed write leaves the sign-in done; returns the saved model.
///
/// A provider that recommends a model per account (Radius) gets nothing saved, as in pi: the
/// recommendation is not the user's preference, and a session without a saved default asks for the
/// current one when it starts (the SDK's `findInitialModel()`).
///
/// `recommends_default_model` is `runtime.getProvider(provider)?.getDefaultModelId`, `available` is
/// `await runtime.getAvailable()`, and `write_default_model` is `writeDefaultPreferences()`.
pub fn save_provider_default_after_auth(
    provider: &str,
    had_model: bool,
    recommends_default_model: &dyn Fn(&str) -> bool,
    available: &[RuntimeModel],
    write_default_model: &dyn Fn(&ProviderDefaultModel) -> Result<(), String>,
    log_error: &dyn Fn(&str),
) -> Option<ProviderDefaultModel> {
    if had_model {
        return None;
    }
    if recommends_default_model(provider) {
        return None;
    }
    let model = provider_default_model(provider, available)?;
    match write_default_model(&model) {
        Ok(()) => Some(model),
        Err(error) => {
            log_error(&format!(
                "[auth] Could not save {provider}'s default model: {error}"
            ));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(provider: &str, id: &str) -> RuntimeModel {
        RuntimeModel::new(provider, id)
    }

    fn no_recommendation(_provider: &str) -> bool {
        false
    }

    fn silent(_message: &str) {}

    #[test]
    fn the_table_is_the_pinned_pis() {
        assert_eq!(PI_DEFAULT_MODEL_PER_PROVIDER.len(), 43);
        assert_eq!(
            PI_DEFAULT_MODEL_PER_PROVIDER
                .iter()
                .find(|(id, _)| *id == "anthropic")
                .map(|(_, model_id)| *model_id),
            Some("claude-opus-5-5")
        );
        assert_eq!(
            PI_DEFAULT_MODEL_PER_PROVIDER
                .iter()
                .find(|(id, _)| *id == "cloudflare-ai-gateway")
                .map(|(_, model_id)| *model_id),
            Some("workers-ai/@cf/zai-org/glm-5.3")
        );
        // No provider appears twice.
        let mut ids: Vec<&str> = PI_DEFAULT_MODEL_PER_PROVIDER.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count);
    }

    #[test]
    fn the_default_model_is_pis_when_it_is_available() {
        let available = vec![model("anthropic", "claude-opus-5-5"), model("anthropic", "claude-haiku")];
        assert_eq!(
            provider_default_model("anthropic", &available),
            Some(ProviderDefaultModel {
                provider: "anthropic".to_string(),
                model_id: "claude-opus-5-5".to_string()
            })
        );
        // Not available, or a provider pi has no entry for: nothing is selected.
        assert_eq!(provider_default_model("anthropic", &[model("anthropic", "claude-haiku")]), None);
        assert_eq!(provider_default_model("acme", &available), None);
        assert_eq!(provider_default_model("anthropic", &[]), None);
    }

    #[test]
    fn a_failed_availability_read_counts_as_yes() {
        assert!(has_available_model(&|| Ok(vec![model("acme", "fast")])));
        assert!(!has_available_model(&|| Ok(Vec::new())));
        assert!(has_available_model(&|| Err("auth.json is damaged".to_string())));
    }

    #[test]
    fn the_default_is_saved_only_after_the_first_model() {
        let available = vec![model("anthropic", "claude-opus-5-5")];
        let saved = std::cell::RefCell::new(Vec::new());
        let write = |model: &ProviderDefaultModel| {
            saved.borrow_mut().push(model.clone());
            Ok(())
        };
        let result = save_provider_default_after_auth(
            "anthropic",
            false,
            &no_recommendation,
            &available,
            &write,
            &silent,
        );
        assert_eq!(
            result,
            Some(ProviderDefaultModel {
                provider: "anthropic".to_string(),
                model_id: "claude-opus-5-5".to_string()
            })
        );
        assert_eq!(saved.borrow().len(), 1);
        // There was already a model: nothing is saved.
        assert_eq!(
            save_provider_default_after_auth(
                "anthropic",
                true,
                &no_recommendation,
                &available,
                &write,
                &silent
            ),
            None
        );
        assert_eq!(saved.borrow().len(), 1);
    }

    #[test]
    fn a_provider_that_recommends_a_model_gets_nothing_saved() {
        let available = vec![model("radius", "deepseek-v4.1-flash")];
        let saved = std::cell::RefCell::new(Vec::new());
        let result = save_provider_default_after_auth(
            "radius",
            false,
            &|provider| provider == "radius",
            &available,
            &|model: &ProviderDefaultModel| {
                saved.borrow_mut().push(model.clone());
                Ok(())
            },
            &silent,
        );
        assert_eq!(result, None);
        assert!(saved.borrow().is_empty());
    }

    #[test]
    fn a_failed_write_leaves_the_sign_in_done() {
        let available = vec![model("anthropic", "claude-opus-5-5")];
        let logged = std::cell::RefCell::new(Vec::new());
        let result = save_provider_default_after_auth(
            "anthropic",
            false,
            &no_recommendation,
            &available,
            &|_model: &ProviderDefaultModel| Err("settings.json is read-only".to_string()),
            &|message| logged.borrow_mut().push(message.to_string()),
        );
        assert_eq!(result, None);
        assert_eq!(
            logged.borrow().as_slice(),
            ["[auth] Could not save anthropic's default model: settings.json is read-only"]
        );
    }
}
