//! Translated from pi-web hooks/useSessionModels.ts, function by function:
//! `MODELS_RETRY_DELAYS_MS = [2_000, 5_000, 10_000]` and `delay`,
//! `asConcreteThinkingLevel` (null for empty and for `"auto"`, else the value),
//! the three display chains — `currentModel = currentModelOverride ??
//! liveModel ?? context?.model ?? pendingModel ?? null`, `displayModel =
//! isNew ? (newSessionModel ?? newSessionDefaultModel) : (currentModel ??
//! (context?.messageCount === 0 ? newSessionDefaultModel : null))`,
//! `currentThinkingLevel = currentThinkingOverride ?? liveThinkingLevel ??
//! contextThinkingLevel` where `contextThinkingLevel` drops `"off"` and empty —
//! and `displayThinkingLevel` with `clampThinkingLevel(level,
//! displayModelLevels)` for a session that has yet to start, `syncLiveModel`,
//! `applySessionRead` (a switch still in flight keeps its model, the reasoning
//! override goes, and a read level other than `"off"` becomes the live one),
//! `applyNewSessionStartState` (only when the user did not pick others since
//! the read), `handleModelChange` (the `isNew` branch: set the override,
//! `setPendingModel`, the new model's automatic level from
//! `thinkingLevelPins["provider/modelId"] ?? defaultThinkingLevel`, ensure a
//! session id, `set_model`, then `set_thinking_level` when a pick or pin
//! exists, else read `agentStatusUrl` for the level pi took; the open-session
//! branch: `modelSwitchPendingRef` guard, optimistic override, `set_model`,
//! mid-run syncs live state instead of reloading, otherwise `loadSession`,
//! and on failure the error notice `Failed to switch model: …` plus a reload),
//! `loadModels` (the URL with `?cwd=`, the non-ok detail from `error` and
//! `missingCwdFromBody`, the retry of the list and the "picked model not
//! offered" rule: an empty list, an active scope or a listed model keeps the
//! pick), `loadAllModels` (`?scope=all`, merging only what is missing, nulling
//! the in-flight marker on failure), the star commits
//! (`/api/models/default` `PUT`, the `Default model: …` / `Default reasoning
//! level: …` notices and the failure notices), and the retry loop with
//! `AbortController`.
//!
//! TODO(untranslated): `fetch`, `AbortController`, `setTimeout`,
//! `console.error` — network, timers and logging; the URLs, the guards, the
//! chains, the retry delays and every notice string are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect`/`useCallback` — React;
//! the state is `SessionModelsState`.
//! Integration: `agentStatusUrl`/`sendAgentCommand` (lib/agent-client.ts),
//! `missingCwdFromBody` (lib/missing-cwd.ts), `clampThinkingLevel`
//! (lib/thinking-levels.ts), `NoticeType` (lib/notice-queue.ts) are other
//! lines' files; their contracts are restated.

pub const MODULE: &str = "hooks/useSessionModels.ts";

/// Retry temporary model-list failures without requiring a page refresh.
pub const MODELS_RETRY_DELAYS_MS: [u64; 3] = [2_000, 5_000, 10_000];
/// The model list's URL and the all-scope one.
pub const MODELS_URL: &str = "/api/models";
pub const MODELS_ALL_SCOPE_PARAM: &str = "scope=all";
/// The default-preferences endpoint the selectors' star PUTs.
pub const MODELS_DEFAULT_URL: &str = "/api/models/default";
/// The `set_model` / `set_thinking_level` commands.
pub const CMD_SET_MODEL: &str = "set_model";
pub const CMD_SET_THINKING_LEVEL: &str = "set_thinking_level";
/// The three notice strings.
pub const NOTICE_DEFAULT_MODEL_PREFIX: &str = "Default model: ";
pub const NOTICE_DEFAULT_THINKING_PREFIX: &str = "Default reasoning level: ";
pub const NOTICE_SWITCH_MODEL_FAILED_PREFIX: &str = "Failed to switch model: ";
pub const NOTICE_SAVE_DEFAULT_MODEL_FAILED_PREFIX: &str = "Failed to save default model: ";
pub const NOTICE_SAVE_DEFAULT_THINKING_FAILED_PREFIX: &str = "Failed to save default reasoning level: ";
/// The two `console.error` strings.
pub const ERR_SET_MODEL: &str = "Failed to set model:";
pub const ERR_SET_THINKING_LEVEL: &str = "Failed to set thinking level:";
/// `Failed to load models (HTTP ${res.status})`.
pub const ERR_LOAD_MODELS_PREFIX: &str = "Failed to load models (HTTP ";
/// The thinking levels a concrete pick can be.
pub const THINKING_LEVEL_OPTIONS: [&str; 7] = [
    "off", "minimal", "low", "medium", "high", "xhigh", "max",
];
/// The automatic choice, which is never a concrete level.
pub const THINKING_LEVEL_AUTO: &str = "auto";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedModel {
    pub provider: String,
    pub model_id: String,
}

