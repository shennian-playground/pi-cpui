//! Translated from pi-web components/HttpProxyForm.tsx.
//!
//! The Network proxy row of Settings › General: a switch, the address field it
//! opens, and a note naming the environment variables in use.
//!
//! TODO(untranslated): HttpProxyForm the React form (`ConfigButton`,
//! `ConfigSwitch`, `<input>`, focus) and the `fetch` round trip. The form's
//! state machine, its derived values and the save/toggle/error decisions are
//! translated below.

use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;

/// `fetch("/api/http-proxy")`, read on mount and written with `PUT`.
pub const HTTP_PROXY_ENDPOINT: &str = "/api/http-proxy";
pub const HTTP_PROXY_METHOD_SAVE: &str = "PUT";
pub const HTTP_PROXY_CONTENT_TYPE: &str = "application/json";
/// `placeholder="http://127.0.0.1:7890"`.
pub const HTTP_PROXY_PLACEHOLDER: &str = "http://127.0.0.1:7890";
/// `className="config-add-source-input"`.
pub const HTTP_PROXY_INPUT_CLASS: &str = "config-add-source-input";
pub const HTTP_PROXY_INPUT_MODE: &str = "url";
/// `id="settings-proxy-source"` / `id="settings-proxy-error"`.
pub const PROXY_SOURCE_ID: &str = "settings-proxy-source";
pub const PROXY_ERROR_ID: &str = "settings-proxy-error";
pub const PROXY_SWITCH_OPTION_CLASS: &str = "settings-chat-option settings-chat-switch-option";
pub const PROXY_OPTIONS_CLASS: &str = "settings-chat-options";
pub const PROXY_HEADING_CLASS: &str = "settings-general-heading";
pub const PROXY_DESCRIPTION_CLASS: &str = "settings-general-description";
pub const PROXY_ERROR_CLASS: &str = "settings-general-error";
/// `settings.httpProxyEnvironment` — `{protocol} uses the {source} environment variable.`
pub const PROXY_ENVIRONMENT_KEY: &str = "settings.httpProxyEnvironment";

/// `ERROR_KEYS`: the state names and the message each one shows.
pub const ERROR_KEYS: [(&str, &str); 4] = [
    ("load", "settings.httpProxyLoadFailed"),
    ("save", "settings.httpProxySaveFailed"),
    ("proxy-required", "settings.httpProxyRequired"),
    ("invalid-proxy", "settings.httpProxyInvalid"),
];

/// `useState<keyof typeof ERROR_KEYS | null>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpProxyError {
    Load,
    Save,
    ProxyRequired,
    InvalidProxy,
}

impl HttpProxyError {
    /// The state name as it appears in `ERROR_KEYS`.
    pub fn name(self) -> &'static str {
        match self {
            HttpProxyError::Load => "load",
            HttpProxyError::Save => "save",
            HttpProxyError::ProxyRequired => "proxy-required",
            HttpProxyError::InvalidProxy => "invalid-proxy",
        }
    }

    /// `t(ERROR_KEYS[error])`, English table.
    pub fn message_key(self) -> &'static str {
        ERROR_KEYS
            .iter()
            .find(|(name, _)| *name == self.name())
            .map(|(_, key)| *key)
            .unwrap_or("settings.httpProxySaveFailed")
    }

    pub fn message(self) -> &'static str {
        let key = self.message_key();
        message(key).unwrap_or(key)
    }

    /// `reason === "proxy-required" || reason === "invalid-proxy"`: the two the
    /// server can answer with, which mark the address field instead of the
    /// whole form.
    pub fn from_reason(reason: &str) -> Option<HttpProxyError> {
        match reason {
            "proxy-required" => Some(HttpProxyError::ProxyRequired),
            "invalid-proxy" => Some(HttpProxyError::InvalidProxy),
            _ => None,
        }
    }

    /// `addressError`: the field, not the form, is wrong.
    pub fn is_address_error(self) -> bool {
        matches!(self, HttpProxyError::ProxyRequired | HttpProxyError::InvalidProxy)
    }
}

/// `HttpProxySettingsResponse`, the fields this form reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HttpProxySettings {
    pub enabled: bool,
    /// The server sends the address without the credentials a saved URL may
    /// hold.
    pub display_address: String,
    /// `sources`: protocol -> where it came from (`settings`, `direct`, or an
    /// environment variable name).
    pub sources: Vec<(String, String)>,
}

