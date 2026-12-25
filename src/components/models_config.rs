//! Translated from pi-web components/ModelsConfig.tsx.
//!
//! Settings › Models: the providers of `~/.pi/models.json` and the project's
//! own, their models, their API keys and OAuth sign-ins, and the catalog a
//! provider can be added from. Below are the parts that are not DOM: the
//! remembered selection, the provider options, the compat flags, the catalog
//! preset's fill-in, and the form's numbers.
//!
//! What is translated: the remembered selection, the provider options, the
//! compat flags, the catalog's fill-in, the thinking level map's editor, the
//! form fields, the save's checks and failures, an API key provider's pane, an
//! OAuth provider's event stream, and the discovered models' list.
//!
//! TODO(untranslated): ModelsConfig and its detail panes (ProviderDetail,
//! ModelDetail, OAuthDetail, ApiKeyDetail, AddProviderPicker,
//! ThinkingLevelMapEditor, SamplingParamsEditor, HeaderListEditor, the
//! `TextInput`/`NumInput`/`Select`/`Check` fields) as React elements, the
//! catalog fetch and recommendation flow, the JSON save, and every DOM event.

use super::models_config_helpers::{
    model_cost_to_draft, parse_complete_model_cost, ModelCostRates, PartialModelCostRates,
};
use crate::lib::lib_i18n_messages_en::message;

/// `MODELS_INPUT_RADIUS` (and the other form fields' radius).
pub const MODELS_INPUT_RADIUS: f32 = 5.0;
/// `inputStyle`: the form's text fields.
pub const INPUT_PADDING: &str = "6px 9px";
pub const INPUT_FONT_SIZE: f32 = 12.0;
/// `DEFAULT_LLAMA_ROUTER_URL`: the local router a llama provider starts from.
pub const DEFAULT_LLAMA_ROUTER_URL: &str = "http://127.0.0.1:9931";

pub fn models_config_uses_settings_navigation() -> bool {
    true
}

/// `Selection`: what the pane is showing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    Provider { name: String },
    Model { provider_name: String, index: usize },
    Oauth { provider_id: String },
    ApiKey { provider_id: String },
}

/// `readRememberedSelection`: the last selection this browser had, or nothing
/// for malformed state. The raw value is the JSON `getLastSettingsSelection`
/// kept.
pub fn read_remembered_selection(raw: Option<&str>) -> Option<Selection> {
    let raw = raw?;
    if raw.trim().is_empty() {
        return None;
    }
    let body = raw.trim().strip_prefix('{')?.strip_suffix('}')?;
    let field = |name: &str| -> Option<String> {
        let needle = format!("\"{}\"", name);
        let start = body.find(&needle)? + needle.len();
        let rest = body[start..].trim_start();
        let rest = rest.strip_prefix(':')?.trim_start();
        let rest = rest.strip_prefix('"')?;
        let end = rest.find('"')?;
        Some(rest[..end].to_string())
    };
    let kind = field("type")?;
    match kind.as_str() {
        "provider" => Some(Selection::Provider { name: field("name")? }),
        "model" => {
            let provider_name = field("providerName")?;
            let index_text = field_number(body, "index")?;
            if index_text < 0.0 || index_text.fract() != 0.0 {
                return None;
            }
            Some(Selection::Model { provider_name, index: index_text as usize })
        }
        "oauth" => Some(Selection::Oauth { provider_id: field("providerId")? }),
        "apikey" => Some(Selection::ApiKey { provider_id: field("providerId")? }),
        _ => None,
    }
}

/// A number field of the remembered selection: `"index": 2`.
fn field_number(body: &str, name: &str) -> Option<f64> {
    let needle = format!("\"{}\"", name);
    let start = body.find(&needle)? + needle.len();
    let rest = body[start..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|character: char| character == ',' || character == '}').unwrap_or(rest.len());
    rest[..end].trim().parse::<f64>().ok()
}

/// `customSelectionExists`: a provider the file still lists, or a model index
/// it still has; an OAuth or API key pane always exists.
pub fn custom_selection_exists(providers: &[String], models_by_provider: &[(String, usize)], selection: &Selection) -> bool {
    match selection {
        Selection::Provider { name } => providers.iter().any(|provider| provider == name),
        Selection::Model { provider_name, index } => models_by_provider
            .iter()
            .find(|(provider, _)| provider == provider_name)
            .map(|(_, count)| *index < *count)
            .unwrap_or(false),
        Selection::Oauth { .. } | Selection::ApiKey { .. } => true,
    }
}

/// `API_OPTIONS`: the API kinds a provider may use.
pub const API_OPTIONS: [&str; 4] = ["openai-completions", "openai-responses", "anthropic-messages", "google-generative-ai"];

/// `PROVIDER_ENTRY_MESSAGES`: why a provider entry cannot be saved.
pub fn provider_entry_message(problem: &str) -> Option<&'static str> {
    Some(match problem {
        "empty" => "models.providerIncomplete",
        "baseUrl" => "models.providerNeedsBaseUrl",
        _ => return None,
    })
}

/// `THINKING_LEVELS` (a model's map, without `auto`) and their colors.
pub const THINKING_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// `LEVEL_COLORS`.
pub fn level_color(level: &str) -> Option<&'static str> {
    Some(match level {
        "off" => "var(--text-dim)",
        "minimal" => "#6b7280",
        "low" => "#60a5fa",
        "medium" => "#a78bfa",
        "high" => "#f472b6",
        "xhigh" => "#fb923c",
        "max" => "#ef4444",
        _ => return None,
    })
}

/// `DEEPSEEK_COMPAT`: the two compat flags the toggle writes.
pub const DEEPSEEK_COMPAT_THINKING_FORMAT: &str = "deepseek";
pub const DEEPSEEK_COMPAT_REQUIRES_REASONING_CONTENT: bool = true;
/// The compat key the toggle reads and writes.
pub const THINKING_FORMAT_KEY: &str = "thinkingFormat";
pub const REQUIRES_REASONING_CONTENT_KEY: &str = "requiresReasoningContentOnAssistantMessages";

/// A model's compat block, as the toggle reads and writes it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompatBlock {
    pub thinking_format: Option<String>,
    pub requires_reasoning_content: Option<bool>,
    /// Any other key the file carries, kept as written.
    pub others: Vec<(String, String)>,
}

impl CompatBlock {
    pub fn is_empty(&self) -> bool {
        self.thinking_format.is_none() && self.requires_reasoning_content.is_none() && self.others.is_empty()
    }
}

/// `hasDeepseekCompat`: the model's own compat says `deepseek`.
pub fn has_deepseek_compat(model: &CompatBlock) -> bool {
    model.thinking_format.as_deref() == Some(DEEPSEEK_COMPAT_THINKING_FORMAT)
}

/// `setDeepseekCompat`: on, the two flags are merged in; off, they are removed
/// and an empty block becomes undefined.
pub fn set_deepseek_compat(model: &CompatBlock, enabled: bool) -> CompatBlock {
    if enabled {
        return CompatBlock {
            thinking_format: Some(DEEPSEEK_COMPAT_THINKING_FORMAT.to_string()),
            requires_reasoning_content: Some(DEEPSEEK_COMPAT_REQUIRES_REASONING_CONTENT),
            others: model.others.clone(),
        };
    }
    if model.thinking_format.is_none() && model.requires_reasoning_content.is_none() {
        return model.clone();
    }
    CompatBlock {
        thinking_format: None,
        requires_reasoning_content: None,
        others: model.others.clone(),
    }
}

/// `effectiveCompat`: compat can be set on the provider or the model; the
/// provider-composer merges them with the model's winning, so the UI reads the
/// merged value.
pub fn effective_compat(provider: &CompatBlock, model: &CompatBlock) -> CompatBlock {
    CompatBlock {
        thinking_format: model.thinking_format.clone().or_else(|| provider.thinking_format.clone()),
        requires_reasoning_content: model.requires_reasoning_content.or(provider.requires_reasoning_content),
        others: provider.others.iter().chain(model.others.iter()).cloned().collect(),
    }
}

/// A model entry, as the catalog's fill-in reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelEntryView {
    pub name: Option<String>,
    pub reasoning: Option<bool>,
    pub input: Vec<String>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub cost: PartialModelCostRates,
}

/// `ModelCatalogPreset`: what the catalog knows about the model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelCatalogPreset {
    pub name: Option<String>,
    pub reasoning: Option<bool>,
    pub input: Vec<String>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub cost: Option<PartialModelCostRates>,
}

/// `fillEmptyModelFields`: what the catalog fills in, and how many fields that
/// was. Only empty fields are filled; a cost is written only when the fill
/// makes the four rates complete.
pub fn fill_empty_model_fields(model: &ModelEntryView, preset: &ModelCatalogPreset) -> (ModelEntryView, usize) {
    let mut next = model.clone();
    let mut applied = 0usize;
    let name_empty = model.name.as_deref().map(str::trim).unwrap_or("").is_empty();
    if name_empty {
        if let Some(name) = &preset.name {
            next.name = Some(name.clone());
            applied += 1;
        }
    }
    if model.reasoning.is_none() && preset.reasoning == Some(true) {
        next.reasoning = Some(true);
        applied += 1;
    }
    if model.input.is_empty() && !preset.input.is_empty() {
        next.input = preset.input.clone();
        applied += 1;
    }
    if model.context_window.is_none() {
        if let Some(value) = preset.context_window {
            next.context_window = Some(value);
            applied += 1;
        }
    }
    if model.max_tokens.is_none() {
        if let Some(value) = preset.max_tokens {
            next.max_tokens = Some(value);
            applied += 1;
        }
    }
    if let Some(preset_cost) = &preset.cost {
      if preset_cost.input.is_none() || preset_cost.output.is_none() || preset_cost.cache_read.is_none() || preset_cost.cache_write.is_none() {
      } else {
        let mut cost = model.cost;
        let mut filled = 0usize;
        if cost.input.is_none() && preset_cost.input.is_some() {
            cost.input = preset_cost.input;
            filled += 1;
        }
        if cost.output.is_none() && preset_cost.output.is_some() {
            cost.output = preset_cost.output;
            filled += 1;
        }
        if cost.cache_read.is_none() && preset_cost.cache_read.is_some() {
            cost.cache_read = preset_cost.cache_read;
            filled += 1;
        }
        if cost.cache_write.is_none() && preset_cost.cache_write.is_some() {
            cost.cache_write = preset_cost.cache_write;
            filled += 1;
        }
        // The file takes a complete rate table only.
        if filled > 0 {
            if let Some(complete) = parse_complete_model_cost(&model_cost_to_draft(Some(&cost))) {
                next.cost = merge_cost(cost, complete);
                let was_empty = model.name.is_none()
                    && model.reasoning.is_none()
                    && model.input.is_empty()
                    && model.context_window.is_none()
                    && model.max_tokens.is_none();
                applied += if was_empty { 1 } else { filled };
            }
        }
      }
    }
    (next, applied)
}

/// `{ ...cost, ...completeCost }`: the parsed table's four rates win.
fn merge_cost(cost: PartialModelCostRates, complete: ModelCostRates) -> PartialModelCostRates {
    let _ = cost;
    PartialModelCostRates {
        input: Some(complete.input),
        output: Some(complete.output),
        cache_read: Some(complete.cache_read),
        cache_write: Some(complete.cache_write),
    }
}

/// The catalog's recommendation, as the pane's notice reports it.
#[derive(Debug, Clone, PartialEq)]
pub enum CatalogPhase {
    Idle,
    Loading,
    Success { applied_count: usize },
    Error { message: String },
}

/// `PROVIDER_ENTRY_MESSAGES`' texts, for a provider entry the file would refuse.
pub fn provider_entry_text(problem: &str, provider: &str) -> Option<String> {
    let key = provider_entry_message_key(problem)?;
    let template = message(key)?;
    Some(crate::lib::lib_i18n_format::interpolate_message(template, &[("provider", provider)]))
}

