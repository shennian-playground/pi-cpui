//! Translated from pi-web components/AgentsConfig.tsx, function by function:
//! the profile list's choices, the draft rules, the request bodies and the
//! labels. The React tree itself is not translated (see the TODO list at the
//! bottom of this file).
//!
//! Shapes this file needs but pi-cpui's `lib/` does not have yet are declared
//! here with a note on where integration should move them:
//! - `SubagentProfile` → `lib/subagents.rs` (with `lib/types.rs`'s status types)
//! - `SubagentProfilesResponse` / `SubagentSettingsResponse` / `ModelsData`
//!   → `lib/api_types.rs`
//! - `same_settings_draft` → `lib/settings_draft.rs`
//! - `get_last_settings_selection` / `set_last_settings_selection`
//!   → `lib/settings_navigation.rs`
//! - `project_trust_reload_key` → `components/settings_ui_helpers.rs`
//! - `read_json_or_throw` → `lib/fetch_json.rs`

use crate::components::agents_config_helpers::{
    editable_profile, profile_key, profile_model_base, with_sorted_tools, EditableProfile,
    SubagentProfileSource,
};
use crate::lib::display_path::{display_path_within, shorten_path};
use crate::lib::thinking_levels::THINKING_LEVELS;

pub const MODULE: &str = "components/AgentsConfig.tsx";

/// The tool switches the panel always offers, in the source's order.
pub const TOOL_OPTIONS: [&str; 7] = ["read", "bash", "edit", "write", "grep", "find", "ls"];

/// `powershell` gets a switch only when the profile names it, so it can be
/// turned off; the panel never offers it for a profile that lacks it.
pub const EXTRA_TOOL_OPTION: &str = "powershell";

/// The `maxConcurrent` input's bounds.
pub const MAX_CONCURRENT_MIN: i64 = 1;
pub const MAX_CONCURRENT_MAX: i64 = 32;
/// `useState(10)`.
pub const MAX_CONCURRENT_DEFAULT: i64 = 10;

/// `setTimeout(() => setSavedOk(false), 2000)`.
pub const SAVED_OK_RESET_MS: u64 = 2000;

/// The scopes the sidebar groups profiles by, in the source's order.
pub const SIDEBAR_SCOPES: [&str; 4] = ["project", "global", "workspace", "builtin"];

/// The scopes the save target offers: a built-in or a workspace profile cannot
/// be written, so a new profile goes to one of these two.
pub const SAVE_TARGET_SCOPES: [&str; 2] = ["global", "project"];

/// The three values of the codemode `<select>`, in the source's order.
pub const CODEMODE_VALUES: [&str; 3] = ["inherit", "on", "off"];

/// The system prompt `<textarea>`'s own numbers.
pub const PROMPT_HEIGHT: f64 = 195.0;
pub const PROMPT_MAX_HEIGHT: &str = "60vh";
pub const PROMPT_LINE_HEIGHT: f64 = 1.5;
pub const PROMPT_PADDING: f64 = 9.0;

/// The field `<input>`'s numbers (`inputStyle`).
pub const FIELD_HEIGHT: f64 = 34.0;
pub const FIELD_PADDING: &str = "0 9px";
pub const FIELD_BORDER_RADIUS: f64 = 5.0;
pub const FIELD_FONT_SIZE: f64 = 12.0;

/// The codemode `<select>`'s own width floor.
pub const CODEMODE_SELECT_MIN_WIDTH: f64 = 180.0;
/// The hint lines under the resources and codemode fields.
pub const HINT_FONT_SIZE: f64 = 11.0;
pub const HINT_LINE_HEIGHT: f64 = 1.4;
/// The model error under the selector.
pub const MODEL_ERROR_FONT_SIZE: f64 = 10.0;
/// The toggle rows' gaps: `gap: 7` for a single switch, `8px 16px`/`8px 20px`
/// for the tool and resource rows.
pub const TOGGLE_GAP: f64 = 7.0;
pub const TOOL_ROW_GAP: &str = "8px 16px";
pub const RESOURCE_ROW_GAP: &str = "8px 20px";
pub const SWITCH_ROW_GAP: &str = "10px 20px";

/// `EditorMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorMode {
    View,
    Edit,
    Create,
}

impl EditorMode {
    pub fn as_str(self) -> &'static str {
        match self {
            EditorMode::View => "view",
            EditorMode::Edit => "edit",
            EditorMode::Create => "create",
        }
    }

    /// `mode !== "view"`: the footer's Save button and the enabled fields.
    pub fn editing(self) -> bool {
        !matches!(self, EditorMode::View)
    }

    pub fn creating(self) -> bool {
        matches!(self, EditorMode::Create)
    }
}

/// The profile list's row, as the sidebar draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentProfile {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub system_prompt: String,
    pub tools: Vec<String>,
    pub skills: Option<Vec<String>>,
    pub extensions: Option<Vec<String>>,
    pub load_skills: bool,
    pub load_extensions: bool,
    pub codemode: Option<String>,
    pub mcp: Option<String>,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub max_turns: Option<i64>,
    pub inherit_context: bool,
    pub run_in_background: bool,
    pub prompt_mode: String,
    pub enabled: bool,
    pub scope: String,
    pub file_path: Option<String>,
}

impl SubagentProfile {
    /// The fields `editableProfile()` copies, for `agents_config_helpers`.
    pub fn source(&self) -> SubagentProfileSource {
        SubagentProfileSource {
            name: self.name.clone(),
            display_name: self.display_name.clone(),
            description: self.description.clone(),
            system_prompt: self.system_prompt.clone(),
            tools: self.tools.clone(),
            load_skills: self.load_skills,
            skills: self.skills.clone(),
            load_extensions: self.load_extensions,
            codemode: self.codemode.clone(),
            mcp: self.mcp.clone(),
            extensions: self.extensions.clone(),
            prompt_mode: self.prompt_mode.clone(),
            model: self.model.clone(),
            thinking: self.thinking.clone(),
            max_turns: self.max_turns,
            inherit_context: self.inherit_context,
            run_in_background: self.run_in_background,
            enabled: self.enabled,
        }
    }

    pub fn key(&self) -> String {
        profile_key(&self.scope, &self.name)
    }
}

/// `EMPTY_PROFILE`.
pub fn empty_profile() -> EditableProfile {
    EditableProfile {
        name: "custom-agent".to_string(),
        display_name: "Custom agent".to_string(),
        description: String::new(),
        system_prompt: String::new(),
        tools: TOOL_OPTIONS.iter().map(|tool| tool.to_string()).collect(),
        load_skills: false,
        skills: None,
        load_extensions: false,
        extensions: None,
        codemode: "off".to_string(),
        mcp: "off".to_string(),
        prompt_mode: "append".to_string(),
        model: None,
        thinking: None,
        max_turns: None,
        inherit_context: false,
        run_in_background: false,
        enabled: true,
    }
}

/// `duplicateProfileName()`: `<name>-copy`, then `-copy-2`, `-copy-3`, …
/// compared case-insensitively against the profiles already listed.
pub fn duplicate_profile_name(name: &str, existing_names: &[&str]) -> String {
    let existing: Vec<String> = existing_names
        .iter()
        .map(|value| value.to_lowercase())
        .collect();
    let base = format!("{name}-copy");
    let mut candidate = base.clone();
    let mut suffix = 2;
    while existing.contains(&candidate.to_lowercase()) {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    candidate
}

/// `isWritableScope()`: only these two have a file the panel may write.
pub fn is_writable_scope(scope: &str) -> bool {
    scope == "global" || scope == "project"
}

/// A built-in has no file to edit, so its fields stay read-only, but its switch
/// is live: the server records the name in `agents/settings.json` instead of
/// writing a copy of the profile to disk.
pub fn is_togglable_scope(scope: &str) -> bool {
    is_writable_scope(scope) || scope == "builtin"
}

/// `displayProfilePath()`: a project or workspace file as `./…` inside `cwd`,
/// anything else shortened to `~/…`.
pub fn display_profile_path(profile: &SubagentProfile, cwd: &str) -> Option<String> {
    let file_path = profile.file_path.as_deref()?;
    Some(
        if profile.scope == "project" || profile.scope == "workspace" {
            display_path_within(file_path, cwd)
        } else {
            shorten_path(file_path)
        },
    )
}

/// `profiles.find((profile) => profileKey(profile) === selectedKey) ?? null`.
pub fn find_selected<'a>(
    profiles: &'a [SubagentProfile],
    selected_key: Option<&str>,
) -> Option<&'a SubagentProfile> {
    let key = selected_key?;
    profiles.iter().find(|profile| profile.key() == key)
}

/// The profile `loadProfiles()` selects after a reload: the remembered key, else
/// the first project profile, else the first global one, else the first row.
pub fn choose_profile_index(
    profiles: &[SubagentProfile],
    remembered_key: Option<&str>,
) -> Option<usize> {
    if let Some(key) = remembered_key {
        if let Some(index) = profiles.iter().position(|profile| profile.key() == key) {
            return Some(index);
        }
    }
    for scope in ["project", "global"] {
        if let Some(index) = profiles.iter().position(|profile| profile.scope == scope) {
            return Some(index);
        }
    }
    if profiles.is_empty() {
        None
    } else {
        Some(0)
    }
}

/// `isWritableScope(chosen.scope) ? "edit" : "view"`, used both by
/// `loadProfiles()` and by `selectProfile()`.
pub fn mode_for_scope(scope: &str) -> EditorMode {
    if is_writable_scope(scope) {
        EditorMode::Edit
    } else {
        EditorMode::View
    }
}

/// `if (isWritableScope(...)) setTargetScope(scope)`: a read-only profile leaves
/// the target where it was.
pub fn target_scope_for(scope: &str, current: &str) -> String {
    if is_writable_scope(scope) {
        scope.to_string()
    } else {
        current.to_string()
    }
}

/// `beginCreate()`: `custom-agent`, then `custom-agent-2`, `custom-agent-3`, …
/// skipping the names already listed. The comparison is exact here (the source
/// uses `profile.name === name`, not a case-insensitive one).
pub fn new_custom_name(profiles: &[SubagentProfile]) -> String {
    let mut name = "custom-agent".to_string();
    let mut suffix = 2;
    while profiles.iter().any(|profile| profile.name == name) {
        name = format!("custom-agent-{suffix}");
        suffix += 1;
    }
    name
}

/// The draft `beginCreate()` starts: `{ ...EMPTY_PROFILE, name, displayName: name }`.
pub fn created_profile(name: &str) -> EditableProfile {
    EditableProfile {
        name: name.to_string(),
        display_name: name.to_string(),
        ..empty_profile()
    }
}

