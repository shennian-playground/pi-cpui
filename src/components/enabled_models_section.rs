//! Translated from pi-web components/EnabledModelsSection.tsx, function by
//! function: `FAILURE_KEYS`, the mutation bodies, `useEnabledModels`'s load and
//! its serialized read-modify-write queue, every controller action, the banner's
//! scope/stale decision and its two buttons, `providerSwitchBlockKey`,
//! `EnabledModelsProviderSwitch`'s three cases, `EnabledModelsProviderSwitchNote`,
//! `useCatalogRefresh`'s four notes and its reload rule, and
//! `EnabledModelsSection`'s provider fallback, shown rows, bulk routing,
//! `editable`/`busy`/note decisions, filter threshold and the empty row.
//!
//! TODO(untranslated): the React tree (`useState`/`useEffect`/`useCallback`,
//! `useId`, `ConfigButton`/`ConfigSwitch`/`ModelContextWindow`/`ConfigSwitch`
//! elements, the `<input>`/`<code>` markup) — elements and hooks; the decisions
//! they render are the functions below. `fetch`/`AbortController` are browser
//! APIs: the URLs, bodies and answers are translated, the sending is not.

use crate::components::enabled_models_helpers::{
    enabled_models_bulk_actions, enabled_models_provider_toggle, filter_enabled_models,
    find_provider_view, is_last_enabled_model, EnabledModelsBulkActions, EnabledModelsModelView,
    EnabledModelsProviderView, EnabledModelsView,
};
use crate::lib::fetch_json::{read_json_body_error, read_json_or_throw_error};

pub const MODULE: &str = "components/EnabledModelsSection.tsx";

/// A known refusal, as its message key.
pub fn failure_key(reason: &str) -> Option<&'static str> {
    match reason {
        "last-model" => Some("models.enabledLastModel"),
        "project-scope" => Some("models.enabledProjectScope"),
        _ => None,
    }
}

/// `Failure`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Failure {
    /// The key of a known refusal.
    pub message_key: Option<&'static str>,
    /// The server's own text for everything else.
    pub message: Option<String>,
}