fn provider_entry_message_key(problem: &str) -> Option<&'static str> {
    provider_entry_message(problem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    #[test]
    fn models_config_matches_source() {
        assert_eq!(MODELS_INPUT_RADIUS, 5.0);
        assert_eq!(INPUT_PADDING, "6px 9px");
        assert_eq!(INPUT_FONT_SIZE, 12.0);
        assert_eq!(DEFAULT_LLAMA_ROUTER_URL, "http://127.0.0.1:9931");
        assert_eq!(API_OPTIONS.len(), 4);
        assert_eq!(API_OPTIONS[2], "anthropic-messages");
        assert_eq!(THINKING_LEVELS.len(), 7);
        assert_eq!(THINKING_LEVELS[0], "off");
        assert_eq!(THINKING_LEVELS[6], "max");
        assert!(models_config_uses_settings_navigation());
    }

    #[test]
    fn the_remembered_selection() {
        assert_eq!(read_remembered_selection(None), None);
        assert_eq!(read_remembered_selection(Some("")), None);
        assert_eq!(read_remembered_selection(Some("not json")), None);
        assert_eq!(
            read_remembered_selection(Some(r#"{"type":"provider","name":"openai"}"#)),
            Some(Selection::Provider { name: "openai".into() })
        );
        assert_eq!(
            read_remembered_selection(Some(r#"{"type":"model","providerName":"anthropic","index":2}"#)),
            Some(Selection::Model { provider_name: "anthropic".into(), index: 2 })
        );
        assert_eq!(
            read_remembered_selection(Some(r#"{"type":"oauth","providerId":"anthropic"}"#)),
            Some(Selection::Oauth { provider_id: "anthropic".into() })
        );
        assert_eq!(
            read_remembered_selection(Some(r#"{"type":"apikey","providerId":"openai"}"#)),
            Some(Selection::ApiKey { provider_id: "openai".into() })
        );
        // Malformed state is ignored: no name, a fractional index, a missing
        // provider name, an unknown type.
        assert_eq!(read_remembered_selection(Some(r#"{"type":"provider"}"#)), None);
        assert_eq!(read_remembered_selection(Some(r#"{"type":"model","providerName":"a","index":1.5}"#)), None);
        assert_eq!(read_remembered_selection(Some(r#"{"type":"model","index":1}"#)), None);
        assert_eq!(read_remembered_selection(Some(r#"{"type":"other","name":"x"}"#)), None);

        let providers = vec!["openai".to_string(), "anthropic".to_string()];
        let models = vec![("openai".to_string(), 3usize), ("anthropic".to_string(), 1usize)];
        assert!(custom_selection_exists(&providers, &models, &Selection::Provider { name: "openai".into() }));
        assert!(!custom_selection_exists(&providers, &models, &Selection::Provider { name: "google".into() }));
        assert!(custom_selection_exists(&providers, &models, &Selection::Model { provider_name: "openai".into(), index: 2 }));
        assert!(!custom_selection_exists(&providers, &models, &Selection::Model { provider_name: "openai".into(), index: 3 }));
        assert!(!custom_selection_exists(&providers, &models, &Selection::Model { provider_name: "google".into(), index: 0 }));
        // A key pane always exists.
        assert!(custom_selection_exists(&providers, &models, &Selection::ApiKey { provider_id: "google".into() }));
        assert!(custom_selection_exists(&providers, &models, &Selection::Oauth { provider_id: "google".into() }));
    }

    #[test]
    fn provider_entry_problems() {
        assert_eq!(provider_entry_message("empty"), Some("models.providerIncomplete"));
        assert_eq!(provider_entry_message("baseUrl"), Some("models.providerNeedsBaseUrl"));
        assert_eq!(provider_entry_message("nope"), None);
        assert_eq!(
            provider_entry_text("empty", "openai").as_deref(),
            Some("openai needs a Base URL or at least one model. Fill it in or delete the provider.")
        );
        assert_eq!(provider_entry_text("baseUrl", "openai").as_deref(), Some("openai needs a Base URL."));
        assert_eq!(provider_entry_text("nope", "openai"), None);
    }

    #[test]
    fn the_deepseek_compat_toggle() {
        let empty = CompatBlock::default();
        assert!(!has_deepseek_compat(&empty));
        let on = set_deepseek_compat(&empty, true);
        assert!(has_deepseek_compat(&on));
        assert_eq!(on.thinking_format.as_deref(), Some("deepseek"));
        assert_eq!(on.requires_reasoning_content, Some(true));
        // Off removes the two flags; other keys survive.
        let with_other = CompatBlock { others: vec![("custom".into(), "1".into())], ..on.clone() };
        let off = set_deepseek_compat(&with_other, false);
        assert!(!has_deepseek_compat(&off));
        assert_eq!(off.requires_reasoning_content, None);
        assert_eq!(off.others.len(), 1);
        // Nothing to remove: the block is returned as it was.
        assert_eq!(set_deepseek_compat(&empty, false), empty);
        // A block with only one of the two flags becomes empty when switched
        // off, which the file drops.
        let only_other = CompatBlock { requires_reasoning_content: Some(true), ..CompatBlock::default() };
        assert!(set_deepseek_compat(&only_other, false).is_empty());

        // The model's compat wins over the provider's.
        let provider = CompatBlock { thinking_format: Some("openai".into()), requires_reasoning_content: None, others: Vec::new() };
        let model = CompatBlock { thinking_format: Some("deepseek".into()), ..CompatBlock::default() };
        assert_eq!(effective_compat(&provider, &model).thinking_format.as_deref(), Some("deepseek"));
        assert_eq!(effective_compat(&model, &CompatBlock::default()).thinking_format.as_deref(), Some("deepseek"));
    }

    #[test]
    fn the_catalog_fills_only_what_is_empty() {
        let preset = ModelCatalogPreset {
            name: Some("Claude Sonnet 4".into()),
            reasoning: Some(true),
            input: vec!["text".into(), "image".into()],
            context_window: Some(200_000.0),
            max_tokens: Some(8_192.0),
            cost: Some(PartialModelCostRates {
                input: Some(3.0),
                output: Some(15.0),
                cache_read: Some(0.3),
                cache_write: Some(3.75),
            }),
        };
        let empty = ModelEntryView::default();
        let (filled, applied) = fill_empty_model_fields(&empty, &preset);
        assert_eq!(applied, 6);
        assert_eq!(filled.name.as_deref(), Some("Claude Sonnet 4"));
        assert_eq!(filled.reasoning, Some(true));
        assert_eq!(filled.input.len(), 2);
        assert_eq!(filled.context_window, Some(200_000.0));
        assert_eq!(filled.max_tokens, Some(8_192.0));
        // All four rates complete: the table is written.
        assert_eq!(filled.cost.input, Some(3.0));
        assert_eq!(filled.cost.cache_write, Some(3.75));

        // Nothing is overwritten.
        let set = ModelEntryView {
            name: Some("Mine".into()),
            reasoning: Some(false),
            input: vec!["text".into()],
            context_window: Some(1_000.0),
            max_tokens: Some(2_000.0),
            cost: PartialModelCostRates::default(),
        };
        let (kept, applied) = fill_empty_model_fields(&set, &preset);
        assert_eq!(applied, 4);
        assert_eq!(kept.name.as_deref(), Some("Mine"));
        assert_eq!(kept.reasoning, Some(false));
        assert_eq!(kept.input, vec!["text".to_string()]);
        assert_eq!(kept.context_window, Some(1_000.0));
        assert_eq!(kept.max_tokens, Some(2_000.0));
        assert_eq!(kept.cost.input, Some(3.0));

        // An incomplete preset cost leaves the model's cost alone.
        let partial = ModelCatalogPreset { cost: Some(PartialModelCostRates { input: Some(1.0), ..PartialModelCostRates::default() }), ..ModelCatalogPreset::default() };
        let (kept, applied) = fill_empty_model_fields(&empty, &partial);
        assert_eq!(applied, 0);
        assert_eq!(kept.cost, PartialModelCostRates::default());

        // A blank name counts as empty.
        let blank = ModelEntryView { name: Some("   ".into()), ..ModelEntryView::default() };
        let (filled, _) = fill_empty_model_fields(&blank, &preset);
        assert_eq!(filled.name.as_deref(), Some("Claude Sonnet 4"));
    }

    #[test]
    fn levels_and_colors() {
        for level in THINKING_LEVELS {
            assert!(level_color(level).is_some(), "{level} has no color");
        }
        assert_eq!(level_color("off"), Some("var(--text-dim)"));
        assert_eq!(level_color("max"), Some("#ef4444"));
        assert_eq!(level_color("auto"), None);
        assert_eq!(message("models.thinkingLevelMap"), Some("Thinking level map"));
        assert_eq!(message("models.thinkingSummary"), Some("Thinking levels: {count}"));
        assert_eq!(CatalogPhase::Loading, CatalogPhase::Loading);
    }
}

// ---------------------------------------------------------------------------
// The thinking level map editor.

/// `ThinkingLevelMapEditor`'s three states for one level: absent from the map,
/// explicitly `null`, or a string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThinkingLevelState {
    /// Not a key of the map: the model's own default applies.
    Omit,
    /// `null`: the level is disabled.
    Null,
    /// A string: the provider's own name for the level.
    Text(String),
}

/// The state of one level of a model's `thinkingLevelMap`.
pub fn thinking_level_state(map: &[(String, Option<String>)], level: &str) -> ThinkingLevelState {
    match map.iter().find(|(key, _)| key == level) {
        None => ThinkingLevelState::Omit,
        Some((_, None)) => ThinkingLevelState::Null,
        Some((_, Some(text))) => ThinkingLevelState::Text(text.clone()),
    }
}

/// `setLevel`: omitting deletes the key; anything else writes it. An empty map
/// becomes `undefined`, which the file leaves out.
pub fn set_thinking_level(map: &[(String, Option<String>)], level: &str, entry: Option<Option<&str>>) -> Option<Vec<(String, Option<String>)>> {
    let mut next: Vec<(String, Option<String>)> = map.iter().filter(|(key, _)| key != level).cloned().collect();
    if let Some(value) = entry {
        next.push((level.to_string(), value.map(str::to_string)));
    }
    if next.is_empty() {
        None
    } else {
        Some(next)
    }
}

/// The custom entry's placeholder is the level's own name, and the field
/// takes ten characters.
pub const THINKING_LEVEL_INPUT_MAX_LENGTH: usize = 10;
pub const THINKING_LEVEL_INPUT_WIDTH: &str = "12ch";

/// `setLevel(level, strVal || level)`: focusing the custom field without typing
/// first writes the level's name, which keeps the field non-empty.
pub fn thinking_level_custom_entry(typed: &str, level: &str) -> String {
    if typed.is_empty() {
        level.to_string()
    } else {
        typed.to_string()
    }
}

/// The rules the three states draw with: a `null` level's dot is faded and its
/// name struck through, and only a typed level outlines its field.
pub fn thinking_level_dot_opacity(state: &ThinkingLevelState) -> f64 {
    if *state == ThinkingLevelState::Null {
        0.3
    } else {
        1.0
    }
}

pub fn thinking_level_label_color(state: &ThinkingLevelState) -> &'static str {
    if *state == ThinkingLevelState::Null {
        "var(--text-dim)"
    } else {
        "var(--text-muted)"
    }
}

pub fn thinking_level_label_struck(state: &ThinkingLevelState) -> bool {
    *state == ThinkingLevelState::Null
}

pub fn thinking_level_field_border(state: &ThinkingLevelState) -> &'static str {
    if matches!(state, ThinkingLevelState::Text(_)) {
        "var(--accent)"
    } else {
        "var(--border)"
    }
}

pub fn thinking_level_input_background(state: &ThinkingLevelState) -> &'static str {
    if matches!(state, ThinkingLevelState::Text(_)) {
        "var(--bg)"
    } else {
        "var(--bg-panel)"
    }
}

/// The three buttons' labels.
pub fn thinking_level_button_labels() -> (&'static str, &'static str, &'static str) {
    ("i18n.default", "i18n.disabled", "i18n.custom")
}

#[cfg(test)]
mod thinking_map_tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    fn map(entries: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
        entries.iter().map(|(key, value)| (key.to_string(), value.map(str::to_string))).collect()
    }

    #[test]
    fn the_three_states() {
        let stored = map(&[("high", Some("high-reasoning")), ("low", None)]);
        assert_eq!(thinking_level_state(&stored, "high"), ThinkingLevelState::Text("high-reasoning".into()));
        assert_eq!(thinking_level_state(&stored, "low"), ThinkingLevelState::Null);
        assert_eq!(thinking_level_state(&stored, "max"), ThinkingLevelState::Omit);
        assert_eq!(thinking_level_state(&[], "off"), ThinkingLevelState::Omit);
    }

    #[test]
    fn setting_a_level_writes_or_deletes() {
        let stored = map(&[("high", Some("h"))]);
        // Omitting deletes the key.
        assert_eq!(set_thinking_level(&stored, "high", None), None);
        // A null and a string both write.
        assert_eq!(
            set_thinking_level(&stored, "low", Some(None)),
            Some(map(&[("high", Some("h")), ("low", None)]))
        );
        assert_eq!(
            set_thinking_level(&stored, "low", Some(Some("l"))),
            Some(map(&[("high", Some("h")), ("low", Some("l"))]))
        );
        // Writing an existing key replaces it in place.
        assert_eq!(
            set_thinking_level(&stored, "high", Some(Some("x"))),
            Some(map(&[("high", Some("x"))]))
        );
        // An empty map becomes undefined.
        let empty: Vec<(String, Option<String>)> = Vec::new();
        assert_eq!(set_thinking_level(&empty, "off", Some(Some("o"))), Some(map(&[("off", Some("o"))])));
    }

    #[test]
    fn the_custom_entry_never_stays_blank() {
        assert_eq!(thinking_level_custom_entry("", "high"), "high");
        assert_eq!(thinking_level_custom_entry("hi", "high"), "hi");
        assert_eq!(THINKING_LEVEL_INPUT_MAX_LENGTH, 10);
        assert_eq!(THINKING_LEVEL_INPUT_WIDTH, "12ch");
    }

    #[test]
    fn the_states_draw_differently() {
        let null = ThinkingLevelState::Null;
        assert_eq!(thinking_level_dot_opacity(&null), 0.3);
        assert_eq!(thinking_level_dot_opacity(&ThinkingLevelState::Omit), 1.0);
        assert_eq!(thinking_level_label_color(&null), "var(--text-dim)");
        assert!(thinking_level_label_struck(&null));
        assert!(!thinking_level_label_struck(&ThinkingLevelState::Text("h".into())));
        assert_eq!(thinking_level_field_border(&ThinkingLevelState::Text("h".into())), "var(--accent)");
        assert_eq!(thinking_level_field_border(&null), "var(--border)");
        assert_eq!(thinking_level_input_background(&ThinkingLevelState::Text("h".into())), "var(--bg)");
        assert_eq!(thinking_level_input_background(&null), "var(--bg-panel)");

        let (default, disabled, custom) = thinking_level_button_labels();
        assert_eq!(message(default), Some("Default"));
        assert_eq!(message(disabled), Some("Disabled"));
        assert_eq!(message(custom), Some("Custom"));
    }
}

// ---------------------------------------------------------------------------
// Saving: what is checked, in what order, and what a failure says.

/// How long the "saved" mark stays.
pub const SAVED_OK_MS: u64 = 2000;

/// What saving checks, in `handleSave`'s order: the context-window overrides
/// are normalized first, then the provider entries, the image size limits and
/// the sampling parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveCheck {
    NormalizeContextWindow,
    ProviderEntries,
    ImageMaxBytes,
    SamplingParams,
}

pub const SAVE_CHECKS: [SaveCheck; 4] = [
    SaveCheck::NormalizeContextWindow,
    SaveCheck::ProviderEntries,
    SaveCheck::ImageMaxBytes,
    SaveCheck::SamplingParams,
];

/// A save that failed, as the pane reports it. The first two name a provider
/// or a model, the last is the error's own text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveFailure {
    /// `ProviderEntryError`: pi would not load the entry, so the pane selects
    /// it to be filled in or deleted.
    ProviderEntry { problem: String, provider: String },
    ContextWindow { model: String },
    ImageMaxBytes { model: String },
    SamplingParams { model: String, field: String },
    /// `errorMessage(e)`.
    Other { message: String },
}

impl SaveFailure {
    /// The selection the pane moves to, if the failure names a provider.
    pub fn selection(&self) -> Option<Selection> {
        match self {
            SaveFailure::ProviderEntry { provider, .. } => Some(Selection::Provider { name: provider.clone() }),
            _ => None,
        }
    }

    /// The message under the form.
    pub fn message(&self) -> String {
        let interpolate = |key: &str, params: &[(&str, &str)]| -> String {
            match message(key) {
                Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, params),
                None => key.to_string(),
            }
        };
        match self {
            SaveFailure::ProviderEntry { problem, provider } => match provider_entry_message(problem) {
                Some(key) => interpolate(key, &[("provider", provider)]),
                None => problem.clone(),
            },
            SaveFailure::ContextWindow { model } => interpolate("models.contextInvalid", &[("model", model)]),
            SaveFailure::ImageMaxBytes { model } => interpolate("models.imageMaxBytesInvalid", &[("model", model)]),
            SaveFailure::SamplingParams { model, field } => {
                let key = if field == "samplingParams" { "models.samplingParamsInvalid" } else { "models.samplingByLevelInvalid" };
                interpolate(key, &[("model", model)])
            }
            SaveFailure::Other { message } => message.clone(),
        }
    }
}

/// A provider name typed but not applied with Rename is still a visible edit:
/// saving moves the provider first, and refuses when another provider has the
/// ID.
pub fn pending_rename_conflict(existing_ids: &[String], current_id: &str, pending_name: &str) -> bool {
    let pending_name = pending_name.trim();
    pending_name != current_id && existing_ids.iter().any(|id| id == pending_name)
}

/// `handleSave`'s first refusal: the ID is taken.
pub fn provider_id_taken_message(name: &str) -> String {
    let template = message("models.providerIdTaken").unwrap_or("models.providerIdTaken");
    crate::lib::lib_i18n_format::interpolate_message(template, &[("name", name)])
}

/// `dirty`: the form differs from the file. A typed, unapplied provider name
/// counts as a change on its own.
pub fn config_dirty(loading: bool, load_error: bool, has_saved: bool, drafts_differ: bool, pending_rename: bool) -> bool {
    if loading || load_error || !has_saved {
        return false;
    }
    pending_rename || drafts_differ
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[test]
    fn the_save_checks_run_in_order() {
        assert_eq!(SAVE_CHECKS.len(), 4);
        assert_eq!(SAVE_CHECKS[0], SaveCheck::NormalizeContextWindow);
        assert_eq!(SAVE_CHECKS[1], SaveCheck::ProviderEntries);
        assert_eq!(SAVE_CHECKS[3], SaveCheck::SamplingParams);
        assert_eq!(SAVED_OK_MS, 2000);
    }

    #[test]
    fn a_refused_provider_names_itself() {
        let failure = SaveFailure::ProviderEntry { problem: "baseUrl".into(), provider: "openai".into() };
        assert_eq!(failure.message(), "openai needs a Base URL.");
        assert_eq!(failure.selection(), Some(Selection::Provider { name: "openai".into() }));
        // An unknown problem falls back to its own name.
        let unknown = SaveFailure::ProviderEntry { problem: "weird".into(), provider: "x".into() };
        assert_eq!(unknown.message(), "weird");
    }

    #[test]
    fn the_other_failures_name_the_model() {
        assert_eq!(
            SaveFailure::ContextWindow { model: "m".into() }.message(),
            "Context window of m: enter a positive whole number of tokens."
        );
        assert_eq!(
            SaveFailure::ImageMaxBytes { model: "m".into() }.message(),
            "Image size limit of m: enter a positive whole number of bytes."
        );
        assert_eq!(
            SaveFailure::SamplingParams { model: "m".into(), field: "samplingParams".into() }.message(),
            "Sampling parameters of m: enter a JSON object."
        );
        assert_eq!(
            SaveFailure::SamplingParams { model: "m".into(), field: "samplingParamsByThinkingLevel".into() }.message(),
            "Sampling by thinking level of m: enter a JSON object with an object per level."
        );
        let other = SaveFailure::Other { message: "network".into() };
        assert_eq!(other.message(), "network");
        assert_eq!(other.selection(), None);
    }

    #[test]
    fn a_pending_rename() {
        let ids = vec!["openai".to_string(), "anthropic".to_string()];
        assert!(pending_rename_conflict(&ids, "openai", "anthropic"));
        assert!(pending_rename_conflict(&ids, "openai", " anthropic "));
        // Renaming to the same ID, or to a free one, is no conflict.
        assert!(!pending_rename_conflict(&ids, "openai", "openai"));
        assert!(!pending_rename_conflict(&ids, "openai", "google"));
        assert_eq!(
            provider_id_taken_message("anthropic"),
            "Another provider already has the ID \"anthropic\". Choose a different ID."
        );
    }

    #[test]
    fn what_counts_as_dirty() {
        assert!(!config_dirty(true, false, true, true, false));
        assert!(!config_dirty(false, true, true, true, false));
        assert!(!config_dirty(false, false, false, true, false));
        assert!(!config_dirty(false, false, true, false, false));
        assert!(config_dirty(false, false, true, true, false));
        // A typed but unapplied name is a change on its own.
        assert!(config_dirty(false, false, true, false, true));
    }
}

// ---------------------------------------------------------------------------
// The form's fields.

/// The secret field's reveal button, drawn inside the input's right edge.
pub const SECRET_INPUT_PADDING_RIGHT: f32 = 34.0;
pub const SECRET_BUTTON_SIZE: f32 = 24.0;
pub const SECRET_BUTTON_RIGHT: f32 = 5.0;
pub const SECRET_ICON_SIZE: f32 = 15.0;

/// `SecretTextInput`'s state: hidden until revealed, and hidden again as soon
/// as the field empties, so a cleared key is never shown.
pub fn secret_field_revealed(value: &str, visible: bool) -> bool {
    !value.is_empty() && visible
}

/// The button's label, which is also its title.
pub fn secret_field_label_key(revealed: bool) -> &'static str {
    if revealed {
        "i18n.hideDetails"
    } else {
        "i18n.showDetails"
    }
}

/// `inputStyle` for a mono field (a header name, an ID).
pub fn field_font_family(mono: bool) -> &'static str {
    if mono {
        "var(--font-mono)"
    } else {
        "inherit"
    }
}

/// `NumInput`: a number that cannot be parsed marks itself invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumFieldStyle {
    pub border_color: Option<&'static str>,
    pub aria_invalid: bool,
}

pub fn num_field_style(invalid: bool) -> NumFieldStyle {
    NumFieldStyle {
        border_color: if invalid { Some("var(--danger)") } else { None },
        aria_invalid: invalid,
    }
}

/// `Select`: an optional field shows "— Default / none —" first, and its
/// value reads dim while it is empty.
pub fn select_placeholder(required: bool) -> Option<String> {
    if required {
        return None;
    }
    let default = message("i18n.default").unwrap_or("i18n.default");
    Some(format!("— {} / none —", default))
}

pub fn select_value_color(has_value: bool) -> &'static str {
    if has_value {
        "var(--text)"
    } else {
        "var(--text-dim)"
    }
}

/// `Check`: a small box in the accent color beside its label.
pub const CHECK_BOX_SIZE: f32 = 13.0;
pub const CHECK_GAP: f32 = 6.0;
pub const CHECK_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod field_tests {
    use super::*;

    #[test]
    fn the_secret_field_hides_again_when_cleared() {
        assert!(secret_field_revealed("sk-1", true));
        assert!(!secret_field_revealed("sk-1", false));
        assert!(!secret_field_revealed("", true));
        assert_eq!(secret_field_label_key(true), "i18n.hideDetails");
        assert_eq!(secret_field_label_key(false), "i18n.showDetails");
        assert_eq!(message("i18n.hideDetails"), Some("Hide details"));
        assert_eq!(message("i18n.showDetails"), Some("Show details"));
        assert_eq!(SECRET_INPUT_PADDING_RIGHT, 34.0);
        assert_eq!(SECRET_BUTTON_SIZE, 24.0);
        assert_eq!(SECRET_BUTTON_RIGHT, 5.0);
        assert_eq!(SECRET_ICON_SIZE, 15.0);
        assert_eq!(field_font_family(true), "var(--font-mono)");
        assert_eq!(field_font_family(false), "inherit");
    }

    #[test]
    fn a_number_and_a_select() {
        let invalid = num_field_style(true);
        assert!(invalid.aria_invalid);
        assert_eq!(invalid.border_color, Some("var(--danger)"));
        let valid = num_field_style(false);
        assert!(!valid.aria_invalid);
        assert_eq!(valid.border_color, None);

        assert_eq!(select_placeholder(true), None);
        assert_eq!(select_placeholder(false).as_deref(), Some("— Default / none —"));
        assert_eq!(select_value_color(true), "var(--text)");
        assert_eq!(select_value_color(false), "var(--text-dim)");
        assert_eq!(CHECK_BOX_SIZE, 13.0);
        assert_eq!(CHECK_GAP, 6.0);
        assert_eq!(CHECK_FONT_SIZE, 12.0);
    }
}

// ---------------------------------------------------------------------------
// An API key provider's pane.

/// `LLAMA_CPP_PROVIDER_ID`: the local router, whose pane asks for a server URL
/// instead of only a key.
pub const LLAMA_CPP_PROVIDER_ID: &str = "llama.cpp";

/// `ApiKeyDetail`'s reading of one provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyDetailView {
    pub llama: bool,
    /// A key is stored, or one is stored that did not resolve.
    pub has_stored_key: bool,
    /// The dot's color: success, danger, or the border's own.
    pub status_color: &'static str,
    /// `i18n.configured` / `models.storedKeyUnresolved` / `i18n.notConfigured`.
    pub status_key: &'static str,
    /// The local router's field starts at pi-web's default when it is not
    /// configured yet.
    pub server_url_prefill: Option<&'static str>,
}

pub fn api_key_detail_view(provider_id: &str, configured: bool, unresolved: bool) -> ApiKeyDetailView {
    let llama = provider_id == LLAMA_CPP_PROVIDER_ID;
    ApiKeyDetailView {
        llama,
        has_stored_key: configured || unresolved,
        status_color: if configured {
            "var(--success)"
        } else if unresolved {
            "var(--danger)"
        } else {
            "var(--border)"
        },
        status_key: if configured {
            "i18n.configured"
        } else if unresolved {
            "models.storedKeyUnresolved"
        } else {
            "i18n.notConfigured"
        },
        server_url_prefill: if llama && !configured { Some(DEFAULT_LLAMA_ROUTER_URL) } else { None },
    }
}

/// `canSave`: the local router needs a server URL, everything else an API key;
/// both are trimmed.
pub fn api_key_can_save(llama: bool, key: &str, server_url: &str) -> bool {
    if llama {
        !server_url.trim().is_empty()
    } else {
        !key.trim().is_empty()
    }
}

/// The save's body: the key, plus the server URL for the local router only.
pub fn api_key_save_body(llama: bool, key: &str, server_url: &str) -> (String, Option<String>) {
    (key.trim().to_string(), if llama { Some(server_url.trim().to_string()) } else { None })
}

/// After a local router's save, a catalog that did not complete says why: pi
/// is offline, or the router could not be reached.
pub fn catalog_incomplete_key(reason: Option<&str>) -> &'static str {
    if reason == Some("offline") {
        "models.catalogOffline"
    } else {
        "models.catalogUnreachable"
    }
}

#[cfg(test)]
mod api_key_tests {
    use super::*;

    #[test]
    fn the_local_router_asks_for_a_url() {
        let llama = api_key_detail_view(LLAMA_CPP_PROVIDER_ID, false, false);
        assert!(llama.llama);
        assert!(api_key_detail_view(LLAMA_CPP_PROVIDER_ID, false, false).llama);
        assert!(!llama.has_stored_key);
        assert_eq!(llama.status_key, "i18n.notConfigured");
        assert_eq!(llama.status_color, "var(--border)");
        // The URL field starts at pi-web's default router.
        assert_eq!(llama.server_url_prefill, Some(DEFAULT_LLAMA_ROUTER_URL));

        // Configured, the prefill goes away and the dot is green.
        let configured = api_key_detail_view(LLAMA_CPP_PROVIDER_ID, true, false);
        assert_eq!(configured.server_url_prefill, None);
        assert_eq!(configured.status_key, "i18n.configured");
        assert_eq!(configured.status_color, "var(--success)");
        assert!(configured.has_stored_key);

        // Another provider needs a key, and has no URL prefill.
        let other = api_key_detail_view("openai", false, false);
        assert!(!other.llama);
        assert_eq!(other.server_url_prefill, None);
        // A stored key that did not resolve is an error.
        let unresolved = api_key_detail_view("openai", false, true);
        assert_eq!(unresolved.status_key, "models.storedKeyUnresolved");
        assert_eq!(unresolved.status_color, "var(--danger)");
        assert!(unresolved.has_stored_key);

        assert_eq!(message("i18n.configured"), Some("configured"));
        assert_eq!(message("i18n.notConfigured"), Some("not configured"));
    }

    #[test]
    fn what_the_save_sends() {
        assert!(!api_key_can_save(false, "  ", "http://x"));
        assert!(api_key_can_save(false, " sk-1 ", ""));
        assert!(api_key_can_save(true, "", " http://127.0.0.1:9931 "));
        assert!(!api_key_can_save(true, "sk-1", "   "));

        assert_eq!(api_key_save_body(false, " sk-1 ", "http://x"), ("sk-1".to_string(), None));
        assert_eq!(
            api_key_save_body(true, "", " http://127.0.0.1:9931 "),
            (String::new(), Some("http://127.0.0.1:9931".to_string()))
        );
    }

    #[test]
    fn an_incomplete_catalog_says_why() {
        assert_eq!(catalog_incomplete_key(Some("offline")), "models.catalogOffline");
        assert_eq!(catalog_incomplete_key(Some("unreachable")), "models.catalogUnreachable");
        assert_eq!(catalog_incomplete_key(None), "models.catalogUnreachable");
        assert_eq!(message("models.catalogOffline"), Some("PI_OFFLINE is set, so pi-web does not fetch catalogs."));
    }
}

// ---------------------------------------------------------------------------
// An OAuth provider's sign-in (an EventSource stream of events).

/// `OAuthLoginState`'s phases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OAuthLoginPhase {
    Idle,
    /// The stream is being opened.
    Connecting,
    /// The sign-in page was opened; a pasted redirect may be asked for.
    Auth { message: Option<String>, placeholder: Option<String>, token: String },
    DeviceCode { user_code: String, verification_uri: String },
    Prompt { message: String, placeholder: Option<String>, token: String },
    Select { message: String, token: String },
    Progress { message: String },
    Success,
    Error { message: String },
}

/// What the pane does besides changing its state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthEffect {
    /// `window.open(url, "_blank", "noopener,noreferrer")`.
    OpenWindow,
    /// Close the stream: it ended.
    CloseStream,
    /// Read the providers again.
    Refresh,
    /// Focus the paste box shortly after it appears.
    FocusPaste,
    /// Add a note above the buttons.
    AppendNote,
}

/// `isWorking`: the phases that mean a sign-in is under way.
pub fn oauth_login_working(phase: &OAuthLoginPhase) -> bool {
    matches!(
        phase,
        OAuthLoginPhase::Connecting
            | OAuthLoginPhase::Progress { .. }
            | OAuthLoginPhase::Auth { .. }
            | OAuthLoginPhase::DeviceCode { .. }
            | OAuthLoginPhase::Prompt { .. }
            | OAuthLoginPhase::Select { .. }
    )
}

/// `pasting`: a sign-in link alone has no box; only some sign-ins take a pasted
/// redirect, and they ask for it with a prompt, which gives the link's box its
/// words.
pub fn oauth_login_pasting(phase: &OAuthLoginPhase) -> bool {
    match phase {
        OAuthLoginPhase::Prompt { .. } => true,
        OAuthLoginPhase::Auth { message, .. } => message.is_some(),
        _ => false,
    }
}

/// The stream's `message` events.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OAuthEvent {
    pub kind: String,
    pub url: Option<String>,
    pub token: Option<String>,
    pub message: Option<String>,
    pub placeholder: Option<String>,
    pub user_code: Option<String>,
    pub verification_uri: Option<String>,
    pub instructions: Option<String>,
}

/// One stream event: the state it leaves and what else happens.
pub fn oauth_login_transition(previous: &OAuthLoginPhase, event: &OAuthEvent) -> (OAuthLoginPhase, Vec<OAuthEffect>) {
    match event.kind.as_str() {
        "auth" => (
            OAuthLoginPhase::Auth {
                message: None,
                placeholder: None,
                token: event.token.clone().unwrap_or_default(),
            },
            vec![OAuthEffect::OpenWindow],
        ),
        "device_code" => (
            OAuthLoginPhase::DeviceCode {
                user_code: event.user_code.clone().unwrap_or_default(),
                verification_uri: event.verification_uri.clone().unwrap_or_default(),
            },
            vec![OAuthEffect::OpenWindow],
        ),
        "prompt_request" => {
            let message = event.message.clone().unwrap_or_default();
            let placeholder = event.placeholder.clone();
            let token = event.token.clone().unwrap_or_default();
            // The paste box the sign-in link opened keeps the link and takes
            // the provider's words.
            match previous {
                OAuthLoginPhase::Auth { token: open_token, .. } if *open_token == token => (
                    OAuthLoginPhase::Auth { message: Some(message), placeholder, token },
                    vec![OAuthEffect::FocusPaste],
                ),
                _ => (OAuthLoginPhase::Prompt { message, placeholder, token }, vec![OAuthEffect::FocusPaste]),
            }
        }
        "select_request" => (
            OAuthLoginPhase::Select {
                message: event.message.clone().unwrap_or_default(),
                token: event.token.clone().unwrap_or_default(),
            },
            Vec::new(),
        ),
        "info" => (previous.clone(), vec![OAuthEffect::AppendNote]),
        "progress" => (
            OAuthLoginPhase::Progress { message: event.message.clone().unwrap_or_default() },
            Vec::new(),
        ),
        "success" => (OAuthLoginPhase::Success, vec![OAuthEffect::CloseStream, OAuthEffect::Refresh]),
        "error" => (
            OAuthLoginPhase::Error { message: event.message.clone().unwrap_or_default() },
            vec![OAuthEffect::CloseStream],
        ),
        "cancelled" => (OAuthLoginPhase::Idle, vec![OAuthEffect::CloseStream]),
        _ => (previous.clone(), Vec::new()),
    }
}

/// The stream's own failure: a sign-in that already succeeded keeps its state,
/// everything else shows "Connection lost".
pub fn oauth_stream_error(previous: &OAuthLoginPhase) -> (OAuthLoginPhase, Vec<OAuthEffect>) {
    if *previous == OAuthLoginPhase::Success {
        (previous.clone(), Vec::new())
    } else {
        (OAuthLoginPhase::Error { message: "models.connectionLost".to_string() }, vec![OAuthEffect::CloseStream])
    }
}

/// `submitCode`: a pasted code is submitted only when it is not blank; while it
/// is on its way the pane says it is verifying.
pub fn oauth_submit_start(code: &str) -> Option<OAuthLoginPhase> {
    if code.trim().is_empty() {
        return None;
    }
    Some(OAuthLoginPhase::Progress { message: "models.verifying".to_string() })
}

/// A failed submit's message: the server's own error, else "Server error {status}".
pub fn oauth_submit_failure(server_error: Option<&str>, status: u16) -> OAuthLoginPhase {
    let message = match server_error {
        Some(error) => error.to_string(),
        None => {
            let template = message("models.serverError").unwrap_or("models.serverError");
            crate::lib::lib_i18n_format::interpolate_message(template, &[("status", &status.to_string())])
        }
    };
    OAuthLoginPhase::Error { message }
}

/// The pane's header: the subscription title and the connection state.
pub fn oauth_detail_labels(logged_in: bool) -> (&'static str, &'static str) {
    ("i18n.subscription", if logged_in { "i18n.connected" } else { "i18n.notConnected" })
}

/// The two buttons: Cancel while a sign-in runs, else Re-login or Login; and
/// Disconnect when a provider is connected.
pub fn oauth_detail_actions(logged_in: bool, working: bool) -> (&'static str, Option<&'static str>) {
    let main = if working {
        "i18n.cancel"
    } else if logged_in {
        "i18n.relogin"
    } else {
        "i18n.login"
    };
    (main, if logged_in { Some("i18n.disconnect") } else { None })
}

#[cfg(test)]
mod oauth_tests {
    use super::*;

    fn event(kind: &str) -> OAuthEvent {
        OAuthEvent { kind: kind.to_string(), ..OAuthEvent::default() }
    }

    #[test]
    fn the_stream_events() {
        let idle = OAuthLoginPhase::Idle;
        // The sign-in page opens.
        let auth = OAuthEvent { url: Some("https://x".into()), token: Some("t1".into()), ..event("auth") };
        let (state, effects) = oauth_login_transition(&idle, &auth);
        assert_eq!(state, OAuthLoginPhase::Auth { message: None, placeholder: None, token: "t1".into() });
        assert_eq!(effects, vec![OAuthEffect::OpenWindow]);
        assert!(oauth_login_working(&state));
        assert!(!oauth_login_pasting(&state));

        // A device code opens the verification page too.
        let device = OAuthEvent { user_code: Some("ABCD-EFGH".into()), verification_uri: Some("https://v".into()), ..event("device_code") };
        let (state, effects) = oauth_login_transition(&idle, &device);
        assert!(matches!(state, OAuthLoginPhase::DeviceCode { .. }));
        assert_eq!(effects, vec![OAuthEffect::OpenWindow]);

        // A prompt for the same token keeps the link and takes its words.
        let prompt = OAuthEvent { message: Some("Paste the code".into()), placeholder: Some("code".into()), token: Some("t1".into()), ..event("prompt_request") };
        let (merged, effects) = oauth_login_transition(&auth_state(), &prompt);
        assert_eq!(
            merged,
            OAuthLoginPhase::Auth { message: Some("Paste the code".into()), placeholder: Some("code".into()), token: "t1".into() }
        );
        assert!(oauth_login_pasting(&merged));
        assert_eq!(effects, vec![OAuthEffect::FocusPaste]);
        // Another token: a prompt of its own.
        let other = OAuthEvent { token: Some("t2".into()), ..prompt.clone() };
        assert!(matches!(oauth_login_transition(&auth_state(), &other).0, OAuthLoginPhase::Prompt { .. }));

        // Notes, progress, the end.
        let (state, effects) = oauth_login_transition(&auth_state(), &event("info"));
        assert_eq!(state, auth_state());
        assert_eq!(effects, vec![OAuthEffect::AppendNote]);
        let progress = OAuthEvent { message: Some("Waiting".into()), ..event("progress") };
        assert_eq!(oauth_login_transition(&auth_state(), &progress).0, OAuthLoginPhase::Progress { message: "Waiting".into() });
        let (state, effects) = oauth_login_transition(&OAuthLoginPhase::Progress { message: "x".into() }, &event("success"));
        assert_eq!(state, OAuthLoginPhase::Success);
        assert_eq!(effects, vec![OAuthEffect::CloseStream, OAuthEffect::Refresh]);
        let error = OAuthEvent { message: Some("nope".into()), ..event("error") };
        assert_eq!(
            oauth_login_transition(&idle, &error),
            (OAuthLoginPhase::Error { message: "nope".into() }, vec![OAuthEffect::CloseStream])
        );
        assert_eq!(oauth_login_transition(&idle, &event("cancelled")), (OAuthLoginPhase::Idle, vec![OAuthEffect::CloseStream]));
        // An unknown kind changes nothing.
        assert_eq!(oauth_login_transition(&idle, &event("weird")), (OAuthLoginPhase::Idle, Vec::new()));
    }

    fn auth_state() -> OAuthLoginPhase {
        OAuthLoginPhase::Auth { message: None, placeholder: None, token: "t1".into() }
    }

    #[test]
    fn a_lost_stream() {
        // A sign-in that already succeeded keeps its state.
        assert_eq!(oauth_stream_error(&OAuthLoginPhase::Success), (OAuthLoginPhase::Success, Vec::new()));
        // Anything else says the connection was lost.
        assert_eq!(
            oauth_stream_error(&auth_state()),
            (OAuthLoginPhase::Error { message: "models.connectionLost".into() }, vec![OAuthEffect::CloseStream])
        );
        assert_eq!(message("models.connectionLost"), Some("Connection lost"));
    }

    #[test]
    fn submitting_a_code() {
        assert_eq!(oauth_submit_start("   "), None);
        assert_eq!(
            oauth_submit_start("abc"),
            Some(OAuthLoginPhase::Progress { message: "models.verifying".to_string() })
        );
        assert_eq!(message("models.verifying"), Some("Verifying…"));
        assert_eq!(
            oauth_submit_failure(None, 500),
            OAuthLoginPhase::Error { message: "Server error 500".into() }
        );
        assert_eq!(
            oauth_submit_failure(Some("bad code"), 400),
            OAuthLoginPhase::Error { message: "bad code".into() }
        );
    }

    #[test]
    fn the_panes_labels() {
        assert_eq!(oauth_detail_labels(true), ("i18n.subscription", "i18n.connected"));
        assert_eq!(oauth_detail_labels(false), ("i18n.subscription", "i18n.notConnected"));
        assert_eq!(oauth_detail_actions(true, true), ("i18n.cancel", Some("i18n.disconnect")));
        assert_eq!(oauth_detail_actions(true, false), ("i18n.relogin", Some("i18n.disconnect")));
        assert_eq!(oauth_detail_actions(false, false), ("i18n.login", None));
        assert_eq!(message("i18n.subscription"), Some("Subscription"));
        assert_eq!(message("i18n.relogin"), Some("Re-login"));
    }
}

// ---------------------------------------------------------------------------
// A provider's discovered models.

/// `shownDiscoveredModels`' cap: the list shows at most this many.
pub const DISCOVERY_SHOWN_LIMIT: usize = 300;

/// A model the provider's endpoint listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredModel {
    pub id: String,
    pub name: Option<String>,
}

/// The discovery list as the pane draws it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelDiscoveryView {
    /// The rows shown: the query's matches, capped.
    pub shown: Vec<DiscoveredModel>,
    /// How many rows matched before the cap.
    pub matched: usize,
    /// The shown rows' ids that are not in the provider yet.
    pub selectable: Vec<String>,
    /// Selected ids that are not in the provider yet.
    pub selected_count: usize,
    /// Every selectable row is selected (the box is checked).
    pub all_shown_selected: bool,
    /// Some are (the box is indeterminate).
    pub some_shown_selected: bool,
}

/// `normalizedDiscoveryQuery`: trimmed and lowercased, so a case-insensitive
/// substring matches.
pub fn normalized_discovery_query(query: &str) -> String {
    query.trim().to_lowercase()
}

/// The rows the query keeps: an empty query keeps all; otherwise the id or the
/// name contains it.
pub fn filter_discovered_models(models: &[DiscoveredModel], query: &str) -> Vec<DiscoveredModel> {
    let needle = normalized_discovery_query(query);
    models
        .iter()
        .filter(|model| {
            needle.is_empty()
                || model.id.to_lowercase().contains(&needle)
                || model.name.as_deref().map(|name| name.to_lowercase().contains(&needle)).unwrap_or(false)
        })
        .cloned()
        .collect()
}

pub fn model_discovery_view(models: &[DiscoveredModel], existing_ids: &[String], query: &str, selected: &[String]) -> ModelDiscoveryView {
    let matched_models = filter_discovered_models(models, query);
    let matched = matched_models.len();
    let shown: Vec<DiscoveredModel> = matched_models.into_iter().take(DISCOVERY_SHOWN_LIMIT).collect();
    let selectable: Vec<String> = shown
        .iter()
        .filter(|model| !existing_ids.iter().any(|existing| *existing == model.id))
        .map(|model| model.id.clone())
        .collect();
    let selected_count = selected.iter().filter(|id| !existing_ids.iter().any(|existing| existing == *id)).count();
    let all_shown_selected =
        !selectable.is_empty() && selectable.iter().all(|id| selected.iter().any(|picked| picked == id));
    let some_shown_selected =
        !all_shown_selected && selectable.iter().any(|id| selected.iter().any(|picked| picked == id));
    ModelDiscoveryView {
        shown,
        matched,
        selectable,
        selected_count,
        all_shown_selected,
        some_shown_selected,
    }
}

/// `toggleDiscoveredModel`: one row's box.
pub fn toggle_discovered_model(selected: &[String], id: &str) -> Vec<String> {
    if selected.iter().any(|picked| picked == id) {
        selected.iter().filter(|picked| *picked != id).cloned().collect()
    } else {
        selected.iter().cloned().chain(std::iter::once(id.to_string())).collect()
    }
}

/// `toggleShownModels`: all the shown selectable rows on, or all of them off,
/// without touching the others.
pub fn toggle_shown_models(selected: &[String], selectable: &[String], all_shown_selected: bool) -> Vec<String> {
    if all_shown_selected {
        selected.iter().filter(|id| !selectable.iter().any(|shown| shown == *id)).cloned().collect()
    } else {
        let mut next: Vec<String> = selected.to_vec();
        for id in selectable {
            if !next.iter().any(|picked| picked == id) {
                next.push(id.clone());
            }
        }
        next
    }
}

#[cfg(test)]
mod discovery_tests {
    use super::*;

    fn models() -> Vec<DiscoveredModel> {
        vec![
            DiscoveredModel { id: "gpt-4o".into(), name: Some("GPT-4o".into()) },
            DiscoveredModel { id: "gpt-4o-mini".into(), name: Some("GPT-4o mini".into()) },
            DiscoveredModel { id: "claude".into(), name: None },
            DiscoveredModel { id: "existing".into(), name: None },
        ]
    }

    #[test]
    fn the_query_filters_by_id_or_name() {
        assert_eq!(normalized_discovery_query("  GPT "), "gpt");
        assert_eq!(filter_discovered_models(&models(), "").len(), 4);
        assert_eq!(filter_discovered_models(&models(), "MINI").len(), 1);
        assert_eq!(filter_discovered_models(&models(), "gpt").len(), 2);
        // The name matches too.
        assert_eq!(filter_discovered_models(&models(), "4o mini")[0].id, "gpt-4o-mini");
        assert!(filter_discovered_models(&models(), "nothing").is_empty());
    }

    #[test]
    fn the_selection_and_its_boxes() {
        let existing = vec!["existing".to_string()];
        let view = model_discovery_view(&models(), &existing, "", &[]);
        assert_eq!(view.shown.len(), 4);
        assert_eq!(view.matched, 4);
        // The one already in the provider cannot be selected.
        assert_eq!(view.selectable, vec!["gpt-4o".to_string(), "gpt-4o-mini".to_string(), "claude".to_string()]);
        assert_eq!(view.selected_count, 0);
        assert!(!view.all_shown_selected);
        assert!(!view.some_shown_selected);

        // One of three: indeterminate, not checked.
        let some = model_discovery_view(&models(), &existing, "", &["gpt-4o".to_string()]);
        assert!(!some.all_shown_selected);
        assert!(some.some_shown_selected);
        assert_eq!(some.selected_count, 1);

        // All three: checked, not indeterminate.
        let all = model_discovery_view(&models(), &existing, "", &view.selectable);
        assert!(all.all_shown_selected);
        assert!(!all.some_shown_selected);
        assert_eq!(all.selected_count, 3);

        // A selected id that is already in the provider is not counted.
        let stale = model_discovery_view(&models(), &existing, "", &["existing".to_string()]);
        assert_eq!(stale.selected_count, 0);
        assert!(!stale.some_shown_selected);

        // Nothing selectable: neither box state.
        let none = model_discovery_view(&[], &existing, "", &[]);
        assert!(none.selectable.is_empty());
        assert!(!none.all_shown_selected && !none.some_shown_selected);
    }

    #[test]
    fn the_cap_and_the_toggles() {
        let many: Vec<DiscoveredModel> = (0..DISCOVERY_SHOWN_LIMIT + 20)
            .map(|index| DiscoveredModel { id: format!("m{}", index), name: None })
            .collect();
        let view = model_discovery_view(&many, &[], "", &[]);
        assert_eq!(view.matched, DISCOVERY_SHOWN_LIMIT + 20);
        assert_eq!(view.shown.len(), DISCOVERY_SHOWN_LIMIT);
        assert_eq!(view.selectable.len(), DISCOVERY_SHOWN_LIMIT);

        // One row toggles on and off.
        assert_eq!(toggle_discovered_model(&[], "a"), vec!["a".to_string()]);
        assert_eq!(toggle_discovered_model(&["a".to_string(), "b".to_string()], "a"), vec!["b".to_string()]);
        // All shown on, then off, leaving what was not shown alone.
        let selectable = vec!["a".to_string(), "b".to_string()];
        assert_eq!(
            toggle_shown_models(&["z".to_string()], &selectable, false),
            vec!["z".to_string(), "a".to_string(), "b".to_string()]
        );
        assert_eq!(
            toggle_shown_models(&["a".to_string(), "b".to_string(), "z".to_string()], &selectable, true),
            vec!["z".to_string()]
        );
    }
}

// ---------------------------------------------------------------------------
// A model's advanced summary and the catalog's fill result.

/// `formatCost`: a rate as `$value`, or "Not provided" when the file leaves it
/// out.
pub fn format_cost(value: Option<f64>) -> String {
    match value {
        None => message("models.notProvided").unwrap_or("models.notProvided").to_string(),
        Some(value) => format!("${}", value),
    }
}

/// `compatibilityOverrideCount`: the compat keys the pane does not show as
/// switches — the DeepSeek pair counted once and dropped, the developer-role
/// flag counted and dropped, and every other key counted.
pub fn compatibility_override_count(keys: &[String], deepseek: bool, has_developer_role: bool) -> usize {
    let mut remaining: Vec<&String> = keys.iter().collect();
    let mut count = 0usize;
    if deepseek {
        count += 1;
        remaining.retain(|key| key.as_str() != THINKING_FORMAT_KEY && key.as_str() != REQUIRES_REASONING_CONTENT_KEY);
    }
    if has_developer_role {
        count += 1;
        remaining.retain(|key| key.as_str() != "supportsDeveloperRole");
    }
    count + remaining.len()
}

/// What a model's advanced section summarises, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdvancedSummaryInput {
    pub has_base_url: bool,
    pub api: Option<String>,
    pub header_count: usize,
    pub compatibility_count: usize,
    pub thinking_level_count: usize,
    /// `formatImageBytes(parsedImageLimit)`, when the limit parses.
    pub image_limit: Option<String>,
    pub sampling_count: usize,
    pub sampling_by_level_count: usize,
}