/// The draft `beginDuplicate()` starts: the selected profile with a free name
/// and a `agents.copyName` display name.
pub fn duplicated_profile(
    selected: &SubagentProfile,
    profiles: &[SubagentProfile],
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> EditableProfile {
    let names: Vec<&str> = profiles
        .iter()
        .map(|profile| profile.name.as_str())
        .collect();
    let name = duplicate_profile_name(&selected.name, &names);
    let mut draft = editable_profile(&selected.source());
    draft.display_name = t(
        "agents.copyName",
        &[("name", selected.display_name.as_str())],
    );
    draft.name = name;
    draft
}

/// `beginDuplicate()`'s target:
/// `isWritableScope(selected.scope) ? selected.scope : "global"`.
pub fn duplicate_target_scope(scope: &str) -> String {
    if is_writable_scope(scope) {
        scope.to_string()
    } else {
        "global".to_string()
    }
}

/// `displayedScope`: a new profile shows the scope it will be saved to; a saved
/// one shows where it lives.
pub fn displayed_scope(
    creating: bool,
    target_scope: &str,
    selected_scope: Option<&str>,
) -> Option<String> {
    if creating {
        Some(target_scope.to_string())
    } else {
        selected_scope.map(|scope| scope.to_string())
    }
}

/// `displayedPath`, the line under the header. A new profile shows the file it
/// would write, with `...` standing in for an empty name.
pub fn displayed_path(
    creating: bool,
    target_scope: &str,
    draft_name: &str,
    selected: Option<&SubagentProfile>,
    cwd: &str,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    if creating {
        let name = if draft_name.is_empty() {
            "..."
        } else {
            draft_name
        };
        return if target_scope == "global" {
            format!("~/.pi/agent/agents/{name}.md")
        } else {
            format!("./.pi/agents/{name}.md")
        };
    }
    let Some(selected) = selected else {
        return String::new();
    };
    display_profile_path(selected, cwd).unwrap_or_else(|| t("agents.builtinPath", &[]))
}

/// `fullPath`, the `title` attribute: a saved profile's real file, else the
/// line already shown.
pub fn full_path(creating: bool, selected: Option<&SubagentProfile>, displayed: &str) -> String {
    if creating {
        return displayed.to_string();
    }
    selected
        .and_then(|profile| profile.file_path.clone())
        .unwrap_or_else(|| displayed.to_string())
}

/// `isListedModel()`: the models `/api/models` returned, as `provider/id`.
pub fn is_listed_model(models: &[(&str, &str)], reference: &str) -> bool {
    models
        .iter()
        .any(|(provider, id)| format!("{provider}/{id}") == reference)
}

/// `draftModelBase`: the model the draft names, without a `:<thinking level>`
/// suffix that pi reads as part of the reference.
pub fn draft_model_base(draft_model: Option<&str>, models: &[(&str, &str)]) -> Option<String> {
    let model = draft_model?;
    profile_model_base(model, &|reference| is_listed_model(models, reference)).into()
}

/// `selectedModelAvailable`: an unlisted model keeps the switch usable so the
/// hint can say so, rather than silently clearing it.
pub fn selected_model_available(base: Option<&str>, models: &[(&str, &str)]) -> bool {
    match base {
        None => true,
        Some(base) => is_listed_model(models, base),
    }
}

/// The `{ provider, modelId }` `ModelSelector` receives. A base without `/`
/// keeps the whole reference as the model id and an empty provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedModel {
    pub provider: String,
    pub model_id: String,
}

pub fn selected_model(base: Option<&str>) -> Option<SelectedModel> {
    let base = base?;
    match base.find('/') {
        None => Some(SelectedModel {
            provider: String::new(),
            model_id: base.to_string(),
        }),
        Some(separator) => Some(SelectedModel {
            provider: base[..separator].to_string(),
            model_id: base[separator + 1..].to_string(),
        }),
    }
}

/// `selectedLabel`: a named model that is not listed says so; a model that is
/// not its own base (it carries a level) shows the raw reference.
pub fn model_selected_label<'a>(
    draft_model: Option<&'a str>,
    draft_model_base: Option<&'a str>,
    available: bool,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Option<String> {
    let model = draft_model?;
    if !available {
        return Some(t("agents.modelUnavailable", &[("model", model)]));
    }
    if Some(model) != draft_model_base {
        return Some(model.to_string());
    }
    None
}

/// `switchDisabled`: a new profile's switch follows the form; a saved one needs
/// a togglable scope and no save in flight.
pub fn switch_disabled(
    creating: bool,
    disabled: bool,
    selected_scope: Option<&str>,
    saving: bool,
    toggling: bool,
) -> bool {
    if creating {
        return disabled;
    }
    match selected_scope {
        None => true,
        Some(scope) => !is_togglable_scope(scope) || saving || toggling,
    }
}

/// `chatOnlyDraft`: as `buildSubagentPromptPlan()` decides, a child with no
/// tools, skills or extensions is a chat-only one and cannot start with MCP on.
pub fn chat_only_draft(draft: &EditableProfile) -> bool {
    draft.tools.is_empty() && !draft.load_skills && !draft.load_extensions
}

/// `update("tools", ...)`: checked appends the tool, unchecked filters it out.
pub fn with_tool(tools: &[String], tool: &str, checked: bool) -> Vec<String> {
    if checked {
        let mut next: Vec<String> = tools.to_vec();
        next.push(tool.to_string());
        next
    } else {
        tools
            .iter()
            .filter(|item| item.as_str() != tool)
            .cloned()
            .collect()
    }
}

/// `[...TOOL_OPTIONS, ...draft.tools.filter((tool) => tool === "powershell")]`:
/// the switches to draw, with a duplicate-free `powershell` appended when the
/// profile names it.
pub fn tool_options(draft_tools: &[String]) -> Vec<String> {
    let mut options: Vec<String> = TOOL_OPTIONS.iter().map(|tool| tool.to_string()).collect();
    let mut extras: Vec<String> = draft_tools
        .iter()
        .filter(|tool| tool.as_str() == EXTRA_TOOL_OPTION)
        .cloned()
        .collect();
    options.append(&mut extras);
    options
}

/// The MCP switch: `disabled || (chatOnlyDraft && draft.mcp !== "on")`, so a
/// chat-only child can still turn MCP off.
pub fn mcp_toggle_disabled(disabled: bool, chat_only: bool, mcp: &str) -> bool {
    disabled || (chat_only && mcp != "on")
}

/// `checked={draft.mcp === "on"}`.
pub fn mcp_checked(mcp: &str) -> bool {
    mcp == "on"
}

/// The hint under the resources field: chat-only first, then the MCP note, else
/// nothing.
pub fn resources_hint(disabled: bool, chat_only: bool, mcp: &str) -> Option<&'static str> {
    if !disabled && chat_only {
        Some("agents.mcpChatOnly")
    } else if mcp == "on" {
        Some("agents.mcpHint")
    } else {
        None
    }
}

/// The `skills:` line: only when skills are loaded and the profile names them.
pub fn skills_hint(draft: &EditableProfile) -> Option<String> {
    if !draft.load_skills {
        return None;
    }
    let skills = draft.skills.as_ref()?;
    Some(skills.join(", "))
}

/// The `extensions:` line, on the same terms.
pub fn extensions_hint(draft: &EditableProfile) -> Option<String> {
    if !draft.load_extensions {
        return None;
    }
    let extensions = draft.extensions.as_ref()?;
    Some(extensions.join(", "))
}

/// The dirty rule: the draft against the value the file holds, with the tools
/// sorted so a tool switched off and on again (now last) is no change.
pub fn is_dirty(
    loading: bool,
    mode: EditorMode,
    draft: &EditableProfile,
    saved: Option<&EditableProfile>,
) -> bool {
    if loading || !mode.editing() {
        return false;
    }
    let Some(saved) = saved else { return false };
    with_sorted_tools(draft) != with_sorted_tools(saved)
}

/// `savedDraft`: the create form's first value, else the selected profile as the
/// file holds it, else nothing.
pub fn saved_draft(
    mode: EditorMode,
    created_draft: &EditableProfile,
    selected: Option<&SubagentProfile>,
) -> Option<EditableProfile> {
    if mode.creating() {
        return Some(created_draft.clone());
    }
    selected.map(|profile| editable_profile(&profile.source()))
}

/// The Save button: `saving || savedOk || toggling || !draft.name.trim()`.
pub fn save_disabled(saving: bool, saved_ok: bool, toggling: bool, name: &str) -> bool {
    saving || saved_ok || toggling || name.trim().is_empty()
}

/// The Save button's word, and whether it shows the check mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveLabel {
    Saved,
    Saving,
    Save,
}

pub fn save_label(saved_ok: bool, saving: bool) -> SaveLabel {
    if saved_ok {
        SaveLabel::Saved
    } else if saving {
        SaveLabel::Saving
    } else {
        SaveLabel::Save
    }
}

impl SaveLabel {
    pub fn key(self) -> &'static str {
        match self {
            SaveLabel::Saved => "i18n.saved",
            SaveLabel::Saving => "agents.saving",
            SaveLabel::Save => "agents.save",
        }
    }
}

/// `agents.scope.<scope>`, the sidebar group and the scope tag's label.
pub fn scope_label_key(scope: &str) -> String {
    format!("agents.scope.{scope}")
}

/// The profiles of one sidebar group, in the order the list holds them.
pub fn scoped_profiles<'a>(
    profiles: &'a [SubagentProfile],
    scope: &str,
) -> Vec<&'a SubagentProfile> {
    profiles
        .iter()
        .filter(|profile| profile.scope == scope)
        .collect()
}

/// `isSubagentProfileOverridden()` for one row: another profile of the same name
/// at a higher scope wins. Mirrors `lib/subagent-profile-precedence.ts`; the
/// helper there takes name/scope pairs, this one takes the rows.
pub fn is_overridden(profile: &SubagentProfile, profiles: &[SubagentProfile]) -> bool {
    fn priority(scope: &str) -> u8 {
        match scope {
            "builtin" => 0,
            "global" => 1,
            "workspace" => 2,
            "project" => 3,
            _ => 0,
        }
    }
    let priority_of_profile = priority(&profile.scope);
    profiles.iter().any(|row| {
        row.name.eq_ignore_ascii_case(&profile.name) && priority(&row.scope) > priority_of_profile
    })
}

/// The sidebar row's text class: `is-grow` plus `is-muted` for a disabled one.
pub fn sidebar_text_class(enabled: bool) -> String {
    if enabled {
        "is-grow".to_string()
    } else {
        "is-grow is-muted".to_string()
    }
}

/// The delete button only exists on a writable profile being edited.
pub fn can_delete(selected: Option<&SubagentProfile>, mode: EditorMode) -> bool {
    match selected {
        None => false,
        Some(profile) => is_writable_scope(&profile.scope) && mode == EditorMode::Edit,
    }
}

/// The duplicate button shows while a profile is selected in view or edit mode.
pub fn can_duplicate(selected: Option<&SubagentProfile>, mode: EditorMode) -> bool {
    selected.is_some() && (mode == EditorMode::View || mode == EditorMode::Edit)
}

/// The reload notice: `reloadNeeded && sessionId`.
pub fn shows_reload_button(reload_needed: bool, session_id: Option<&str>) -> bool {
    reload_needed && session_id.is_some()
}

/// `setReloadNeeded(Boolean(sessionId))` after a settings change: a change
/// reloads only a session that is open.
pub fn reload_needed_after_settings(session_id: Option<&str>) -> bool {
    session_id.is_some()
}