/// `MutationBody`, as the JSON the PUT sends (`{ ...body, ...(cwd ? { cwd } : {}) }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MutationBody {
    Models {
        refs: Vec<String>,
        enabled: bool,
    },
    Provider {
        provider: String,
        enabled: bool,
    },
    Clear,
    Prune,
    Resync {
        renames: Vec<ModelRename>,
        model_renames: Vec<ModelRename>,
        fully_enabled: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRename {
    pub from: String,
    pub to: String,
}

impl MutationBody {
    /// The `key` the controller shows as pending.
    pub fn key(&self) -> String {
        match self {
            Self::Models { .. } => "models".to_string(),
            Self::Provider { provider, .. } => format!("provider:{provider}"),
            Self::Clear => "clear".to_string(),
            Self::Prune => "prune".to_string(),
            Self::Resync { .. } => "resync".to_string(),
        }
    }

    /// `JSON.stringify({ ...body, ...(cwd ? { cwd } : {}) })`.
    pub fn json(&self, cwd: Option<&str>) -> String {
        let mut parts: Vec<String> = Vec::new();
        match self {
            Self::Models { refs, enabled } => {
                parts.push("\"op\":\"models\"".into());
                parts.push(format!("\"refs\":{}", json_string_array(refs)));
                parts.push(format!("\"enabled\":{enabled}"));
            }
            Self::Provider { provider, enabled } => {
                parts.push("\"op\":\"provider\"".into());
                parts.push(format!("\"provider\":{}", json_string(provider)));
                parts.push(format!("\"enabled\":{enabled}"));
            }
            Self::Clear => parts.push("\"op\":\"clear\"".into()),
            Self::Prune => parts.push("\"op\":\"prune\"".into()),
            Self::Resync {
                renames,
                model_renames,
                fully_enabled,
            } => {
                parts.push("\"op\":\"resync\"".into());
                parts.push(format!("\"renames\":{}", json_renames(renames)));
                parts.push(format!("\"modelRenames\":{}", json_renames(model_renames)));
                parts.push(format!(
                    "\"fullyEnabled\":{}",
                    json_string_array(fully_enabled)
                ));
            }
        }
        if let Some(cwd) = cwd {
            parts.push(format!("\"cwd\":{}", json_string(cwd)));
        }
        format!("{{{}}}", parts.join(","))
    }
}

fn json_renames(renames: &[ModelRename]) -> String {
    let items: Vec<String> = renames
        .iter()
        .map(|rename| {
            format!(
                "{{\"from\":{},\"to\":{}}}",
                json_string(&rename.from),
                json_string(&rename.to)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn json_string_array(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| json_string(value)).collect();
    format!("[{}]", items.join(","))
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// The read's URL: `/api/models/enabled`, with `?cwd=` when a folder is given.
pub fn enabled_url(cwd: Option<&str>) -> String {
    match cwd {
        Some(cwd) => format!("/api/models/enabled?cwd={}", encode_uri_component(cwd)),
        None => "/api/models/enabled".to_string(),
    }
}

/// `encodeURIComponent`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The write's URL.
pub const MUTATE_URL: &str = "/api/models/enabled";

/// The catalog refresh's URL.
pub const REFRESH_URL: &str = "/api/models/refresh";

/// The refresh's request body: `JSON.stringify({ provider })`.
pub fn refresh_body(provider_id: &str) -> String {
    format!("{{\"provider\":{}}}", json_string(provider_id))
}

/// `useEnabledModels`'s queue: one write at a time, the next one kept.
///
/// A save can land while a switch is still in flight; the request is queued
/// rather than dropped, or the panel keeps describing the previous
/// models.json.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MutationQueue {
    /// The key of the write under way, as `pendingRef` holds it.
    pub pending: Option<String>,
    /// The write waiting, if any.
    pub queued: Option<(String, MutationBody)>,
}

impl MutationQueue {
    /// `mutate`'s opening: `None` while another write is in flight (the write is
    /// queued instead), else the key now pending.
    pub fn begin(&mut self, key: &str, body: MutationBody) -> Option<String> {
        if self.pending.is_some() {
            self.queued = Some((key.to_string(), body));
            return None;
        }
        self.pending = Some(key.to_string());
        Some(key.to_string())
    }

    /// The write's `finally`: the pending key clears, then the queued write
    /// starts.
    pub fn finish(&mut self) -> Option<(String, MutationBody)> {
        self.pending = None;
        self.queued.take()
    }
}

/// The write's answer: the fresh view, or the failure to show.
pub fn mutation_result(
    ok: bool,
    status: u16,
    error: Option<&str>,
    reason: Option<&str>,
    view: Option<EnabledModelsView>,
) -> Result<EnabledModelsView, Failure> {
    if !ok || error.is_some() {
        let message_key = reason.and_then(failure_key);
        return Err(match message_key {
            Some(key) => Failure {
                message_key: Some(key),
                message: None,
            },
            None => Failure {
                message_key: None,
                message: Some(
                    error
                        .map(|error| error.to_string())
                        .unwrap_or_else(|| format!("HTTP {status}")),
                ),
            },
        });
    }
    match view {
        Some(view) => Ok(view),
        // `readJsonBody` answered something that is not a view: the status.
        None => Err(Failure {
            message_key: None,
            message: read_json_body_error(status, true)
                .or_else(|| read_json_or_throw_error(ok, status, error)),
        }),
    }
}

/// A load's failure: the message alone (the source sets `{ message }`).
pub fn load_failure(message: String) -> Failure {
    Failure {
        message_key: None,
        message: Some(message),
    }
}

/// The failure's text: the key's word, else the raw message.
pub fn failure_text(failure: Option<&Failure>, t: &dyn Fn(&str) -> String) -> Option<String> {
    let failure = failure?;
    Some(match failure.message_key {
        Some(key) => t(key),
        None => failure.message.clone().unwrap_or_default(),
    })
}

/// `setProvider`'s key: `provider:<id>`.
pub fn provider_key(provider_id: &str) -> String {
    format!("provider:{provider_id}")
}

/// `resync`'s intent: the providers whose models are all enabled right now.
pub fn fully_enabled_providers(view: Option<&EnabledModelsView>) -> Vec<String> {
    view.map(|view| &view.providers)
        .map(|providers| {
            providers
                .iter()
                .filter(|provider| {
                    !provider.models.is_empty() && provider.enabled_count == provider.models.len()
                })
                .map(|provider| provider.id.clone())
                .collect()
        })
        .unwrap_or_default()
}

// ── EnabledModelsBanner ──

/// The banner's two flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BannerState {
    pub scoped: bool,
    pub stale: usize,
}

/// The banner draws only for a view that is scoped or has stale patterns.
pub fn banner_state(view: Option<&EnabledModelsView>) -> Option<BannerState> {
    let view = view?;
    let scoped = !view.all_enabled;
    let stale = view.stale_patterns.len();
    if !scoped && stale == 0 {
        return None;
    }
    Some(BannerState { scoped, stale })
}

/// The facts line: `· enabledModels {enabledTotal}/{availableTotal}`, then the
/// stale count when there is one.
pub fn banner_facts(
    view: &EnabledModelsView,
    stale: usize,
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    let mut text = format!(
        "· enabledModels {}/{}",
        view.enabled_total, view.available_total
    );
    if stale > 0 {
        text.push_str(&format!(
            " · {}",
            t_params("models.enabledStale", &[("count", &stale.to_string())])
        ));
    }
    text
}

/// The stale count's text span's `title`: the hint only when there are stale
/// patterns.
pub fn banner_text_title(stale: usize, t: &dyn Fn(&str) -> String) -> Option<String> {
    if stale > 0 {
        Some(t("models.enabledStaleHint"))
    } else {
        None
    }
}

/// Whether the prune button draws: editable and something stale.
pub fn banner_shows_prune(view: &EnabledModelsView, stale: usize) -> bool {
    view.editable && stale > 0
}

/// Whether the clear button draws: editable and scoped.
pub fn banner_shows_clear(view: &EnabledModelsView, scoped: bool) -> bool {
    view.editable && scoped
}

/// Both buttons are disabled while a write is pending.
pub fn banner_button_disabled(pending: Option<&str>) -> bool {
    pending.is_some()
}

// ── EnabledModelsProviderSwitch ──

/// `providerSwitchBlockKey`: the key of why a provider's switch cannot move, or
/// none while it can or is not shown.
pub fn provider_switch_block_key(
    view: Option<&EnabledModelsView>,
    loading: bool,
    provider_id: &str,
) -> Option<&'static str> {
    if loading && view.is_none() {
        return None;
    }
    let Some(provider) = find_provider_view(view, provider_id) else {
        // Missing from the runtime: edits not saved yet, no models, or a key
        // that does not work — never a sign-in.
        return Some("models.enabledCustomEmpty");
    };
    let toggle = enabled_models_provider_toggle(view, provider);
    toggle
        .reason
        .and_then(|reason| failure_key(reason.as_str()))
}

/// What the provider switch draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderSwitchView {
    /// Loading with no view yet: nothing.
    Hidden,
    /// Not in the view: a switch that cannot move.
    Missing,
    Shown(ProviderSwitchShown),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderSwitchShown {
    pub checked: bool,
    pub loading: bool,
    pub disabled: bool,
    pub label_key: &'static str,
    /// The provider's name, interpolated into the label.
    pub provider_name: String,
    /// The note's id when the switch points at one.
    pub described_by: Option<String>,
    pub error: Option<String>,
}

/// `EnabledModelsProviderSwitch`'s body.
pub fn provider_switch_view(
    view: Option<&EnabledModelsView>,
    loading: bool,
    pending: Option<&str>,
    failure: Option<&Failure>,
    provider_id: &str,
    note_id: &str,
    t: &dyn Fn(&str) -> String,
) -> ProviderSwitchView {
    if loading && view.is_none() {
        return ProviderSwitchView::Hidden;
    }
    let message = failure_text(failure, t);
    let described_by =
        provider_switch_block_key(view, loading, provider_id).map(|_| note_id.to_string());
    let Some(provider) = find_provider_view(view, provider_id) else {
        return ProviderSwitchView::Missing;
    };
    let toggle = enabled_models_provider_toggle(view, provider);
    ProviderSwitchView::Shown(ProviderSwitchShown {
        checked: toggle.checked,
        loading: pending == Some(provider_key(&provider.id).as_str()),
        disabled: pending.is_some() || toggle.blocked,
        label_key: "models.enabledProviderToggle",
        provider_name: provider.name.clone(),
        described_by,
        error: message,
    })
}

/// The missing provider's label, which names the id (there is no name to read).
pub fn missing_provider_label(
    provider_id: &str,
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t_params("models.enabledProviderToggle", &[("provider", provider_id)])
}

/// The shown provider's label, which names the provider.
pub fn provider_switch_label(
    provider_name: &str,
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t_params(
        "models.enabledProviderToggle",
        &[("provider", provider_name)],
    )
}

// ── useCatalogRefresh ──

/// `CatalogRefreshResponse`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogRefreshResponse {
    pub completed: Option<bool>,
    pub changed: Option<bool>,
    pub reason: Option<String>,
    pub error: Option<String>,
}

/// The note the refresh leaves: offline first, then not completed, then
/// changed or unchanged.
pub fn refresh_note(data: &CatalogRefreshResponse) -> &'static str {
    if data.reason.as_deref() == Some("offline") {
        "models.catalogOffline"
    } else if data.completed != Some(true) {
        "models.catalogUnreachable"
    } else if data.changed == Some(true) {
        "models.catalogUpdated"
    } else {
        "models.catalogUnchanged"
    }
}