/// `asConcreteThinkingLevel`: `null` for empty and for `"auto"`.
pub fn as_concrete_thinking_level(value: Option<&str>) -> Option<String> {
    match value {
        None => None,
        Some(value) if value.is_empty() || value == THINKING_LEVEL_AUTO => None,
        Some(value) => Some(value.to_string()),
    }
}

/// `loadModels`'s URL: `modelCwd ? "/api/models?cwd=…" : "/api/models"`.
pub fn models_url(model_cwd: &str) -> String {
    if model_cwd.is_empty() {
        MODELS_URL.to_string()
    } else {
        format!("{MODELS_URL}?cwd={}", encode_uri_component(model_cwd))
    }
}

/// `loadAllModels`'s URL: `?scope=all` plus the cwd when there is one.
pub fn all_models_url(model_cwd: &str) -> String {
    if model_cwd.is_empty() {
        format!("{MODELS_URL}?{MODELS_ALL_SCOPE_PARAM}")
    } else {
        format!("{MODELS_URL}?{MODELS_ALL_SCOPE_PARAM}&cwd={}", encode_uri_component(model_cwd))
    }
}

/// `encodeURIComponent`, near enough for the paths this takes: everything but
/// the unreserved set is percent-encoded, a space becomes `%20`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The non-ok error message: `Failed to load models (HTTP ${status})`, or the
/// body's `error` when it carries one, or the cwd-gone message when the body
/// named a missing cwd (in which case `modelError` is cleared and
/// `modelsMissingCwd` set instead).
pub fn load_models_error_message(body_error: Option<&str>, status: u16) -> String {
    match body_error {
        Some(error) if !error.is_empty() => error.to_string(),
        _ => format!("{ERR_LOAD_MODELS_PREFIX}{status})"),
    }
}

/// `set_model` on a new session: after `set_model`, the level to send — the
/// pick when there is one, else the model's pin, else none (and then the
/// composer reads the level pi took).
pub fn new_session_start_level(
    override_level: Option<&str>,
    pin: Option<&str>,
) -> Option<String> {
    override_level
        .map(|level| level.to_string())
        .or_else(|| as_concrete_thinking_level(pin))
}

/// The pinned level for a model, the keys the source uses:
/// `thinkingLevelPins["provider/modelId"]` in the new-session branch and
/// `[`${provider}/${modelId}`]` here.
pub fn thinking_level_pin<'a>(pins: &'a [(String, String)], provider: &str, model_id: &str) -> Option<&'a str> {
    let key = format!("{provider}/{model_id}");
    pins.iter()
        .find(|(name, _)| *name == key)
        .map(|(_, level)| level.as_str())
}

/// The new session's starting model: the pick when it is offered — an empty
/// list offers nothing to compare with, an active scope does not wipe out an
/// intentionally selected unscoped model — else the list's default.
pub fn new_session_start_model_kept(
    picked: Option<&SelectedModel>,
    list_len: usize,
    is_scoped: bool,
    listed: impl Fn(&SelectedModel) -> bool,
) -> bool {
    match picked {
        None => false,
        Some(pick) => list_len == 0 || is_scoped || listed(pick),
    }
}

/// `failedToSetModel`'s notice text.
pub fn switch_model_failed_message(message: &str) -> String {
    format!("{NOTICE_SWITCH_MODEL_FAILED_PREFIX}{message}")
}

/// The star's two notices.
pub fn default_model_notice(provider: &str, model_id: &str) -> String {
    format!("{NOTICE_DEFAULT_MODEL_PREFIX}{provider}/{model_id}")
}

pub fn default_thinking_notice(level: &str) -> String {
    format!("{NOTICE_DEFAULT_THINKING_PREFIX}{level}")
}

/// The model thinking-level map lookup: `modelThinkingLevels["provider:modelId"]`.
pub fn display_model_levels<'a>(
    levels: &'a [(String, Vec<String>)],
    provider: &str,
    model_id: &str,
) -> Option<&'a [String]> {
    let key = format!("{provider}:{model_id}");
    levels
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, list)| list.as_slice())
}

/// `startingThinkingLevel`: a level the model does not offer moves to the
/// nearest it does (`clampThinkingLevel`); without a level list the level
/// stays as given.
pub fn starting_thinking_level(
    level: Option<&str>,
    levels: Option<&[String]>,
    clamp: impl Fn(&str, &[String]) -> String,
) -> Option<String> {
    match (level, levels) {
        (None, _) => None,
        (Some(level), None) => Some(level.to_string()),
        (Some(level), Some(levels)) => Some(clamp(level, levels)),
    }
}