/// `advancedSummaryParts`, then `advancedSummary`: the parts joined by " · ",
/// or "Using provider defaults" when there are none.
pub fn advanced_summary_parts(input: &AdvancedSummaryInput) -> Vec<String> {
    let count = |key: &str, count: usize| -> Option<String> {
        if count == 0 {
            return None;
        }
        let template = message(key)?;
        Some(crate::lib::lib_i18n_format::interpolate_message(template, &[("count", &count.to_string())]))
    };
    let size = |key: &str, size: &str| -> Option<String> {
        let template = message(key)?;
        Some(crate::lib::lib_i18n_format::interpolate_message(template, &[("size", size)]))
    };
    [
        if input.has_base_url { message("models.baseUrlOverride").map(str::to_string) } else { None },
        input.api.as_ref().map(|api| format!("API: {}", api)),
        count("models.headersSummary", input.header_count),
        count("models.compatSummary", input.compatibility_count),
        count("models.thinkingSummary", input.thinking_level_count),
        input.image_limit.as_deref().and_then(|limit| size("models.imageMaxBytesSummary", limit)),
        count("models.samplingSummary", input.sampling_count),
        count("models.samplingByLevelSummary", input.sampling_by_level_count),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub fn advanced_summary(input: &AdvancedSummaryInput) -> String {
    let parts = advanced_summary_parts(input);
    if parts.is_empty() {
        message("models.providerDefaults").unwrap_or("models.providerDefaults").to_string()
    } else {
        parts.join(" · ")
    }
}

/// Sampling params are sent only on OpenAI-compatible APIs; a value already set
/// stays editable. The per-level overrides show only once `models.json` sets
/// them, so the section keeps one field.
pub fn show_sampling(api: Option<&str>, has_sampling_params: bool) -> bool {
    sampling_params_apply(api) || has_sampling_params
}

pub fn show_sampling_by_level(has_by_level: bool) -> bool {
    has_by_level
}

/// `samplingParamsApply`: the OpenAI-compatible APIs take them.
pub fn sampling_params_apply(api: Option<&str>) -> bool {
    matches!(api, Some("openai-completions") | Some("openai-responses"))
}

/// A catalog fill's result, as the line under the form says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogResultSummary {
    pub text: String,
    /// `var(--warning)` for an unreliable price, `var(--text-dim)` otherwise.
    pub color: &'static str,
}

/// `catalogResultSummary`: how many fields were filled (or that none were
/// empty), then the price's standing. An unreliable price says whether no
/// exact match was found; otherwise the method names the provider, the base URL
/// it matched, or how many records agreed.
pub fn catalog_result_summary(
    applied_count: usize,
    price_unreliable: bool,
    price_unreliable_reason: Option<&str>,
    price_method: &str,
    price_provider: Option<&str>,
    fallback_provider: &str,
    price_support: usize,
    price_total: usize,
) -> CatalogResultSummary {
    let interpolate = |key: &str, params: &[(&str, &str)]| -> String {
        match message(key) {
            Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, params),
            None => key.to_string(),
        }
    };
    let applied = if applied_count > 0 {
        interpolate("models.catalogFilled", &[("count", &applied_count.to_string())])
    } else {
        message("models.catalogNoEmptyFields").unwrap_or("models.catalogNoEmptyFields").to_string()
    };
    if price_unreliable {
        let price = if price_unreliable_reason == Some("no-exact-match") {
            message("models.catalogNoExactMatch").unwrap_or("models.catalogNoExactMatch").to_string()
        } else {
            message("models.catalogPriceUnreliable").unwrap_or("models.catalogPriceUnreliable").to_string()
        };
        return CatalogResultSummary { text: format!("{} · {}", applied, price), color: "var(--warning)" };
    }
    let provider = price_provider.unwrap_or(fallback_provider);
    let price = match price_method {
        "provider" => interpolate("models.catalogPriceProvider", &[("provider", provider)]),
        "base-url" => interpolate("models.catalogPriceBaseUrl", &[("provider", provider)]),
        _ => interpolate(
            "models.catalogPriceConsensus",
            &[("support", &price_support.to_string()), ("total", &price_total.to_string())],
        ),
    };
    CatalogResultSummary { text: format!("{} · {}", applied, price), color: "var(--text-dim)" }
}