/// Whether the refresh reloads the panel: only when something changed.
pub fn refresh_reloads(data: &CatalogRefreshResponse) -> bool {
    data.changed == Some(true)
}

/// The note a thrown refresh leaves.
pub const REFRESH_ERROR_NOTE: &str = "models.catalogUnreachable";

/// The refresh button's word: refreshing or idle.
pub fn refresh_button_key(refreshing: bool) -> &'static str {
    if refreshing {
        "models.refreshingCatalog"
    } else {
        "models.refreshCatalog"
    }
}

/// The refresh button is disabled while a write is pending or a refresh runs.
pub fn refresh_disabled(busy: bool, refreshing: bool) -> bool {
    busy || refreshing
}

// ── EnabledModelsSection ──

/// The filter field appears past this many models.
pub const FILTER_THRESHOLD: usize = 8;

/// `provider` as the section resolves it: the view's own, else an empty
/// provider while an empty-catalog hint is given and nothing failed.
pub fn section_provider(
    view: Option<&EnabledModelsView>,
    provider_id: &str,
    empty_catalog_hint: Option<&str>,
    failure: Option<&Failure>,
) -> Option<EnabledModelsProviderView> {
    if let Some(provider) = find_provider_view(view, provider_id) {
        return Some(provider.clone());
    }
    match empty_catalog_hint {
        Some(_) if failure.is_none() => Some(EnabledModelsProviderView {
            id: provider_id.to_string(),
            models: Vec::new(),
            enabled_count: 0,
            ..Default::default()
        }),
        _ => None,
    }
}

/// The section's first two cases: loading, or no provider at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionBody {
    /// The loading word.
    Loading,
    /// The failure's raw message (not its key: the source prints
    /// `failure.message` here).
    Error(String),
    /// The unavailable word.
    Unavailable,
    Content,
}

pub fn section_body(
    loading: bool,
    view: Option<&EnabledModelsView>,
    provider: Option<&EnabledModelsProviderView>,
    failure: Option<&Failure>,
) -> SectionBody {
    if loading && view.is_none() {
        return SectionBody::Loading;
    }
    if provider.is_none() {
        return match failure.and_then(|failure| failure.message.clone()) {
            Some(message) => SectionBody::Error(message),
            None => SectionBody::Unavailable,
        };
    }
    SectionBody::Content
}

/// The section's body word, for the cases that have one.
pub fn section_body_key(body: &SectionBody) -> Option<&'static str> {
    match body {
        SectionBody::Loading => Some("agents.modelsLoading"),
        SectionBody::Unavailable => Some("models.enabledUnavailable"),
        _ => None,
    }
}

/// The content's decisions.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionContent {
    pub shown: Vec<EnabledModelsModelView>,
    pub bulk: EnabledModelsBulkActions,
    /// `shown.length !== provider.models.length`.
    pub filtered: bool,
    pub busy: bool,
    pub bulk_key: String,
    pub editable: bool,
    pub scope_note_id: String,
    pub last_model_note_id: String,
    pub context_note_id: String,
    pub disable_blocked_by_last_model: bool,
    pub show_last_model_note: bool,
    pub show_filter: bool,
    pub show_context_note: bool,
    pub empty_key: Option<&'static str>,
    pub empty_hint: Option<String>,
}