/// The reload button's word: `reloading ? agents.reloading : agents.reloadSession`.
pub fn reload_button_label(reloading: bool) -> &'static str {
    if reloading {
        "agents.reloading"
    } else {
        "agents.reloadSession"
    }
}

/// The `<input type="number">` value for `maxTurns`: empty when absent.
pub fn max_turns_value(max_turns: Option<i64>) -> String {
    max_turns.map(|value| value.to_string()).unwrap_or_default()
}

/// `update("maxTurns", event.target.value ? Number(...) : undefined)`.
pub fn max_turns_from_input(value: &str) -> Option<i64> {
    if value.is_empty() {
        return None;
    }
    value.trim().parse::<i64>().ok()
}

/// The thinking `<select>`: the empty value is "inherit", and the label for it is
/// `agents.inherit`.
pub fn thinking_options() -> Vec<Option<String>> {
    let mut options: Vec<Option<String>> = vec![None];
    for level in THINKING_LEVELS {
        options.push(Some(level.to_string()));
    }
    options
}

/// The thinking option's `value`, and its `<option key>`.
pub fn thinking_option_value(level: Option<&str>) -> String {
    level.unwrap_or("").to_string()
}

pub fn thinking_option_key(level: Option<&str>) -> String {
    match level {
        None => "default".to_string(),
        Some(level) => level.to_string(),
    }
}

/// `(event.target.value || undefined) as EditableProfile["thinking"]`.
pub fn thinking_from_input(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// The codemode `<select>`'s value: `draft.codemode ?? "off"`.
pub fn codemode_value(codemode: &str) -> String {
    if codemode.is_empty() {
        "off".to_string()
    } else {
        codemode.to_string()
    }
}

/// The request URLs and bodies this panel sends.
pub const PROFILES_URL: &str = "/api/subagents/profiles";
pub const SETTINGS_URL: &str = "/api/subagents/settings";
pub const MODELS_URL: &str = "/api/models";

/// `/api/subagents/profiles?cwd=…`, the URL-encoded folder.
pub fn profiles_url(cwd: &str) -> String {
    format!("{PROFILES_URL}?cwd={}", encode_uri_component(cwd))
}

/// `/api/models?cwd=…`.
pub fn models_url(cwd: &str) -> String {
    format!("{MODELS_URL}?cwd={}", encode_uri_component(cwd))
}

/// `encodeURIComponent`: the reserved characters percent-encoded, UTF-8 bytes.
/// A surrogate pair has no Rust equivalent (a `String` holds scalar values), so
/// the encoding is over the code points the source would see as whole pairs.
pub fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &str = "-_.!~*'()";
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let ch = byte as char;
        if ch.is_ascii_alphanumeric() || UNRESERVED.contains(ch) {
            out.push(ch);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The `PUT /api/subagents/profiles` body: `{ cwd, scope, profile }`.
pub fn save_body(cwd: &str, target_scope: &str, draft: &EditableProfile) -> String {
    format!(
        "{{\"cwd\":{},\"scope\":{},\"profile\":{}}}",
        json_string(cwd),
        json_string(target_scope),
        draft_json(draft)
    )
}

/// The `DELETE /api/subagents/profiles` body: `{ cwd, scope, name }`.
pub fn delete_body(cwd: &str, scope: &str, name: &str) -> String {
    format!(
        "{{\"cwd\":{},\"scope\":{},\"name\":{}}}",
        json_string(cwd),
        json_string(scope),
        json_string(name)
    )
}

/// The `PATCH /api/subagents/profiles` body:
/// `{ cwd, scope, name, enabled }`.
pub fn toggle_body(cwd: &str, scope: &str, name: &str, enabled: bool) -> String {
    format!(
        "{{\"cwd\":{},\"scope\":{},\"name\":{},\"enabled\":{}}}",
        json_string(cwd),
        json_string(scope),
        json_string(name),
        enabled
    )
}

/// The `PUT /api/subagents/settings` bodies.
pub fn settings_enabled_body(enabled: bool) -> String {
    format!("{{\"enabled\":{enabled}}}")
}

pub fn settings_max_concurrent_body(value: i64) -> String {
    format!("{{\"maxConcurrent\":{value}}}")
}

/// The `reload` command `sendAgentCommand()` sends to the open session.
pub fn reload_command_body() -> &'static str {
    "{\"type\":\"reload\"}"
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
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The profile as JSON, in the source's key order: the keys the editor does not
/// carry (`scope`, `filePath`) are left out, and a conditional key is written
/// only when the draft has it.
pub fn draft_json(draft: &EditableProfile) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("\"name\":{}", json_string(&draft.name)));
    parts.push(format!(
        "\"displayName\":{}",
        json_string(&draft.display_name)
    ));
    parts.push(format!(
        "\"description\":{}",
        json_string(&draft.description)
    ));
    parts.push(format!(
        "\"systemPrompt\":{}",
        json_string(&draft.system_prompt)
    ));
    parts.push(format!("\"tools\":{}", json_string_array(&draft.tools)));
    if let Some(skills) = &draft.skills {
        parts.push(format!("\"skills\":{}", json_string_array(skills)));
    }
    if let Some(extensions) = &draft.extensions {
        parts.push(format!("\"extensions\":{}", json_string_array(extensions)));
    }
    parts.push(format!("\"loadSkills\":{}", draft.load_skills));
    parts.push(format!("\"loadExtensions\":{}", draft.load_extensions));
    parts.push(format!("\"codemode\":{}", json_string(&draft.codemode)));
    parts.push(format!("\"mcp\":{}", json_string(&draft.mcp)));
    if let Some(model) = &draft.model {
        parts.push(format!("\"model\":{}", json_string(model)));
    }
    if let Some(thinking) = &draft.thinking {
        parts.push(format!("\"thinking\":{}", json_string(thinking)));
    }
    if let Some(max_turns) = draft.max_turns {
        parts.push(format!("\"maxTurns\":{max_turns}"));
    }
    parts.push(format!("\"inheritContext\":{}", draft.inherit_context));
    parts.push(format!("\"runInBackground\":{}", draft.run_in_background));
    parts.push(format!(
        "\"promptMode\":{}",
        json_string(&draft.prompt_mode)
    ));
    parts.push(format!("\"enabled\":{}", draft.enabled));
    format!("{{{}}}", parts.join(","))
}

fn json_string_array(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| json_string(value)).collect();
    format!("[{}]", items.join(","))
}

/// `readJsonOrThrow<{ profile?: SubagentProfile }>` plus the guard
/// `if (!data.profile) throw new Error(\`HTTP ${response.status}\`)`.
pub fn saved_profile_or_error(
    profile: Option<SubagentProfile>,
    status: u16,
) -> Result<SubagentProfile, String> {
    profile.ok_or_else(|| format!("HTTP {status}"))
}

/// `typeof data.enabled !== "boolean"` throws the same shape of error.
pub fn settings_enabled_or_error(enabled: Option<bool>, status: u16) -> Result<bool, String> {
    enabled.ok_or_else(|| format!("HTTP {status}"))
}

/// `typeof data.maxConcurrent !== "number"`.
pub fn settings_max_concurrent_or_error(value: Option<i64>, status: u16) -> Result<i64, String> {
    value.ok_or_else(|| format!("HTTP {status}"))
}

/// `data.profiles ?? []`.
pub fn profiles_or_empty(profiles: Option<Vec<SubagentProfile>>) -> Vec<SubagentProfile> {
    profiles.unwrap_or_default()
}

/// `data.modelList ?? []` and `data.modelError ?? null`.
pub fn models_of(
    model_list: Option<Vec<(String, String)>>,
    model_error: Option<String>,
) -> (Vec<(String, String)>, Option<String>) {
    (model_list.unwrap_or_default(), model_error)
}

/// The `ModelSelector` options: one per listed model, with its provider's name.
pub fn model_selector_options(models: &[(String, String, String)]) -> Vec<SelectedModelOption> {
    models
        .iter()
        .map(|(provider, provider_name, id)| SelectedModelOption {
            provider: provider.clone(),
            provider_name: provider_name.clone(),
            model_id: id.clone(),
        })
        .collect()
}

/// `{ provider, providerName, modelId }`: `ModelsData["modelList"]` row as the
/// selector takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedModelOption {
    pub provider: String,
    pub provider_name: String,
    pub model_id: String,
}

/// `onChange={(provider, modelId) => update("model", \`${provider}/${modelId}\`)}`.
pub fn model_from_selection(provider: &str, model_id: &str) -> String {
    format!("{provider}/{model_id}")
}

/// The state `loadProfiles()` settles on. Kept as a value so the choice can be
/// tested without React: `None` means the list came back empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfilesLoaded {
    pub profiles: Vec<SubagentProfile>,
    pub selected_key: Option<String>,
    pub draft: EditableProfile,
    pub mode: EditorMode,
    /// Set only when the chosen profile is writable.
    pub target_scope: Option<String>,
}

impl Default for EditorMode {
    fn default() -> Self {
        EditorMode::View
    }
}

/// What `loadProfiles()` does with the answer: the list, the chosen profile
/// (remembered key, else the first project, else global, else the first row),
/// its draft, the mode its scope allows and, for a writable one, its scope.
pub fn apply_profiles(
    profiles: Vec<SubagentProfile>,
    remembered_key: Option<&str>,
) -> ProfilesLoaded {
    let chosen = choose_profile_index(&profiles, remembered_key);
    let Some(index) = chosen else {
        return ProfilesLoaded {
            profiles,
            selected_key: None,
            draft: empty_profile(),
            mode: EditorMode::View,
            target_scope: None,
        };
    };
    let profile = &profiles[index];
    let writable = is_writable_scope(&profile.scope);
    ProfilesLoaded {
        selected_key: Some(profile.key()),
        draft: editable_profile(&profile.source()),
        mode: if writable {
            EditorMode::Edit
        } else {
            EditorMode::View
        },
        target_scope: if writable {
            Some(profile.scope.clone())
        } else {
            None
        },
        profiles,
    }
}

/// `toggleEnabled()`'s optimistic list update: the row with the same key takes
/// the server's copy, and the draft follows the saved `enabled`.
pub fn apply_toggled(profiles: &mut [SubagentProfile], saved: &SubagentProfile) {
    let saved_key = saved.key();
    for profile in profiles.iter_mut() {
        if profile.key() == saved_key {
            *profile = saved.clone();
        }
    }
}

/// `projectTrustReloadKey()`: a change in trust reloads the model list. Mirrors
/// `components/settings-ui-helpers.ts`, which pi-cpui's copy does not have yet;
/// integration should move this function there.
pub fn project_trust_reload_key(trust: Option<&ProjectTrustStatus>) -> String {
    let Some(trust) = trust else {
        return String::new();
    };
    format!(
        "[{},{},{},{},{}]",
        trust.requires_trust,
        trust.trusted,
        match trust.decision {
            None => "null".to_string(),
            Some(decision) => decision.to_string(),
        },
        match &trust.decision_path {
            None => "null".to_string(),
            Some(path) => json_string(path),
        },
        trust.inherited
    )
}