/// The retry loop's delay for an attempt that just failed: `None` when the
/// attempts are exhausted (the source's `attempt >= MODELS_RETRY_DELAYS_MS.length`).
pub fn models_retry_delay(attempt: usize) -> Option<u64> {
    MODELS_RETRY_DELAYS_MS.get(attempt).copied()
}

/// One step of the retry loop: stop immediately when aborted or the error is
/// an AbortError; otherwise retry after the attempt's delay, or stop when the
/// three delays are spent.
pub fn models_retry_plan(attempt: usize, aborted: bool, abort_error: bool) -> Option<u64> {
    if aborted || abort_error {
        return None;
    }
    models_retry_delay(attempt)
}

/// `const modelCwd = newSessionCwd ?? session?.cwd ?? ""` — nullish
/// coalescing, so an empty `newSessionCwd` is kept, not skipped.
pub fn effective_model_cwd(new_session_cwd: Option<&str>, session_cwd: Option<&str>) -> String {
    new_session_cwd
        .or(session_cwd)
        .unwrap_or("")
        .to_string()
}

/// The default model is shown only when it is in the folder's `modelList`
/// (same provider and id); otherwise the default is null.
pub fn default_model_in_list(
    default_model: Option<&SelectedModel>,
    model_list: &[SelectedModel],
) -> Option<SelectedModel> {
    let default_model = default_model?;
    model_list
        .iter()
        .find(|entry| {
            entry.provider == default_model.provider && entry.model_id == default_model.model_id
        })
        .cloned()
}

/// `typeof d.missingCwd === "string" && d.missingCwd ? d.missingCwd : null`.
pub fn missing_cwd_value(missing_cwd: Option<&str>) -> Option<String> {
    match missing_cwd {
        Some(value) if !value.is_empty() => Some(value.to_string()),
        _ => None,
    }
}

/// `handleModelChange`'s `isNew` branch picks the model, its pending value and
/// the automatic level shown while a pick hides the default:
/// `pin ?? defaultThinkingLevel`.
pub fn new_session_model_choice(
    provider: &str,
    model_id: &str,
    pins: &[(String, String)],
    default_thinking_level: Option<&str>,
) -> (SelectedModel, Option<String>) {
    let selected = SelectedModel {
        provider: provider.to_string(),
        model_id: model_id.to_string(),
    };
    let level = thinking_level_pin(pins, provider, model_id)
        .map(|level| level.to_string())
        .or_else(|| default_thinking_level.map(|level| level.to_string()));
    (selected, level)
}

/// The `/api/models/default` PUT body: `JSON.stringify({ ...(cwd ? { cwd } :
/// {}), ...edit })` — `cwd` omitted when absent, then the one edit field.
pub fn save_default_preferences_body(
    cwd: Option<&str>,
    provider: Option<&str>,
    model_id: Option<&str>,
    thinking_level: Option<&str>,
) -> String {
    let mut fields: Vec<String> = Vec::new();
    if let Some(cwd) = cwd {
        fields.push(format!("\"cwd\":{}", json_string(cwd)));
    }
    if let (Some(provider), Some(model_id)) = (provider, model_id) {
        fields.push(format!("\"provider\":{}", json_string(provider)));
        fields.push(format!("\"modelId\":{}", json_string(model_id)));
    }
    if let Some(level) = thinking_level {
        fields.push(format!("\"thinkingLevel\":{}", json_string(level)));
    }
    format!("{{{}}}", fields.join(","))
}

fn json_string(text: &str) -> String {
    format!(
        "\"{}\"",
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}

/// The hook's state.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SessionModelsState {
    pub is_new: bool,
    pub message_count: u32,
    pub model_names: Vec<(String, String)>,
    pub model_list: Vec<String>,
    pub models_listed: bool,
    pub model_error: Option<String>,
    pub models_missing_cwd: Option<String>,
    pub model_scope_warnings: Vec<String>,
    pub is_model_scope_active: bool,
    pub all_model_list: Option<Vec<String>>,
    pub all_models_loading: bool,
    pub model_thinking_levels: Vec<(String, Vec<String>)>,
    pub new_session_model: Option<SelectedModel>,
    pub new_session_default_model: Option<SelectedModel>,
    pub new_session_thinking_level: Option<String>,
    pub new_session_default_thinking_level: Option<String>,
    pub saved_default_thinking_level: Option<String>,
    pub current_thinking_override: Option<String>,
    pub live_thinking_level: Option<String>,
    pub current_model_override: Option<SelectedModel>,
    pub live_model: Option<SelectedModel>,
    pub pending_model: Option<SelectedModel>,
    pub model_switching: bool,
    pub model_switch_pending: bool,
    pub context_model: Option<SelectedModel>,
    pub context_thinking_level: Option<String>,
    pub thinking_level_pins: Vec<(String, String)>,
    pub default_thinking_level: Option<String>,
}