/// The form's state (`settings`, `opened`, `draft`, `saving`, `error`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HttpProxyFormState {
    /// `null` until the mount request answers.
    pub settings: Option<HttpProxySettings>,
    /// Switching on only opens the field; nothing is saved until an address is.
    pub opened: bool,
    /// `null` means "show the saved address".
    pub draft: Option<String>,
    pub saving: bool,
    pub error: Option<HttpProxyError>,
}

/// The resolved values of one render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpProxyView {
    /// `settings?.displayAddress ?? ""`.
    pub saved_address: String,
    /// `draft ?? savedAddress`.
    pub address: String,
    /// `address.trim() !== savedAddress`.
    pub changed: bool,
    /// `settings?.enabled === true || opened`.
    pub checked: bool,
    /// The source note, already joined; empty when nothing is inherited.
    pub source_note: String,
    /// `sourceNote ? "settings-proxy-source" : undefined`.
    pub described_by: Option<&'static str>,
    pub address_error: bool,
    /// `checked && changed`: the Save button is shown.
    pub show_save: bool,
    /// `disabled={!settings}` on the switch.
    pub switch_disabled: bool,
    /// `loading={saving || (!settings && !error)}`.
    pub switch_loading: bool,
    /// `readOnly={saving}` on the address field.
    pub input_read_only: bool,
    pub error: Option<HttpProxyError>,
    pub error_message: Option<&'static str>,
}

impl HttpProxyFormState {
    pub fn saved_address(&self) -> &str {
        self.settings.as_ref().map(|settings| settings.display_address.as_str()).unwrap_or("")
    }

    pub fn address(&self) -> String {
        self.draft.clone().unwrap_or_else(|| self.saved_address().to_string())
    }

    pub fn checked(&self) -> bool {
        self.settings.as_ref().map(|settings| settings.enabled).unwrap_or(false) || self.opened
    }

    pub fn changed(&self) -> bool {
        self.address().trim() != self.saved_address()
    }

    /// `sources && sources.http === sources.https ? { "HTTP/HTTPS": sources.http } : sources`
    pub fn sources_by_protocol(&self) -> Vec<(String, String)> {
        let settings = match &self.settings {
            Some(settings) => settings,
            None => return Vec::new(),
        };
        let source = |protocol: &str| {
            settings
                .sources
                .iter()
                .find(|(key, _)| key == protocol)
                .map(|(_, value)| value.clone())
        };
        let http = source("http");
        let https = source("https");
        if http.is_some() && http == https {
            vec![("HTTP/HTTPS".to_string(), http.unwrap())]
        } else {
            settings.sources.clone()
        }
    }