/// The section's content: the shown rows, the bulk actions, the note ids and
/// the switches' guards.
pub fn section_content(
    view: Option<&EnabledModelsView>,
    provider: &EnabledModelsProviderView,
    query: &str,
    pending: Option<&str>,
    note_id: &str,
    empty_catalog_hint: Option<&str>,
    has_context_settings: bool,
) -> SectionContent {
    let shown = filter_enabled_models(&provider.models, query);
    let bulk = enabled_models_bulk_actions(view, &shown);
    let filtered = shown.len() != provider.models.len();
    let busy = pending.is_some();
    let editable = view.is_some_and(|view| view.editable);
    let disable_blocked_by_last_model =
        editable && !bulk.can_disable && !bulk.disable_refs.is_empty();
    let show_last_model_note = disable_blocked_by_last_model
        || (editable && shown.iter().any(|model| is_last_enabled_model(view, model)));
    let empty_hint = if provider.models.is_empty() {
        empty_catalog_hint.map(|hint| hint.to_string())
    } else {
        None
    };
    SectionContent {
        bulk_key: provider_key(&provider.id),
        scope_note_id: format!("{note_id}-scope"),
        last_model_note_id: format!("{note_id}-last"),
        context_note_id: format!("{note_id}-context"),
        show_filter: provider.models.len() > FILTER_THRESHOLD,
        show_context_note: has_context_settings && !provider.models.is_empty(),
        empty_key: if shown.is_empty() && empty_hint.is_none() {
            Some("models.enabledNoMatches")
        } else {
            None
        },
        empty_hint,
        shown,
        bulk,
        filtered,
        busy,
        editable,
        disable_blocked_by_last_model,
        show_last_model_note,
    }
}

/// The bulk buttons' words: shown-only or all.
pub fn enable_button_key(filtered: bool) -> &'static str {
    if filtered {
        "models.enableShown"
    } else {
        "models.enableAll"
    }
}

pub fn disable_button_key(filtered: bool) -> &'static str {
    if filtered {
        "models.disableShown"
    } else {
        "models.disableAll"
    }
}

/// The bulk buttons are disabled while a write is pending or the action cannot
/// run.
pub fn bulk_disabled(busy: bool, can: bool) -> bool {
    busy || !can
}

/// `runBulk`: a filtered action names its rows; otherwise the provider-wide
/// action lets the server resolve models the browser has not seen yet.
pub fn bulk_body(
    content: &SectionContent,
    provider_id: &str,
    enabled: bool,
    refs: &[String],
) -> MutationBody {
    if content.filtered {
        MutationBody::Models {
            refs: refs.to_vec(),
            enabled,
        }
    } else {
        MutationBody::Provider {
            provider: provider_id.to_string(),
            enabled,
        }
    }
}

/// The count line's key.
pub const COUNT_KEY: &str = "models.enabledCount";

/// The count line: `{enabled}/{total}`.
pub fn count_text(
    provider: &EnabledModelsProviderView,
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t_params(
        COUNT_KEY,
        &[
            ("enabled", &provider.enabled_count.to_string()),
            ("total", &provider.models.len().to_string()),
        ],
    )
}

/// The filter field's placeholder and its accessible name.
pub fn filter_placeholder(
    model_count: usize,
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t_params(
        "models.enabledFilterPlaceholder",
        &[("count", &model_count.to_string())],
    )
}

pub fn filter_label(t: &dyn Fn(&str) -> String) -> String {
    t("models.enabledFilter")
}