impl SessionModelsState {
    /// `currentModel`.
    pub fn current_model(&self) -> Option<SelectedModel> {
        self.current_model_override
            .clone()
            .or_else(|| self.live_model.clone())
            .or_else(|| self.context_model.clone())
            .or_else(|| self.pending_model.clone())
    }

    /// `displayModel`.
    pub fn display_model(&self) -> Option<SelectedModel> {
        if self.is_new {
            self.new_session_model
                .clone()
                .or_else(|| self.new_session_default_model.clone())
        } else {
            self.current_model().or_else(|| {
                if self.message_count == 0 {
                    self.new_session_default_model.clone()
                } else {
                    None
                }
            })
        }
    }

    /// `contextThinkingLevel`: `context?.thinkingLevel && !== "off" ? … : null`.
    pub fn context_thinking(&self) -> Option<String> {
        match self.context_thinking_level.as_deref() {
            Some(level) if level != "off" && !level.is_empty() => as_concrete_thinking_level(Some(level)),
            _ => None,
        }
    }

    /// `currentThinkingLevel`.
    pub fn current_thinking_level(&self) -> Option<String> {
        self.current_thinking_override
            .clone()
            .or_else(|| self.live_thinking_level.clone())
            .or_else(|| self.context_thinking())
    }

    /// `displayThinkingLevel` without a clamp (the model offers the level).
    pub fn display_thinking_level(&self) -> Option<String> {
        if self.is_new {
            self.new_session_thinking_level
                .clone()
                .or_else(|| self.new_session_default_thinking_level.clone())
        } else {
            self.current_thinking_level().or_else(|| {
                if self.message_count == 0 {
                    self.new_session_default_thinking_level.clone()
                } else {
                    None
                }
            })
        }
    }

    /// `syncLiveModel(state)`: the live model and (when defined) the live level.
    pub fn sync_live_model(&mut self, model: Option<(String, String)>, thinking_level: Option<&str>) {
        self.live_model = model.map(|(provider, model_id)| SelectedModel {
            provider,
            model_id,
        });
        if let Some(level) = thinking_level {
            self.live_thinking_level = as_concrete_thinking_level(Some(level));
        }
    }

    /// `applySessionRead`: a switch in flight keeps its model; the reasoning
    /// override goes; a read level other than `"off"` becomes the live one.
    pub fn apply_session_read(&mut self, read_thinking_level: Option<&str>) {
        if !self.model_switch_pending {
            self.current_model_override = None;
        }
        self.current_thinking_override = None;
        if let Some(level) = read_thinking_level {
            if level != "off" && !level.is_empty() {
                self.live_thinking_level = as_concrete_thinking_level(Some(level));
            }
        }
    }

    /// `applyNewSessionStartState`: the model and level a fresh composer's
    /// session started with, unless the user picked others since.
    pub fn apply_new_session_start_state(
        &mut self,
        state_model: Option<SelectedModel>,
        state_thinking_level: Option<&str>,
        selected_model: Option<&SelectedModel>,
        selected_thinking_level: Option<&str>,
    ) {
        if let Some(model) = state_model {
            if self.new_session_model == selected_model.cloned() {
                if selected_model.is_none() {
                    self.new_session_default_model = Some(model.clone());
                }
                self.pending_model = Some(model);
            }
        }
        if let Some(level) = state_thinking_level {
            if self.new_session_thinking_level.as_deref() == selected_thinking_level {
                self.live_thinking_level = as_concrete_thinking_level(Some(level));
                if selected_thinking_level.is_none() {
                    self.new_session_default_thinking_level = as_concrete_thinking_level(Some(level));
                }
            }
        }
    }

    /// `loadModels`'s success: the maps are replaced, so the all-scope list is
    /// dropped and has to be loaded again.
    pub fn apply_models_response(
        &mut self,
        model_names: Vec<(String, String)>,
        model_list: Vec<String>,
        model_error: Option<String>,
        warnings: Vec<String>,
        is_scoped: bool,
        levels: Vec<(String, Vec<String>)>,
        default_model_listed: Option<SelectedModel>,
        pins: Vec<(String, String)>,
        default_thinking: Option<String>,
        saved_default_thinking: Option<String>,
        missing_cwd: Option<String>,
    ) {
        self.models_missing_cwd = missing_cwd;
        self.model_names = model_names;
        self.model_error = model_error;
        self.model_scope_warnings = warnings;
        self.is_model_scope_active = is_scoped;
        self.all_model_list = None;
        self.all_models_loading = false;
        self.model_thinking_levels = levels;
        self.model_list = model_list;
        self.models_listed = true;
        self.new_session_default_model = default_model_listed;
        self.thinking_level_pins = pins;
        self.default_thinking_level = as_concrete_thinking_level(default_thinking.as_deref());
        self.saved_default_thinking_level = as_concrete_thinking_level(saved_default_thinking.as_deref());
    }