    /// `sourceNote`: the inherited protocols, in map order, each rendered with
    /// `settings.httpProxyEnvironment` and joined by a space. `settings` and
    /// `direct` are the form's own choices, so they are left out.
    pub fn source_note(&self) -> String {
        self.sources_by_protocol()
            .into_iter()
            .filter(|(_, source)| source != "settings" && source != "direct")
            .map(|(protocol, source)| {
                let template = message(PROXY_ENVIRONMENT_KEY).unwrap_or(PROXY_ENVIRONMENT_KEY);
                interpolate_message(
                    template,
                    &[("protocol", &protocol.to_uppercase()), ("source", &source)],
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn view(&self) -> HttpProxyView {
        let source_note = self.source_note();
        let checked = self.checked();
        let changed = self.changed();
        HttpProxyView {
            saved_address: self.saved_address().to_string(),
            address: self.address(),
            changed,
            checked,
            described_by: if source_note.is_empty() { None } else { Some(PROXY_SOURCE_ID) },
            address_error: self.error.map(HttpProxyError::is_address_error).unwrap_or(false),
            show_save: checked && changed,
            switch_disabled: self.settings.is_none(),
            switch_loading: self.saving || (self.settings.is_none() && self.error.is_none()),
            input_read_only: self.saving,
            source_note,
            error: self.error,
            error_message: self.error.map(HttpProxyError::message),
        }
    }
}

/// `saveProxy`'s body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpProxyUpdate {
    Disable,
    Enable { http_proxy: String },
}

/// `JSON.stringify(update)`.
pub fn http_proxy_update_body(update: &HttpProxyUpdate) -> String {
    match update {
        HttpProxyUpdate::Disable => "{\"enabled\":false}".to_string(),
        HttpProxyUpdate::Enable { http_proxy } => {
            format!("{{\"enabled\":true,\"httpProxy\":{}}}", json_string(http_proxy))
        }
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            character if (character as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", character as u32)),
            character => out.push(character),
        }
    }
    out.push('"');
    out
}

/// `if (!settings || saving) return;` — a save with nothing loaded, or one
/// already in flight, is dropped.
pub fn can_save_proxy(state: &HttpProxyFormState) -> bool {
    state.settings.is_some() && !state.saving
}

/// The start of `saveProxy`: clear the error, mark saving.
pub fn begin_save_proxy(state: &mut HttpProxyFormState) {
    state.error = None;
    state.saving = true;
}

/// The `!response.ok` branch: the two known reasons mark the field and refocus
/// it, anything else (or a body without a reason) is a plain save failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveFailureDecision {
    pub error: HttpProxyError,
    /// `inputRef.current?.focus()`.
    pub focus_input: bool,
}

pub fn save_proxy_failure(reason: Option<&str>) -> SaveFailureDecision {
    match reason.and_then(HttpProxyError::from_reason) {
        Some(error) => SaveFailureDecision { error, focus_input: true },
        None => SaveFailureDecision { error: HttpProxyError::Save, focus_input: false },
    }
}

/// Apply the failure decision to the form.
pub fn apply_save_failure(state: &mut HttpProxyFormState, reason: Option<&str>) {
    let decision = save_proxy_failure(reason);
    state.error = Some(decision.error);
    state.saving = false;
}

/// The success branch: the response replaces the settings, the draft is
/// dropped and the field closes.
pub fn apply_save_success(state: &mut HttpProxyFormState, settings: HttpProxySettings) {
    state.settings = Some(settings);
    state.draft = None;
    state.opened = false;
    state.saving = false;
}

/// The `catch` branch: `setError("save")`.
pub fn apply_save_throw(state: &mut HttpProxyFormState) {
    state.error = Some(HttpProxyError::Save);
    state.saving = false;
}

/// The mount request failing: `setError("load")`.
pub fn apply_load_failure(state: &mut HttpProxyFormState) {
    state.error = Some(HttpProxyError::Load);
}

/// `toggle(enabled)`: clear the error and the draft, then open the field or
/// save the disable — a switch that is already off just closes the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToggleOutcome {
    Opened,
    SaveDisable,
    Closed,
}

pub fn toggle_proxy(state: &mut HttpProxyFormState, enabled: bool) -> ToggleOutcome {
    state.error = None;
    state.draft = None;
    if enabled {
        state.opened = true;
        return ToggleOutcome::Opened;
    }
    if state.settings.as_ref().map(|settings| settings.enabled).unwrap_or(false) {
        ToggleOutcome::SaveDisable
    } else {
        state.opened = false;
        ToggleOutcome::Closed
    }
}

/// The form's `onSubmit`: only a changed address is saved, trimmed.
pub fn submit_proxy(state: &HttpProxyFormState) -> Option<HttpProxyUpdate> {
    if state.changed() {
        Some(HttpProxyUpdate::Enable { http_proxy: state.address().trim().to_string() })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loaded(enabled: bool, address: &str, sources: Vec<(&str, &str)>) -> HttpProxyFormState {
        HttpProxyFormState {
            settings: Some(HttpProxySettings {
                enabled,
                display_address: address.to_string(),
                sources: sources.into_iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
            }),
            ..Default::default()
        }
    }

    #[test]
    fn http_proxy_form_matches_source() {
        assert_eq!(HTTP_PROXY_ENDPOINT, "/api/http-proxy");
        assert_eq!(HTTP_PROXY_PLACEHOLDER, "http://127.0.0.1:7890");
        assert_eq!(ERROR_KEYS.len(), 4);
        assert_eq!(ERROR_KEYS[3], ("invalid-proxy", "settings.httpProxyInvalid"));
    }

    #[test]
    fn derived_values_before_the_load_answers() {
        let state = HttpProxyFormState::default();
        let view = state.view();
        assert_eq!(view.address, "");
        assert!(!view.changed);
        assert!(!view.checked);
        assert!(!view.show_save);
        assert!(view.switch_disabled);
        assert!(view.switch_loading);
        assert_eq!(view.described_by, None);
        assert_eq!(view.error_message, None);
    }

    #[test]
    fn draft_and_address_trimming() {
        let mut state = loaded(true, "http://127.0.0.1:7890", vec![]);
        assert!(!state.changed());
        state.draft = Some(" http://proxy:8080 ".to_string());
        assert!(state.changed());
        assert_eq!(state.address(), " http://proxy:8080 ");
        let update = submit_proxy(&state).unwrap();
        assert_eq!(update, HttpProxyUpdate::Enable { http_proxy: "http://proxy:8080".to_string() });
        assert_eq!(
            http_proxy_update_body(&update),
            "{\"enabled\":true,\"httpProxy\":\"http://proxy:8080\"}"
        );
        assert_eq!(http_proxy_update_body(&HttpProxyUpdate::Disable), "{\"enabled\":false}");
    }

    #[test]
    fn unchanged_address_does_not_submit() {
        let state = loaded(true, "http://127.0.0.1:7890", vec![]);
        assert_eq!(submit_proxy(&state), None);
    }

    #[test]
    fn toggle_decisions() {
        let mut state = loaded(false, "", vec![]);
        assert_eq!(toggle_proxy(&mut state, true), ToggleOutcome::Opened);
        assert!(state.opened);
        assert!(state.checked());
        assert_eq!(toggle_proxy(&mut state, false), ToggleOutcome::Closed);
        assert!(!state.opened);

        let mut enabled = loaded(true, "http://127.0.0.1:7890", vec![]);
        assert_eq!(toggle_proxy(&mut enabled, false), ToggleOutcome::SaveDisable);
        assert!(enabled.error.is_none());
        assert_eq!(enabled.draft, None);
    }

    #[test]
    fn save_is_dropped_without_settings_or_while_saving() {
        assert!(!can_save_proxy(&HttpProxyFormState::default()));
        let mut state = loaded(true, "", vec![]);
        assert!(can_save_proxy(&state));
        state.saving = true;
        assert!(!can_save_proxy(&state));
    }

    #[test]
    fn failure_reasons_mark_the_field() {
        let mut state = loaded(true, "http://127.0.0.1:7890", vec![]);
        state.saving = true;
        begin_save_proxy(&mut state);
        apply_save_failure(&mut state, Some("proxy-required"));
        assert_eq!(state.error, Some(HttpProxyError::ProxyRequired));
        assert!(!state.saving);
        let view = state.view();
        assert!(view.address_error);
        assert_eq!(view.error_message, Some("Enter a proxy address to enable it."));

        apply_save_failure(&mut state, Some("invalid-proxy"));
        assert!(state.view().address_error);

        apply_save_failure(&mut state, Some("other"));
        assert_eq!(state.error, Some(HttpProxyError::Save));
        assert!(!state.view().address_error);
        apply_save_failure(&mut state, None);
        assert_eq!(state.error, Some(HttpProxyError::Save));
        assert_eq!(save_proxy_failure(Some("proxy-required")).focus_input, true);
        assert_eq!(save_proxy_failure(None).focus_input, false);
    }

    #[test]
    fn success_and_throw_paths() {
        let mut state = loaded(false, "", vec![]);
        state.opened = true;
        state.draft = Some("http://proxy:8080".to_string());
        state.saving = true;
        apply_save_success(&mut state, HttpProxySettings { enabled: true, display_address: "http://proxy:8080".into(), sources: vec![] });
        assert_eq!(state.draft, None);
        assert!(!state.opened);
        assert!(!state.saving);
        assert!(state.settings.as_ref().unwrap().enabled);

        let mut state = loaded(true, "", vec![]);
        apply_save_throw(&mut state);
        assert_eq!(state.error, Some(HttpProxyError::Save));
        assert!(!state.saving);

        let mut state = HttpProxyFormState::default();
        apply_load_failure(&mut state);
        assert_eq!(state.error, Some(HttpProxyError::Load));
        assert_eq!(state.view().error_message, Some("Could not read the global proxy settings."));
    }

    #[test]
    fn source_note_names_inherited_protocols_only() {
        let state = loaded(true, "", vec![("http", "HTTPS_PROXY"), ("https", "HTTPS_PROXY")]);
        assert_eq!(
            state.sources_by_protocol(),
            vec![("HTTP/HTTPS".to_string(), "HTTPS_PROXY".to_string())]
        );
        assert_eq!(
            state.source_note(),
            "HTTP/HTTPS uses the HTTPS_PROXY environment variable."
        );
        assert_eq!(state.view().described_by, Some("settings-proxy-source"));

        let own = loaded(true, "", vec![("http", "settings"), ("https", "direct")]);
        assert_eq!(own.source_note(), "");
        assert_eq!(own.view().described_by, None);

        let mixed = loaded(true, "", vec![("http", "settings"), ("https", "ALL_PROXY")]);
        assert_eq!(mixed.sources_by_protocol().len(), 2);
        assert_eq!(mixed.source_note(), "HTTPS uses the ALL_PROXY environment variable.");
    }
}