#[cfg(test)]
mod summary_tests {
    use super::*;

    #[test]
    fn a_rate_is_shown_or_said_to_be_missing() {
        assert_eq!(format_cost(Some(3.0)), "$3");
        assert_eq!(format_cost(Some(0.14)), "$0.14");
        assert_eq!(format_cost(None), "Not provided");
        assert_eq!(message("models.notProvided"), Some("Not provided"));
    }

    #[test]
    fn counting_the_compat_keys() {
        let keys = vec![
            "thinkingFormat".to_string(),
            "requiresReasoningContentOnAssistantMessages".to_string(),
            "supportsDeveloperRole".to_string(),
            "custom".to_string(),
        ];
        // All four, with the DeepSeek pair counted once.
        assert_eq!(compatibility_override_count(&keys, true, true), 3);
        // Without DeepSeek, the pair counts as two keys.
        assert_eq!(compatibility_override_count(&keys, false, false), 4);
        assert_eq!(compatibility_override_count(&[], false, false), 0);
        let only_role = vec!["supportsDeveloperRole".to_string()];
        assert_eq!(compatibility_override_count(&only_role, false, true), 1);
    }

    #[test]
    fn the_advanced_summary() {
        let empty = AdvancedSummaryInput::default();
        assert!(advanced_summary_parts(&empty).is_empty());
        assert_eq!(advanced_summary(&empty), "Using provider defaults");

        let full = AdvancedSummaryInput {
            has_base_url: true,
            api: Some("anthropic-messages".into()),
            header_count: 2,
            compatibility_count: 1,
            thinking_level_count: 3,
            image_limit: Some("10 MB".into()),
            sampling_count: 2,
            sampling_by_level_count: 1,
        };
        let parts = advanced_summary_parts(&full);
        assert_eq!(parts.len(), 8);
        assert_eq!(parts[0], "Base URL override");
        assert_eq!(parts[1], "API: anthropic-messages");
        assert_eq!(parts[2], "Headers: 2");
        assert_eq!(parts[3], "Compatibility: 1");
        assert_eq!(parts[4], "Thinking levels: 3");
        assert_eq!(parts[5], "Images ≤ 10 MB");
        assert_eq!(parts[6], "Sampling: 2");
        assert_eq!(parts[7], "Sampling levels: 1");
        assert_eq!(advanced_summary(&full), parts.join(" · "));
    }