    /// `loadModels`'s failure: a moved or deleted project folder is not a
    /// model problem.
    pub fn apply_models_failure(&mut self, cwd_gone: Option<String>, message: String) {
        self.models_missing_cwd = cwd_gone.clone();
        self.model_error = match cwd_gone {
            Some(_) => None,
            None => Some(message),
        };
    }

    /// `loadAllModels` merges only what is missing: `{...d.models, ...prev}`.
    pub fn merge_all_scope(
        &mut self,
        model_names: Vec<(String, String)>,
        levels: Vec<(String, Vec<String>)>,
        model_list: Vec<String>,
    ) {
        for (name, value) in model_names {
            if !self.model_names.iter().any(|(known, _)| *known == name) {
                self.model_names.push((name, value));
            }
        }
        for (name, list) in levels {
            if !self.model_thinking_levels.iter().any(|(known, _)| *known == name) {
                self.model_thinking_levels.push((name, list));
            }
        }
        self.all_model_list = Some(model_list);
    }

    /// The `modelChange` guard for an open session: no sid or a switch already
    /// pending does nothing.
    pub fn may_switch_model(&self, has_sid: bool) -> bool {
        has_sid && !self.model_switch_pending
    }

    /// The new-session branch's `stillShown` guard.
    pub fn still_shown(&self, mounted: bool, current_sid_matches: bool, override_matches: bool) -> bool {
        mounted && current_sid_matches && override_matches
    }

    /// A switch's optimistic start.
    pub fn begin_model_switch(&mut self, target: SelectedModel) -> Option<SelectedModel> {
        let previous = self.current_model_override.clone();
        self.model_switch_pending = true;
        self.current_model_override = Some(target);
        self.model_switching = true;
        previous
    }

    /// A switch's success: the live model takes the server's answer, and the
    /// pending flag clears.
    pub fn finish_model_switch(&mut self, provider: String, model_id: String, mid_run: bool) {
        self.live_model = Some(SelectedModel { provider, model_id });
        self.model_switch_pending = false;
        if mid_run {
            self.current_model_override = None;
        }
    }

    /// A switch's failure: restore the previous override, set the error
    /// notice, clear the pending flag.
    pub fn fail_model_switch(&mut self, previous: Option<SelectedModel>, message: &str) -> String {
        self.model_switch_pending = false;
        self.current_model_override = previous;
        switch_model_failed_message(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(MODELS_RETRY_DELAYS_MS, [2_000, 5_000, 10_000]);
        assert_eq!(MODELS_URL, "/api/models");
        assert_eq!(MODELS_ALL_SCOPE_PARAM, "scope=all");
        assert_eq!(MODELS_DEFAULT_URL, "/api/models/default");
        assert_eq!(CMD_SET_MODEL, "set_model");
        assert_eq!(CMD_SET_THINKING_LEVEL, "set_thinking_level");
        assert_eq!(THINKING_LEVEL_AUTO, "auto");
        assert_eq!(THINKING_LEVEL_OPTIONS.len(), 7);
    }

    #[test]
    fn urls_and_encoding_match_source() {
        assert_eq!(models_url(""), "/api/models");
        assert_eq!(models_url("/a b"), "/api/models?cwd=%2Fa%20b");
        assert_eq!(all_models_url(""), "/api/models?scope=all");
        assert_eq!(all_models_url("/a"), "/api/models?scope=all&cwd=%2Fa");
        assert_eq!(encode_uri_component("/repo/x y"), "%2Frepo%2Fx%20y");
    }

    #[test]
    fn retry_delays_are_bounded() {
        assert_eq!(models_retry_delay(0), Some(2_000));
        assert_eq!(models_retry_delay(1), Some(5_000));
        assert_eq!(models_retry_delay(2), Some(10_000));
        assert_eq!(models_retry_delay(3), None);
    }
}

#[cfg(test)]
mod use_session_models_extra_tests {
    use super::*;

    fn model(provider: &str, model_id: &str) -> SelectedModel {
        SelectedModel {
            provider: provider.to_string(),
            model_id: model_id.to_string(),
        }
    }

    #[test]
    fn concrete_levels_drop_auto_and_empty() {
        assert_eq!(as_concrete_thinking_level(None), None);
        assert_eq!(as_concrete_thinking_level(Some("")), None);
        assert_eq!(as_concrete_thinking_level(Some("auto")), None);
        assert_eq!(
            as_concrete_thinking_level(Some("high")),
            Some("high".to_string())
        );
    }