/// A row's model switch: checked, loading only for its own ref, disabled while
/// busy, when settings are read-only, or for the last enabled model.
pub fn model_switch(
    view: Option<&EnabledModelsView>,
    model: &EnabledModelsModelView,
    pending: Option<&str>,
    editable: bool,
    scope_note_id: &str,
    last_model_note_id: &str,
) -> ModelSwitch {
    let last_one = is_last_enabled_model(view, model);
    ModelSwitch {
        checked: model.enabled,
        loading: pending == Some(model.r#ref.as_str()),
        disabled: pending.is_some() || !editable || last_one,
        label_key: "models.enabledToggle",
        model_name: model.name.clone(),
        described_by: if !editable {
            Some(scope_note_id.to_string())
        } else if last_one {
            Some(last_model_note_id.to_string())
        } else {
            None
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelSwitch {
    pub checked: bool,
    pub loading: bool,
    pub disabled: bool,
    pub label_key: &'static str,
    pub model_name: String,
    pub described_by: Option<String>,
}

/// A row's switch's `onChange`: one ref at a time.
pub fn model_switch_body(model: &EnabledModelsModelView, enabled: bool) -> MutationBody {
    MutationBody::Models {
        refs: vec![model.r#ref.clone()],
        enabled,
    }
}

/// The row's pin: `thinkingPin`, shown with its hint.
pub fn pin_text(model: &EnabledModelsModelView) -> Option<String> {
    model.thinking_pin.clone()
}

/// The row's context override: only a plain object's `contextWindow` counts.
pub fn context_override(override_value: Option<&ContextOverrideValue>) -> Option<u32> {
    match override_value {
        Some(ContextOverrideValue::Object(fields)) => fields
            .iter()
            .find(|(key, _)| key == "contextWindow")
            .and_then(|(_, value)| value.as_u32()),
        _ => None,
    }
}

/// `contextSettings.overrides[model.id]`: whatever the object held.
#[derive(Clone, Debug, PartialEq)]
pub enum ContextOverrideValue {
    /// A non-array object's fields.
    Object(Vec<(String, OverrideField)>),
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OverrideField {
    Number(f64),
    Other,
}

impl OverrideField {
    fn as_u32(&self) -> Option<u32> {
        match self {
            Self::Number(value) if value.is_finite() && *value >= 0.0 => Some(*value as u32),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::enabled_models_helpers::{
        EnabledModelsModelView, EnabledModelsProviderView, EnabledModelsView,
    };

    fn en(key: &str) -> String {
        crate::lib::lib_i18n_messages_en::message(key)
            .map(|text| text.to_string())
            .unwrap_or_else(|| key.to_string())
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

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
        let enabled_count = models.iter().filter(|model| model.enabled).count();
        let models_len = models.len();
        EnabledModelsView {
            editable,
            enabled_total,
            available_total: models.len(),
            providers: vec![EnabledModelsProviderView {
                id: "p".into(),
                name: "Provider".into(),
                kind: "builtin".into(),
                enabled_count,
                models,
            }],
            settings_path: "/home/a/.pi/settings.json".into(),
            // `allEnabled: enabledTotal === availableTotal`.
            all_enabled: enabled_total == models_len,
            ..Default::default()
        }
    }

    #[test]
    fn module_and_keys_match_source() {
        assert_eq!(MODULE, "components/EnabledModelsSection.tsx");
        assert_eq!(failure_key("last-model"), Some("models.enabledLastModel"));
        assert_eq!(
            failure_key("project-scope"),
            Some("models.enabledProjectScope")
        );
        assert_eq!(failure_key("other"), None);
        assert_eq!(FILTER_THRESHOLD, 8);
        assert_eq!(MUTATE_URL, "/api/models/enabled");
        assert_eq!(REFRESH_URL, "/api/models/refresh");
        assert_eq!(REFRESH_ERROR_NOTE, "models.catalogUnreachable");
    }

    #[test]
    fn the_read_url_carries_the_folder() {
        assert_eq!(enabled_url(None), "/api/models/enabled");
        assert_eq!(
            enabled_url(Some("/home/a b")),
            "/api/models/enabled?cwd=%2Fhome%2Fa%20b"
        );
        assert_eq!(
            encode_uri_component("a-b_c.d!e~f*g'h(i)"),
            "a-b_c.d!e~f*g'h(i)"
        );
    }

    #[test]
    fn the_mutation_bodies_are_json() {
        let body = MutationBody::Models {
            refs: vec!["p/a".into(), "p/b".into()],
            enabled: false,
        };
        assert_eq!(body.key(), "models");
        assert_eq!(
            body.json(None),
            "{\"op\":\"models\",\"refs\":[\"p/a\",\"p/b\"],\"enabled\":false}"
        );
        assert_eq!(
            body.json(Some("/w")),
            "{\"op\":\"models\",\"refs\":[\"p/a\",\"p/b\"],\"enabled\":false,\"cwd\":\"/w\"}"
        );
        let body = MutationBody::Provider {
            provider: "p".into(),
            enabled: true,
        };
        assert_eq!(body.key(), "provider:p");
        assert_eq!(
            body.json(None),
            "{\"op\":\"provider\",\"provider\":\"p\",\"enabled\":true}"
        );
        assert_eq!(MutationBody::Clear.key(), "clear");
        assert_eq!(MutationBody::Clear.json(None), "{\"op\":\"clear\"}");
        assert_eq!(MutationBody::Prune.json(None), "{\"op\":\"prune\"}");
        let body = MutationBody::Resync {
            renames: vec![ModelRename {
                from: "a".into(),
                to: "b".into(),
            }],
            model_renames: Vec::new(),
            fully_enabled: vec!["p".into()],
        };
        assert_eq!(body.key(), "resync");
        assert_eq!(
            body.json(None),
            "{\"op\":\"resync\",\"renames\":[{\"from\":\"a\",\"to\":\"b\"}],\"modelRenames\":[],\"fullyEnabled\":[\"p\"]}"
        );
        assert_eq!(refresh_body("p"), "{\"provider\":\"p\"}");
    }

    #[test]
    fn writes_are_one_at_a_time() {
        let mut queue = MutationQueue::default();
        let body = MutationBody::Clear;
        assert_eq!(queue.begin("clear", body.clone()), Some("clear".into()));
        // A second write waits rather than dropping.
        assert_eq!(queue.begin("prune", MutationBody::Prune), None);
        assert_eq!(queue.pending.as_deref(), Some("clear"));
        assert_eq!(queue.queued.as_ref().unwrap().0, "prune");
        let next = queue.finish();
        assert_eq!(next.unwrap().0, "prune");
        assert!(queue.pending.is_none());
        assert!(queue.queued.is_none());
        // Nothing queued: nothing to run.
        assert!(queue.finish().is_none());
    }

    #[test]
    fn a_write_answers_with_the_view_or_a_failure() {
        let view = view(true, 1, vec![model("a", "A", true)]);
        assert_eq!(
            mutation_result(true, 200, None, None, Some(view.clone())),
            Ok(view)
        );
        // A refusal with a known reason becomes its key.
        let failure = mutation_result(false, 409, None, Some("last-model"), None).unwrap_err();
        assert_eq!(failure.message_key, Some("models.enabledLastModel"));
        assert_eq!(failure.message, None);
        // An unknown reason keeps the server's text.
        let failure = mutation_result(false, 500, Some("boom"), Some("weird"), None).unwrap_err();
        assert_eq!(failure.message_key, None);
        assert_eq!(failure.message.as_deref(), Some("boom"));
        // No text at all: the status.
        let failure = mutation_result(false, 500, None, None, None).unwrap_err();
        assert_eq!(failure.message.as_deref(), Some("HTTP 500"));
    }

    #[test]
    fn the_failure_text_prefers_its_key() {
        let failure = Failure {
            message_key: Some("models.enabledLastModel"),
            message: None,
        };
        assert_eq!(
            failure_text(Some(&failure), &en),
            Some(en("models.enabledLastModel"))
        );
        let failure = Failure {
            message_key: None,
            message: Some("raw".into()),
        };
        assert_eq!(failure_text(Some(&failure), &en), Some("raw".into()));
        assert_eq!(failure_text(None, &en), None);
    }

    #[test]
    fn resync_keeps_the_fully_enabled_providers() {
        let mut v = view(true, 2, vec![model("a", "A", true), model("b", "B", true)]);
        assert_eq!(fully_enabled_providers(Some(&v)), vec!["p"]);
        v.providers[0].models[1].enabled = false;
        v.providers[0].enabled_count = 1;
        assert!(fully_enabled_providers(Some(&v)).is_empty());
        // An empty provider is never fully enabled.
        let v = view(true, 0, Vec::new());
        assert!(fully_enabled_providers(Some(&v)).is_empty());
        assert!(fully_enabled_providers(None).is_empty());
    }

    #[test]
    fn the_banner_draws_only_when_it_has_something_to_say() {
        let v = view(true, 2, vec![model("a", "A", true), model("b", "B", true)]);
        // Everything enabled and nothing stale: nothing.
        assert_eq!(banner_state(Some(&v)), None);
        assert_eq!(banner_state(None), None);
        // Stale patterns alone draw it.
        let mut stale = v.clone();
        stale.stale_patterns = vec!["gone/*".into()];
        let state = banner_state(Some(&stale)).unwrap();
        assert!(!state.scoped);
        assert_eq!(state.stale, 1);
        // A scope alone draws it.
        let mut scoped = v.clone();
        scoped.all_enabled = false;
        let state = banner_state(Some(&scoped)).unwrap();
        assert!(state.scoped);
        assert_eq!(state.stale, 0);
        // The facts line names the setting, the counts and the stale count.
        let facts = banner_facts(&scoped, 0, &en_params);
        assert_eq!(facts, "· enabledModels 2/2");
        let facts = banner_facts(&scoped, 3, &en_params);
        assert_eq!(
            facts,
            format!(
                "· enabledModels 2/2 · {}",
                en_params("models.enabledStale", &[("count", "3")])
            )
        );
        // The hint rides on the text only with stale patterns.
        assert_eq!(banner_text_title(0, &en), None);
        assert_eq!(
            banner_text_title(1, &en),
            Some(en("models.enabledStaleHint"))
        );
        // The buttons.
        assert!(banner_shows_prune(&stale, 1));
        assert!(!banner_shows_prune(&stale, 0));
        assert!(!banner_shows_prune(&scoped_with_editable(false, &stale), 1));
        assert!(banner_shows_clear(&scoped, true));
        assert!(!banner_shows_clear(&scoped, false));
        assert!(banner_button_disabled(Some("prune")));
        assert!(!banner_button_disabled(None));
    }

    fn scoped_with_editable(editable: bool, v: &EnabledModelsView) -> EnabledModelsView {
        let mut next = v.clone();
        next.editable = editable;
        next
    }

    #[test]
    fn the_provider_switch_block_key_matches_source() {
        let v = view(true, 1, vec![model("a", "A", true)]);
        // Everything enabled but it is the last model: blocked by the guard.
        assert_eq!(
            provider_switch_block_key(Some(&v), false, "p"),
            Some("models.enabledLastModel")
        );
        // A provider the view does not hold: custom-empty.
        assert_eq!(
            provider_switch_block_key(Some(&v), false, "x"),
            Some("models.enabledCustomEmpty")
        );
        // Read-only settings: the scope.
        let fixed = view(false, 0, vec![model("a", "A", false)]);
        assert_eq!(
            provider_switch_block_key(Some(&fixed), false, "p"),
            Some("models.enabledProjectScope")
        );
        // Loading with no view: no key yet.
        assert_eq!(provider_switch_block_key(None, true, "p"), None);
        // A provider that can move: none.
        let free = view(true, 3, vec![model("a", "A", true), model("b", "B", false)]);
        assert_eq!(provider_switch_block_key(Some(&free), false, "p"), None);
        // Every key has a word.
        for key in [
            "models.enabledLastModel",
            "models.enabledProjectScope",
            "models.enabledCustomEmpty",
        ] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn the_provider_switch_draws_three_ways() {
        // Loading with no view: nothing.
        assert_eq!(
            provider_switch_view(None, true, None, None, "p", "note", &en),
            ProviderSwitchView::Hidden
        );
        // Missing: the empty switch.
        let v = view(true, 1, vec![model("a", "A", true)]);
        assert_eq!(
            provider_switch_view(Some(&v), false, None, None, "x", "note", &en),
            ProviderSwitchView::Missing
        );
        // Shown: checked from the full count, disabled while pending.
        let shown = provider_switch_view(Some(&v), false, None, None, "p", "note", &en);
        match shown {
            ProviderSwitchView::Shown(shown) => {
                assert!(shown.checked);
                assert!(!shown.loading);
                assert!(shown.disabled);
                assert_eq!(shown.label_key, "models.enabledProviderToggle");
                assert_eq!(shown.provider_name, "Provider");
                assert_eq!(shown.described_by.as_deref(), Some("note"));
                assert_eq!(shown.error, None);
            }
            other => panic!("expected a shown switch, got {other:?}"),
        }
        // Its own write shows the spinner; `describedBy` does not consult the
        // pending write, so the note stays.
        let shown =
            provider_switch_view(Some(&v), false, Some("provider:p"), None, "p", "note", &en);
        match shown {
            ProviderSwitchView::Shown(shown) => {
                assert!(shown.loading);
                assert!(shown.disabled);
                assert_eq!(shown.described_by.as_deref(), Some("note"));
            }
            other => panic!("expected a shown switch, got {other:?}"),
        }
        // A failure rides above the switch.
        let failure = Failure {
            message_key: Some("models.enabledLastModel"),
            message: None,
        };
        let shown = provider_switch_view(Some(&v), false, None, Some(&failure), "p", "note", &en);
        match shown {
            ProviderSwitchView::Shown(shown) => {
                assert_eq!(
                    shown.error.as_deref(),
                    Some(en("models.enabledLastModel").as_str())
                );
            }
            other => panic!("expected a shown switch, got {other:?}"),
        }
        assert_eq!(
            provider_switch_label("Provider", &en_params),
            en_params("models.enabledProviderToggle", &[("provider", "Provider")])
        );
        assert_eq!(
            missing_provider_label("p", &en_params),
            en_params("models.enabledProviderToggle", &[("provider", "p")])
        );
    }

    #[test]
    fn the_refresh_note_follows_the_source() {
        let offline = CatalogRefreshResponse {
            reason: Some("offline".into()),
            ..Default::default()
        };
        assert_eq!(refresh_note(&offline), "models.catalogOffline");
        assert!(!refresh_reloads(&offline));
        // Not completed: unreachable.
        let partial = CatalogRefreshResponse {
            completed: Some(false),
            ..Default::default()
        };
        assert_eq!(refresh_note(&partial), "models.catalogUnreachable");
        // Completed and changed: updated, and the panel reloads.
        let changed = CatalogRefreshResponse {
            completed: Some(true),
            changed: Some(true),
            ..Default::default()
        };
        assert_eq!(refresh_note(&changed), "models.catalogUpdated");
        assert!(refresh_reloads(&changed));
        let unchanged = CatalogRefreshResponse {
            completed: Some(true),
            changed: Some(false),
            ..Default::default()
        };
        assert_eq!(refresh_note(&unchanged), "models.catalogUnchanged");
        assert!(!refresh_reloads(&unchanged));
        // A completed refresh with no `changed` reads as unchanged.
        let bare = CatalogRefreshResponse {
            completed: Some(true),
            ..Default::default()
        };
        assert_eq!(refresh_note(&bare), "models.catalogUnchanged");
        for key in [
            "models.catalogOffline",
            "models.catalogUnreachable",
            "models.catalogUpdated",
            "models.catalogUnchanged",
            "models.refreshCatalog",
            "models.refreshingCatalog",
            "models.refreshCatalogHint",
        ] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
        assert_eq!(refresh_button_key(true), "models.refreshingCatalog");
        assert_eq!(refresh_button_key(false), "models.refreshCatalog");
        assert!(refresh_disabled(true, false));
        assert!(refresh_disabled(false, true));
        assert!(!refresh_disabled(false, false));
    }

    #[test]
    fn the_section_falls_back_to_an_empty_provider() {
        let v = view(true, 1, vec![model("a", "A", true)]);
        assert!(section_provider(Some(&v), "p", None, None).is_some());
        // Missing, but an empty-catalog hint and no failure: an empty provider.
        let provider = section_provider(Some(&v), "x", Some("no models yet"), None).unwrap();
        assert_eq!(provider.id, "x");
        assert!(provider.models.is_empty());
        assert_eq!(provider.enabled_count, 0);
        // A failure stops that fallback.
        let failure = load_failure("boom".into());
        assert!(section_provider(Some(&v), "x", Some("no models yet"), Some(&failure)).is_none());
        assert!(section_provider(None, "p", None, None).is_none());
    }

    #[test]
    fn the_section_bodies_match_source() {
        let v = view(true, 1, vec![model("a", "A", true)]);
        assert_eq!(section_body(true, None, None, None), SectionBody::Loading);
        assert_eq!(
            section_body_key(&SectionBody::Loading),
            Some("agents.modelsLoading")
        );
        // No provider and a raw failure message: the message.
        let failure = load_failure("boom".into());
        assert_eq!(
            section_body(false, Some(&v), None, Some(&failure)),
            SectionBody::Error("boom".into())
        );
        // No provider, no message: unavailable.
        assert_eq!(
            section_body(false, Some(&v), None, None),
            SectionBody::Unavailable
        );
        assert_eq!(
            section_body_key(&SectionBody::Unavailable),
            Some("models.enabledUnavailable")
        );
        // A provider: the content.
        assert_eq!(
            section_body(false, Some(&v), Some(&v.providers[0]), None),
            SectionBody::Content
        );
        assert_eq!(section_body_key(&SectionBody::Content), None);
        for key in ["agents.modelsLoading", "models.enabledUnavailable"] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn the_content_counts_and_guards() {
        let models: Vec<EnabledModelsModelView> = (0..9)
            .map(|index| model(&format!("m{index}"), &format!("M{index}"), index < 2))
            .collect();
        let v = view(true, 2, models);
        let content = section_content(Some(&v), &v.providers[0], "", None, "n1", None, false);
        assert_eq!(content.shown.len(), 9);
        assert!(!content.filtered);
        assert!(!content.busy);
        assert!(content.editable);
        assert_eq!(content.bulk_key, "provider:p");
        assert_eq!(content.scope_note_id, "n1-scope");
        assert_eq!(content.last_model_note_id, "n1-last");
        assert_eq!(content.context_note_id, "n1-context");
        // Nine models: the filter appears.
        assert!(content.show_filter);
        assert!(!content.show_context_note);
        // A filter narrows the rows and the bulk actions with them.
        let content = section_content(Some(&v), &v.providers[0], "M1", None, "n1", None, false);
        assert_eq!(content.shown.len(), 1);
        assert!(content.filtered);
        assert!(content.disable_blocked_by_last_model == false);
        // Disabling both enabled models would leave none: blocked by the last model.
        let content = section_content(Some(&v), &v.providers[0], "M", None, "n1", None, false);
        assert!(content.disable_blocked_by_last_model);
        assert!(content.show_last_model_note);
        // Read-only settings: no bulk action at all.
        let fixed = view(false, 2, v.providers[0].models.clone());
        let content = section_content(
            Some(&fixed),
            &fixed.providers[0],
            "",
            None,
            "n1",
            None,
            false,
        );
        assert!(!content.editable);
        assert!(!content.bulk.can_enable);
        assert!(!content.disable_blocked_by_last_model);
        // Context settings show the help line when there are models.
        let content = section_content(Some(&v), &v.providers[0], "", None, "n1", None, true);
        assert!(content.show_context_note);
        // Eight models: no filter.
        let eight = view(
            true,
            0,
            (0..8)
                .map(|index| model(&format!("m{index}"), "M", false))
                .collect(),
        );
        let content = section_content(
            Some(&eight),
            &eight.providers[0],
            "",
            None,
            "n1",
            None,
            false,
        );
        assert!(!content.show_filter);
    }

    #[test]
    fn an_empty_list_says_why() {
        // No matches: the word.
        let v = view(true, 1, vec![model("a", "A", true)]);
        let content = section_content(Some(&v), &v.providers[0], "zzz", None, "n1", None, false);
        assert!(content.shown.is_empty());
        assert_eq!(content.empty_key, Some("models.enabledNoMatches"));
        assert_eq!(content.empty_hint, None);
        // An empty catalog with a hint: the hint instead.
        let empty = view(true, 0, Vec::new());
        let content = section_content(
            Some(&empty),
            &empty.providers[0],
            "",
            None,
            "n1",
            Some("add a model"),
            false,
        );
        assert_eq!(content.empty_key, None);
        assert_eq!(content.empty_hint.as_deref(), Some("add a model"));
        // An empty catalog with no hint: the word.
        let content = section_content(
            Some(&empty),
            &empty.providers[0],
            "",
            None,
            "n1",
            None,
            false,
        );
        assert_eq!(content.empty_key, Some("models.enabledNoMatches"));
        assert!(crate::lib::lib_i18n_messages_en::message("models.enabledNoMatches").is_some());
    }

    #[test]
    fn the_bulk_bodies_route_by_filter() {
        let v = view(true, 3, vec![model("a", "A", true), model("b", "B", false)]);
        let unfiltered = section_content(Some(&v), &v.providers[0], "", None, "n1", None, false);
        let body = bulk_body(&unfiltered, "p", false, &unfiltered.bulk.disable_refs);
        assert_eq!(
            body,
            MutationBody::Provider {
                provider: "p".into(),
                enabled: false
            }
        );
        let filtered = section_content(Some(&v), &v.providers[0], "A", None, "n1", None, false);
        let body = bulk_body(&filtered, "p", false, &filtered.bulk.disable_refs);
        assert_eq!(
            body,
            MutationBody::Models {
                refs: vec!["p/a".into()],
                enabled: false
            }
        );
        assert_eq!(enable_button_key(true), "models.enableShown");
        assert_eq!(enable_button_key(false), "models.enableAll");
        assert_eq!(disable_button_key(true), "models.disableShown");
        assert_eq!(disable_button_key(false), "models.disableAll");
        assert!(bulk_disabled(true, true));
        assert!(bulk_disabled(false, false));
        assert!(!bulk_disabled(false, true));
        for key in [
            "models.enableShown",
            "models.enableAll",
            "models.disableShown",
            "models.disableAll",
            "models.enabledSection",
            "models.enabledCount",
            "models.enabledFilterPlaceholder",
            "models.enabledFilter",
            "models.enabledToggle",
            "models.contextOverrideHelp",
        ] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn the_count_and_filter_words_interpolate() {
        let v = view(true, 2, vec![model("a", "A", true), model("b", "B", true)]);
        assert_eq!(
            count_text(&v.providers[0], &en_params),
            en_params("models.enabledCount", &[("enabled", "2"), ("total", "2")])
        );
        assert_eq!(
            filter_placeholder(12, &en_params),
            en_params("models.enabledFilterPlaceholder", &[("count", "12")])
        );
        assert_eq!(filter_label(&en), en("models.enabledFilter"));
    }

    #[test]
    fn a_row_switch_guards_the_last_model() {
        let v = view(true, 1, vec![model("a", "A", true), model("b", "B", false)]);
        let switch = model_switch(
            Some(&v),
            &v.providers[0].models[0],
            None,
            true,
            "scope",
            "last",
        );
        assert!(switch.checked);
        assert!(!switch.loading);
        // The only enabled model cannot move.
        assert!(switch.disabled);
        assert_eq!(switch.described_by.as_deref(), Some("last"));
        assert_eq!(switch.label_key, "models.enabledToggle");
        assert_eq!(switch.model_name, "A");
        // The other one can.
        let switch = model_switch(
            Some(&v),
            &v.providers[0].models[1],
            None,
            true,
            "scope",
            "last",
        );
        assert!(!switch.disabled);
        assert_eq!(switch.described_by, None);
        // Its own write shows the spinner.
        let switch = model_switch(
            Some(&v),
            &v.providers[0].models[1],
            Some("p/b"),
            true,
            "scope",
            "last",
        );
        assert!(switch.loading);
        assert!(switch.disabled);
        // Read-only settings point at the scope note.
        let switch = model_switch(
            Some(&v),
            &v.providers[0].models[1],
            None,
            false,
            "scope",
            "last",
        );
        assert!(switch.disabled);
        assert_eq!(switch.described_by.as_deref(), Some("scope"));
        // The change names one ref.
        assert_eq!(
            model_switch_body(&v.providers[0].models[1], true),
            MutationBody::Models {
                refs: vec!["p/b".into()],
                enabled: true
            }
        );
    }

    #[test]
    fn the_pin_and_the_context_override_match_source() {
        let mut model = model("a", "A", true);
        assert_eq!(pin_text(&model), None);
        model.thinking_pin = Some("high".into());
        assert_eq!(pin_text(&model).as_deref(), Some("high"));
        // A plain object's numeric contextWindow counts.
        let value = ContextOverrideValue::Object(vec![(
            "contextWindow".into(),
            OverrideField::Number(200_000.0),
        )]);
        assert_eq!(context_override(Some(&value)), Some(200_000));
        // A non-numeric or missing field does not.
        let value =
            ContextOverrideValue::Object(vec![("contextWindow".into(), OverrideField::Other)]);
        assert_eq!(context_override(Some(&value)), None);
        let value =
            ContextOverrideValue::Object(vec![("other".into(), OverrideField::Number(1.0))]);
        assert_eq!(context_override(Some(&value)), None);
        // An array or a non-object is not read at all.
        assert_eq!(context_override(Some(&ContextOverrideValue::Other)), None);
        assert_eq!(context_override(None), None);
    }
}