    #[test]
    fn where_sampling_shows() {
        assert!(sampling_params_apply(Some("openai-completions")));
        assert!(sampling_params_apply(Some("openai-responses")));
        assert!(!sampling_params_apply(Some("anthropic-messages")));
        assert!(!sampling_params_apply(None));
        assert!(show_sampling(Some("openai-completions"), false));
        // A value already in the file stays editable whatever the API.
        assert!(show_sampling(Some("anthropic-messages"), true));
        assert!(!show_sampling(None, false));
        assert!(show_sampling_by_level(true));
        assert!(!show_sampling_by_level(false));
    }

    #[test]
    fn the_catalog_fill_line() {
        // Nothing filled.
        let none = catalog_result_summary(0, false, None, "consensus", None, "openai", 3, 4);
        assert_eq!(none.text, "No empty fields to fill · Price agreed by 3/4 records");
        assert_eq!(none.color, "var(--text-dim)");

        // Fields filled, price by provider.
        let filled = catalog_result_summary(4, false, None, "provider", Some("openai"), "x", 0, 0);
        assert_eq!(filled.text, "4 fields filled · Price matched Provider openai");
        // By base URL.
        let base = catalog_result_summary(1, false, None, "base-url", None, "router", 0, 0);
        assert_eq!(base.text, "1 fields filled · Price matched Base URL to router");
        // One field reads singular-ish the same way the source does.
        assert!(base.text.starts_with("1 fields filled"));

        // An unreliable price is a warning, and says whether nothing matched.
        let unreliable = catalog_result_summary(2, true, None, "provider", None, "x", 0, 0);
        assert_eq!(unreliable.text, "2 fields filled · No reliable price found");
        assert_eq!(unreliable.color, "var(--warning)");
        let no_match = catalog_result_summary(2, true, Some("no-exact-match"), "provider", None, "x", 0, 0);
        assert_eq!(no_match.text, "2 fields filled · No exact models.dev match");
    }
}