    #[test]
    fn the_model_chain_prefers_the_override() {
        let mut state = SessionModelsState::default();
        assert_eq!(state.current_model(), None);
        state.pending_model = Some(model("p", "pending"));
        assert_eq!(state.current_model(), Some(model("p", "pending")));
        state.context_model = Some(model("p", "context"));
        assert_eq!(state.current_model(), Some(model("p", "context")));
        state.live_model = Some(model("p", "live"));
        assert_eq!(state.current_model(), Some(model("p", "live")));
        state.current_model_override = Some(model("p", "override"));
        assert_eq!(state.current_model(), Some(model("p", "override")));
    }

    #[test]
    fn a_new_session_shows_its_pick_then_the_default() {
        let mut state = SessionModelsState {
            is_new: true,
            new_session_default_model: Some(model("p", "default")),
            ..Default::default()
        };
        assert_eq!(state.display_model(), Some(model("p", "default")));
        state.new_session_model = Some(model("p", "picked"));
        assert_eq!(state.display_model(), Some(model("p", "picked")));
    }

    #[test]
    fn an_empty_open_session_shows_the_default_but_a_used_one_does_not() {
        let mut state = SessionModelsState {
            is_new: false,
            new_session_default_model: Some(model("p", "default")),
            ..Default::default()
        };
        assert_eq!(state.display_model(), Some(model("p", "default")));
        state.message_count = 1;
        assert_eq!(state.display_model(), None);
        // With a live model the default no longer matters.
        state.live_model = Some(model("p", "live"));
        assert_eq!(state.display_model(), Some(model("p", "live")));
    }

    #[test]
    fn the_thinking_chain_drops_off() {
        let mut state = SessionModelsState {
            context_thinking_level: Some("off".into()),
            ..Default::default()
        };
        assert_eq!(state.current_thinking_level(), None);
        state.context_thinking_level = Some("low".into());
        assert_eq!(state.current_thinking_level(), Some("low".to_string()));
        state.live_thinking_level = Some("medium".into());
        assert_eq!(
            state.current_thinking_level(),
            Some("medium".to_string())
        );
        state.current_thinking_override = Some("high".into());
        assert_eq!(state.current_thinking_level(), Some("high".to_string()));
    }

    #[test]
    fn reading_a_session_keeps_a_switch_in_flight() {
        let mut state = SessionModelsState::default();
        state.current_model_override = Some(model("p", "target"));
        state.model_switch_pending = true;
        state.current_thinking_override = Some("high".into());
        state.apply_session_read(Some("low"));
        // The override survives because a switch is pending.
        assert_eq!(state.current_model_override, Some(model("p", "target")));
        assert_eq!(state.current_thinking_override, None);
        assert_eq!(state.live_thinking_level, Some("low".to_string()));

        // Without a pending switch the override goes.
        let mut state = SessionModelsState::default();
        state.current_model_override = Some(model("p", "old"));
        state.apply_session_read(Some("off"));
        assert_eq!(state.current_model_override, None);
        // `"off"` is not taken as the live level.
        assert_eq!(state.live_thinking_level, None);
    }

    #[test]
    fn a_start_state_only_applies_when_the_user_did_not_pick_since() {
        let mut state = SessionModelsState::default();
        state.apply_new_session_start_state(
            Some(model("p", "started")),
            Some("medium"),
            None,
            None,
        );
        assert_eq!(state.pending_model, Some(model("p", "started")));
        assert_eq!(state.new_session_default_model, Some(model("p", "started")));
        assert_eq!(state.live_thinking_level, Some("medium".to_string()));
        assert_eq!(
            state.new_session_default_thinking_level,
            Some("medium".to_string())
        );

        // The user picked another model meanwhile: nothing is applied.
        let mut picked = SessionModelsState {
            new_session_model: Some(model("p", "mine")),
            new_session_thinking_level: Some("high".into()),
            ..Default::default()
        };
        picked.apply_new_session_start_state(
            Some(model("p", "started")),
            Some("medium"),
            Some(&model("p", "picked")),
            Some("low"),
        );
        assert_eq!(picked.pending_model, None);
        assert_eq!(picked.live_thinking_level, None);
    }

    #[test]
    fn the_start_level_prefers_the_pick_then_the_pin() {
        assert_eq!(
            new_session_start_level(Some("high"), Some("low")),
            Some("high".to_string())
        );
        assert_eq!(
            new_session_start_level(None, Some("low")),
            Some("low".to_string())
        );
        assert_eq!(new_session_start_level(None, None), None);
        // A pin of "auto" is not a concrete level.
        assert_eq!(new_session_start_level(None, Some("auto")), None);
    }

    #[test]
    fn pins_are_looked_up_by_provider_and_model() {
        let pins = vec![("anthropic/claude".to_string(), "high".to_string())];
        assert_eq!(
            thinking_level_pin(&pins, "anthropic", "claude"),
            Some("high")
        );
        assert_eq!(thinking_level_pin(&pins, "openai", "gpt"), None);
    }