/// `ProjectTrustStatus`'s fields `projectTrustReloadKey()` reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectTrustStatus {
    pub requires_trust: bool,
    pub trusted: bool,
    pub decision: Option<bool>,
    pub decision_path: Option<String>,
    pub inherited: bool,
}

/// `selectionKey()` from `lib/settings-navigation.ts`: `agents` is not `models`,
/// so a project key is the JSON pair and a missing `cwd` gives no key at all.
pub fn settings_selection_key(section: &str, cwd: Option<&str>) -> Option<String> {
    if section == "models" {
        return Some(section.to_string());
    }
    if let Some(cwd) = cwd {
        return Some(format!("[{}]", json_string(cwd)));
    }
    if section == "mcp" {
        return Some(section.to_string());
    }
    None
}

/// `getLastSettingsSelection()`/`setLastSettingsSelection()` over a storage the
/// caller supplies: pi-cpui has no `localStorage`, so the panel takes the raw
/// string it would have read. Mirrors `lib/settings-navigation.ts`.
pub fn last_settings_selection(
    section: &str,
    cwd: Option<&str>,
    raw: Option<&str>,
) -> Option<String> {
    let key = settings_selection_key(section, cwd)?;
    let state = parse_navigation_state(raw?);
    let selections = state.1?;
    let value = selections
        .iter()
        .find(|(stored, _)| stored == &key)
        .map(|(_, value)| value.clone())?;
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

/// `setLastSettingsSelection()`'s new storage value: the state with this
/// section's selection set.
pub fn with_settings_selection(
    section: &str,
    value: &str,
    cwd: Option<&str>,
    raw: Option<&str>,
) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    let key = settings_selection_key(section, cwd)?;
    let (stored_section, stored_selections) = parse_navigation_state(raw.unwrap_or(""));
    let mut selections = stored_selections.unwrap_or_default();
    match selections.iter_mut().find(|(stored, _)| stored == &key) {
        Some(entry) => entry.1 = value.to_string(),
        None => selections.push((key, value.to_string())),
    }
    let selections_json: Vec<String> = selections
        .iter()
        .map(|(key, value)| format!("{}:{}", json_string(key), json_string(value)))
        .collect();
    let mut parts: Vec<String> = Vec::new();
    if let Some(section) = stored_section {
        parts.push(format!("\"section\":{}", json_string(&section)));
    }
    parts.push(format!("\"selections\":{{{}}}", selections_json.join(",")));
    Some(format!("{{{}}}", parts.join(",")))
}

/// `readState()`: the stored `section` and its `selections`, best-effort. The
/// source `JSON.parse`s and checks the shapes; pi-cpui has no JSON parser in
/// `lib/`, so the subset the panel writes is parsed here.
fn parse_navigation_state(raw: &str) -> (Option<String>, Option<Vec<(String, String)>>) {
    let Ok(Json::Object(fields)) = parse_json(raw.trim()) else {
        return (None, None);
    };
    let section =
        fields
            .iter()
            .find(|(key, _)| key == "section")
            .and_then(|(_, value)| match value {
                Json::Text(text) => Some(text.clone()),
                _ => None,
            });
    let selections = fields
        .iter()
        .find(|(key, _)| key == "selections")
        .and_then(|(_, value)| match value {
            Json::Object(entries) => {
                let mut out: Vec<(String, String)> = Vec::new();
                for (key, value) in entries {
                    let Json::Text(text) = value else { return None };
                    out.push((key.clone(), text.clone()));
                }
                Some(out)
            }
            _ => None,
        });
    (section, selections)
}

/// The JSON subset `lib/settings-navigation.ts` stores: an object of strings and
/// of objects of strings.
#[derive(Clone, Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

fn parse_json(raw: &str) -> Result<Json, ()> {
    let mut chars: Vec<char> = raw.chars().collect();
    let mut index = 0usize;
    let value = parse_value(&mut chars, &mut index)?;
    skip_space(&mut chars, &mut index);
    if index != chars.len() {
        return Err(());
    }
    Ok(value)
}

fn skip_space(chars: &[char], index: &mut usize) {
    while *index < chars.len() && chars[*index].is_whitespace() {
        *index += 1;
    }
}

fn parse_value(chars: &mut Vec<char>, index: &mut usize) -> Result<Json, ()> {
    skip_space(chars, index);
    let Some(ch) = chars.get(*index).copied() else {
        return Err(());
    };
    match ch {
        '{' => parse_object(chars, index),
        '[' => parse_array(chars, index),
        '"' => Ok(Json::Text(parse_text(chars, index)?)),
        't' | 'f' | 'n' => parse_literal(chars, index),
        _ => parse_number(chars, index),
    }
}

fn parse_object(chars: &mut Vec<char>, index: &mut usize) -> Result<Json, ()> {
    *index += 1;
    let mut fields: Vec<(String, Json)> = Vec::new();
    skip_space(chars, index);
    if chars.get(*index) == Some(&'}') {
        *index += 1;
        return Ok(Json::Object(fields));
    }
    loop {
        skip_space(chars, index);
        if chars.get(*index) != Some(&'"') {
            return Err(());
        }
        let key = parse_text(chars, index)?;
        skip_space(chars, index);
        if chars.get(*index) != Some(&':') {
            return Err(());
        }
        *index += 1;
        let value = parse_value(chars, index)?;
        fields.push((key, value));
        skip_space(chars, index);
        match chars.get(*index) {
            Some(',') => {
                *index += 1;
            }
            Some('}') => {
                *index += 1;
                return Ok(Json::Object(fields));
            }
            _ => return Err(()),
        }
    }
}

fn parse_array(chars: &mut Vec<char>, index: &mut usize) -> Result<Json, ()> {
    *index += 1;
    let mut items: Vec<Json> = Vec::new();
    skip_space(chars, index);
    if chars.get(*index) == Some(&']') {
        *index += 1;
        return Ok(Json::Array(items));
    }
    loop {
        let value = parse_value(chars, index)?;
        items.push(value);
        skip_space(chars, index);
        match chars.get(*index) {
            Some(',') => {
                *index += 1;
            }
            Some(']') => {
                *index += 1;
                return Ok(Json::Array(items));
            }
            _ => return Err(()),
        }
    }
}

fn parse_text(chars: &mut Vec<char>, index: &mut usize) -> Result<String, ()> {
    *index += 1;
    let mut out = String::new();
    loop {
        let Some(ch) = chars.get(*index).copied() else {
            return Err(());
        };
        *index += 1;
        match ch {
            '"' => return Ok(out),
            '\\' => {
                let Some(escaped) = chars.get(*index).copied() else {
                    return Err(());
                };
                *index += 1;
                match escaped {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let Some(digit) = chars.get(*index).and_then(|ch| ch.to_digit(16))
                            else {
                                return Err(());
                            };
                            *index += 1;
                            code = code * 16 + digit;
                        }
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err(()),
                }
            }
            ch => out.push(ch),
        }
    }
}

fn parse_literal(chars: &mut Vec<char>, index: &mut usize) -> Result<Json, ()> {
    let rest: String = chars[*index..].iter().collect();
    if rest.starts_with("true") {
        *index += 4;
        return Ok(Json::Bool(true));
    }
    if rest.starts_with("false") {
        *index += 5;
        return Ok(Json::Bool(false));
    }
    if rest.starts_with("null") {
        *index += 4;
        return Ok(Json::Null);
    }
    Err(())
}

fn parse_number(chars: &mut Vec<char>, index: &mut usize) -> Result<Json, ()> {
    let start = *index;
    if chars.get(*index) == Some(&'-') {
        *index += 1;
    }
    let mut digits = 0;
    while let Some(ch) = chars.get(*index) {
        if ch.is_ascii_digit() {
            *index += 1;
            digits += 1;
        } else if *ch == '.' || *ch == 'e' || *ch == 'E' || *ch == '+' || *ch == '-' {
            *index += 1;
        } else {
            break;
        }
    }
    if digits == 0 {
        return Err(());
    }
    let text: String = chars[start..*index].iter().collect();
    text.parse::<f64>().map(Json::Number).map_err(|_| ())
}

/// The body's choice: a profile is selected, a new one is being made, or the
/// empty state shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyState {
    Empty,
    Profile,
}

pub fn body_state(selected: bool, creating: bool) -> BodyState {
    if !selected && !creating {
        BodyState::Empty
    } else {
        BodyState::Profile
    }
}

/// The header's path line: a new profile shows the save target picker, a saved
/// one its scope tag and path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderPath {
    SaveTarget,
    Saved,
}

pub fn header_path(creating: bool) -> HeaderPath {
    if creating {
        HeaderPath::SaveTarget
    } else {
        HeaderPath::Saved
    }
}

/// The scope tag: drawn only when there is a scope to show.
pub fn shows_scope_tag(scope: Option<&str>) -> bool {
    scope.is_some()
}

/// The name field: an editable `<input>` while creating, a read-only `<code>`
/// otherwise.
pub fn name_is_input(creating: bool) -> bool {
    creating
}

/// The footer's status line: `settingsError || error`, the settings error first.
pub fn footer_error(settings_error: Option<&str>, error: Option<&str>) -> Option<String> {
    settings_error.or(error).map(|text| text.to_string())
}

/// The footer draws the status slot only when there is one of them.
pub fn footer_has_status(settings_error: Option<&str>, error: Option<&str>) -> bool {
    settings_error.is_some() || error.is_some()
}

/// The reload notice text is `agents.reloadRequired`, shown while a change waits.
pub const RELOAD_REQUIRED_KEY: &str = "agents.reloadRequired";

/// The `aria-label`s and titles the panel repeats: `agents.maxConcurrent` names
/// both the concurrency input and its label, `agents.builtInTitle` both the
/// section title and its switch.
pub const MAX_CONCURRENT_KEY: &str = "agents.maxConcurrent";
pub const BUILT_IN_TITLE_KEY: &str = "agents.builtInTitle";

/// The concurrency input's `disabled`: `settingsLoading || settingsSaving`.
pub fn concurrency_input_disabled(settings_loading: bool, settings_saving: bool) -> bool {
    settings_loading || settings_saving
}

/// The built-in switch: `disabled={settingsLoading || reloading}`, and a spinner
/// while `settingsSaving`.
pub fn builtin_switch_disabled(settings_loading: bool, reloading: bool) -> bool {
    settings_loading || reloading
}

pub fn builtin_switch_loading(settings_saving: bool) -> bool {
    settings_saving
}

/// The reload button: `disabled={reloading || settingsSaving}`.
pub fn reload_button_disabled(reloading: bool, settings_saving: bool) -> bool {
    reloading || settings_saving
}

/// `onChange={(event) => setMaxConcurrent(Number(event.target.value))}`: a
/// cleared field is `Number("")`, which is 0, and is kept as typed until the
/// blur saves it.
pub fn max_concurrent_from_input(value: &str) -> i64 {
    match value.trim().parse::<f64>() {
        Ok(number) => number as i64,
        Err(_) => 0,
    }
}