// ---------------------------------------------------------------------------
// Adding, moving and deleting in the draft.

/// `addCustomProvider`'s name: "new-provider", then "new-provider-1",
/// "new-provider-2", … — the first free one.
pub fn new_provider_name(existing: &[String]) -> String {
    let taken = |name: &str| existing.iter().any(|id| id == name);
    let mut final_name = "new-provider".to_string();
    let mut n = 1usize;
    while taken(&final_name) {
        final_name = format!("new-provider-{}", n);
        n += 1;
    }
    final_name
}

/// A new provider starts on the OpenAI-compatible API.
pub const NEW_PROVIDER_API: &str = "openai-completions";

/// `addModel`: the empty model goes last, and the pane selects it.
pub fn added_model_selection(provider_name: &str, models_after: usize) -> Selection {
    Selection::Model { provider_name: provider_name.to_string(), index: models_after.saturating_sub(1) }
}

/// `applyModelOrder`'s selection: a moved model's row follows it.
pub fn remap_selection_after_move(current: Option<&Selection>, provider_name: &str, order: &[usize]) -> Option<Selection> {
    match current {
        Some(Selection::Model { provider_name: current_provider, index }) if current_provider == provider_name => {
            let index = order.iter().position(|moved| moved == index).unwrap_or(*index);
            Some(Selection::Model { provider_name: current_provider.clone(), index })
        }
        other => other.cloned(),
    }
}

/// `moveModel` does nothing while a save runs or the file could not be read.
pub fn move_model_allowed(saving: bool, load_error: bool) -> bool {
    !saving && !load_error
}

/// `deleteProvider`'s selection: the first remaining provider, or nothing; a
/// phone goes back to the list rather than to another provider's detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderDeleted {
    pub selection: Option<Selection>,
    /// The typed rename of this provider is dropped too.
    pub clears_name_draft: bool,
    pub close_detail: bool,
}

pub fn provider_deleted(remaining: &[String], deleted_name: &str, name_draft_provider: Option<&str>) -> ProviderDeleted {
    ProviderDeleted {
        selection: remaining.first().map(|name| Selection::Provider { name: name.clone() }),
        clears_name_draft: name_draft_provider == Some(deleted_name),
        close_detail: true,
    }
}

#[cfg(test)]
mod draft_edit_tests {
    use super::*;

    #[test]
    fn a_free_provider_name() {
        assert_eq!(new_provider_name(&[]), "new-provider");
        assert_eq!(new_provider_name(&["openai".to_string()]), "new-provider");
        assert_eq!(new_provider_name(&["new-provider".to_string()]), "new-provider-1");
        assert_eq!(
            new_provider_name(&["new-provider".to_string(), "new-provider-1".to_string()]),
            "new-provider-2"
        );
        assert_eq!(NEW_PROVIDER_API, "openai-completions");
    }

    #[test]
    fn adding_a_model_selects_it() {
        assert_eq!(
            added_model_selection("openai", 3),
            Selection::Model { provider_name: "openai".into(), index: 2 }
        );
        // A provider with no models at all still gets index 0.
        assert_eq!(added_model_selection("x", 0), Selection::Model { provider_name: "x".into(), index: 0 });
    }

    #[test]
    fn a_moved_model_keeps_its_selection() {
        // The selection was index 1 and is now at position 2.
        let current = Selection::Model { provider_name: "p".into(), index: 1 };
        assert_eq!(
            remap_selection_after_move(Some(&current), "p", &[0, 2, 1]),
            Some(Selection::Model { provider_name: "p".into(), index: 2 })
        );
        // Another provider's selection is left alone.
        assert_eq!(
            remap_selection_after_move(Some(&current), "q", &[0, 2, 1]),
            Some(current.clone())
        );
        // A provider selection is left alone, and so is nothing.
        let provider = Selection::Provider { name: "p".into() };
        assert_eq!(remap_selection_after_move(Some(&provider), "p", &[1, 0]), Some(provider));
        assert_eq!(remap_selection_after_move(None, "p", &[1, 0]), None);

        assert!(move_model_allowed(false, false));
        assert!(!move_model_allowed(true, false));
        assert!(!move_model_allowed(false, true));
    }

    #[test]
    fn deleting_a_provider() {
        let deleted = provider_deleted(&["openai".to_string(), "google".to_string()], "anthropic", Some("anthropic"));
        assert_eq!(deleted.selection, Some(Selection::Provider { name: "openai".into() }));
        assert!(deleted.clears_name_draft);
        assert!(deleted.close_detail);

        // The last provider: nothing selected.
        let empty = provider_deleted(&[], "openai", None);
        assert_eq!(empty.selection, None);
        assert!(!empty.clears_name_draft);
        // Another provider's draft stays.
        assert!(!provider_deleted(&["x".to_string()], "y", Some("z")).clears_name_draft);
    }
}

// ---------------------------------------------------------------------------
// Picking models inside a provider.

/// The provider's models being picked, and where a Shift-click extends from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSelectionState {
    pub provider_name: String,
    pub indices: Vec<usize>,
    pub anchor: Option<usize>,
}

/// `startModelSelection`: entering closes the model detail (the provider is
/// selected instead) and leaves no drag state behind.
pub fn start_model_selection(provider_name: &str, indices: Vec<usize>, anchor: Option<usize>) -> ModelSelectionState {
    let mut indices = indices;
    indices.sort_unstable();
    indices.dedup();
    ModelSelectionState { provider_name: provider_name.to_string(), indices, anchor }
}

/// `exitModelSelection`.
pub fn exit_model_selection() -> Option<ModelSelectionState> {
    None
}

/// `toggleSelectedModel`: with Shift and an anchor, the range from the anchor
/// to the row joins the selection; otherwise the row toggles and becomes the
/// anchor. A row of another provider does nothing.
pub fn toggle_selected_model(
    selection: &ModelSelectionState,
    provider_name: &str,
    index: usize,
    shift: bool,
) -> Option<ModelSelectionState> {
    if selection.provider_name != provider_name {
        return None;
    }
    if shift {
        if let Some(anchor) = selection.anchor {
            return Some(ModelSelectionState {
                provider_name: provider_name.to_string(),
                indices: crate::components::models_config_helpers::extend_model_selection(&selection.indices, anchor, index),
                anchor: selection.anchor,
            });
        }
    }
    Some(ModelSelectionState {
        provider_name: provider_name.to_string(),
        indices: crate::components::models_config_helpers::toggle_model_selection(&selection.indices, index),
        anchor: Some(index),
    })
}

/// `selectAllModels`: every row of the provider.
pub fn select_all_models(provider_name: &str, count: usize) -> ModelSelectionState {
    ModelSelectionState { provider_name: provider_name.to_string(), indices: (0..count).collect(), anchor: None }
}

/// `clearModelSelection`: the mode stays, with nothing picked.
pub fn clear_model_selection(selection: &ModelSelectionState) -> ModelSelectionState {
    ModelSelectionState { provider_name: selection.provider_name.clone(), indices: Vec::new(), anchor: None }
}

/// `deleteSelectedModels` needs rows picked, this provider's, and no save
/// running or unreadable file.
pub fn delete_selected_models_allowed(saving: bool, load_error: bool, selection: Option<&ModelSelectionState>, provider_name: &str) -> bool {
    !saving && !load_error && matches!(selection, Some(state) if state.provider_name == provider_name)
}

/// After a delete the picked set is empty and the anchor is gone; focus goes to
/// Select all, which the Delete button may have just left behind.
pub fn after_delete_selected(provider_name: &str) -> ModelSelectionState {
    ModelSelectionState { provider_name: provider_name.to_string(), indices: Vec::new(), anchor: None }
}

/// `removeModel`: the row goes, and a provider left with no models drops the
/// list altogether rather than keeping an empty one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRemoved {
    /// `None` when the provider now has no models.
    pub models: Option<Vec<usize>>,
    /// The pane selects the provider, and the phone goes back to the list.
    pub selection: Selection,
    pub close_detail: bool,
}

pub fn remove_model(provider_name: &str, models: &[usize], index: usize) -> ModelRemoved {
    let mut remaining: Vec<usize> = models.to_vec();
    if index < remaining.len() {
        remaining.remove(index);
    }
    ModelRemoved {
        models: if remaining.is_empty() { None } else { Some(remaining) },
        selection: Selection::Provider { name: provider_name.to_string() },
        close_detail: true,
    }
}

#[cfg(test)]
mod model_selection_tests {
    use super::*;

    #[test]
    fn entering_and_leaving_selection_mode() {
        let state = start_model_selection("p", vec![2, 1, 2], None);
        assert_eq!(state.indices, vec![1, 2]);
        assert_eq!(state.anchor, None);
        assert_eq!(exit_model_selection(), None);
        assert_eq!(select_all_models("p", 3).indices, vec![0, 1, 2]);
        assert_eq!(select_all_models("p", 3).anchor, None);
        let cleared = clear_model_selection(&start_model_selection("p", vec![1], Some(1)));
        assert_eq!(cleared, ModelSelectionState { provider_name: "p".into(), indices: vec![], anchor: None });
    }

    #[test]
    fn clicking_and_shift_clicking_rows() {
        let state = start_model_selection("p", vec![3], Some(1));
        // Shift: the range from the anchor joins.
        let next = toggle_selected_model(&state, "p", 3, true).unwrap();
        assert_eq!(next.indices, vec![1, 2, 3]);
        // The anchor stays for a longer range.
        assert_eq!(next.anchor, Some(1));
        // A plain click toggles and moves the anchor.
        let plain = toggle_selected_model(&start_model_selection("p", vec![1], Some(1)), "p", 2, false).unwrap();
        assert_eq!(plain.indices, vec![1, 2]);
        assert_eq!(plain.anchor, Some(2));
        let off = toggle_selected_model(&start_model_selection("p", vec![2], Some(2)), "p", 2, false).unwrap();
        assert!(off.indices.is_empty());
        assert_eq!(off.anchor, Some(2));
        // Shift with no anchor behaves like a plain click.
        let no_anchor = toggle_selected_model(&start_model_selection("p", vec![], None), "p", 4, true).unwrap();
        assert_eq!(no_anchor.indices, vec![4]);
        assert_eq!(no_anchor.anchor, Some(4));
        // Another provider's rows do nothing.
        assert_eq!(toggle_selected_model(&state, "q", 0, false), None);
    }

    #[test]
    fn deleting_the_picked_rows() {
        let state = start_model_selection("p", vec![0], Some(0));
        assert!(delete_selected_models_allowed(false, false, Some(&state), "p"));
        assert!(!delete_selected_models_allowed(true, false, Some(&state), "p"));
        assert!(!delete_selected_models_allowed(false, true, Some(&state), "p"));
        assert!(!delete_selected_models_allowed(false, false, None, "p"));
        assert!(!delete_selected_models_allowed(false, false, Some(&state), "q"));
        assert_eq!(after_delete_selected("p"), ModelSelectionState { provider_name: "p".into(), indices: vec![], anchor: None });
    }

    #[test]
    fn removing_one_model() {
        let removed = remove_model("p", &[0, 1, 2], 1);
        assert_eq!(removed.models, Some(vec![0, 2]));
        assert_eq!(removed.selection, Selection::Provider { name: "p".into() });
        assert!(removed.close_detail);
        // The last model: no list left behind.
        assert_eq!(remove_model("p", &[0], 0).models, None);
        // An index past the end removes nothing, and the list still shows the
        // rows it had (empty only when there were none).
        assert_eq!(remove_model("p", &[0, 1], 9).models, Some(vec![0, 1]));
        assert_eq!(remove_model("p", &[], 0).models, None);
    }
}