    #[test]
    fn a_pick_the_folder_does_not_offer_goes_back_to_automatic() {
        let pick = model("p", "x");
        // An empty list offers nothing to compare with: the pick stays.
        assert!(new_session_start_model_kept(Some(&pick), 0, false, |_| false));
        // An active scope keeps an intentionally selected unscoped model.
        assert!(new_session_start_model_kept(Some(&pick), 5, true, |_| false));
        // A listed model is kept.
        assert!(new_session_start_model_kept(Some(&pick), 5, false, |m| {
            m.model_id == "x"
        }));
        // A listed model the folder does not offer is dropped.
        assert!(!new_session_start_model_kept(Some(&pick), 5, false, |_| {
            false
        }));
        // No pick: nothing to keep.
        assert!(!new_session_start_model_kept(None, 5, false, |_| true));
    }

    #[test]
    fn the_level_map_lookup_and_clamp_match_source() {
        let levels = vec![(
            "p:m".to_string(),
            vec!["low".to_string(), "high".to_string()],
        )];
        assert_eq!(
            display_model_levels(&levels, "p", "m"),
            Some(["low".to_string(), "high".to_string()].as_slice())
        );
        assert_eq!(display_model_levels(&levels, "p", "other"), None);

        let clamp = |level: &str, levels: &[String]| {
            if levels.iter().any(|known| known == level) {
                level.to_string()
            } else {
                levels.last().cloned().unwrap_or_default()
            }
        };
        assert_eq!(
            starting_thinking_level(Some("high"), Some(&levels[0].1), clamp),
            Some("high".to_string())
        );
        assert_eq!(
            starting_thinking_level(Some("max"), Some(&levels[0].1), clamp),
            Some("high".to_string())
        );
        // Without a level list the level stays as given.
        assert_eq!(
            starting_thinking_level(Some("max"), None, clamp),
            Some("max".to_string())
        );
        assert_eq!(starting_thinking_level(None, Some(&levels[0].1), clamp), None);
    }

    #[test]
    fn a_models_response_replaces_the_maps_and_drops_the_all_list() {
        let mut state = SessionModelsState {
            all_model_list: Some(vec!["old".into()]),
            all_models_loading: true,
            ..Default::default()
        };
        state.apply_models_response(
            vec![("p".into(), "P".into())],
            vec!["m".into()],
            None,
            vec!["warn".into()],
            true,
            vec![("p:m".into(), vec!["high".into()])],
            Some(model("p", "m")),
            vec![("p/m".into(), "high".into())],
            Some("medium".into()),
            Some("low".into()),
            None,
        );
        assert_eq!(state.all_model_list, None);
        assert!(!state.all_models_loading);
        assert!(state.is_model_scope_active);
        assert!(state.models_listed);
        assert_eq!(state.new_session_default_model, Some(model("p", "m")));
        assert_eq!(state.default_thinking_level, Some("medium".to_string()));
        assert_eq!(state.saved_default_thinking_level, Some("low".to_string()));
        assert_eq!(state.model_list, vec!["m".to_string()]);
    }

    #[test]
    fn a_failed_load_clears_the_model_error_when_the_folder_is_gone() {
        let mut state = SessionModelsState::default();
        state.apply_models_failure(Some("/gone".into()), "HTTP 500".into());
        assert_eq!(state.models_missing_cwd.as_deref(), Some("/gone"));
        assert_eq!(state.model_error, None);

        state.apply_models_failure(None, "boom".into());
        assert_eq!(state.models_missing_cwd, None);
        assert_eq!(state.model_error.as_deref(), Some("boom"));
    }

    #[test]
    fn merging_the_all_scope_fills_only_the_gaps() {
        let mut state = SessionModelsState::default();
        state.model_names = vec![("p".into(), "Mine".into())];
        state.merge_all_scope(
            vec![("p".into(), "Other".into()), ("q".into(), "Q".into())],
            vec![("p:m".into(), vec!["low".into()])],
            vec!["a".into(), "b".into()],
        );
        assert_eq!(
            state.model_names,
            vec![("p".into(), "Mine".into()), ("q".into(), "Q".into())]
        );
        assert_eq!(state.all_model_list, Some(vec!["a".into(), "b".into()]));
    }

    #[test]
    fn the_switch_guards_and_transitions_match_source() {
        let mut state = SessionModelsState::default();
        assert!(state.may_switch_model(true));
        assert!(!state.may_switch_model(false));

        let previous = state.begin_model_switch(model("p", "target"));
        assert_eq!(previous, None);
        assert!(state.model_switching);
        assert!(!state.may_switch_model(true));
        assert_eq!(state.current_model_override, Some(model("p", "target")));

        state.finish_model_switch("p".into(), "target".into(), false);
        assert_eq!(state.live_model, Some(model("p", "target")));
        assert!(!state.model_switch_pending);
        // Not mid-run: the override stays until the session read clears it.
        assert_eq!(state.current_model_override, Some(model("p", "target")));
    }