/// The switch's `label`: `draft.enabled ? agents.disable : agents.enable`.
pub fn enabled_switch_label(enabled: bool) -> &'static str {
    if enabled {
        "agents.disable"
    } else {
        "agents.enable"
    }
}

/// `onDirtyChange?.(dirty)` with the cleanup that reports `false`.
pub fn dirty_callback_value(dirty: bool, unmounting: bool) -> bool {
    if unmounting {
        false
    } else {
        dirty
    }
}

// TODO(untranslated): AgentsConfig <div className="agents-feature-setting"> and
// the Config* layout (ConfigPanelShell, ConfigSplitView, ConfigSidebar,
// ConfigDetail, ConfigField, ConfigFooter) — React markup with no body to
// translate; every value it shows is one of the functions above.
// TODO(untranslated): Toggle — a <label><input type="checkbox"> wrapper, whose
// only decision (disabled → cursor default, dim text) is a CSS value.
// TODO(untranslated): ModelSelector — the popover's positioning and keyboard
// handling live in components/ModelSelector.tsx, another file of this line.
// TODO(untranslated): useEffect bodies — fetch with AbortController and the
// setState calls they make; the decisions they carry (choose_profile_index,
// apply_profiles, the reload key) are translated above.
// TODO(untranslated): window.confirm(t("settings.discardChanges")) and
// window.confirm(t("agents.deleteConfirm")) — a browser dialog; the rule around
// them is `!dirty || confirm`, kept in `is_dirty`.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_format::interpolate_message;
    use crate::lib::lib_i18n_messages_en::message;

    fn en(key: &str) -> String {
        message(key)
            .unwrap_or_else(|| panic!("missing i18n key {key}"))
            .to_string()
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        interpolate_message(&en(key), params)
    }

    fn profile(name: &str, scope: &str) -> SubagentProfile {
        SubagentProfile {
            name: name.to_string(),
            display_name: name.to_string(),
            description: String::new(),
            system_prompt: String::new(),
            tools: TOOL_OPTIONS.iter().map(|tool| tool.to_string()).collect(),
            skills: None,
            extensions: None,
            load_skills: false,
            load_extensions: false,
            codemode: None,
            mcp: None,
            model: None,
            thinking: None,
            max_turns: None,
            inherit_context: false,
            run_in_background: false,
            prompt_mode: "append".to_string(),
            enabled: true,
            scope: scope.to_string(),
            file_path: None,
        }
    }

    #[test]
    fn module_matches_source() {
        assert_eq!(MODULE, "components/AgentsConfig.tsx");
    }

    #[test]
    fn constants_match_source() {
        assert_eq!(
            TOOL_OPTIONS,
            ["read", "bash", "edit", "write", "grep", "find", "ls"]
        );
        assert_eq!(EXTRA_TOOL_OPTION, "powershell");
        assert_eq!(MAX_CONCURRENT_MIN, 1);
        assert_eq!(MAX_CONCURRENT_MAX, 32);
        assert_eq!(MAX_CONCURRENT_DEFAULT, 10);
        assert_eq!(SAVED_OK_RESET_MS, 2000);
        assert_eq!(
            SIDEBAR_SCOPES,
            ["project", "global", "workspace", "builtin"]
        );
        assert_eq!(SAVE_TARGET_SCOPES, ["global", "project"]);
        assert_eq!(CODEMODE_VALUES, ["inherit", "on", "off"]);
        assert_eq!(PROMPT_HEIGHT, 195.0);
        assert_eq!(PROMPT_MAX_HEIGHT, "60vh");
        assert_eq!(PROMPT_LINE_HEIGHT, 1.5);
        assert_eq!(PROMPT_PADDING, 9.0);
        assert_eq!(FIELD_HEIGHT, 34.0);
        assert_eq!(FIELD_PADDING, "0 9px");
        assert_eq!(FIELD_BORDER_RADIUS, 5.0);
        assert_eq!(FIELD_FONT_SIZE, 12.0);
        assert_eq!(CODEMODE_SELECT_MIN_WIDTH, 180.0);
        assert_eq!(HINT_FONT_SIZE, 11.0);
        assert_eq!(HINT_LINE_HEIGHT, 1.4);
        assert_eq!(MODEL_ERROR_FONT_SIZE, 10.0);
        assert_eq!(TOGGLE_GAP, 7.0);
        assert_eq!(TOOL_ROW_GAP, "8px 16px");
        assert_eq!(RESOURCE_ROW_GAP, "8px 20px");
        assert_eq!(SWITCH_ROW_GAP, "10px 20px");
        assert_eq!(PROFILES_URL, "/api/subagents/profiles");
        assert_eq!(SETTINGS_URL, "/api/subagents/settings");
        assert_eq!(MODELS_URL, "/api/models");
    }

    #[test]
    fn empty_profile_matches_source() {
        let draft = empty_profile();
        assert_eq!(draft.name, "custom-agent");
        assert_eq!(draft.display_name, "Custom agent");
        assert_eq!(draft.description, "");
        assert_eq!(draft.system_prompt, "");
        assert_eq!(draft.tools, TOOL_OPTIONS);
        assert!(!draft.load_skills);
        assert!(!draft.load_extensions);
        assert_eq!(draft.codemode, "off");
        assert_eq!(draft.mcp, "off");
        assert_eq!(draft.prompt_mode, "append");
        assert!(!draft.inherit_context);
        assert!(!draft.run_in_background);
        assert!(draft.enabled);
        assert_eq!(draft.model, None);
        assert_eq!(draft.thinking, None);
        assert_eq!(draft.max_turns, None);
    }

    #[test]
    fn duplicate_names_are_free_and_case_insensitive() {
        assert_eq!(duplicate_profile_name("agent", &[]), "agent-copy");
        assert_eq!(duplicate_profile_name("agent", &["agent"]), "agent-copy");
        assert_eq!(
            duplicate_profile_name("agent", &["AGENT-COPY"]),
            "agent-copy-2"
        );
        assert_eq!(
            duplicate_profile_name("agent", &["agent-copy", "Agent-Copy-2"]),
            "agent-copy-3"
        );
        assert_eq!(
            duplicate_profile_name("Agent", &["agent-copy"]),
            "Agent-copy-2"
        );
    }

    #[test]
    fn scopes_split_writable_and_togglable() {
        assert!(is_writable_scope("global"));
        assert!(is_writable_scope("project"));
        assert!(!is_writable_scope("builtin"));
        assert!(!is_writable_scope("workspace"));
        assert!(!is_writable_scope("nope"));
        // A built-in has no file but its switch is live.
        assert!(is_togglable_scope("builtin"));
        assert!(is_togglable_scope("global"));
        assert!(!is_togglable_scope("workspace"));
    }

    #[test]
    fn profile_paths_follow_the_scope() {
        let mut project_profile = profile("p", "project");
        project_profile.file_path = Some("/repo/.pi/agents/p.md".into());
        assert_eq!(
            display_profile_path(&project_profile, "/repo").as_deref(),
            Some("./.pi/agents/p.md")
        );
        let mut workspace_profile = profile("w", "workspace");
        workspace_profile.file_path = Some("/repo/.pi/agents/w.md".into());
        assert_eq!(
            display_profile_path(&workspace_profile, "/repo").as_deref(),
            Some("./.pi/agents/w.md")
        );
        let mut global_profile = profile("g", "global");
        global_profile.file_path = Some("/home/someone/.pi/agent/agents/g.md".into());
        assert_eq!(
            display_profile_path(&global_profile, "/repo").as_deref(),
            Some("~/.pi/agent/agents/g.md")
        );
        // No file: no line to show.
        assert_eq!(
            display_profile_path(&profile("b", "builtin"), "/repo"),
            None
        );
    }

    #[test]
    fn the_remembered_profile_wins_over_the_scope_order() {
        let rows = vec![
            profile("builtin-one", "builtin"),
            profile("global-one", "global"),
            profile("project-one", "project"),
        ];
        assert_eq!(
            find_selected(&rows, Some("global:global-one")).map(|p| p.name.clone()),
            Some("global-one".into())
        );
        assert_eq!(find_selected(&rows, Some("missing:x")), None);
        assert_eq!(find_selected(&rows, None), None);

        // No remembered key: project, then global, then the first row.
        assert_eq!(choose_profile_index(&rows, None), Some(2));
        assert_eq!(choose_profile_index(&rows, Some("missing:x")), Some(2));
        let no_project = vec![
            profile("global-one", "global"),
            profile("builtin-one", "builtin"),
        ];
        assert_eq!(choose_profile_index(&no_project, None), Some(0));
        let only_builtin = vec![
            profile("builtin-one", "builtin"),
            profile("other", "workspace"),
        ];
        assert_eq!(choose_profile_index(&only_builtin, None), Some(0));
        assert_eq!(choose_profile_index(&[], None), None);
        // The remembered key still wins when it exists.
        assert_eq!(
            choose_profile_index(&rows, Some("builtin:builtin-one")),
            Some(0)
        );
    }

    #[test]
    fn apply_profiles_settles_the_panel() {
        let rows = vec![
            profile("builtin-one", "builtin"),
            profile("global-one", "global"),
        ];
        let loaded = apply_profiles(rows.clone(), None);
        assert_eq!(loaded.selected_key.as_deref(), Some("global:global-one"));
        assert_eq!(loaded.mode, EditorMode::Edit);
        assert_eq!(loaded.target_scope.as_deref(), Some("global"));
        assert_eq!(loaded.draft.name, "global-one");
        assert_eq!(loaded.profiles.len(), 2);

        let builtin = apply_profiles(vec![profile("b", "builtin")], None);
        assert_eq!(builtin.mode, EditorMode::View);
        assert_eq!(builtin.target_scope, None);

        let empty = apply_profiles(vec![], None);
        assert_eq!(empty.selected_key, None);
        assert_eq!(empty.draft, empty_profile());
        assert_eq!(empty.mode, EditorMode::View);
        assert_eq!(empty.target_scope, None);
    }

    #[test]
    fn modes_and_targets_follow_the_scope() {
        assert_eq!(mode_for_scope("global"), EditorMode::Edit);
        assert_eq!(mode_for_scope("project"), EditorMode::Edit);
        assert_eq!(mode_for_scope("builtin"), EditorMode::View);
        assert_eq!(target_scope_for("project", "global"), "project");
        // A read-only profile leaves the target where it was.
        assert_eq!(target_scope_for("builtin", "global"), "global");
        assert_eq!(duplicate_target_scope("project"), "project");
        assert_eq!(duplicate_target_scope("builtin"), "global");
    }

    #[test]
    fn new_profiles_get_free_names() {
        assert_eq!(new_custom_name(&[]), "custom-agent");
        assert_eq!(
            new_custom_name(&[profile("custom-agent", "global")]),
            "custom-agent-2"
        );
        assert_eq!(
            new_custom_name(&[
                profile("custom-agent", "global"),
                profile("custom-agent-2", "global"),
            ]),
            "custom-agent-3"
        );
        // The source compares exactly: a different case does not clash.
        assert_eq!(
            new_custom_name(&[profile("Custom-Agent", "global")]),
            "custom-agent"
        );
        // Gaps are not filled in: the next free suffix is used.
        assert_eq!(
            new_custom_name(&[
                profile("custom-agent", "global"),
                profile("custom-agent-3", "global")
            ]),
            "custom-agent-2"
        );

        let created = created_profile("custom-agent-2");
        assert_eq!(created.name, "custom-agent-2");
        assert_eq!(created.display_name, "custom-agent-2");
        assert_eq!(created.tools, TOOL_OPTIONS);
    }

    #[test]
    fn duplicating_renames_and_keeps_the_fields() {
        let mut source = profile("agent", "global");
        source.display_name = "Agent".into();
        source.model = Some("openai/gpt-5".into());
        source.load_skills = true;
        source.skills = Some(vec!["s1".into()]);
        let rows = vec![source.clone(), profile("agent-copy", "global")];
        let draft = duplicated_profile(&source, &rows, &|key, params| en_params(key, params));
        assert_eq!(draft.name, "agent-copy-2");
        assert_eq!(
            draft.display_name,
            en_params("agents.copyName", &[("name", "Agent")])
        );
        assert_eq!(draft.model.as_deref(), Some("openai/gpt-5"));
        assert_eq!(draft.skills.as_deref(), Some(&["s1".to_string()][..]));
        // `scope` and `filePath` are not part of the draft.
        assert_eq!(draft.codemode, "off");
    }

    #[test]
    fn displayed_scope_and_path_match_the_header() {
        assert_eq!(
            displayed_scope(true, "project", None).as_deref(),
            Some("project")
        );
        assert_eq!(
            displayed_scope(false, "global", Some("builtin")).as_deref(),
            Some("builtin")
        );
        assert_eq!(displayed_scope(false, "global", None), None);

        let t = |key: &str, params: &[(&str, &str)]| en_params(key, params);
        // A new global profile writes under ~/.pi/agent/agents.
        assert_eq!(
            displayed_path(true, "global", "custom-agent", None, "/repo", &t),
            "~/.pi/agent/agents/custom-agent.md"
        );
        assert_eq!(
            displayed_path(true, "project", "custom-agent", None, "/repo", &t),
            "./.pi/agents/custom-agent.md"
        );
        // An empty name shows `...`.
        assert_eq!(
            displayed_path(true, "project", "", None, "/repo", &t),
            "./.pi/agents/....md"
        );

        let mut project_profile = profile("p", "project");
        project_profile.file_path = Some("/repo/.pi/agents/p.md".into());
        assert_eq!(
            displayed_path(false, "global", "", Some(&project_profile), "/repo", &t),
            "./.pi/agents/p.md"
        );
        // A built-in has no file: the label says so.
        assert_eq!(
            displayed_path(
                false,
                "global",
                "",
                Some(&profile("b", "builtin")),
                "/repo",
                &t
            ),
            en("agents.builtinPath")
        );
        // Nothing selected: nothing to show.
        assert_eq!(displayed_path(false, "global", "", None, "/repo", &t), "");

        assert_eq!(
            full_path(true, Some(&project_profile), "./.pi/agents/p.md"),
            "./.pi/agents/p.md"
        );
        assert_eq!(
            full_path(false, Some(&project_profile), "./.pi/agents/p.md"),
            "/repo/.pi/agents/p.md"
        );
        assert_eq!(full_path(false, None, ""), "");
    }

    #[test]
    fn models_are_matched_and_split() {
        let models = [("openai", "gpt-5"), ("anthropic", "claude")];
        assert!(is_listed_model(&models, "openai/gpt-5"));
        assert!(!is_listed_model(&models, "openai/gpt-4"));
        assert_eq!(draft_model_base(None, &models), None);
        assert_eq!(
            draft_model_base(Some("openai/gpt-5"), &models).as_deref(),
            Some("openai/gpt-5")
        );
        // A level suffix is not part of the listed id.
        assert_eq!(
            draft_model_base(Some("openai/gpt-5:high"), &models).as_deref(),
            Some("openai/gpt-5")
        );
        // An unlisted reference stays as typed.
        assert_eq!(
            draft_model_base(Some("openai/gpt-4"), &models).as_deref(),
            Some("openai/gpt-4")
        );
        assert!(selected_model_available(None, &models));
        assert!(selected_model_available(Some("openai/gpt-5"), &models));
        assert!(!selected_model_available(Some("openai/gpt-4"), &models));

        assert_eq!(
            selected_model(Some("openai/gpt-5")),
            Some(SelectedModel {
                provider: "openai".into(),
                model_id: "gpt-5".into()
            })
        );
        // A base without `/` keeps the whole reference and an empty provider.
        assert_eq!(
            selected_model(Some("gpt-5")),
            Some(SelectedModel {
                provider: String::new(),
                model_id: "gpt-5".into()
            })
        );
        assert_eq!(selected_model(None), None);

        let t = |key: &str, params: &[(&str, &str)]| en_params(key, params);
        assert_eq!(
            model_selected_label(Some("openai/gpt-4"), Some("openai/gpt-4"), false, &t).as_deref(),
            Some(en_params("agents.modelUnavailable", &[("model", "openai/gpt-4")]).as_str())
        );
        // A model that is not its own base shows the raw reference.
        assert_eq!(
            model_selected_label(Some("openai/gpt-5:high"), Some("openai/gpt-5"), true, &t)
                .as_deref(),
            Some("openai/gpt-5:high")
        );
        assert_eq!(
            model_selected_label(Some("openai/gpt-5"), Some("openai/gpt-5"), true, &t),
            None
        );
        assert_eq!(model_selected_label(None, None, true, &t), None);
        assert_eq!(model_from_selection("openai", "gpt-5"), "openai/gpt-5");
    }

    #[test]
    fn switches_and_forms_follow_the_mode() {
        assert!(switch_disabled(true, true, None, false, false));
        assert!(!switch_disabled(true, false, None, false, false));
        // A saved profile needs a togglable scope.
        assert!(switch_disabled(false, false, None, false, false));
        assert!(!switch_disabled(
            false,
            false,
            Some("builtin"),
            false,
            false
        ));
        assert!(switch_disabled(
            false,
            false,
            Some("workspace"),
            false,
            false
        ));
        assert!(switch_disabled(false, false, Some("global"), true, false));
        assert!(switch_disabled(false, false, Some("global"), false, true));
        assert!(!switch_disabled(false, false, Some("global"), false, false));

        let mut draft = empty_profile();
        assert!(!chat_only_draft(&draft));
        draft.tools.clear();
        assert!(chat_only_draft(&draft));
        draft.load_skills = true;
        assert!(!chat_only_draft(&draft));
        draft.load_skills = false;
        draft.load_extensions = true;
        assert!(!chat_only_draft(&draft));

        let tools = vec!["read".to_string(), "bash".to_string()];
        assert_eq!(
            with_tool(&tools, "edit", true),
            vec!["read", "bash", "edit"]
        );
        assert_eq!(with_tool(&tools, "read", false), vec!["bash"]);
        assert_eq!(with_tool(&tools, "missing", false), vec!["read", "bash"]);
        // The source appends, so checking a tool twice lists it twice.
        assert_eq!(
            with_tool(&tools, "read", true),
            vec!["read", "bash", "read"]
        );

        assert_eq!(
            tool_options(&["read".to_string(), "powershell".to_string()]),
            vec![
                "read",
                "bash",
                "edit",
                "write",
                "grep",
                "find",
                "ls",
                "powershell"
            ]
        );
        let all: Vec<String> = TOOL_OPTIONS.iter().map(|tool| tool.to_string()).collect();
        assert_eq!(tool_options(&[]), all);
    }

    #[test]
    fn mcp_and_resource_hints_match_source() {
        assert!(mcp_toggle_disabled(true, false, "off"));
        assert!(!mcp_toggle_disabled(false, false, "off"));
        // A chat-only child cannot start with MCP on…
        assert!(mcp_toggle_disabled(false, true, "off"));
        // …but it can turn it off.
        assert!(!mcp_toggle_disabled(false, true, "on"));
        assert!(mcp_checked("on"));
        assert!(!mcp_checked("off"));

        assert_eq!(
            resources_hint(false, true, "off"),
            Some("agents.mcpChatOnly")
        );
        // A disabled form shows the chat-only note only when it is not disabled.
        assert_eq!(resources_hint(true, true, "off"), None);
        assert_eq!(resources_hint(false, false, "on"), Some("agents.mcpHint"));
        assert_eq!(resources_hint(true, false, "on"), Some("agents.mcpHint"));
        assert_eq!(resources_hint(false, false, "off"), None);

        let mut draft = empty_profile();
        assert_eq!(skills_hint(&draft), None);
        draft.load_skills = true;
        // `draft.skills !== undefined` guards the line: loaded but unnamed is no line.
        assert_eq!(skills_hint(&draft), None);
        draft.skills = Some(vec!["a".into(), "b".into()]);
        assert_eq!(skills_hint(&draft).as_deref(), Some("a, b"));
        draft.skills = Some(vec![]);
        assert_eq!(skills_hint(&draft).as_deref(), Some(""));

        let mut draft = empty_profile();
        draft.load_extensions = true;
        assert_eq!(extensions_hint(&draft), None);
        draft.extensions = Some(vec!["x".into()]);
        assert_eq!(extensions_hint(&draft).as_deref(), Some("x"));
        draft.load_extensions = false;
        assert_eq!(extensions_hint(&draft), None);
    }

    #[test]
    fn dirty_ignores_tool_order_and_views() {
        let saved = empty_profile();
        let mut draft = saved.clone();
        assert!(!is_dirty(false, EditorMode::Edit, &draft, Some(&saved)));
        // A tool switched off and on again is last, which is no change.
        draft.tools = vec!["bash", "read", "edit", "write", "grep", "find", "ls"]
            .iter()
            .map(|t| t.to_string())
            .collect();
        assert!(!is_dirty(false, EditorMode::Edit, &draft, Some(&saved)));
        draft.description = "changed".into();
        assert!(is_dirty(false, EditorMode::Edit, &draft, Some(&saved)));
        // Loading, the view mode and a missing saved side are never dirty.
        assert!(!is_dirty(true, EditorMode::Edit, &draft, Some(&saved)));
        assert!(!is_dirty(false, EditorMode::View, &draft, Some(&saved)));
        assert!(!is_dirty(false, EditorMode::Edit, &draft, None));
        assert!(is_dirty(false, EditorMode::Create, &draft, Some(&saved)));

        assert_eq!(
            saved_draft(EditorMode::Create, &saved, None),
            Some(saved.clone())
        );
        assert_eq!(saved_draft(EditorMode::Edit, &saved, None), None);
        let row = profile("agent", "global");
        assert_eq!(
            saved_draft(EditorMode::Edit, &saved, Some(&row)).map(|draft| draft.name),
            Some("agent".to_string())
        );
    }

    #[test]
    fn the_save_button_state_and_word() {
        assert!(save_disabled(false, false, false, ""));
        assert!(save_disabled(false, false, false, "   "));
        assert!(save_disabled(true, false, false, "agent"));
        assert!(save_disabled(false, true, false, "agent"));
        assert!(save_disabled(false, false, true, "agent"));
        assert!(!save_disabled(false, false, false, "agent"));

        assert_eq!(save_label(true, true), SaveLabel::Saved);
        assert_eq!(save_label(false, true), SaveLabel::Saving);
        assert_eq!(save_label(false, false), SaveLabel::Save);
        assert_eq!(SaveLabel::Saved.key(), "i18n.saved");
        assert_eq!(SaveLabel::Saving.key(), "agents.saving");
        assert_eq!(SaveLabel::Save.key(), "agents.save");
    }

    #[test]
    fn the_sidebar_groups_by_scope() {
        assert_eq!(scope_label_key("project"), "agents.scope.project");
        assert_eq!(scope_label_key("builtin"), "agents.scope.builtin");
        let rows = vec![
            profile("p", "project"),
            profile("g", "global"),
            profile("g2", "global"),
        ];
        assert_eq!(scoped_profiles(&rows, "global").len(), 2);
        assert_eq!(scoped_profiles(&rows, "project")[0].name, "p");
        assert!(scoped_profiles(&rows, "builtin").is_empty());
        assert_eq!(sidebar_text_class(true), "is-grow");
        assert_eq!(sidebar_text_class(false), "is-grow is-muted");
    }

    #[test]
    fn a_row_is_overridden_by_a_higher_scope_of_the_same_name() {
        let rows = vec![
            profile("agent", "builtin"),
            profile("agent", "project"),
            profile("solo", "builtin"),
        ];
        assert!(is_overridden(&rows[0], &rows));
        assert!(!is_overridden(&rows[1], &rows));
        assert!(!is_overridden(&rows[2], &rows));
        // The name comparison is case-insensitive.
        let mixed = vec![profile("Agent", "builtin"), profile("agent", "global")];
        assert!(is_overridden(&mixed[0], &mixed));
    }

    #[test]
    fn buttons_follow_the_selection_and_mode() {
        let row = profile("agent", "global");
        let builtin = profile("agent", "builtin");
        assert!(!can_delete(None, EditorMode::Edit));
        assert!(can_delete(Some(&row), EditorMode::Edit));
        assert!(!can_delete(Some(&row), EditorMode::View));
        assert!(!can_delete(Some(&builtin), EditorMode::Edit));
        assert!(!can_duplicate(None, EditorMode::View));
        assert!(can_duplicate(Some(&row), EditorMode::View));
        assert!(can_duplicate(Some(&row), EditorMode::Edit));
        assert!(!can_duplicate(Some(&row), EditorMode::Create));
        assert!(can_duplicate(Some(&builtin), EditorMode::View));
    }

    #[test]
    fn the_reload_notice_needs_an_open_session() {
        assert!(!shows_reload_button(true, None));
        assert!(shows_reload_button(true, Some("s1")));
        assert!(!shows_reload_button(false, Some("s1")));
        assert!(!reload_needed_after_settings(None));
        assert!(reload_needed_after_settings(Some("s1")));
        assert_eq!(reload_button_label(true), "agents.reloading");
        assert_eq!(reload_button_label(false), "agents.reloadSession");
        assert!(reload_button_disabled(true, false));
        assert!(reload_button_disabled(false, true));
        assert!(!reload_button_disabled(false, false));
        assert_eq!(RELOAD_REQUIRED_KEY, "agents.reloadRequired");
    }

    #[test]
    fn number_and_select_fields_convert_as_source() {
        assert_eq!(max_turns_value(None), "");
        assert_eq!(max_turns_value(Some(12)), "12");
        assert_eq!(max_turns_from_input(""), None);
        assert_eq!(max_turns_from_input("12"), Some(12));
        assert_eq!(max_turns_from_input(" 12 "), Some(12));
        assert_eq!(max_turns_from_input("abc"), None);

        let options = thinking_options();
        assert_eq!(options.len(), 8);
        assert_eq!(options[0], None);
        assert_eq!(options[1].as_deref(), Some("off"));
        assert_eq!(options[7].as_deref(), Some("max"));
        assert_eq!(thinking_option_value(None), "");
        assert_eq!(thinking_option_value(Some("high")), "high");
        assert_eq!(thinking_option_key(None), "default");
        assert_eq!(thinking_option_key(Some("high")), "high");
        assert_eq!(thinking_from_input(""), None);
        assert_eq!(thinking_from_input("high").as_deref(), Some("high"));

        assert_eq!(codemode_value(""), "off");
        assert_eq!(codemode_value("inherit"), "inherit");
        // `Number("")` is 0 and `Number("7")` is 7.
        assert_eq!(max_concurrent_from_input(""), 0);
        assert_eq!(max_concurrent_from_input("7"), 7);
        assert_eq!(max_concurrent_from_input("nope"), 0);
        assert_eq!(enabled_switch_label(true), "agents.disable");
        assert_eq!(enabled_switch_label(false), "agents.enable");
    }

    #[test]
    fn requests_match_the_source() {
        assert_eq!(encode_uri_component("/repo/a b"), "%2Frepo%2Fa%20b");
        assert_eq!(encode_uri_component("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(encode_uri_component("é"), "%C3%A9");
        assert_eq!(profiles_url("/repo"), "/api/subagents/profiles?cwd=%2Frepo");
        assert_eq!(models_url("/a b"), "/api/models?cwd=%2Fa%20b");

        let draft = empty_profile();
        let body = save_body("/repo", "global", &draft);
        assert!(body.starts_with("{\"cwd\":\"/repo\",\"scope\":\"global\",\"profile\":{"));
        assert!(body.contains("\"name\":\"custom-agent\""));
        assert!(body.contains("\"loadSkills\":false"));
        assert!(body
            .contains("\"tools\":[\"read\",\"bash\",\"edit\",\"write\",\"grep\",\"find\",\"ls\"]"));
        // Conditional keys are left out when the draft has none.
        assert!(!body.contains("\"model\""));
        assert!(!body.contains("\"thinking\""));
        assert!(!body.contains("\"maxTurns\""));
        assert!(!body.contains("\"skills\""));
        assert!(body.ends_with(",\"enabled\":true}}"));

        let mut named = empty_profile();
        named.model = Some("openai/gpt-5".into());
        named.thinking = Some("high".into());
        named.max_turns = Some(4);
        named.skills = Some(vec!["a".into()]);
        named.extensions = Some(vec![]);
        let body = draft_json(&named);
        assert!(body.contains("\"model\":\"openai/gpt-5\""));
        assert!(body.contains("\"thinking\":\"high\""));
        assert!(body.contains("\"maxTurns\":4"));
        assert!(body.contains("\"skills\":[\"a\"]"));
        assert!(body.contains("\"extensions\":[]"));

        assert_eq!(
            delete_body("/repo", "global", "agent"),
            "{\"cwd\":\"/repo\",\"scope\":\"global\",\"name\":\"agent\"}"
        );
        assert_eq!(
            toggle_body("/repo", "builtin", "agent", false),
            "{\"cwd\":\"/repo\",\"scope\":\"builtin\",\"name\":\"agent\",\"enabled\":false}"
        );
        assert_eq!(settings_enabled_body(true), "{\"enabled\":true}");
        assert_eq!(settings_max_concurrent_body(12), "{\"maxConcurrent\":12}");
        assert_eq!(reload_command_body(), "{\"type\":\"reload\"}");
        // Quotes and control characters are escaped.
        assert_eq!(json_string("a\"b"), "\"a\\\"b\"");
        assert_eq!(json_string("a\nb"), "\"a\\nb\"");
    }

    #[test]
    fn responses_are_guarded_like_the_source() {
        let row = profile("agent", "global");
        assert_eq!(
            saved_profile_or_error(Some(row.clone()), 200),
            Ok(row.clone())
        );
        assert_eq!(
            saved_profile_or_error(None, 500),
            Err("HTTP 500".to_string())
        );
        assert_eq!(settings_enabled_or_error(Some(true), 200), Ok(true));
        assert_eq!(settings_enabled_or_error(None, 400), Err("HTTP 400".into()));
        assert_eq!(settings_max_concurrent_or_error(Some(8), 200), Ok(8));
        assert_eq!(
            settings_max_concurrent_or_error(None, 502),
            Err("HTTP 502".into())
        );
        assert!(profiles_or_empty(None).is_empty());
        assert_eq!(profiles_or_empty(Some(vec![row])).len(), 1);
        let (list, error) = models_of(None, None);
        assert!(list.is_empty());
        assert_eq!(error, None);
        let (list, error) = models_of(
            Some(vec![("openai".into(), "gpt-5".into())]),
            Some("boom".into()),
        );
        assert_eq!(list.len(), 1);
        assert_eq!(error.as_deref(), Some("boom"));
        assert_eq!(
            model_selector_options(&[("openai".into(), "OpenAI".into(), "gpt-5".into())]),
            vec![SelectedModelOption {
                provider: "openai".into(),
                provider_name: "OpenAI".into(),
                model_id: "gpt-5".into()
            }]
        );
    }

    #[test]
    fn a_toggle_updates_the_matching_row_only() {
        let mut rows = vec![profile("a", "global"), profile("b", "global")];
        let mut saved = rows[1].clone();
        saved.enabled = false;
        apply_toggled(&mut rows, &saved);
        assert!(rows[0].enabled);
        assert!(!rows[1].enabled);
        // A key is scope plus name: the same name elsewhere is untouched.
        let mut other_scope = profile("a", "project");
        other_scope.enabled = false;
        apply_toggled(&mut rows, &other_scope);
        assert!(rows[0].enabled);
    }

    #[test]
    fn body_and_header_follow_the_selection() {
        assert_eq!(body_state(false, false), BodyState::Empty);
        assert_eq!(body_state(true, false), BodyState::Profile);
        assert_eq!(body_state(false, true), BodyState::Profile);
        assert_eq!(body_state(true, true), BodyState::Profile);
        assert_eq!(header_path(true), HeaderPath::SaveTarget);
        assert_eq!(header_path(false), HeaderPath::Saved);
        assert!(shows_scope_tag(Some("global")));
        assert!(!shows_scope_tag(None));
        assert!(name_is_input(true));
        assert!(!name_is_input(false));
        assert_eq!(footer_error(Some("s"), Some("e")), Some("s".into()));
        assert_eq!(footer_error(None, Some("e")), Some("e".into()));
        assert_eq!(footer_error(None, None), None);
        assert!(footer_has_status(None, Some("e")));
        assert!(!footer_has_status(None, None));
        assert!(concurrency_input_disabled(true, false));
        assert!(concurrency_input_disabled(false, true));
        assert!(!concurrency_input_disabled(false, false));
        assert!(builtin_switch_disabled(true, false));
        assert!(builtin_switch_disabled(false, true));
        assert!(builtin_switch_loading(true));
        assert!(!builtin_switch_loading(false));
        assert!(dirty_callback_value(true, false));
        assert!(!dirty_callback_value(true, true));
        assert_eq!(MAX_CONCURRENT_KEY, "agents.maxConcurrent");
        assert_eq!(BUILT_IN_TITLE_KEY, "agents.builtInTitle");
    }

    #[test]
    fn the_reload_key_changes_with_trust() {
        assert_eq!(project_trust_reload_key(None), "");
        let trust = ProjectTrustStatus {
            requires_trust: true,
            trusted: false,
            decision: None,
            decision_path: None,
            inherited: false,
        };
        assert_eq!(
            project_trust_reload_key(Some(&trust)),
            "[true,false,null,null,false]"
        );
        let decided = ProjectTrustStatus {
            requires_trust: true,
            trusted: true,
            decision: Some(true),
            decision_path: Some("/repo".into()),
            inherited: true,
        };
        assert_eq!(
            project_trust_reload_key(Some(&decided)),
            "[true,true,true,\"/repo\",true]"
        );
        assert_ne!(
            project_trust_reload_key(Some(&trust)),
            project_trust_reload_key(Some(&decided))
        );
    }

    #[test]
    fn the_settings_selection_lives_under_a_project_key() {
        // `agents` needs a project: without a cwd there is no key.
        assert_eq!(settings_selection_key("agents", None), None);
        assert_eq!(
            settings_selection_key("agents", Some("/repo")),
            Some("[\"/repo\"]".into())
        );
        // `models` ignores the cwd; `mcp` works without one.
        assert_eq!(
            settings_selection_key("models", Some("/repo")),
            Some("models".into())
        );
        assert_eq!(settings_selection_key("mcp", None), Some("mcp".into()));

        assert_eq!(last_settings_selection("agents", Some("/repo"), None), None);
        assert_eq!(
            last_settings_selection(
                "agents",
                Some("/repo"),
                Some("{\"selections\":{\"[\\\"/repo\\\"]\":\"global:agent\"}}")
            )
            .as_deref(),
            Some("global:agent")
        );
        // A stored empty string reads as no selection.
        assert_eq!(
            last_settings_selection(
                "agents",
                Some("/repo"),
                Some("{\"selections\":{\"x\":\"\"}}")
            ),
            None
        );
        // Garbage is best-effort: nothing.
        assert_eq!(
            last_settings_selection("agents", Some("/repo"), Some("nope")),
            None
        );
        assert_eq!(
            last_settings_selection("agents", Some("/repo"), Some("[1,2]")),
            None
        );

        let written =
            with_settings_selection("agents", "global:agent", Some("/repo"), None).unwrap();
        assert_eq!(
            last_settings_selection("agents", Some("/repo"), Some(written.as_str())).as_deref(),
            Some("global:agent")
        );
        // A second write keeps the first and adds the section.
        let existing = "{\"section\":\"agents\",\"selections\":{}}".to_string();
        let written =
            with_settings_selection("models", "openai", Some("/repo"), Some(existing.as_str()))
                .unwrap();
        assert!(written.contains("\"section\":\"agents\""));
        assert!(written.contains("\"models\":\"openai\""));
        // An empty value is not written at all.
        assert_eq!(
            with_settings_selection("agents", "", Some("/repo"), None),
            None
        );
        assert_eq!(with_settings_selection("agents", "x", None, None), None);
    }

    #[test]
    fn json_subset_round_trips_the_navigation_state() {
        let state = "{\"section\":\"agents\",\"selections\":{\"[\\\"/repo\\\"]\":\"a\"},\"n\":[1,-2.5,true,null]}";
        let Ok(Json::Object(fields)) = parse_json(state) else {
            panic!("should parse");
        };
        assert_eq!(fields.len(), 3);
        assert_eq!(parse_navigation_state(state).0.as_deref(), Some("agents"));
        // A section that is not a string is ignored.
        assert_eq!(parse_navigation_state("{\"section\":1}").0, None);
        // Selections whose values are not strings are ignored.
        assert_eq!(parse_navigation_state("{\"selections\":{\"a\":1}}").1, None);
        assert!(parse_json("").is_err());
        assert!(parse_json("{").is_err());
        assert!(parse_json("{}x").is_err());
    }

    #[test]
    fn every_key_the_panel_uses_exists() {
        let keys: &[&str] = &[
            "settings.discardChanges",
            "agents.copyName",
            "agents.deleteConfirm",
            "agents.builtinPath",
            "agents.close",
            "common.agents",
            "agents.builtInTitle",
            "agents.builtInDescription",
            "agents.reloadRequired",
            "agents.reloading",
            "agents.reloadSession",
            "agents.maxConcurrentDescription",
            "agents.maxConcurrent",
            "agents.loading",
            "agents.overridden",
            "agents.new",
            "agents.empty",
            "config.saveTo",
            "agents.duplicate",
            "agents.delete",
            "agents.disable",
            "agents.enable",
            "agents.name",
            "agents.displayName",
            "agents.description",
            "agents.prompt",
            "agents.tools",
            "agents.resources",
            "agents.loadSkills",
            "agents.loadExtensions",
            "agents.mcp",
            "agents.skillsOnly",
            "agents.skillsNone",
            "agents.extensionsOnly",
            "agents.extensionsNone",
            "agents.mcpChatOnly",
            "agents.mcpHint",
            "agents.codemode",
            "agents.codemode.inherit",
            "agents.codemode.on",
            "agents.codemode.off",
            "agents.codemodeHint",
            "agents.model",
            "agents.modelsLoading",
            "agents.inherit",
            "agents.modelUnavailable",
            "agents.thinking",
            "agents.maxTurns",
            "agents.inheritContext",
            "agents.background",
            "i18n.saved",
            "agents.saving",
            "agents.save",
        ];
        for key in keys {
            assert!(!en(key).is_empty(), "key {key}");
        }
        for scope in SIDEBAR_SCOPES {
            assert!(!en(&scope_label_key(scope)).is_empty());
        }
        // The Save button's three words all resolve.
        for label in [SaveLabel::Saved, SaveLabel::Saving, SaveLabel::Save] {
            assert!(!en(label.key()).is_empty());
        }
        // The copy name and the delete confirm interpolate the profile's name.
        assert!(en_params("agents.copyName", &[("name", "Agent")]).contains("Agent"));
        assert!(en_params("agents.deleteConfirm", &[("name", "Agent")]).contains("Agent"));
        assert!(en_params("agents.modelUnavailable", &[("model", "x/y")]).contains("x/y"));
        assert!(en_params("agents.skillsOnly", &[("skills", "a, b")]).contains("a, b"));
        assert!(en_params("agents.extensionsOnly", &[("extensions", "x")]).contains("x"));
    }
}

#[cfg(test)]
mod agents_config_depth_tests {
    use super::*;

    #[test]
    fn layout_and_option_constants_match_the_source() {
        assert_eq!(MODULE, "components/AgentsConfig.tsx");
        assert_eq!(TOOL_OPTIONS.len(), 7);
        assert_eq!(EXTRA_TOOL_OPTION, "powershell");
        assert_eq!(MAX_CONCURRENT_MIN, 1);
        assert_eq!(MAX_CONCURRENT_MAX, 32);
        assert_eq!(MAX_CONCURRENT_DEFAULT, 10);
        assert_eq!(SAVED_OK_RESET_MS, 2000);
        assert_eq!(SIDEBAR_SCOPES, ["project", "global", "workspace", "builtin"]);
        assert_eq!(SAVE_TARGET_SCOPES, ["global", "project"]);
        assert_eq!(CODEMODE_VALUES, ["inherit", "on", "off"]);
        assert_eq!(PROMPT_HEIGHT, 195.0);
        assert_eq!(PROMPT_MAX_HEIGHT, "60vh");
        assert_eq!(PROMPT_LINE_HEIGHT, 1.5);
        assert_eq!(PROMPT_PADDING, 9.0);
        assert_eq!(FIELD_HEIGHT, 34.0);
        assert_eq!(FIELD_PADDING, "0 9px");
        assert_eq!(FIELD_BORDER_RADIUS, 5.0);
        assert_eq!(FIELD_FONT_SIZE, 12.0);
        assert_eq!(CODEMODE_SELECT_MIN_WIDTH, 180.0);
        assert_eq!(HINT_FONT_SIZE, 11.0);
        assert_eq!(HINT_LINE_HEIGHT, 1.4);
        assert_eq!(MODEL_ERROR_FONT_SIZE, 10.0);
        assert_eq!(TOGGLE_GAP, 7.0);
        assert_eq!(TOOL_ROW_GAP, "8px 16px");
        assert_eq!(RESOURCE_ROW_GAP, "8px 20px");
        assert_eq!(SWITCH_ROW_GAP, "10px 20px");
    }

    #[test]
    fn scope_and_duplicate_name_rules() {
        assert!(is_writable_scope("global"));
        assert!(is_writable_scope("project"));
        assert!(!is_writable_scope("workspace"));
        assert!(!is_writable_scope("builtin"));
        assert!(is_togglable_scope("builtin"));
        assert!(is_togglable_scope("project"));
        assert!(!is_togglable_scope("workspace"));
        assert_eq!(scope_label_key("global"), "agents.scope.global");
        assert_eq!(duplicate_profile_name("review", &[]), "review-copy");
        assert_eq!(duplicate_profile_name("review", &["REVIEW-copy"]), "review-copy-2");
        assert_eq!(
            duplicate_profile_name("review", &["review-copy", "Review-Copy-2"]),
            "review-copy-3"
        );
    }

    #[test]
    fn tool_mcp_and_save_labels() {
        let tools = vec!["read".to_string()];
        assert_eq!(with_tool(&tools, "bash", true), vec!["read".to_string(), "bash".to_string()]);
        assert_eq!(with_tool(&tools, "read", false), Vec::<String>::new());
        assert_eq!(
            tool_options(&["read".into(), "powershell".into(), "powershell".into()]),
            TOOL_OPTIONS.iter().map(|tool| tool.to_string()).chain(vec!["powershell".to_string(), "powershell".to_string()]).collect::<Vec<String>>()
        );
        assert!(!mcp_toggle_disabled(false, false, "off"));
        assert!(mcp_toggle_disabled(true, false, "on"));
        assert!(mcp_toggle_disabled(false, true, "off"));
        assert!(!mcp_toggle_disabled(false, true, "on"));
        assert!(mcp_checked("on"));
        assert!(!mcp_checked("off"));
        assert_eq!(resources_hint(false, true, "off"), Some("agents.mcpChatOnly"));
        assert_eq!(resources_hint(true, false, "on"), Some("agents.mcpHint"));
        assert_eq!(resources_hint(false, false, "off"), None);
        assert_eq!(save_label(false, false), SaveLabel::Save);
        assert_eq!(save_label(false, true), SaveLabel::Saving);
        assert_eq!(save_label(true, true), SaveLabel::Saved);
        assert_eq!(SaveLabel::Save.key(), "agents.save");
        assert_eq!(SaveLabel::Saving.key(), "agents.saving");
        assert_eq!(SaveLabel::Saved.key(), "i18n.saved");
    }
}