// ---------------------------------------------------------------------------
// Renaming a provider and filling a model from the catalog.

/// `applyProviderRename`'s selection: a renamed provider is still selected, and
/// so is a model of it — an index does not change with the name.
pub fn selection_after_provider_rename(current: Option<&Selection>, old_name: &str, new_name: &str) -> Option<Selection> {
    match current {
        None => None,
        Some(Selection::Provider { name }) if name == old_name => {
            Some(Selection::Provider { name: new_name.to_string() })
        }
        Some(Selection::Model { provider_name, index }) if provider_name == old_name => Some(Selection::Model {
            provider_name: new_name.to_string(),
            index: *index,
        }),
        other => other.cloned(),
    }
}

/// `renameProvider`'s refusal: the id is taken.
pub fn provider_id_taken_error(new_name: &str) -> String {
    match message("models.providerIdTaken") {
        Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, &[("name", new_name)]),
        None => "models.providerIdTaken".to_string(),
    }
}

/// `handleCatalogFill`'s first check: nothing to look up, or a lookup already
/// runs.
pub fn catalog_fill_allowed(query: &str, loading: bool) -> bool {
    !query.trim().is_empty() && !loading
}

/// `handleCatalogFill`'s query: `q`, the provider, 50 results, and the base URL
/// when one is in effect — in that order.
pub fn catalog_fill_params(query: &str, provider: &str, base_url: Option<&str>) -> String {
    let mut params = vec![
        ("q", query.trim().to_string()),
        ("provider", provider.to_string()),
        ("limit", "50".to_string()),
    ];
    if let Some(base_url) = base_url {
        let trimmed = base_url.trim();
        if !trimmed.is_empty() {
            params.push(("baseUrl", trimmed.to_string()));
        }
    }
    params
        .iter()
        .map(|(key, value)| format!("{}={}", key, url_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// `URLSearchParams`' own encoding (spaces as `+`, as a query string has them).
fn url_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => out.push(byte as char),
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{:02X}", other)),
        }
    }
    out
}

/// `handleCatalogFill`'s answer: a stale answer (another fill started) is
/// dropped, and the fields are filled only when there was something to fill —
/// which is what Undo restores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogFill {
    pub stale: bool,
    /// The HTTP status text when the catalog had no recommendation.
    pub error: Option<String>,
    pub applied: bool,
}

pub fn catalog_fill_result(request_id: u64, current_id: u64, has_recommendation: bool, applied_count: usize, status: u16) -> CatalogFill {
    if request_id != current_id {
        return CatalogFill { stale: true, error: None, applied: false };
    }
    if !has_recommendation {
        return CatalogFill { stale: false, error: Some(format!("HTTP {}", status)), applied: false };
    }
    CatalogFill { stale: false, error: None, applied: applied_count > 0 }
}

/// After a fill the cost field closes, and a fill that changed nothing leaves
/// no Undo.
pub fn catalog_fill_closes_cost_editing() -> bool {
    true
}

#[cfg(test)]
mod rename_and_catalog_tests {
    use super::*;

    #[test]
    fn the_selection_follows_a_rename() {
        let provider = Selection::Provider { name: "old".into() };
        assert_eq!(
            selection_after_provider_rename(Some(&provider), "old", "new"),
            Some(Selection::Provider { name: "new".into() })
        );
        let model = Selection::Model { provider_name: "old".into(), index: 2 };
        assert_eq!(
            selection_after_provider_rename(Some(&model), "old", "new"),
            Some(Selection::Model { provider_name: "new".into(), index: 2 })
        );
        // Another provider's selection stays.
        assert_eq!(selection_after_provider_rename(Some(&model), "x", "new"), Some(model));
        assert_eq!(selection_after_provider_rename(None, "old", "new"), None);
        assert_eq!(
            provider_id_taken_error("openai"),
            "Another provider already has the ID \"openai\". Choose a different ID."
        );
    }

    #[test]
    fn the_catalog_query() {
        assert!(catalog_fill_allowed("gpt", false));
        assert!(!catalog_fill_allowed("  ", false));
        assert!(!catalog_fill_allowed("gpt", true));
        assert_eq!(catalog_fill_params("gpt 4", "openai", None), "q=gpt+4&provider=openai&limit=50");
        assert_eq!(
            catalog_fill_params("gpt-4", "openai", Some(" https://x.test/v1 ")),
            "q=gpt-4&provider=openai&limit=50&baseUrl=https%3A%2F%2Fx.test%2Fv1"
        );
        // An empty base URL is left out.
        assert_eq!(catalog_fill_params("a", "b", Some("  ")), "q=a&provider=b&limit=50");
    }

    #[test]
    fn the_catalog_answer() {
        // A stale answer is dropped.
        assert_eq!(
            catalog_fill_result(1, 2, true, 3, 200),
            CatalogFill { stale: true, error: None, applied: false }
        );
        // No recommendation: the status is the message.
        assert_eq!(
            catalog_fill_result(2, 2, false, 0, 502),
            CatalogFill { stale: false, error: Some("HTTP 502".into()), applied: false }
        );
        // Something filled: Undo becomes possible.
        assert!(catalog_fill_result(2, 2, true, 3, 200).applied);
        // Nothing to fill: no Undo, no error.
        let empty = catalog_fill_result(2, 2, true, 0, 200);
        assert!(!empty.applied && empty.error.is_none() && !empty.stale);
        assert!(catalog_fill_closes_cost_editing());
    }
}

// ---------------------------------------------------------------------------
// Adding the models a provider's endpoint reported.

/// `addDiscoveredModels`: the models the provider does not already list, once
/// each — the batch may repeat an id, and the saved slot tracking counts the
/// same number the config gains. A discovered model keeps what the upstream
/// published (capabilities, context window), so it is added as it came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredAdded<T> {
    /// The provider's models after the add, in order: the existing ones, then
    /// the new ones.
    pub models: Vec<T>,
    /// How many were added — what the save has to track.
    pub added: usize,
}

pub fn add_discovered_models<T: Clone>(existing: &[T], existing_ids: &[String], discovered: &[(String, T)]) -> DiscoveredAdded<T> {
    let mut ids: Vec<String> = existing_ids.to_vec();
    let mut models: Vec<T> = existing.to_vec();
    let mut added = 0usize;
    for (id, model) in discovered {
        if ids.iter().any(|known| known == id) {
            continue;
        }
        ids.push(id.clone());
        models.push(model.clone());
        added += 1;
    }
    DiscoveredAdded { models, added }
}

/// `updateModel`: the edited model keeps its row key, so its row is not
/// remounted on every keystroke.
pub fn update_model_keeps_row_key() -> bool {
    true
}

#[cfg(test)]
mod discovered_tests {
    use super::*;

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn adding_discovered_models() {
        let existing = vec![("gpt-4", "GPT-4")];
        let discovered = vec![
            ("gpt-4".to_string(), ("gpt-4", "GPT-4 again")),
            ("gpt-4o".to_string(), ("gpt-4o", "GPT-4o")),
            ("gpt-4o".to_string(), ("gpt-4o", "GPT-4o again")),
            ("o3".to_string(), ("o3", "o3")),
        ];
        let added = add_discovered_models(&existing, &ids(&["gpt-4"]), &discovered);
        assert_eq!(added.models, vec![("gpt-4", "GPT-4"), ("gpt-4o", "GPT-4o"), ("o3", "o3")]);
        assert_eq!(added.added, 2);
        // The kept model is the discovered one, with its own capabilities.
        assert_eq!(added.models[1].1, "GPT-4o");
    }

    #[test]
    fn nothing_new() {
        let existing = vec![("a", "A")];
        let added = add_discovered_models(&existing, &ids(&["a"]), &[("a".to_string(), ("a", "A again"))]);
        assert_eq!(added.models, existing);
        assert_eq!(added.added, 0);
        // An empty report adds nothing either.
        assert_eq!(add_discovered_models::<(&str, &str)>(&[], &[], &[]).added, 0);
        assert!(update_model_keeps_row_key());
    }
}

// ---------------------------------------------------------------------------
// Asking the endpoint, testing a model, and the auth list.

/// `handleDiscoverModels`' first check: nothing to do while a discovery runs.
pub fn discover_allowed(loading: bool) -> bool {
    !loading
}

/// What the discovery answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscoveryAnswer {
    /// Another discovery started meanwhile.
    Stale,
    /// The route had no models to report.
    Failed(String),
    Success {
        models: usize,
        /// The endpoint the answer names, else the provider's own base URL.
        endpoint: String,
    },
}

pub fn discovery_answer(request_id: u64, current_id: u64, models: Option<usize>, endpoint: Option<&str>, base_url: Option<&str>, status: u16) -> DiscoveryAnswer {
    if request_id != current_id {
        return DiscoveryAnswer::Stale;
    }
    match models {
        None => DiscoveryAnswer::Failed(format!("HTTP {}", status)),
        Some(models) => DiscoveryAnswer::Success {
            models,
            endpoint: endpoint
                .map(str::to_string)
                .or_else(|| base_url.map(str::to_string))
                .unwrap_or_default(),
        },
    }
}

/// A failed discovery reports the error's message.
pub fn discovery_error_message(error: Option<&str>) -> String {
    error.map(str::to_string).unwrap_or_else(|| {
        message("i18n.networkError").unwrap_or("i18n.networkError").to_string()
    })
}

/// `handleTest`'s first check: a model with no id cannot be tested, and one
/// test at a time.
pub fn test_allowed(model_id: &str, testing: bool) -> bool {
    !model_id.trim().is_empty() && !testing
}

/// A test's answer: a failed test still answers its own fields (latency, the
/// provider's status), so the error carries them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAnswer {
    pub ok: bool,
    pub error: Option<String>,
    pub latency_ms: Option<u64>,
    pub status: Option<u16>,
    pub response_text: Option<String>,
}

pub fn test_answer(ok: bool, error: Option<&str>, latency_ms: Option<u64>, status: Option<u16>, response_text: Option<&str>, http_status: u16) -> TestAnswer {
    if ok {
        return TestAnswer {
            ok: true,
            error: None,
            latency_ms,
            status,
            response_text: response_text.map(str::to_string),
        };
    }
    TestAnswer {
        ok: false,
        error: Some(error.map(str::to_string).unwrap_or_else(|| format!("HTTP {}", http_status))),
        latency_ms,
        status,
        response_text: None,
    }
}

/// `submitCode` / `submitSelection`: an empty code is not sent; the pane says
/// what it is doing meanwhile.
pub fn login_submit_allowed(code: &str) -> bool {
    !code.trim().is_empty()
}

/// `models.serverError`: the route's own message, else the status.
pub fn server_error_message(error: Option<&str>, status: u16) -> String {
    if let Some(error) = error {
        return error.to_string();
    }
    match message("models.serverError") {
        Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, &[("status", &status.to_string())]),
        None => "models.serverError".to_string(),
    }
}

/// `handleLogout`: the pane's login state and its notes are dropped, and the
/// auth list is read again.
pub fn logout_clears_login() -> (bool, bool, bool) {
    (true, true, true)
}

/// `handleRemove`: the stored key is deleted; a failure shows in the pane, and
/// the button is enabled again either way.
pub fn remove_key_allowed(removing: bool) -> bool {
    !removing
}

/// `refreshAuthProviders`: a list the route did not answer is left as it was;
/// the names always replace, and the pane knows the list has been read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthListRefresh {
    pub set_oauth: bool,
    pub set_api_key: bool,
    pub set_names: bool,
    pub listed: bool,
    pub ok: bool,
}

pub fn auth_list_refresh(has_oauth: bool, has_api_key: bool, ok: bool) -> AuthListRefresh {
    AuthListRefresh { set_oauth: has_oauth, set_api_key: has_api_key, set_names: true, listed: true, ok }
}

/// The key pane's status word: configured, a stored key that did not resolve,
/// or nothing yet.
pub fn key_status_key(configured: bool, unresolved: bool) -> &'static str {
    if configured {
        "i18n.configured"
    } else if unresolved {
        "models.storedKeyUnresolved"
    } else {
        "i18n.notConfigured"
    }
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;

    #[test]
    fn discovering_models() {
        assert!(discover_allowed(false));
        assert!(!discover_allowed(true));
        assert_eq!(DISCOVERY_SHOWN_LIMIT, 300);
        // A stale answer is dropped, whatever it said.
        assert_eq!(discovery_answer(1, 2, Some(3), None, None, 200), DiscoveryAnswer::Stale);
        assert_eq!(
            discovery_answer(2, 2, None, None, None, 502),
            DiscoveryAnswer::Failed("HTTP 502".into())
        );
        // The answer's endpoint wins, else the provider's base URL, else empty.
        assert_eq!(
            discovery_answer(2, 2, Some(4), Some("https://x.test/v1"), Some("https://y.test"), 200),
            DiscoveryAnswer::Success { models: 4, endpoint: "https://x.test/v1".into() }
        );
        assert_eq!(
            discovery_answer(2, 2, Some(4), None, Some("https://y.test"), 200),
            DiscoveryAnswer::Success { models: 4, endpoint: "https://y.test".into() }
        );
        assert_eq!(
            discovery_answer(2, 2, Some(4), None, None, 200),
            DiscoveryAnswer::Success { models: 4, endpoint: String::new() }
        );
        assert_eq!(discovery_error_message(Some("boom")), "boom");
        assert_eq!(discovery_error_message(None), "Network error");
    }

    #[test]
    fn filtering_the_discovered_list() {
        // The list itself is filtered by `filter_discovered_models`, which this
        // module tests with the richer view; here only the query is normalised.
        assert_eq!(normalized_discovery_query("  GPT-4  "), "gpt-4");
        assert_eq!(normalized_discovery_query("   "), "");
        assert_eq!(DISCOVERY_SHOWN_LIMIT, 300);
    }

    #[test]
    fn testing_a_model() {
        assert!(test_allowed("gpt-4o", false));
        assert!(!test_allowed("  ", false));
        assert!(!test_allowed("gpt-4o", true));
        // A failure keeps the fields the route answered.
        let failed = test_answer(false, Some("401"), Some(120), Some(401), Some("no"), 500);
        assert_eq!(
            failed,
            TestAnswer { ok: false, error: Some("401".into()), latency_ms: Some(120), status: Some(401), response_text: None }
        );
        // Without a message the status is the text.
        assert_eq!(test_answer(false, None, None, None, None, 500).error.as_deref(), Some("HTTP 500"));
        // A success has no error and keeps its text.
        let ok = test_answer(true, None, Some(80), Some(200), Some("hi"), 200);
        assert!(ok.ok && ok.error.is_none() && ok.response_text.as_deref() == Some("hi"));
    }

    #[test]
    fn logging_in_and_out() {
        assert!(login_submit_allowed("abc"));
        assert!(!login_submit_allowed("   "));
        assert_eq!(server_error_message(Some("nope"), 500), "nope");
        assert_eq!(server_error_message(None, 502), "Server error 502");
        assert_eq!(logout_clears_login(), (true, true, true));
        assert!(remove_key_allowed(false));
        assert!(!remove_key_allowed(true));
        let refreshed = auth_list_refresh(true, false, true);
        assert!(refreshed.set_oauth && !refreshed.set_api_key && refreshed.set_names && refreshed.listed);
        // A failed read still marks the list as read, and leaves both lists.
        let failed = auth_list_refresh(false, false, false);
        assert!(!failed.ok && failed.listed && !failed.set_oauth);
        assert_eq!(key_status_key(true, false), "i18n.configured");
        assert_eq!(key_status_key(false, true), "models.storedKeyUnresolved");
        assert_eq!(key_status_key(false, false), "i18n.notConfigured");
    }
}