    #[test]
    fn a_mid_run_switch_clears_the_override() {
        let mut state = SessionModelsState::default();
        state.begin_model_switch(model("p", "target"));
        state.finish_model_switch("p".into(), "target".into(), true);
        assert_eq!(state.current_model_override, None);
        assert_eq!(state.live_model, Some(model("p", "target")));
    }

    #[test]
    fn a_failed_switch_restores_the_previous_override() {
        let mut state = SessionModelsState::default();
        state.current_model_override = Some(model("p", "old"));
        let previous = state.begin_model_switch(model("p", "target"));
        assert_eq!(previous, Some(model("p", "old")));
        state.fail_model_switch(previous, "nope");
        assert_eq!(state.current_model_override, Some(model("p", "old")));
        assert!(!state.model_switch_pending);
    }

    #[test]
    fn the_notice_strings_match_source() {
        assert_eq!(
            switch_model_failed_message("boom"),
            "Failed to switch model: boom"
        );
        assert_eq!(default_model_notice("p", "m"), "Default model: p/m");
        assert_eq!(
            default_thinking_notice("high"),
            "Default reasoning level: high"
        );
        assert_eq!(
            load_models_error_message(None, 500),
            "Failed to load models (HTTP 500)"
        );
        assert_eq!(load_models_error_message(Some("nope"), 400), "nope");
    }
}

#[cfg(test)]
mod use_session_models_depth_tests {
    use super::*;

    fn model(provider: &str, model_id: &str) -> SelectedModel {
        SelectedModel {
            provider: provider.to_string(),
            model_id: model_id.to_string(),
        }
    }

    #[test]
    fn retry_plan_stops_on_abort_or_after_three_delays() {
        assert_eq!(models_retry_plan(0, false, false), Some(2000));
        assert_eq!(models_retry_plan(1, false, false), Some(5000));
        assert_eq!(models_retry_plan(2, false, false), Some(10000));
        assert_eq!(models_retry_plan(3, false, false), None);
        assert_eq!(models_retry_plan(0, true, false), None);
        assert_eq!(models_retry_plan(0, false, true), None);
    }

    #[test]
    fn nullish_cwd_keeps_an_empty_new_session_cwd() {
        assert_eq!(effective_model_cwd(Some(""), Some("/session")), "");
        assert_eq!(effective_model_cwd(None, Some("/session")), "/session");
        assert_eq!(effective_model_cwd(None, None), "");
    }

    #[test]
    fn default_model_must_be_listed_and_missing_cwd_must_be_truthy() {
        let list = vec![model("p", "m"), model("q", "n")];
        assert_eq!(
            default_model_in_list(Some(&model("p", "m")), &list),
            Some(model("p", "m"))
        );
        assert_eq!(default_model_in_list(Some(&model("p", "n")), &list), None);
        assert_eq!(default_model_in_list(None, &list), None);
        assert_eq!(missing_cwd_value(Some("/gone")), Some("/gone".into()));
        assert_eq!(missing_cwd_value(Some("")), None);
        assert_eq!(missing_cwd_value(None), None);
    }

    #[test]
    fn new_session_choice_uses_pin_before_default_level() {
        let pins = vec![("p/m".to_string(), "high".to_string())];
        let (selected, level) = new_session_model_choice("p", "m", &pins, Some("low"));
        assert_eq!(selected, model("p", "m"));
        assert_eq!(level.as_deref(), Some("high"));
        let (_, level) = new_session_model_choice("p", "other", &pins, Some("low"));
        assert_eq!(level.as_deref(), Some("low"));
        let (_, level) = new_session_model_choice("p", "other", &pins, None);
        assert_eq!(level, None);
    }

    #[test]
    fn default_preferences_body_matches_spread_shape() {
        assert_eq!(
            save_default_preferences_body(Some("/repo"), Some("p"), Some("m"), None),
            "{\"cwd\":\"/repo\",\"provider\":\"p\",\"modelId\":\"m\"}"
        );
        assert_eq!(
            save_default_preferences_body(None, None, None, Some("high")),
            "{\"thinkingLevel\":\"high\"}"
        );
        assert_eq!(
            save_default_preferences_body(Some("/a\"b"), Some("p"), Some("m"), None),
            "{\"cwd\":\"/a\\\"b\",\"provider\":\"p\",\"modelId\":\"m\"}"
        );
    }

    #[test]
    fn failed_switch_uses_the_actual_error_message() {
        let mut state = SessionModelsState::default();
        state.current_model_override = Some(model("p", "old"));
        let previous = state.begin_model_switch(model("p", "target"));
        let notice = state.fail_model_switch(previous, "network down");
        assert_eq!(notice, "Failed to switch model: network down");
        assert!(!state.model_switch_pending);
        assert_eq!(state.current_model_override, Some(model("p", "old")));
    }
}