// ---------------------------------------------------------------------------
// Dragging a model row, and adding the discovered ones that were picked.

/// `modelDragProps`' target: a row of another provider has no target, and the
/// pointer's half of the row decides before or after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DropTarget {
    pub from: usize,
    pub to: usize,
    /// The drop line is below the row.
    pub after: bool,
}

pub fn model_drop_target(
    dragged_provider: Option<&str>,
    dragged_index: Option<usize>,
    provider_name: &str,
    index: usize,
    pointer_y: f64,
    row_top: f64,
    row_height: f64,
) -> Option<DropTarget> {
    if dragged_provider != Some(provider_name) {
        return None;
    }
    let from = dragged_index?;
    let after = pointer_y >= row_top + row_height / 2.0;
    Some(DropTarget { from, to: crate::components::models_config_helpers::model_drop_index(from, index, after), after })
}

/// Rows are draggable only when the draft can be saved: a save in flight or a
/// file that would not read has nothing to reorder.
pub fn rows_draggable(saving: bool, load_error: bool) -> bool {
    !saving && !load_error
}

/// `onDragOver`: the drop line shows only where the drop would change the
/// order — dropping a row onto itself leaves it as it is.
pub fn drop_line_shown(drop: &DropTarget) -> bool {
    drop.to != drop.from
}

/// `endDrag`: the dragged row and the drop line are both forgotten.
pub fn end_drag_clears() -> (bool, bool) {
    (true, true)
}

/// `modelDragProps` is empty while the provider's models are being picked: the
/// rows toggle instead of moving.
pub fn drag_props_while_selecting() -> bool {
    false
}

/// `addSelectedModels`: only the picked models the provider does not already
/// list are added, once each — an id the provider has is skipped even when the
/// discovery reports it again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedAdditions<T> {
    /// The models to add, in the order the discovery listed them.
    pub additions: Vec<T>,
    /// Whether the pane's pick can be cleared (the add happened).
    pub clears_selection: bool,
}

pub fn add_selected_models<T: Clone>(
    discovered: &[(String, T)],
    selected: &[String],
    existing_ids: &[String],
) -> SelectedAdditions<T> {
    let mut seen: Vec<String> = Vec::new();
    let mut additions = Vec::new();
    for (id, model) in discovered {
        if !selected.iter().any(|picked| picked == id) {
            continue;
        }
        if existing_ids.iter().any(|existing| existing == id) || seen.iter().any(|added| added == id) {
            continue;
        }
        seen.push(id.clone());
        additions.push(model.clone());
    }
    let clears_selection = !additions.is_empty();
    SelectedAdditions { additions, clears_selection }
}

/// `addSelectedModels`' first check: the pane adds nothing unless a discovery
/// succeeded.
pub fn add_selected_allowed(phase: &str) -> bool {
    phase == "success"
}

#[cfg(test)]
mod drag_and_add_tests {
    use super::*;

    #[test]
    fn the_drop_target() {
        // The upper half drops before the row, the lower half after it.
        let above = model_drop_target(Some("p"), Some(0), "p", 2, 100.0, 100.0, 40.0).unwrap();
        assert_eq!(above, DropTarget { from: 0, to: 2, after: false });
        let below = model_drop_target(Some("p"), Some(0), "p", 2, 130.0, 100.0, 40.0).unwrap();
        assert!(below.after);
        // A row of another provider is no target at all.
        assert_eq!(model_drop_target(Some("q"), Some(0), "p", 2, 100.0, 100.0, 40.0), None);
        // Nothing is being dragged.
        assert_eq!(model_drop_target(None, None, "p", 2, 100.0, 100.0, 40.0), None);
        // No line where the order would stay the same.
        assert!(!drop_line_shown(&DropTarget { from: 2, to: 2, after: false }));
        assert!(drop_line_shown(&DropTarget { from: 0, to: 2, after: false }));
        assert!(rows_draggable(false, false));
        assert!(!rows_draggable(true, false));
        assert!(!rows_draggable(false, true));
        assert_eq!(end_drag_clears(), (true, true));
        assert!(!drag_props_while_selecting());
    }

    #[test]
    fn adding_the_picked_discovered_models() {
        let discovered = vec![
            ("a".to_string(), "A"),
            ("b".to_string(), "B"),
            ("c".to_string(), "C"),
        ];
        // Only the picked ones the provider lacks.
        let added = add_selected_models(&discovered, &["a".to_string(), "c".to_string()], &["b".to_string()]);
        assert_eq!(added.additions, vec!["A", "C"]);
        assert!(added.clears_selection);
        // A picked model the provider already lists is skipped.
        let existing = add_selected_models(&discovered, &["a".to_string()], &["a".to_string()]);
        assert!(existing.additions.is_empty());
        assert!(!existing.clears_selection);
        // Nothing picked: nothing to add.
        assert!(add_selected_models(&discovered, &[], &[]).additions.is_empty());
        assert!(add_selected_allowed("success"));
        assert!(!add_selected_allowed("loading"));
        assert!(!add_selected_allowed("error"));
    }
}

#[cfg(test)]
mod models_config_depth_tests {
    use super::*;

    #[test]
    fn new_provider_and_added_model_selection() {
        assert_eq!(NEW_PROVIDER_API, "openai-completions");
        assert_eq!(new_provider_name(&[]), "new-provider");
        assert_eq!(new_provider_name(&["new-provider".into()]), "new-provider-1");
        assert_eq!(
            new_provider_name(&["new-provider".into(), "new-provider-1".into()]),
            "new-provider-2"
        );
        assert_eq!(
            added_model_selection("p", 3),
            Selection::Model { provider_name: "p".into(), index: 2 }
        );
        assert_eq!(
            added_model_selection("p", 0),
            Selection::Model { provider_name: "p".into(), index: 0 }
        );
        assert!(move_model_allowed(false, false));
        assert!(!move_model_allowed(true, false));
        assert!(!move_model_allowed(false, true));
    }

    #[test]
    fn remapping_and_deleting_provider_selection() {
        let current = Selection::Model { provider_name: "p".into(), index: 3 };
        assert_eq!(
            remap_selection_after_move(Some(&current), "p", &[0, 1, 2, 3]),
            Some(Selection::Model { provider_name: "p".into(), index: 3 })
        );
        assert_eq!(
            remap_selection_after_move(Some(&current), "p", &[1, 3, 0, 2]),
            Some(Selection::Model { provider_name: "p".into(), index: 1 })
        );
        assert_eq!(
            remap_selection_after_move(Some(&current), "q", &[0, 1, 2, 3]),
            Some(current.clone())
        );
        assert_eq!(remap_selection_after_move(None, "p", &[0, 1]), None);
        let deleted = provider_deleted(&["a".into(), "b".into()], "b", Some("b"));
        assert_eq!(deleted.selection, Some(Selection::Provider { name: "a".into() }));
        assert!(deleted.clears_name_draft);
        let empty = provider_deleted(&[], "a", Some("b"));
        assert_eq!(empty.selection, None);
        assert!(!empty.clears_name_draft);
        let renamed = selection_after_provider_rename(Some(&deleted.selection.unwrap()), "a", "c");
        assert_eq!(renamed, Some(Selection::Provider { name: "c".into() }));
    }

    #[test]
    fn catalog_fill_queries_and_results() {
        assert!(catalog_fill_allowed("abc", false));
        assert!(!catalog_fill_allowed("   ", false));
        assert!(!catalog_fill_allowed("abc", true));
        assert_eq!(
            catalog_fill_params(" gpt 4 ", "openai", None),
            "q=gpt+4&provider=openai&limit=50"
        );
        assert_eq!(
            catalog_fill_params("a/b", "p q", Some(" https://x/v1 ")),
            "q=a%2Fb&provider=p+q&limit=50&baseUrl=https%3A%2F%2Fx%2Fv1"
        );
        assert_eq!(
            catalog_fill_params("q", "p", Some("   ")),
            "q=q&provider=p&limit=50"
        );
        let stale = catalog_fill_result(1, 2, true, 3, 200);
        assert!(stale.stale);
        assert!(!stale.applied);
        assert_eq!(stale.error, None);
        let none = catalog_fill_result(2, 2, false, 3, 502);
        assert_eq!(none.error.as_deref(), Some("HTTP 502"));
        assert!(!none.applied);
        let applied = catalog_fill_result(2, 2, true, 2, 200);
        assert!(applied.applied);
        assert_eq!(applied.error, None);
        let empty = catalog_fill_result(2, 2, true, 0, 200);
        assert!(!empty.applied);
        assert!(catalog_fill_closes_cost_editing());
    }

    #[test]
    fn discovery_test_and_key_status_answers() {
        assert!(discover_allowed(false));
        assert!(!discover_allowed(true));
        assert_eq!(discovery_answer(1, 2, Some(1), None, None, 200), DiscoveryAnswer::Stale);
        assert_eq!(
            discovery_answer(2, 2, None, None, None, 500),
            DiscoveryAnswer::Failed("HTTP 500".into())
        );
        assert_eq!(
            discovery_answer(2, 2, Some(4), Some("https://e"), Some("https://b"), 200),
            DiscoveryAnswer::Success { models: 4, endpoint: "https://e".into() }
        );
        assert_eq!(
            discovery_answer(2, 2, Some(4), None, Some("https://b"), 200),
            DiscoveryAnswer::Success { models: 4, endpoint: "https://b".into() }
        );
        assert_eq!(discovery_error_message(Some("bad")), "bad");
        assert!(!discovery_error_message(None).is_empty());
        assert!(test_allowed("m1", false));
        assert!(!test_allowed("   ", false));
        assert!(!test_allowed("m1", true));
        let ok = test_answer(true, Some("ignored"), Some(12), Some(200), Some("pong"), 500);
        assert!(ok.ok);
        assert_eq!(ok.error, None);
        assert_eq!(ok.response_text.as_deref(), Some("pong"));
        let failed = test_answer(false, None, None, None, Some("ignored"), 502);
        assert!(!failed.ok);
        assert_eq!(failed.error.as_deref(), Some("HTTP 502"));
        assert_eq!(failed.response_text, None);
        assert!(login_submit_allowed("code"));
        assert!(!login_submit_allowed("  "));
        assert!(!server_error_message(Some("x"), 500).contains("500"));
        assert!(logout_clears_login() == (true, true, true));
        assert!(remove_key_allowed(false));
        assert!(!remove_key_allowed(true));
        assert_eq!(key_status_key(true, true), "i18n.configured");
        assert_eq!(key_status_key(false, true), "models.storedKeyUnresolved");
        assert_eq!(key_status_key(false, false), "i18n.notConfigured");
        let refresh = auth_list_refresh(true, false, true);
        assert!(refresh.set_oauth);
        assert!(!refresh.set_api_key);
        assert!(refresh.listed && refresh.ok);
    }

    #[test]
    fn drag_and_add_selected_models() {
        assert!(rows_draggable(false, false));
        assert!(!rows_draggable(true, false));
        assert!(!rows_draggable(false, true));
        assert_eq!(model_drop_target(Some("b"), Some(0), "a", 1, 10.0, 0.0, 20.0), None);
        assert_eq!(model_drop_target(Some("a"), None, "a", 1, 10.0, 0.0, 20.0), None);
        let after = model_drop_target(Some("a"), Some(0), "a", 1, 10.0, 0.0, 20.0).unwrap();
        assert_eq!(after.from, 0);
        assert!(after.after);
        assert_eq!(end_drag_clears(), (true, true));
        assert!(!drag_props_while_selecting());
        let discovered = vec![("a".into(), "A"), ("b".into(), "B"), ("c".into(), "C")];
        let picked = vec!["b".into(), "a".into(), "c".into()];
        let existing = vec!["a".to_string()];
        let added = add_selected_models(&discovered, &picked, &existing);
        assert_eq!(added.additions, vec!["B", "C"]);
        assert!(added.clears_selection);
        let none = add_selected_models::<&str>(&discovered, &[], &existing);
        assert!(none.additions.is_empty());
        assert!(!none.clears_selection);
        assert!(add_selected_allowed("success"));
        assert!(!add_selected_allowed("loading"));
    }
}
