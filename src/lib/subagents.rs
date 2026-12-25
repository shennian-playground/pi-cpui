//! Translated from pi-web lib/subagents.ts, function by function, as far as it is not the file
//! system.
//!
//! Subagent profiles: the built-in ones, the ones a file defines (frontmatter and system
//! prompt), the tools a child gets, and the metadata a child's session carries.

use crate::lib::session_reader::SessionEntry;
use crate::lib::subagent_extension::SubagentStatus;
use crate::lib::thinking_levels::is_thinking_level;
use crate::lib::tool_fields::JsonValue;
use crate::lib::tool_presets::PRESET_READ_ONLY;

pub const SUBAGENT_META_TYPE: &str = "pi-web:subagent";
pub const SUBAGENT_STATUS_TYPE: &str = "pi-web:subagent-status";
pub const SUBAGENT_RESULT_TYPE: &str = "pi-web:subagent-result";

pub const SUBAGENT_CONTROL_TOOL_NAMES: [&str; 4] =
    ["Agent", "get_subagent_result", "steer_subagent", "stop_subagent"];

/// `DEFAULT_TOOLS`.
pub const DEFAULT_TOOLS: [&str; 7] = ["read", "bash", "edit", "write", "grep", "find", "ls"];

/// A profile may name `powershell` explicitly; the defaults stay portable, and the platform's
/// shell is picked for either name at spawn.
pub const BUILTIN_TOOLS: [&str; 8] =
    ["read", "bash", "edit", "write", "grep", "find", "ls", "powershell"];

/// Frontmatter keys the web UI owns. Everything else in a profile file belongs to whichever
/// runtime reads it (pi-subagents and friends), so a save from this app must carry those keys
/// through untouched: dropping them silently changed behaviour (`allowed_subagents` was lost
/// and an orchestrator could no longer spawn anything, `exclude_extensions` was lost and an
/// opt-out became an opt-in).
pub const MANAGED_FRONTMATTER_KEYS: [&str; 16] = [
    "description",
    "display_name",
    "tools",
    "load_skills",
    "load_extensions",
    "codemode",
    "mcp",
    "enabled",
    "inherit_context",
    "run_in_background",
    "model",
    "thinking",
    "max_turns",
    "prompt_mode",
    "color",
    "isolation",
];

/// The aliases the UI owns while they hold a switch spelling. pi-subagents reads `skills` /
/// `extensions`, which also accept a whitelist; such a list expresses scoping the UI cannot
/// show, so it stays as authored.
pub const OWNED_ALIAS_VALUES: [&str; 4] = ["none", "all", "true", "false"];

/// `persist_session` is managed too (the list above stops at `isolation`).
pub const MANAGED_FRONTMATTER_KEYS_TAIL: [&str; 1] = ["persist_session"];

/// Every tool the SDK builds in (its `allToolNames`, which the package does not export).
pub const SDK_BUILTIN_TOOLS: [&str; 8] =
    ["read", "bash", "powershell", "edit", "write", "grep", "find", "ls"];

/// MCP tools by the SDK's `isMcpToolName()`: `mcp__*` and its three resource tools.
pub const MCP_TOOL_PATTERNS: [&str; 4] =
    ["mcp__*", "list_mcp_resources", "list_mcp_resource_templates", "read_mcp_resource"];

/// `SubagentCodemode`: whether a profile enables Pi Web's codemode tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentCodemode {
    Inherit,
    On,
    Off,
}

impl SubagentCodemode {
    pub fn as_str(self) -> &'static str {
        match self {
            SubagentCodemode::Inherit => "inherit",
            SubagentCodemode::On => "on",
            SubagentCodemode::Off => "off",
        }
    }
}

/// `SubagentMcp`: whether the children connect the servers in `mcp.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentMcp {
    On,
    Off,
}

impl SubagentMcp {
    pub fn as_str(self) -> &'static str {
        match self {
            SubagentMcp::On => "on",
            SubagentMcp::Off => "off",
        }
    }
}

/// `SubagentScope`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentScope {
    Builtin,
    Global,
    Workspace,
    Project,
}

impl SubagentScope {
    pub fn as_str(self) -> &'static str {
        match self {
            SubagentScope::Builtin => "builtin",
            SubagentScope::Global => "global",
            SubagentScope::Workspace => "workspace",
            SubagentScope::Project => "project",
        }
    }
}

/// `SubagentWritableScope`: the scopes a profile can be saved in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentWritableScope {
    Global,
    Project,
}

impl SubagentWritableScope {
    pub fn scope(self) -> SubagentScope {
        match self {
            SubagentWritableScope::Global => SubagentScope::Global,
            SubagentWritableScope::Project => SubagentScope::Project,
        }
    }
}

/// `promptMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptMode {
    Replace,
    Append,
}

impl PromptMode {
    pub fn as_str(self) -> &'static str {
        match self {
            PromptMode::Replace => "replace",
            PromptMode::Append => "append",
        }
    }
}

/// `isolation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentIsolation {
    Worktree,
    Off,
}

impl SubagentIsolation {
    pub fn as_str(self) -> &'static str {
        match self {
            SubagentIsolation::Worktree => "worktree",
            SubagentIsolation::Off => "off",
        }
    }
}

/// `SubagentProfile`: one agent a child can be started with.
#[derive(Clone, Debug, PartialEq)]
pub struct SubagentProfile {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub system_prompt: String,
    pub tools: Vec<String>,
    /// Raw `ext:` selectors, resolved against the loaded extensions at spawn time.
    pub extension_tools: Option<Vec<String>>,
    /// Raw `ext:` deny selectors, resolved against the loaded extensions at spawn time.
    pub disallowed_extension_tools: Option<Vec<String>>,
    /// `None` = SDK on-demand discovery; `Some([])` = explicitly no selected skills.
    pub skills: Option<Vec<String>>,
    /// `None` = every enabled extension; `Some([])` = none. Names only, resolved like `ext:`
    /// selectors.
    pub extensions: Option<Vec<String>>,
    pub load_skills: bool,
    pub load_extensions: bool,
    /// `None` = disabled.
    pub codemode: Option<SubagentCodemode>,
    /// `None` = off.
    pub mcp: Option<SubagentMcp>,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub max_turns: Option<i64>,
    pub inherit_context: bool,
    pub run_in_background: bool,
    pub prompt_mode: PromptMode,
    pub color: Option<String>,
    pub isolation: Option<SubagentIsolation>,
    pub persist_session: Option<bool>,
    pub enabled: bool,
    pub scope: SubagentScope,
    pub file_path: Option<String>,
}

impl Default for SubagentProfile {
    fn default() -> Self {
        Self {
            name: String::new(),
            display_name: String::new(),
            description: String::new(),
            system_prompt: String::new(),
            tools: Vec::new(),
            extension_tools: None,
            disallowed_extension_tools: None,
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
            prompt_mode: PromptMode::Append,
            color: None,
            isolation: None,
            persist_session: None,
            enabled: false,
            scope: SubagentScope::Builtin,
            file_path: None,
        }
    }
}

/// `SubagentSessionResources`: the isolated prompt and tool scope a persisted child restores.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubagentSessionResources {
    pub skills: Option<Vec<String>>,
    pub extensions: Option<Vec<String>>,
    pub append_system_prompt: Vec<String>,
    pub tools: Vec<String>,
    pub load_skills: bool,
    pub load_extensions: bool,
    pub codemode: bool,
    pub mcp: bool,
    pub all_extension_tools: bool,
    pub exact_system_prompt: Option<String>,
}

/// `subagentToolOptions()`'s result: what a child's session is created with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubagentToolOptions {
    /// The allowlist (`tools`), or `None` when the child gets none.
    pub tools: Option<Vec<String>>,
    pub exclude_tools: Vec<String>,
    /// `noTools`: `"builtin"` when the allowlist would not admit late-registered tools.
    pub no_tools: Option<String>,
}

/// The resources `subagent_tool_options()` reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolResources {
    pub tools: Vec<String>,
    pub all_extension_tools: bool,
    pub mcp: bool,
}

fn json_field<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    match value {
        JsonValue::Object(entries) => entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value),
        _ => None,
    }
}

fn json_text<'a>(value: &'a JsonValue, key: &str) -> Option<&'a str> {
    match json_field(value, key) {
        Some(JsonValue::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

fn json_array<'a>(value: &'a JsonValue, key: &str) -> Option<&'a Vec<JsonValue>> {
    match json_field(value, key) {
        Some(JsonValue::Array(items)) => Some(items),
        _ => None,
    }
}

fn object_with(value: &JsonValue, key: &str, replacement: JsonValue) -> JsonValue {
    let mut fields = match value {
        JsonValue::Object(fields) => fields.clone(),
        other => return other.clone(),
    };
    match fields.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = replacement,
        None => fields.push((key.to_string(), replacement)),
    }
    JsonValue::Object(fields)
}

#[cfg(test)]
fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn text(value: &str) -> JsonValue {
    JsonValue::Text(value.to_string())
}

/// `parseCodemode()`: `on`/`true` are on, `inherit` inherits, anything else is off.
pub fn parse_codemode(value: Option<&JsonValue>) -> SubagentCodemode {
    match value {
        Some(JsonValue::Text(value)) if value == "on" => SubagentCodemode::On,
        Some(JsonValue::Bool(true)) => SubagentCodemode::On,
        Some(JsonValue::Text(value)) if value == "inherit" => SubagentCodemode::Inherit,
        _ => SubagentCodemode::Off,
    }
}

/// `validateSavedCodemode()`: what a save may write; an absent value saves `off`.
pub fn validate_saved_codemode(value: Option<&JsonValue>) -> Result<SubagentCodemode, String> {
    match value {
        None => Ok(SubagentCodemode::Off),
        Some(JsonValue::Text(value)) => match value.as_str() {
            "inherit" => Ok(SubagentCodemode::Inherit),
            "on" => Ok(SubagentCodemode::On),
            "off" => Ok(SubagentCodemode::Off),
            _ => Err("codemode must be one of: inherit, on, off".to_string()),
        },
        Some(_) => Err("codemode must be one of: inherit, on, off".to_string()),
    }
}

/// `parseMcp()`: `on`/`true` connect, anything else does not.
pub fn parse_mcp(value: Option<&JsonValue>) -> SubagentMcp {
    match value {
        Some(JsonValue::Text(value)) if value == "on" => SubagentMcp::On,
        Some(JsonValue::Bool(true)) => SubagentMcp::On,
        _ => SubagentMcp::Off,
    }
}

/// `validateSavedMcp()`: what a save may write; `None` (an older client naming none) keeps the
/// file's value.
pub fn validate_saved_mcp(value: Option<&JsonValue>) -> Result<Option<SubagentMcp>, String> {
    match value {
        None => Ok(None),
        Some(JsonValue::Text(value)) => match value.as_str() {
            "on" => Ok(Some(SubagentMcp::On)),
            "off" => Ok(Some(SubagentMcp::Off)),
            _ => Err("mcp must be one of: on, off".to_string()),
        },
        Some(_) => Err("mcp must be one of: on, off".to_string()),
    }
}

/// `stringValue()`: a trimmed non-empty string.
pub fn string_value(value: Option<&JsonValue>) -> Option<String> {
    match value {
        Some(JsonValue::Text(value)) if !value.trim().is_empty() => Some(value.trim().to_string()),
        _ => None,
    }
}

/// `booleanValue()`: the value when it is a boolean, else the fallback.
pub fn boolean_value(value: Option<&JsonValue>, fallback: bool) -> bool {
    match value {
        Some(JsonValue::Bool(value)) => *value,
        _ => fallback,
    }
}

/// `resourceBoolean()`: a list or a string is a resource selection, hence on.
pub fn resource_boolean(value: Option<&JsonValue>, fallback: bool) -> bool {
    match value {
        Some(JsonValue::Bool(value)) => *value,
        Some(JsonValue::Array(_)) | Some(JsonValue::Text(_)) => true,
        _ => fallback,
    }
}

/// `subagentNameList()`: skill or extension names from a list or a comma-separated string,
/// trimmed and deduplicated. Empty and non-string items are dropped, as pi-subagents does: a
/// stray comma must not make the whole profile unreadable.
pub fn subagent_name_list(value: Option<&JsonValue>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut push = |name: &str| {
        let name = name.trim();
        if !name.is_empty() && !names.iter().any(|seen| seen == name) {
            names.push(name.to_string());
        }
    };
    match value {
        Some(JsonValue::Array(items)) => {
            for item in items {
                if let JsonValue::Text(name) = item {
                    push(name);
                }
            }
        }
        Some(JsonValue::Text(value)) => {
            for name in value.split(',') {
                push(name);
            }
        }
        _ => {}
    }
    names
}

/// `profileNameList()`: the names a profile lists in `skills:` or `extensions:`. `None` means no
/// list: the key is absent or empty, or holds a switch spelling (`true`, `all`, `none`, ...) that
/// `load_skills` / `load_extensions` fall back to and a save keeps in step with them.
pub fn profile_name_list(value: Option<&JsonValue>) -> Option<Vec<String>> {
    match value {
        Some(JsonValue::Array(_)) => Some(subagent_name_list(value)),
        Some(JsonValue::Text(value)) => {
            if OWNED_ALIAS_VALUES.contains(&value.trim().to_lowercase().as_str()) {
                return None;
            }
            let names = subagent_name_list(Some(&text(value)));
            if names.is_empty() {
                None
            } else {
                Some(names)
            }
        }
        _ => None,
    }
}

/// `profileExtensions()`: an `extensions:` list; `*` in it loads every extension, as in
/// pi-subagents.
pub fn profile_extensions(value: Option<&JsonValue>) -> Option<Vec<String>> {
    let names = profile_name_list(value)?;
    if names.iter().any(|name| name == "*") {
        None
    } else {
        Some(names)
    }
}

/// `profileResourceSwitch()`: `load_skills` / `load_extensions`, else the alias, where `none` and
/// `false` switch it off.
pub fn profile_resource_switch(value: Option<&JsonValue>, fallback: bool) -> bool {
    if let Some(JsonValue::Text(value)) = value {
        let lowered = value.trim().to_lowercase();
        if lowered == "none" || lowered == "false" {
            return false;
        }
    }
    resource_boolean(value, fallback)
}

/// `stringList()`: a list or a comma-separated string, trimmed, empties dropped.
pub fn string_list(value: Option<&JsonValue>) -> Vec<String> {
    let items: Vec<String> = match value {
        Some(JsonValue::Array(items)) => items.iter().map(js_string).collect(),
        Some(JsonValue::Text(value)) => value.split(',').map(|item| item.to_string()).collect(),
        _ => Vec::new(),
    };
    items
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

/// `String(item)`: what a list item reads as.
fn js_string(item: &JsonValue) -> String {
    match item {
        JsonValue::Text(value) => value.clone(),
        JsonValue::Number(value) => {
            if value.fract() == 0.0 && value.abs() < 1e15 {
                format!("{}", *value as i64)
            } else {
                format!("{}", value)
            }
        }
        JsonValue::Bool(value) => value.to_string(),
        JsonValue::Null => "null".to_string(),
        JsonValue::Object(_) => "[object Object]".to_string(),
        JsonValue::Array(items) => items.iter().map(js_string).collect::<Vec<_>>().join(","),
    }
}

/// `parseTools()`: `none` is no tools, `all`/`*` are the defaults, an empty list the fallback;
/// anything else narrows to the built-ins pi-web can dispatch.
pub fn parse_tools(value: Option<&JsonValue>, fallback: &[String]) -> Vec<String> {
    let tools = string_list(value);
    if tools.iter().any(|tool| tool == "none") {
        return Vec::new();
    }
    if tools.iter().any(|tool| tool == "all" || tool == "*") {
        return DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect();
    }
    if tools.is_empty() {
        return fallback.to_vec();
    }
    let mut parsed: Vec<String> = Vec::new();
    for tool in tools {
        if BUILTIN_TOOLS.contains(&tool.as_str()) && !parsed.contains(&tool) {
            parsed.push(tool);
        }
    }
    parsed
}

/// `parseExtensionToolSelectors()`: the `ext:` selectors, deduplicated.
pub fn parse_extension_tool_selectors(value: Option<&JsonValue>) -> Vec<String> {
    let mut selectors: Vec<String> = Vec::new();
    for tool in string_list(value) {
        if tool.to_lowercase().starts_with("ext:") && !selectors.contains(&tool) {
            selectors.push(tool);
        }
    }
    selectors
}

/// `normalizeExtensionSelector()`: an `ext:` selector's name, without its trailing slashes and
/// its `/*`.
pub fn normalize_extension_selector(selector: &str) -> String {
    let body = selector
        .get(4..)
        .unwrap_or("")
        .trim()
        .trim_end_matches('/');
    match body.strip_suffix("/*") {
        Some(stripped) => stripped.to_string(),
        None => body.to_string(),
    }
}

/// `unmanagedFrontmatter()`: the keys another runtime owns, in file order, so a save
/// round-trips them.
pub fn unmanaged_frontmatter(stored: &JsonValue) -> Vec<(String, JsonValue)> {
    let JsonValue::Object(entries) = stored else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|(key, _)| {
            !MANAGED_FRONTMATTER_KEYS.contains(&key.as_str())
                && !MANAGED_FRONTMATTER_KEYS_TAIL.contains(&key.as_str())
        })
        .cloned()
        .collect()
}

/// `composeToolsField()`: pi-web filters `tools` down to the built-ins it can dispatch, which
/// would drop another runtime's `ext:<name>` selectors on every save — carry them through.
pub fn compose_tools_field(tools: &[String], stored_tools: Option<&JsonValue>) -> String {
    let selectors: Vec<String> = string_list(stored_tools)
        .into_iter()
        .filter(|tool| tool.to_lowercase().starts_with("ext:"))
        .collect();
    let mut combined: Vec<String> = tools.to_vec();
    for selector in selectors {
        let lowered = selector.to_lowercase();
        if !tools.iter().any(|tool| tool.to_lowercase() == lowered) {
            combined.push(selector);
        }
    }
    if combined.is_empty() {
        "none".to_string()
    } else {
        combined.join(", ")
    }
}

/// `syncFlagAlias()`: keep the alias in step with the boolean the UI owns. A boolean (or a
/// `none`/`all` spelling) is ours to rewrite; a whitelist stays as authored.
pub fn sync_flag_alias(
    frontmatter: &JsonValue,
    alias: &str,
    stored_value: Option<&JsonValue>,
    flag: bool,
) -> JsonValue {
    let owned = match stored_value {
        None => true,
        Some(JsonValue::Bool(_)) => true,
        Some(JsonValue::Text(value)) => {
            OWNED_ALIAS_VALUES.contains(&value.trim().to_lowercase().as_str())
        }
        Some(_) => false,
    };
    if owned {
        object_with(frontmatter, alias, JsonValue::Bool(flag))
    } else {
        frontmatter.clone()
    }
}

/// `assertProfileName()`: the trimmed name, or the error the UI shows.
pub fn assert_profile_name(name: &str) -> Result<String, String> {
    let normalized = name.trim();
    if !is_valid_profile_name(normalized) {
        return Err(
            "Agent name may contain only letters, numbers, dots, underscores, and hyphens"
                .to_string(),
        );
    }
    Ok(normalized.to_string())
}

/// `/^[A-Za-z0-9][A-Za-z0-9._-]*$/`.
pub fn is_valid_profile_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphanumeric() => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '-')
}

/// `builtInProfiles()`: the built-in profiles, with the ones the settings switched off disabled.
/// A built-in has no file, so `enabled: false` cannot be written next to it; its off state is a
/// name in `agents/settings.json` instead of a copied-out override file, which would otherwise
/// freeze the built-in prompt at the version it was copied from.
pub fn built_in_profiles(disabled: &[String]) -> Vec<SubagentProfile> {
    builtin_profiles_list()
        .iter()
        .map(|profile| {
            let mut profile = profile.clone();
            profile.enabled = !disabled
                .iter()
                .any(|name| name.to_lowercase() == profile.name.to_lowercase());
            profile
        })
        .collect()
}

const GENERAL_PURPOSE_PROMPT: &str = "Work autonomously on the delegated task. Keep the final answer concise and include important files, decisions, and remaining risks.";
const EXPLORE_PROMPT: &str = "Explore the codebase to answer the delegated question. Do not modify files. Report concrete findings with file paths and relevant symbols.";
const PLAN_PROMPT: &str = "Produce an implementation-ready plan for the delegated task. Inspect the repository as needed, do not modify files, and call out dependencies, risks, and verification steps.";

fn builtin_profile(
    name: &str,
    display_name: &str,
    description: &str,
    prompt: &str,
    tools: Vec<String>,
) -> SubagentProfile {
    SubagentProfile {
        name: name.to_string(),
        display_name: display_name.to_string(),
        description: description.to_string(),
        system_prompt: prompt.to_string(),
        tools,
        extension_tools: None,
        disallowed_extension_tools: None,
        skills: None,
        extensions: None,
        load_skills: false,
        load_extensions: false,
        codemode: Some(SubagentCodemode::Off),
        mcp: Some(SubagentMcp::Off),
        model: None,
        thinking: None,
        max_turns: None,
        inherit_context: false,
        run_in_background: false,
        prompt_mode: PromptMode::Append,
        color: None,
        isolation: None,
        persist_session: None,
        enabled: true,
        scope: SubagentScope::Builtin,
        file_path: None,
    }
}

/// `BUILTIN_PROFILES`: the three profiles pi-web ships.
pub fn builtin_profiles_list() -> Vec<SubagentProfile> {
    vec![
        builtin_profile(
            "general-purpose",
            "General purpose",
            "Handle a focused implementation or investigation task",
            GENERAL_PURPOSE_PROMPT,
            DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect(),
        ),
        builtin_profile(
            "explore",
            "Explore",
            "Quickly inspect a codebase without modifying it",
            EXPLORE_PROMPT,
            PRESET_READ_ONLY.iter().map(|tool| tool.to_string()).collect(),
        ),
        builtin_profile(
            "plan",
            "Plan",
            "Design an implementation plan without modifying files",
            PLAN_PROMPT,
            PRESET_READ_ONLY.iter().map(|tool| tool.to_string()).collect(),
        ),
    ]
}

/// `resolveSubagentProfile()` over a profile list: the enabled profile of that name.
pub fn resolve_subagent_profile(profiles: &[SubagentProfile], name: &str) -> Option<SubagentProfile> {
    let wanted = name.trim().to_lowercase();
    profiles
        .iter()
        .find(|profile| profile.name.to_lowercase() == wanted && profile.enabled)
        .cloned()
}

/// `parseProfileFile()`: a profile from its parsed frontmatter and the rest of the file. `None`
/// when the name is unusable.
pub fn parse_profile_data(
    data: &JsonValue,
    rest: &str,
    file_name: &str,
    file_path: &str,
    scope: SubagentScope,
) -> Option<SubagentProfile> {
    let name = match string_value(json_field(data, "name")) {
        Some(name) => name,
        None => file_name
            .strip_suffix(".md")
            .unwrap_or(file_name)
            .to_string(),
    };
    if !is_valid_profile_name(&name) {
        return None;
    }
    let thinking = string_value(json_field(data, "thinking"))
        .filter(|level| is_thinking_level(level));
    let max_turns = match json_field(data, "max_turns") {
        Some(JsonValue::Number(value)) => Some(value.floor() as i64),
        _ => None,
    };
    let defaults: Vec<String> = DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect();
    let tools = parse_tools(json_field(data, "tools"), &defaults);
    let codemode = parse_codemode(json_field(data, "codemode"));
    let skills = profile_name_list(json_field(data, "skills"));
    let extensions = profile_extensions(json_field(data, "extensions"));
    let disallowed_tools = parse_tools(json_field(data, "disallowed_tools"), &[]);
    // The deny list is also handed to the runtime, which resolves both sides against the loaded
    // extensions. This parse-time filter is only the cheap literal fast path: it cannot see
    // extension aliases (`ext:codegraph` vs `ext:@scope/pi-codegraph`), so it must never be the
    // only gate.
    let disallowed_extension_tools =
        parse_extension_tool_selectors(json_field(data, "disallowed_tools"));
    let denied_keys: Vec<String> = disallowed_extension_tools
        .iter()
        .map(|tool| normalize_extension_selector(tool).to_lowercase())
        .collect();
    let extension_selectors = parse_extension_tool_selectors(json_field(data, "tools"));
    let extension_tools: Vec<String> = extension_selectors
        .iter()
        .filter(|tool| {
            let allowed = normalize_extension_selector(tool).to_lowercase();
            !denied_keys.iter().any(|denied| {
                denied == "*" || &allowed == denied || allowed.starts_with(&format!("{}/", denied))
            })
        })
        .cloned()
        .collect();
    let load_skills_value = json_field(data, "load_skills").or_else(|| json_field(data, "skills"));
    let load_extensions_value =
        json_field(data, "load_extensions").or_else(|| json_field(data, "extensions"));
    let isolation = match json_text(data, "isolation") {
        Some("worktree") => Some(SubagentIsolation::Worktree),
        Some("off") => Some(SubagentIsolation::Off),
        _ => None,
    };
    let persist_session = match json_field(data, "persist_session") {
        Some(JsonValue::Bool(value)) => Some(*value),
        _ => None,
    };
    Some(SubagentProfile {
        display_name: string_value(json_field(data, "display_name")).unwrap_or_else(|| name.clone()),
        description: string_value(json_field(data, "description")).unwrap_or_else(|| name.clone()),
        system_prompt: rest.trim().to_string(),
        tools: tools
            .into_iter()
            .filter(|tool| !disallowed_tools.contains(tool))
            .collect(),
        extension_tools: if extension_selectors.is_empty() {
            None
        } else {
            Some(extension_tools)
        },
        disallowed_extension_tools: if disallowed_extension_tools.is_empty() {
            None
        } else {
            Some(disallowed_extension_tools)
        },
        skills,
        extensions,
        load_skills: profile_resource_switch(load_skills_value, false),
        load_extensions: profile_resource_switch(
            load_extensions_value,
            !extension_selectors.is_empty(),
        ),
        codemode: Some(codemode),
        mcp: Some(parse_mcp(json_field(data, "mcp"))),
        model: string_value(json_field(data, "model")),
        thinking,
        max_turns: max_turns.filter(|turns| *turns > 0),
        inherit_context: boolean_value(json_field(data, "inherit_context"), false),
        run_in_background: boolean_value(json_field(data, "run_in_background"), false),
        prompt_mode: if json_text(data, "prompt_mode") == Some("replace") {
            PromptMode::Replace
        } else {
            PromptMode::Append
        },
        color: string_value(json_field(data, "color")),
        isolation,
        persist_session,
        enabled: boolean_value(json_field(data, "enabled"), true),
        scope,
        file_path: Some(file_path.to_string()),
        name,
    })
}

/// `subagentMetadataData()`: the metadata entry's data, when it is a valid one.
pub fn subagent_metadata_data(entries: &[SessionEntry]) -> Option<JsonValue> {
    let meta = entries.iter().find(|entry| {
        entry.kind() == Some("custom") && json_text(&entry.entry, "customType") == Some(SUBAGENT_META_TYPE)
    })?;
    let data = json_field(&meta.entry, "data")?;
    if !matches!(data, JsonValue::Object(_)) {
        return None;
    }
    if json_field(data, "version") != Some(&JsonValue::Number(1.0))
        || !matches!(json_field(data, "parentSessionId"), Some(JsonValue::Text(_)))
        || !matches!(json_field(data, "parentSessionPath"), Some(JsonValue::Text(_)))
    {
        return None;
    }
    Some(data.clone())
}

/// `readSubagentParentSessionId()`: the session that spawned this child, from its metadata
/// entry.
pub fn read_subagent_parent_session_id(entries: &[SessionEntry]) -> Option<String> {
    let data = subagent_metadata_data(entries)?;
    json_text(&data, "parentSessionId").map(|id| id.to_string())
}

/// `hasSubagentResourceSnapshot()`.
pub fn has_subagent_resource_snapshot(entries: &[SessionEntry]) -> bool {
    entries.iter().any(|entry| {
        entry.kind() == Some("custom")
            && json_text(&entry.entry, "customType") == Some(SUBAGENT_META_TYPE)
            && match json_field(&entry.entry, "data") {
                Some(JsonValue::Object(_)) => {
                    json_field(json_field(&entry.entry, "data").unwrap(), "resourceSnapshot")
                        .is_some()
                }
                _ => false,
            }
    })
}

/// `readSubagentSessionResources()`: restore the isolated prompt and tool scope used by a
/// persisted subagent session.
pub fn read_subagent_session_resources(entries: &[SessionEntry]) -> Option<SubagentSessionResources> {
    let data = subagent_metadata_data(entries)?;
    let snapshot = json_field(&data, "resourceSnapshot")?;
    // A malformed list narrows to what it names, never back to the whole catalog.
    let skills = if json_field(snapshot, "skills").is_some() {
        Some(subagent_name_list(json_field(snapshot, "skills")))
    } else {
        None
    };
    let extensions = if json_field(snapshot, "extensions").is_some() {
        Some(subagent_name_list(json_field(snapshot, "extensions")))
    } else {
        None
    };
    let is_record = matches!(snapshot, JsonValue::Object(_));
    let load_skills = is_record && json_field(snapshot, "loadSkills") == Some(&JsonValue::Bool(true));
    let load_extensions =
        is_record && json_field(snapshot, "loadExtensions") == Some(&JsonValue::Bool(true));
    let codemode = is_record && json_field(snapshot, "codemode") == Some(&JsonValue::Bool(true));
    let mcp = is_record && json_field(snapshot, "mcp") == Some(&JsonValue::Bool(true));
    let append_ok = json_array(snapshot, "appendSystemPrompt")
        .is_some_and(|items| items.iter().all(|item| matches!(item, JsonValue::Text(_))));
    let codemode_ok = match json_field(snapshot, "codemode") {
        None => true,
        Some(JsonValue::Bool(_)) => true,
        _ => false,
    };
    let mcp_ok = match json_field(snapshot, "mcp") {
        None => true,
        Some(JsonValue::Bool(_)) => true,
        _ => false,
    };
    let tools_ok = json_array(snapshot, "tools").is_some_and(|items| {
        items.iter().all(|item| match item {
            JsonValue::Text(name) => {
                !name.is_empty()
                    && !SUBAGENT_CONTROL_TOOL_NAMES.contains(&name.as_str())
                    && ((name == "codemode" && codemode)
                        || BUILTIN_TOOLS.contains(&name.as_str())
                        || load_extensions)
            }
            _ => false,
        })
    });
    if !(is_record
        && json_field(snapshot, "version") == Some(&JsonValue::Number(1.0))
        && append_ok
        && codemode_ok
        && mcp_ok
        && tools_ok)
    {
        return None;
    }
    let append_system_prompt: Vec<String> = json_array(snapshot, "appendSystemPrompt")
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    JsonValue::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    let mut tools: Vec<String> = Vec::new();
    for item in json_array(snapshot, "tools").unwrap_or(&Vec::new()) {
        if let JsonValue::Text(name) = item {
            if !tools.contains(name) {
                tools.push(name.clone());
            }
        }
    }
    Some(SubagentSessionResources {
        skills,
        extensions,
        append_system_prompt,
        tools,
        load_skills,
        load_extensions,
        codemode,
        mcp,
        all_extension_tools: load_extensions
            && json_field(snapshot, "allExtensionTools") == Some(&JsonValue::Bool(true)),
        exact_system_prompt: json_text(snapshot, "exactSystemPrompt").map(|text| text.to_string()),
    })
}

/// `withSubagentExtensionTools()`: a profile's tools plus the extension tools it may call,
/// without the control tools.
pub fn with_subagent_extension_tools(
    profile_tools: &[String],
    extension_tool_names: impl IntoIterator<Item = String>,
) -> Vec<String> {
    let mut tools: Vec<String> = profile_tools.to_vec();
    for name in extension_tool_names {
        if !SUBAGENT_CONTROL_TOOL_NAMES.contains(&name.as_str()) && !tools.contains(&name) {
            tools.push(name);
        }
    }
    tools
}

/// `subagentToolOptions()`: the SDK tool options of a child, shared by spawn and reopen.
///
/// A `tools` allowlist is fixed when the session is created, so it admits only tools registered
/// by then: one an extension registers at `session_start` or later would never be callable
/// (#883). A child that loads extensions without `ext:` selectors therefore gets no allowlist:
/// its built-ins are added to none (`noTools: "builtin"`) and the rest excluded, so no extension
/// can switch them on. `ext:` selectors keep the allowlist, since the SDK admits tools by name,
/// not by source.
pub fn subagent_tool_options(resources: &ToolResources) -> SubagentToolOptions {
    let mut exclude_tools: Vec<String> = SUBAGENT_CONTROL_TOOL_NAMES
        .iter()
        .map(|name| name.to_string())
        .collect();
    let dedupe = |names: Vec<String>| {
        let mut unique: Vec<String> = Vec::new();
        for name in names {
            if !unique.contains(&name) {
                unique.push(name);
            }
        }
        unique
    };
    if !resources.all_extension_tools && resources.mcp {
        // MCP tools register as their servers connect, long after the allowlist is fixed, so it
        // admits them by name. Without Code mode, `codemode` servers register as `deferred`,
        // which only `tool_search` declares to the model.
        let mut names: Vec<String> = resources.tools.clone();
        if !resources.tools.iter().any(|tool| tool == "codemode") {
            names.push("tool_search".to_string());
        }
        names.extend(MCP_TOOL_PATTERNS.iter().map(|name| name.to_string()));
        return SubagentToolOptions {
            tools: Some(dedupe(names)),
            exclude_tools,
            no_tools: None,
        };
    }
    if !resources.all_extension_tools {
        // An allowlist that names no MCP tool keeps every MCP tool registered for codemode
        // scripts and tool_search, as pi's `--tools` does, so a script could reach one an
        // extension the profile did not select registers. A child's allowlist is its whole
        // scope: exclude them.
        let names_mcp = resources.tools.iter().any(|name| name.starts_with("mcp__"));
        if !names_mcp {
            for pattern in MCP_TOOL_PATTERNS {
                if !resources.tools.iter().any(|name| name == pattern) {
                    exclude_tools.push(pattern.to_string());
                }
            }
        }
        return SubagentToolOptions {
            tools: Some(resources.tools.clone()),
            exclude_tools,
            no_tools: None,
        };
    }
    let builtins: Vec<String> = resources
        .tools
        .iter()
        .filter(|name| SDK_BUILTIN_TOOLS.contains(&name.as_str()))
        .cloned()
        .collect();
    // Code mode registers inactive (`defaultActive: false`), so a child that has it names it
    // too.
    let mut added = builtins.clone();
    if resources.tools.iter().any(|tool| tool == "codemode") {
        added.push("codemode".to_string());
    }
    for name in SDK_BUILTIN_TOOLS {
        if !builtins.iter().any(|builtin| builtin == name) {
            exclude_tools.push(name.to_string());
        }
    }
    SubagentToolOptions {
        tools: if added.is_empty() {
            None
        } else {
            // Only `+name` entries: they add to the default selection instead of forming an
            // allowlist.
            Some(added.iter().map(|name| format!("+{}", name)).collect())
        },
        exclude_tools,
        no_tools: Some("builtin".to_string()),
    }
}

/// `saveSubagentProfile()`'s managed frontmatter, merged with the keys this app does not own.
/// `stored` is the file's current frontmatter; the result is what the YAML body is written
/// from.
pub fn compose_profile_frontmatter(
    profile: &SubagentProfile,
    stored: &JsonValue,
    mcp: SubagentMcp,
) -> JsonValue {
    let mut managed: Vec<(String, JsonValue)> = Vec::new();
    managed.push(("description".to_string(), text(&profile.description)));
    managed.push(("display_name".to_string(), text(&profile.display_name)));
    let mut tools: Vec<String> = profile.tools.clone();
    if let Some(extension_tools) = &profile.extension_tools {
        tools.extend(extension_tools.iter().cloned());
    }
    managed.push((
        "tools".to_string(),
        text(&compose_tools_field(&tools, json_field(stored, "tools"))),
    ));
    managed.push(("load_skills".to_string(), JsonValue::Bool(profile.load_skills)));
    managed.push((
        "load_extensions".to_string(),
        JsonValue::Bool(profile.load_extensions),
    ));
    managed.push((
        "codemode".to_string(),
        text(profile.codemode.unwrap_or(SubagentCodemode::Off).as_str()),
    ));
    // Written once on, or once the file names it; profiles that never used MCP stay without the
    // key.
    if mcp == SubagentMcp::On || json_field(stored, "mcp").is_some() {
        managed.push(("mcp".to_string(), text(mcp.as_str())));
    }
    managed.push(("enabled".to_string(), JsonValue::Bool(profile.enabled)));
    managed.push((
        "inherit_context".to_string(),
        JsonValue::Bool(profile.inherit_context),
    ));
    managed.push((
        "run_in_background".to_string(),
        JsonValue::Bool(profile.run_in_background),
    ));
    managed.push(("prompt_mode".to_string(), text(profile.prompt_mode.as_str())));
    if let Some(model) = &profile.model {
        managed.push(("model".to_string(), text(model)));
    }
    if let Some(thinking) = &profile.thinking {
        managed.push(("thinking".to_string(), text(thinking)));
    }
    if let Some(max_turns) = profile.max_turns {
        if max_turns > 0 {
            managed.push(("max_turns".to_string(), JsonValue::Number(max_turns as f64)));
        }
    }
    if let Some(color) = &profile.color {
        managed.push(("color".to_string(), text(color)));
    }
    if let Some(isolation) = profile.isolation {
        managed.push(("isolation".to_string(), text(isolation.as_str())));
    }
    if let Some(persist_session) = profile.persist_session {
        managed.push(("persist_session".to_string(), JsonValue::Bool(persist_session)));
    }
    let mut frontmatter = JsonValue::Object(managed);
    // The panel has no editor for an `extensions:` list, so the file's own list always stays.
    frontmatter = sync_flag_alias(
        &frontmatter,
        "extensions",
        json_field(stored, "extensions"),
        profile.load_extensions,
    );
    // A profile's own skills replace the alias; without one the alias follows the flag.
    match &profile.skills {
        Some(skills) => {
            let stored_skills = profile_name_list(json_field(stored, "skills"));
            let keep_stored = stored_skills.as_ref() == Some(skills);
            let value = if keep_stored {
                json_field(stored, "skills").cloned().unwrap_or(JsonValue::Null)
            } else {
                JsonValue::Array(skills.iter().map(|name| text(name)).collect())
            };
            frontmatter = object_with(&frontmatter, "skills", value);
        }
        None => {
            frontmatter = sync_flag_alias(
                &frontmatter,
                "skills",
                json_field(stored, "skills"),
                profile.load_skills,
            );
        }
    }
    // Managed keys win; keys this app does not own follow in their original order.
    for (key, value) in unmanaged_frontmatter(stored) {
        if json_field(&frontmatter, &key).is_none() {
            frontmatter = object_with(&frontmatter, &key, value);
        }
    }
    frontmatter
}

/// `saveSubagentProfile()`'s file body: the frontmatter, then the system prompt.
pub fn profile_document(yaml_body: &str, system_prompt: &str) -> String {
    format!("---\n{}\n---\n\n{}\n", yaml_body.trim_end(), system_prompt)
}

/// `profileDirectories()`: where profiles live, and in which scope.
pub fn profile_directories(cwd: &str, agent_dir: &str) -> Vec<(String, SubagentScope)> {
    vec![
        (format!("{}/agents", agent_dir), SubagentScope::Global),
        (
            format!("{}/.agents/agents", crate::lib::session_reader::resolve_path(cwd)),
            SubagentScope::Workspace,
        ),
        (
            format!("{}/.pi/agents", crate::lib::session_reader::resolve_path(cwd)),
            SubagentScope::Project,
        ),
    ]
}

/// `writableProfileDirectory()`: where a saved profile goes.
pub fn writable_profile_directory(
    cwd: &str,
    agent_dir: &str,
    scope: SubagentWritableScope,
) -> String {
    match scope {
        SubagentWritableScope::Global => format!("{}/agents", agent_dir),
        SubagentWritableScope::Project => format!(
            "{}/.pi/agents",
            crate::lib::session_reader::resolve_path(cwd)
        ),
    }
}

/// `SubagentExtensionLike`: a loaded extension as the selector logic reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct SubagentExtensionLike {
    pub path: String,
    /// `sourceInfo.source`.
    pub source: Option<String>,
    /// `sourceInfo.origin`: `"package"` for a package resource.
    pub origin: Option<String>,
    /// The names of the tools the extension registered (`extension.tools.keys()`).
    pub tool_names: Vec<String>,
}

/// `SUBAGENT_MCP_EXTENSION_PATHS`: the built-in extensions a child with `mcp: on` keeps.
pub const SUBAGENT_MCP_EXTENSION_PATHS: [&str; 1] = ["<inline:pi-web-subagent-mcp>"];

/// `extensionPathParts()`: the file's parent directory and its base name.
pub fn extension_path_parts(path: &str) -> (String, String) {
    let normalized = path.replace('\\', "/");
    let segments: Vec<&str> = normalized.split('/').collect();
    let parent_dir = if segments.len() >= 2 {
        segments[segments.len() - 2].to_string()
    } else {
        path.to_string()
    };
    let last = segments.last().copied().unwrap_or("");
    let base_name = match last.rfind('.') {
        Some(index) if index > 0 => last[..index].to_string(),
        _ => last.to_string(),
    };
    (parent_dir, base_name)
}

/// `extensionSourceKey()`: the source a file belongs to. Only package resources have a real
/// identity in `sourceInfo.source`; top-level ones all carry the shared constant `"local"`
/// (settings entry) or `"auto"` (auto-discovered), so they fall back to their own path.
pub fn extension_source_key(extension: &SubagentExtensionLike) -> String {
    let source = extension.source.as_deref().unwrap_or("").trim();
    if !source.is_empty() && extension.origin.as_deref() == Some("package") {
        source.to_string()
    } else {
        extension.path.clone()
    }
}

/// `extensionCandidateNames()`: every spelling an `ext:<name>` selector could use for one
/// extension — the file's parent directory, its basename, and, for package resources only, the
/// npm source name and that name without its scope. `"local"` / `"auto"` are deliberately never
/// candidates: they are shared constants, so accepting them would turn `ext:local` into "every
/// local extension".
pub fn extension_candidate_names(extension: &SubagentExtensionLike) -> Vec<String> {
    let (parent_dir, base_name) = extension_path_parts(&extension.path);
    let mut names = vec![parent_dir, base_name];
    if extension.origin.as_deref() == Some("package") {
        let source = extension.source.as_deref().unwrap_or("").trim().to_string();
        let package_name = crate::lib::npm_source::parse_npm_source(&source)
            .map(|parsed| parsed.name)
            .unwrap_or(source);
        let unscoped = match package_name.strip_prefix('@') {
            Some(rest) => match rest.find('/') {
                Some(index) => rest[index + 1..].to_string(),
                None => package_name.clone(),
            },
            None => package_name.clone(),
        };
        names.push(package_name);
        names.push(unscoped);
    }
    let mut candidates: Vec<String> = Vec::new();
    for name in names {
        let name = name.to_lowercase();
        if !name.is_empty() && !candidates.contains(&name) {
            candidates.push(name);
        }
    }
    candidates
}

/// `extensionNameOwners()`: each candidate name and the sources that can offer it, in the
/// order the names were first claimed.
pub fn extension_name_owners(extensions: &[SubagentExtensionLike]) -> Vec<(String, Vec<String>)> {
    let mut owners: Vec<(String, Vec<String>)> = Vec::new();
    for extension in extensions {
        let owner = extension_source_key(extension);
        for name in extension_candidate_names(extension) {
            match owners.iter_mut().find(|(claimed, _)| *claimed == name) {
                Some((_, claimed)) => {
                    if !claimed.contains(&owner) {
                        claimed.push(owner.clone());
                    }
                }
                None => owners.push((name, vec![owner.clone()])),
            }
        }
    }
    owners
}

/// `ExtensionSelectorMatch`: the addressable name a selector resolved to, and the tool it asked
/// for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionSelectorMatch {
    pub name: String,
    pub tool_name: Option<String>,
}

/// `resolveExtensionSelector()`: resolve one selector against the addressable names, keeping the
/// longest match. Resolving names per extension instead would let `ext:@scope/pkg` bind to the
/// shorter, unrelated name `@scope` offered by a different extension. Extension names are
/// case-insensitive; tool names are matched exactly as authored.
pub fn resolve_extension_selector(
    selector: &str,
    addressable_names: &[String],
) -> Option<ExtensionSelectorMatch> {
    let lower = selector.to_lowercase();
    let mut best: Option<&String> = None;
    for name in addressable_names {
        if lower != *name && !lower.starts_with(&format!("{}/", name)) {
            continue;
        }
        if best.is_none() || name.len() > best.unwrap().len() {
            best = Some(name);
        }
    }
    let best = best?;
    let tool_name = if lower == *best {
        None
    } else {
        let rest = selector.get(best.len() + 1..).unwrap_or("");
        if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        }
    };
    Some(ExtensionSelectorMatch {
        name: best.clone(),
        tool_name,
    })
}

/// `selectSubagentExtensionTools()`: the tools an `ext:` selection admits. A name claimed by
/// more than one source is not addressable: `index.ts`, a shared `extensions/` directory and two
/// packages collapsing to the same unscoped name are all common, and a selector for one of them
/// would otherwise grant tools from unrelated extensions. Several files of the same source may
/// share a name — they are one unit, not a collision.
pub fn select_subagent_extension_tools(
    extensions: &[SubagentExtensionLike],
    selectors: &[String],
    denied_selectors: &[String],
) -> Vec<String> {
    let normalize_all = |values: &[String]| -> Vec<String> {
        values
            .iter()
            .filter(|selector| selector.to_lowercase().starts_with("ext:"))
            .map(|selector| normalize_extension_selector(selector))
            .filter(|selector| !selector.is_empty())
            .collect()
    };
    let wanted = normalize_all(selectors);
    let denied = normalize_all(denied_selectors);
    if wanted.is_empty() {
        return Vec::new();
    }
    let owners = extension_name_owners(extensions);
    let addressable: Vec<String> = owners
        .iter()
        .filter(|(_, claimed)| claimed.len() == 1)
        .map(|(name, _)| name.clone())
        .collect();
    let every_extension = wanted.iter().any(|selector| selector == "*");
    let deny_every_extension = denied.iter().any(|selector| selector == "*");
    // Allow and deny are resolved with the same candidate names, so a deny written with one
    // alias also covers a grant written with another.
    let resolve_all = |values: &[String]| -> Vec<ExtensionSelectorMatch> {
        let mut matches = Vec::new();
        for selector in values {
            if selector == "*" {
                continue;
            }
            if let Some(resolved) = resolve_extension_selector(selector, &addressable) {
                matches.push(resolved);
            }
        }
        matches
    };
    let matches = resolve_all(&wanted);
    let denials = resolve_all(&denied);
    let covers = |matched: &ExtensionSelectorMatch, tool_name: &str| {
        matched.tool_name.is_none() || matched.tool_name.as_deref() == Some(tool_name)
    };
    let mut selected: Vec<String> = Vec::new();
    for extension in extensions {
        let owned: Vec<String> = extension_candidate_names(extension)
            .into_iter()
            .filter(|name| addressable.contains(name))
            .collect();
        let owned_matches: Vec<&ExtensionSelectorMatch> =
            matches.iter().filter(|matched| owned.contains(&matched.name)).collect();
        if !every_extension && owned_matches.is_empty() {
            continue;
        }
        let owned_denials: Vec<&ExtensionSelectorMatch> =
            denials.iter().filter(|matched| owned.contains(&matched.name)).collect();
        for tool_name in &extension.tool_names {
            let granted =
                every_extension || owned_matches.iter().any(|matched| covers(matched, tool_name));
            if !granted || deny_every_extension {
                continue;
            }
            if owned_denials.iter().any(|matched| covers(matched, tool_name)) {
                continue;
            }
            if !selected.contains(tool_name) {
                selected.push(tool_name.clone());
            }
        }
    }
    selected
}

/// `isWithin()`: whether `path` is inside `root`.
pub fn is_within(root: &str, path: &str) -> bool {
    let root = crate::lib::session_reader::resolve_path(root);
    let path = crate::lib::session_reader::resolve_path(path);
    let prefix = if root == "/" {
        "/".to_string()
    } else {
        format!("{}/", root)
    };
    path.starts_with(&prefix)
}

/// `SubagentPackageRoot`: an installed package's root and the source its settings entry names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentPackageRoot {
    pub source: String,
    pub root: String,
}

/// `withPackageSource()`: the extension as pi will describe it. pi assigns package `sourceInfo`
/// only after the `extensionsOverride` returns, so a package's files still read as top-level
/// here. A file under a configured package's installed root takes that package's source, as pi's
/// own path metadata gives it (the deepest root wins).
pub fn with_package_source(
    extension: &SubagentExtensionLike,
    roots: &[SubagentPackageRoot],
) -> SubagentExtensionLike {
    if extension.origin.as_deref() == Some("package") || !extension.path.starts_with('/') {
        return extension.clone();
    }
    let path = crate::lib::session_reader::resolve_path(&extension.path);
    let mut owner: Option<&SubagentPackageRoot> = None;
    for root in roots {
        if is_within(&root.root, &path)
            && owner.map(|current| root.root.len() > current.root.len()).unwrap_or(true)
        {
            owner = Some(root);
        }
    }
    match owner {
        Some(owner) => SubagentExtensionLike {
            path: extension.path.clone(),
            source: Some(owner.source.clone()),
            origin: Some("package".to_string()),
            tool_names: extension.tool_names.clone(),
        },
        None => extension.clone(),
    }
}

/// A load result as `scopeSubagentExtensions()` reads and writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadExtensionsLike {
    pub extensions: Vec<SubagentExtensionLike>,
    /// The loader's errors, as `(path, message)`.
    pub errors: Vec<(String, String)>,
    /// The runtime's pending registrations, by extension path.
    pub pending_registrations: Vec<String>,
}

/// `scopeSubagentExtensions()`: keep only the extensions an `extensions:` list names, after the
/// SDK has loaded them, as pi-subagents does. A dropped extension binds no handlers, tools,
/// commands or providers, but its factory has already run once: this scopes the child, it is not
/// a sandbox. Names resolve like `ext:` selectors (directory, file or package name,
/// case-insensitive), so a name two sources claim keeps neither; package names come from
/// `package_roots`. pi-web's own inline extensions always stay, as do the built-ins a child with
/// `mcp: on` names.
pub fn scope_subagent_extensions(
    names: &[String],
    package_roots: &[SubagentPackageRoot],
    base: &LoadExtensionsLike,
) -> LoadExtensionsLike {
    let wanted: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
    let described: Vec<SubagentExtensionLike> = base
        .extensions
        .iter()
        .map(|extension| with_package_source(extension, package_roots))
        .collect();
    let owners = extension_name_owners(&described);
    let extensions: Vec<SubagentExtensionLike> = base
        .extensions
        .iter()
        .enumerate()
        .filter(|(index, extension)| {
            extension.path.starts_with("<inline:")
                || SUBAGENT_MCP_EXTENSION_PATHS.contains(&extension.path.as_str())
                || extension_candidate_names(&described[*index]).iter().any(|name| {
                    wanted.contains(name)
                        && owners
                            .iter()
                            .any(|(claimed, sources)| claimed == name && sources.len() == 1)
                })
        })
        .map(|(_, extension)| extension.clone())
        .collect();
    let kept: Vec<String> = extensions.iter().map(|extension| extension.path.clone()).collect();
    let dropped: Vec<String> = base
        .extensions
        .iter()
        .map(|extension| extension.path.clone())
        .filter(|path| !kept.contains(path))
        .collect();
    let errors: Vec<(String, String)> = if dropped.is_empty() {
        base.errors.clone()
    } else {
        base.errors
            .iter()
            .filter(|(path, message)| {
                !dropped.contains(path)
                    && !dropped
                        .iter()
                        .any(|dropped_path| message.ends_with(&format!(" conflicts with {}", dropped_path)))
            })
            .cloned()
            .collect()
    };
    // Registrations queued by a dropped extension's factory would still reach the model runtime.
    let pending_registrations: Vec<String> = base
        .pending_registrations
        .iter()
        .filter(|path| kept.contains(path))
        .cloned()
        .collect();
    LoadExtensionsLike {
        extensions,
        errors,
        pending_registrations,
    }
}

/// `SubagentRunInfo`: one run of a subagent session, as the debug panel and the catalogue read
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct SubagentRunInfo {
    pub session_id: String,
    pub session_path: String,
    pub parent_session_id: String,
    pub parent_tool_call_id: String,
    pub profile: String,
    pub description: String,
    pub task: String,
    pub run_in_background: bool,
    pub status: SubagentStatus,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub result: Option<String>,
    pub error: Option<String>,
    pub worktree_path: Option<String>,
    pub worktree_branch: Option<String>,
    pub worktree_cleanup_error: Option<String>,
    /// Set once the run's result is recorded.
    pub worktree_exists: Option<bool>,
    /// Set on a run started by `resume`, which reuses the session ID of an earlier run. Not
    /// persisted.
    pub resumed: bool,
}

/// A persisted status string as the status it names.
fn status_from_str(status: &str) -> Option<SubagentStatus> {
    match status {
        "queued" => Some(SubagentStatus::Queued),
        "starting" => Some(SubagentStatus::Starting),
        "running" => Some(SubagentStatus::Running),
        "completed" => Some(SubagentStatus::Completed),
        "failed" => Some(SubagentStatus::Failed),
        "aborted" => Some(SubagentStatus::Aborted),
        "interrupted" => Some(SubagentStatus::Interrupted),
        _ => None,
    }
}

/// `subagentExtensionLoaderOptions()`: what a child's extension loader is given. A child that
/// loads extensions and names an `extensions:` list gets the override that scopes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentExtensionLoaderOptions {
    pub no_extensions: bool,
    pub additional_extension_paths: Vec<String>,
    /// The names `scope_subagent_extensions()` keeps.
    pub scoped_extensions: Option<Vec<String>>,
}

/// `subagentExtensionLoaderOptions()`.
pub fn subagent_extension_loader_options(
    load_extensions: bool,
    extensions: Option<&[String]>,
    mcp: bool,
) -> SubagentExtensionLoaderOptions {
    SubagentExtensionLoaderOptions {
        no_extensions: !load_extensions,
        additional_extension_paths: if mcp {
            SUBAGENT_MCP_EXTENSION_PATHS
                .iter()
                .map(|path| path.to_string())
                .collect()
        } else {
            Vec::new()
        },
        scoped_extensions: if load_extensions {
            extensions.map(|extensions| extensions.to_vec())
        } else {
            None
        },
    }
}

/// `readSubagentRun()`: the run a subagent session records — its metadata entry, and the newest
/// lifecycle entry that says how far it got. Without a status it is `interrupted`: the session
/// stopped before its end was recorded.
pub fn read_subagent_run(
    entries: &[SessionEntry],
    session_id: &str,
    session_path: &str,
) -> Option<SubagentRunInfo> {
    let data = subagent_metadata_data(entries)?;
    let lifecycle = entries.iter().rev().find(|entry| {
        entry.kind() == Some("custom")
            && matches!(
                json_text(&entry.entry, "customType"),
                Some(SUBAGENT_RESULT_TYPE) | Some(SUBAGENT_STATUS_TYPE)
            )
    });
    let entry_data = |entry: &SessionEntry| -> Option<JsonValue> {
        match json_field(&entry.entry, "data") {
            Some(data @ JsonValue::Object(_)) => Some(data.clone()),
            _ => None,
        }
    };
    let result = lifecycle
        .filter(|entry| json_text(&entry.entry, "customType") == Some(SUBAGENT_RESULT_TYPE))
        .and_then(entry_data);
    let status_data = lifecycle
        .filter(|entry| json_text(&entry.entry, "customType") == Some(SUBAGENT_STATUS_TYPE))
        .and_then(entry_data);
    let persisted_status = result
        .as_ref()
        .and_then(|result| json_text(result, "status"))
        .filter(|status| matches!(*status, "completed" | "failed" | "aborted"))
        .and_then(status_from_str)
        .or_else(|| {
            let status_data = status_data.as_ref()?;
            if json_field(status_data, "version") != Some(&JsonValue::Number(1.0)) {
                return None;
            }
            match json_text(status_data, "status") {
                Some("queued") => Some(SubagentStatus::Queued),
                Some("running") => Some(SubagentStatus::Running),
                _ => None,
            }
        })
        .unwrap_or(SubagentStatus::Interrupted);
    let string_of = |value: Option<&JsonValue>, fallback: &str| -> String {
        match value {
            Some(JsonValue::Text(text)) => text.clone(),
            _ => fallback.to_string(),
        }
    };
    Some(SubagentRunInfo {
        session_id: session_id.to_string(),
        session_path: session_path.to_string(),
        parent_session_id: json_text(&data, "parentSessionId")
            .unwrap_or("")
            .to_string(),
        parent_tool_call_id: string_of(json_field(&data, "parentToolCallId"), ""),
        profile: string_of(json_field(&data, "profile"), "general-purpose"),
        description: string_of(json_field(&data, "description"), "Subagent"),
        task: string_of(json_field(&data, "task"), ""),
        run_in_background: json_field(&data, "runInBackground") == Some(&JsonValue::Bool(true)),
        status: persisted_status,
        created_at: string_of(json_field(&data, "createdAt"), ""),
        completed_at: result
            .as_ref()
            .and_then(|result| json_text(result, "completedAt"))
            .map(|value| value.to_string()),
        result: result
            .as_ref()
            .and_then(|result| json_text(result, "result"))
            .map(|value| value.to_string()),
        error: result
            .as_ref()
            .and_then(|result| json_text(result, "error"))
            .map(|value| value.to_string()),
        worktree_path: json_text(&data, "worktreePath").map(|value| value.to_string()),
        worktree_branch: json_text(&data, "worktreeBranch").map(|value| value.to_string()),
        worktree_cleanup_error: result
            .as_ref()
            .and_then(|result| json_text(result, "worktreeCleanupError"))
            .map(|value| value.to_string()),
        worktree_exists: match result
            .as_ref()
            .and_then(|result| json_field(result, "worktreeExists"))
        {
            Some(JsonValue::Bool(value)) => Some(*value),
            _ => None,
        },
        resumed: false,
    })
}

/// `listSubagentProfileSources()`: every configured source, including profiles shadowed by a
/// higher-precedence scope, by display name.
pub fn list_subagent_profile_sources(
    builtin: &[SubagentProfile],
    on_disk: &[SubagentProfile],
) -> Vec<SubagentProfile> {
    let mut profiles = builtin.to_vec();
    profiles.extend(on_disk.iter().cloned());
    profiles.sort_by(|a, b| a.display_name.cmp(&b.display_name));
    profiles
}

/// `listSubagentProfiles()`: the profile of each name, a same-name file replacing the built-in
/// outright, its own `enabled` included; by display name.
pub fn list_subagent_profiles(
    builtin: &[SubagentProfile],
    on_disk: &[SubagentProfile],
) -> Vec<SubagentProfile> {
    let mut by_name: Vec<(String, SubagentProfile)> = Vec::new();
    for profile in builtin.iter().chain(on_disk.iter()) {
        let key = profile.name.to_lowercase();
        match by_name.iter_mut().find(|(name, _)| *name == key) {
            Some((_, existing)) => *existing = profile.clone(),
            None => by_name.push((key, profile.clone())),
        }
    }
    let mut profiles: Vec<SubagentProfile> = by_name.into_iter().map(|(_, profile)| profile).collect();
    profiles.sort_by(|a, b| a.display_name.cmp(&b.display_name));
    profiles
}

// TODO(untranslated): the file system and YAML — `readFileSync`/`parseFrontmatter()` in
// `readStoredFrontmatter()`/`parseProfileFile()` (`parse_profile_data()` takes the parsed
// frontmatter), `readdirSync()` in `readProfileDirectory()`, `writePrivateFileAtomicSync()` and
// `js-yaml`'s `dump()` in `saveSubagentProfile()` (`compose_profile_frontmatter()` builds the
// object), `unlinkSync()` in `deleteSubagentProfile()`, `getProjectTrustStatus()` in
// `listSubagentProfiles()`, and the extension catalogue behind `extensionSourceKey()`/
// `SubagentExtensionLike`.

/// The session status a run can be in when its result is recorded.
pub fn result_status(status: SubagentStatus) -> Option<SubagentStatus> {
    if matches!(
        status,
        SubagentStatus::Starting
            | SubagentStatus::Running
            | SubagentStatus::Queued
            | SubagentStatus::Interrupted
    ) {
        None
    } else {
        Some(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fm(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        object(pairs)
    }

    fn strings(values: &[&str]) -> JsonValue {
        JsonValue::Array(values.iter().map(|value| text(value)).collect())
    }

    fn profile(pairs: Vec<(&str, JsonValue)>) -> SubagentProfile {
        parse_profile_data(&fm(pairs), "You are a helper.", "helper.md", "/agents/helper.md", SubagentScope::Project)
            .unwrap()
    }

    fn entry(id: &str, custom_type: &str, data: JsonValue) -> SessionEntry {
        SessionEntry::from_json(&object(vec![
            ("id", text(id)),
            ("type", text("custom")),
            ("customType", text(custom_type)),
            ("data", data),
        ]))
        .unwrap()
    }

    fn metadata(resources: Option<JsonValue>) -> JsonValue {
        let mut pairs = vec![
            ("version", JsonValue::Number(1.0)),
            ("parentSessionId", text("parent")),
            ("parentSessionPath", text("/sessions/parent.jsonl")),
        ];
        if let Some(resources) = resources {
            pairs.push(("resourceSnapshot", resources));
        }
        fm(pairs)
    }

    #[test]
    fn codemode_and_mcp_read_their_spellings() {
        assert_eq!(parse_codemode(Some(&text("on"))), SubagentCodemode::On);
        assert_eq!(parse_codemode(Some(&JsonValue::Bool(true))), SubagentCodemode::On);
        assert_eq!(parse_codemode(Some(&text("inherit"))), SubagentCodemode::Inherit);
        assert_eq!(parse_codemode(Some(&text("off"))), SubagentCodemode::Off);
        assert_eq!(parse_codemode(Some(&text("yes"))), SubagentCodemode::Off);
        assert_eq!(parse_codemode(None), SubagentCodemode::Off);
        assert_eq!(parse_mcp(Some(&text("on"))), SubagentMcp::On);
        assert_eq!(parse_mcp(Some(&JsonValue::Bool(true))), SubagentMcp::On);
        assert_eq!(parse_mcp(Some(&text("inherit"))), SubagentMcp::Off);
        assert_eq!(validate_saved_codemode(None), Ok(SubagentCodemode::Off));
        assert_eq!(
            validate_saved_codemode(Some(&text("on"))),
            Ok(SubagentCodemode::On)
        );
        assert_eq!(
            validate_saved_codemode(Some(&text("maybe"))),
            Err("codemode must be one of: inherit, on, off".to_string())
        );
        // An older client names no MCP: the file's value stands.
        assert_eq!(validate_saved_mcp(None), Ok(None));
        assert_eq!(
            validate_saved_mcp(Some(&text("off"))),
            Ok(Some(SubagentMcp::Off))
        );
        assert_eq!(
            validate_saved_mcp(Some(&JsonValue::Bool(true))),
            Err("mcp must be one of: on, off".to_string())
        );
    }

    #[test]
    fn a_name_list_is_trimmed_and_deduplicated() {
        assert_eq!(
            subagent_name_list(Some(&strings(&["a", " b ", "a", "", "c"]))),
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
        // A comma-separated string works too, and non-strings are dropped.
        assert_eq!(
            subagent_name_list(Some(&text("a, b ,,a"))),
            vec!["a".to_string(), "b".to_string()]
        );
        assert!(subagent_name_list(Some(&fm(vec![("a", text("x"))]))).is_empty());
        assert!(subagent_name_list(None).is_empty());
        // A switch spelling is no list; a real one is.
        for spelling in ["none", "ALL", "true", "False"] {
            assert_eq!(profile_name_list(Some(&text(spelling))), None);
        }
        assert_eq!(
            profile_name_list(Some(&text("pi-advisor-flow"))),
            Some(vec!["pi-advisor-flow".to_string()])
        );
        assert_eq!(profile_name_list(Some(&text(" , "))), None);
        // `*` in an `extensions:` list means every extension, hence no list.
        assert_eq!(profile_extensions(Some(&strings(&["*"]))), None);
        assert_eq!(
            profile_extensions(Some(&strings(&["a"]))),
            Some(vec!["a".to_string()])
        );
        // `none`/`false` switch a resource off; a list switches it on.
        assert!(!profile_resource_switch(Some(&text("none")), true));
        assert!(!profile_resource_switch(Some(&text("false")), true));
        assert!(profile_resource_switch(Some(&strings(&["a"])), false));
        assert!(profile_resource_switch(Some(&JsonValue::Bool(true)), false));
        assert!(!profile_resource_switch(None, false));
    }

    #[test]
    fn tools_narrow_to_the_builtins() {
        let defaults: Vec<String> = DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect();
        assert_eq!(parse_tools(Some(&text("none")), &defaults), Vec::<String>::new());
        assert_eq!(parse_tools(Some(&text("all")), &[]), defaults);
        assert_eq!(parse_tools(Some(&text("*")), &[]), defaults);
        // An empty list is the fallback.
        assert_eq!(parse_tools(Some(&strings(&[])), &defaults), defaults);
        assert_eq!(parse_tools(None, &[]), Vec::<String>::new());
        // Unknown tools are dropped and duplicates collapse; `powershell` is a built-in.
        assert_eq!(
            parse_tools(Some(&text("read, read, web_search, powershell")), &[]),
            vec!["read".to_string(), "powershell".to_string()]
        );
        // A list mixing a switch with names keeps the switch's meaning.
        assert_eq!(parse_tools(Some(&text("read, none")), &defaults), Vec::<String>::new());
        // `ext:` selectors survive the tool parse as selectors.
        assert_eq!(
            parse_extension_tool_selectors(Some(&text("read, ext:codegraph, EXT:Other"))),
            vec!["ext:codegraph".to_string(), "EXT:Other".to_string()]
        );
        assert_eq!(normalize_extension_selector("ext:codegraph/*"), "codegraph");
        assert_eq!(normalize_extension_selector("ext: @scope/pi-codegraph/ "), "@scope/pi-codegraph");
        assert_eq!(normalize_extension_selector("ext:x"), "x");
    }

    #[test]
    fn a_profile_file_becomes_a_profile() {
        let parsed = profile(vec![
            ("description", text("  Handles tasks  ")),
            ("display_name", text("  Helper  ")),
            ("tools", text("read, write, web_search, ext:codegraph")),
            ("disallowed_tools", text("write, ext:codegraph")),
            ("codemode", text("inherit")),
            ("mcp", text("on")),
            ("model", text("anthropic/sonnet")),
            ("thinking", text("high")),
            ("max_turns", JsonValue::Number(7.9)),
            ("inherit_context", JsonValue::Bool(true)),
            ("run_in_background", JsonValue::Bool(true)),
            ("prompt_mode", text("replace")),
            ("color", text("#fff")),
            ("isolation", text("worktree")),
            ("persist_session", JsonValue::Bool(true)),
            ("enabled", JsonValue::Bool(false)),
        ]);
        assert_eq!(parsed.name, "helper");
        assert_eq!(parsed.display_name, "Helper");
        assert_eq!(parsed.description, "Handles tasks");
        assert_eq!(parsed.system_prompt, "You are a helper.");
        // The deny list wins, and an `ext:` deny drops the matching selector.
        assert_eq!(parsed.tools, vec!["read".to_string()]);
        // The deny list drops the selector's tool, though the selectors stay named.
        assert_eq!(parsed.extension_tools, Some(Vec::<String>::new()));
        assert_eq!(
            parsed.disallowed_extension_tools,
            Some(vec!["ext:codegraph".to_string()])
        );
        assert_eq!(parsed.codemode, Some(SubagentCodemode::Inherit));
        assert_eq!(parsed.mcp, Some(SubagentMcp::On));
        assert_eq!(parsed.model.as_deref(), Some("anthropic/sonnet"));
        assert_eq!(parsed.thinking.as_deref(), Some("high"));
        assert_eq!(parsed.max_turns, Some(7));
        assert!(parsed.inherit_context);
        assert!(parsed.run_in_background);
        assert_eq!(parsed.prompt_mode, PromptMode::Replace);
        assert_eq!(parsed.color.as_deref(), Some("#fff"));
        assert_eq!(parsed.isolation, Some(SubagentIsolation::Worktree));
        assert_eq!(parsed.persist_session, Some(true));
        assert!(!parsed.enabled);
        assert_eq!(parsed.scope, SubagentScope::Project);
        assert_eq!(parsed.file_path.as_deref(), Some("/agents/helper.md"));
        // `ext:` selectors switch extension loading on by default.
        assert!(parsed.load_extensions);
        assert!(!parsed.load_skills);
        // An allowed selector stays; a `*` deny drops every one.
        let star = profile(vec![
            ("tools", text("ext:a, ext:b")),
            ("disallowed_tools", text("ext:*")),
        ]);
        assert_eq!(star.extension_tools, Some(Vec::<String>::new()));
        let allowed = profile(vec![("tools", text("read, ext:a, ext:b"))]);
        assert_eq!(
            allowed.extension_tools,
            Some(vec!["ext:a".to_string(), "ext:b".to_string()])
        );
        // A name from the file wins over the file's, and an unusable one is no profile.
        assert_eq!(profile(vec![("name", text("named"))]).name, "named");
        assert_eq!(
            parse_profile_data(&fm(vec![("name", text("-bad"))]), "", "x.md", "/x.md", SubagentScope::Global),
            None
        );
        // An invalid thinking level is dropped, and a zero turn cap too.
        let odd = profile(vec![
            ("thinking", text("turbo")),
            ("max_turns", JsonValue::Number(0.0)),
            ("prompt_mode", text("whatever")),
        ]);
        assert_eq!(odd.thinking, None);
        assert_eq!(odd.max_turns, None);
        assert_eq!(odd.prompt_mode, PromptMode::Append);
        assert_eq!(odd.enabled, true);
        assert_eq!(odd.scope, SubagentScope::Project);
    }

    #[test]
    fn the_built_ins_can_be_switched_off() {
        let profiles = built_in_profiles(&["Explore".to_string()]);
        assert_eq!(profiles.len(), 3);
        assert!(profiles[0].enabled);
        assert!(!profiles[1].enabled);
        assert_eq!(profiles[1].name, "explore");
        // `explore` and `plan` inspect only.
        assert_eq!(
            profiles[1].tools,
            PRESET_READ_ONLY.iter().map(|tool| tool.to_string()).collect::<Vec<_>>()
        );
        assert_eq!(profiles[0].codemode, Some(SubagentCodemode::Off));
        assert_eq!(profiles[0].mcp, Some(SubagentMcp::Off));
        assert_eq!(profiles[0].prompt_mode, PromptMode::Append);
        // A disabled profile is not resolved, and the name is trimmed and case-insensitive.
        assert_eq!(resolve_subagent_profile(&profiles, "explore"), None);
        assert_eq!(
            resolve_subagent_profile(&profiles, "  General-Purpose ").map(|profile| profile.name),
            Some("general-purpose".to_string())
        );
        assert_eq!(resolve_subagent_profile(&profiles, "nope"), None);
    }

    #[test]
    fn a_profile_name_is_checked() {
        assert_eq!(assert_profile_name("  helper "), Ok("helper".to_string()));
        assert_eq!(assert_profile_name("a.b_c-d"), Ok("a.b_c-d".to_string()));
        for bad in ["", "-x", ".x", "a b", "a/b"] {
            assert_eq!(
                assert_profile_name(bad),
                Err("Agent name may contain only letters, numbers, dots, underscores, and hyphens".to_string())
            );
        }
        assert!(is_valid_profile_name("9lives"));
    }

    #[test]
    fn a_save_keeps_the_keys_it_does_not_own() {
        let stored = fm(vec![
            ("description", text("old")),
            ("allowed_subagents", strings(&["a", "b"])),
            ("exclude_extensions", text("x")),
            ("tools", text("read, ext:codegraph")),
            ("skills", text("pi-advisor-flow")),
        ]);
        let unmanaged = unmanaged_frontmatter(&stored);
        assert_eq!(
            unmanaged.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>(),
            vec![
                "allowed_subagents".to_string(),
                "exclude_extensions".to_string(),
                // The aliases are not managed keys: the merge keeps them out of the way only
                // because `syncFlagAlias` already wrote them.
                "skills".to_string()
            ]
        );
        // A save carries the file's `ext:` selectors along with the profile's tools.
        assert_eq!(
            compose_tools_field(&["read".to_string()], Some(&text("read, ext:codegraph"))),
            "read, ext:codegraph"
        );
        assert_eq!(
            compose_tools_field(&["READ".to_string()], Some(&text("read, ext:codegraph"))),
            "READ, ext:codegraph"
        );
        assert_eq!(compose_tools_field(&[], None), "none");
        // The alias follows the flag only while the file's value is a switch.
        let with_flag = sync_flag_alias(&stored, "skills", Some(&JsonValue::Bool(false)), true);
        assert_eq!(json_field(&with_flag, "skills"), Some(&JsonValue::Bool(true)));
        let kept = sync_flag_alias(&stored, "skills", Some(&text("pi-advisor-flow")), true);
        assert_eq!(json_text(&kept, "skills"), Some("pi-advisor-flow"));
        let added = sync_flag_alias(&stored, "extensions", None, false);
        assert_eq!(json_field(&added, "extensions"), Some(&JsonValue::Bool(false)));
    }

    #[test]
    fn the_managed_frontmatter_carries_a_profile() {
        let stored = fm(vec![
            ("allowed_subagents", strings(&["a"])),
            ("skills", text("pi-advisor-flow")),
            ("extensions", text("all")),
            ("mcp", text("off")),
        ]);
        let mut saved = profile(vec![
            ("description", text("d")),
            ("tools", text("read, ext:codegraph")),
            ("load_skills", JsonValue::Bool(true)),
            ("load_extensions", JsonValue::Bool(true)),
            ("codemode", text("on")),
            ("enabled", JsonValue::Bool(true)),
            ("inherit_context", JsonValue::Bool(false)),
            ("run_in_background", JsonValue::Bool(true)),
            ("prompt_mode", text("append")),
            ("max_turns", JsonValue::Number(3.0)),
            ("color", text("#abc")),
        ]);
        saved.model = Some("anthropic/sonnet".to_string());
        let frontmatter = compose_profile_frontmatter(&saved, &stored, SubagentMcp::Off);
        assert_eq!(json_text(&frontmatter, "description"), Some("d"));
        assert_eq!(json_text(&frontmatter, "tools"), Some("read, ext:codegraph"));
        assert_eq!(json_field(&frontmatter, "load_skills"), Some(&JsonValue::Bool(true)));
        assert_eq!(json_text(&frontmatter, "codemode"), Some("on"));
        // The file names MCP, so the key is written.
        assert_eq!(json_text(&frontmatter, "mcp"), Some("off"));
        assert_eq!(json_text(&frontmatter, "model"), Some("anthropic/sonnet"));
        assert_eq!(json_field(&frontmatter, "max_turns"), Some(&JsonValue::Number(3.0)));
        assert_eq!(json_text(&frontmatter, "color"), Some("#abc"));
        // The whitelist alias stays as authored; the switch alias follows the flag.
        assert_eq!(json_text(&frontmatter, "skills"), Some("pi-advisor-flow"));
        assert_eq!(json_field(&frontmatter, "extensions"), Some(&JsonValue::Bool(true)));
        // Unmanaged keys follow.
        assert_eq!(json_field(&frontmatter, "allowed_subagents"), Some(&strings(&["a"])));
        // A profile without MCP and a file without the key leave it out.
        let bare = compose_profile_frontmatter(&saved, &fm(vec![]), SubagentMcp::Off);
        assert!(json_field(&bare, "mcp").is_none());
        // The document frames the frontmatter and the prompt.
        assert_eq!(
            profile_document("a: 1\n", "You are a helper.\n"),
            "---\na: 1\n---\n\nYou are a helper.\n\n"
        );
    }

    #[test]
    fn a_saved_profile_lives_in_its_scope() {
        assert_eq!(
            writable_profile_directory("/proj", "/agent", SubagentWritableScope::Global),
            "/agent/agents"
        );
        assert_eq!(
            writable_profile_directory("/proj/", "/agent", SubagentWritableScope::Project),
            "/proj/.pi/agents"
        );
        assert_eq!(
            profile_directories("/proj", "/agent"),
            vec![
                ("/agent/agents".to_string(), SubagentScope::Global),
                ("/proj/.agents/agents".to_string(), SubagentScope::Workspace),
                ("/proj/.pi/agents".to_string(), SubagentScope::Project),
            ]
        );
        assert_eq!(SubagentWritableScope::Project.scope(), SubagentScope::Project);
        assert_eq!(SubagentCodemode::Inherit.as_str(), "inherit");
        assert_eq!(SubagentMcp::On.as_str(), "on");
        assert_eq!(SubagentIsolation::Worktree.as_str(), "worktree");
        assert_eq!(PromptMode::Replace.as_str(), "replace");
    }

    #[test]
    fn a_childs_metadata_names_its_parent() {
        let entries = vec![
            entry("m", SUBAGENT_META_TYPE, metadata(None)),
            entry("s", SUBAGENT_STATUS_TYPE, fm(vec![("version", JsonValue::Number(1.0))])),
        ];
        assert_eq!(
            read_subagent_parent_session_id(&entries).as_deref(),
            Some("parent")
        );
        assert!(!has_subagent_resource_snapshot(&entries));
        assert_eq!(read_subagent_session_resources(&entries), None);
        // A malformed metadata entry is no metadata.
        let bad = vec![entry("m", SUBAGENT_META_TYPE, fm(vec![("version", JsonValue::Number(2.0))]))];
        assert_eq!(read_subagent_parent_session_id(&bad), None);
        let no_path = vec![entry(
            "m",
            SUBAGENT_META_TYPE,
            fm(vec![
                ("version", JsonValue::Number(1.0)),
                ("parentSessionId", text("parent")),
            ]),
        )];
        assert_eq!(read_subagent_parent_session_id(&no_path), None);
        // Another custom type is not the metadata.
        let other = vec![entry("m", "pi-web:other", metadata(None))];
        assert_eq!(read_subagent_parent_session_id(&other), None);
    }

    #[test]
    fn a_persisted_child_restores_its_scope() {
        let snapshot = fm(vec![
            ("version", JsonValue::Number(1.0)),
            ("skills", text("pi-advisor-flow")),
            ("appendSystemPrompt", strings(&["Be brief."])),
            ("tools", strings(&["read", "codemode", "read"])),
            ("loadSkills", JsonValue::Bool(false)),
            ("loadExtensions", JsonValue::Bool(true)),
            ("codemode", JsonValue::Bool(true)),
            ("mcp", JsonValue::Bool(true)),
            ("allExtensionTools", JsonValue::Bool(true)),
            ("exactSystemPrompt", text("Exact.")),
        ]);
        let entries = vec![entry("m", SUBAGENT_META_TYPE, metadata(Some(snapshot)))];
        assert!(has_subagent_resource_snapshot(&entries));
        let resources = read_subagent_session_resources(&entries).unwrap();
        assert_eq!(resources.skills, Some(vec!["pi-advisor-flow".to_string()]));
        assert_eq!(resources.extensions, None);
        assert_eq!(resources.append_system_prompt, vec!["Be brief.".to_string()]);
        assert_eq!(resources.tools, vec!["read".to_string(), "codemode".to_string()]);
        assert!(!resources.load_skills);
        assert!(resources.load_extensions);
        assert!(resources.codemode);
        assert!(resources.mcp);
        assert!(resources.all_extension_tools);
        assert_eq!(resources.exact_system_prompt.as_deref(), Some("Exact."));
        // A control tool is not a child's tool, and `codemode` needs the flag.
        let bad_tools = fm(vec![
            ("version", JsonValue::Number(1.0)),
            ("appendSystemPrompt", strings(&[])),
            ("tools", text("Agent")),
        ]);
        let entries = vec![entry("m", SUBAGENT_META_TYPE, metadata(Some(bad_tools)))];
        assert_eq!(read_subagent_session_resources(&entries), None);
        let codemode_off = fm(vec![
            ("version", JsonValue::Number(1.0)),
            ("appendSystemPrompt", strings(&[])),
            ("tools", text("codemode")),
        ]);
        let entries = vec![entry("m", SUBAGENT_META_TYPE, metadata(Some(codemode_off)))];
        assert_eq!(read_subagent_session_resources(&entries), None);
        // An unknown tool is no tool.
        let unknown = fm(vec![
            ("version", JsonValue::Number(1.0)),
            ("appendSystemPrompt", strings(&[])),
            ("tools", text("web_search")),
        ]);
        let entries = vec![entry("m", SUBAGENT_META_TYPE, metadata(Some(unknown)))];
        assert_eq!(read_subagent_session_resources(&entries), None);
        // An extension tool needs extension loading.
        let extension = fm(vec![
            ("version", JsonValue::Number(1.0)),
            ("appendSystemPrompt", strings(&[])),
            ("tools", text("ext:codegraph")),
        ]);
        let entries = vec![entry("m", SUBAGENT_META_TYPE, metadata(Some(extension)))];
        assert_eq!(read_subagent_session_resources(&entries), None);
        // A malformed snapshot is no snapshot at all.
        let broken = fm(vec![("version", JsonValue::Number(1.0))]);
        let entries = vec![entry("m", SUBAGENT_META_TYPE, metadata(Some(broken)))];
        assert_eq!(read_subagent_session_resources(&entries), None);
    }

    #[test]
    fn the_extension_tools_skip_the_control_ones() {
        assert_eq!(
            with_subagent_extension_tools(
                &["read".to_string()],
                vec!["steer_subagent".to_string(), "ext:codegraph".to_string(), "read".to_string()]
            ),
            vec!["read".to_string(), "ext:codegraph".to_string()]
        );
        assert_eq!(SDK_BUILTIN_TOOLS.len(), 8);
        assert!(SDK_BUILTIN_TOOLS.contains(&"powershell"));
    }

    #[test]
    fn a_childs_tool_options_follow_its_scope() {
        // A plain child: an allowlist of its tools, MCP tools excluded.
        let plain = subagent_tool_options(&ToolResources {
            tools: vec!["read".to_string(), "bash".to_string()],
            ..Default::default()
        });
        assert_eq!(
            plain.tools,
            Some(vec!["read".to_string(), "bash".to_string()])
        );
        assert_eq!(
            plain.exclude_tools,
            vec![
                "Agent".to_string(),
                "get_subagent_result".to_string(),
                "steer_subagent".to_string(),
                "stop_subagent".to_string(),
                "mcp__*".to_string(),
                "list_mcp_resources".to_string(),
                "list_mcp_resource_templates".to_string(),
                "read_mcp_resource".to_string()
            ]
        );
        assert_eq!(plain.no_tools, None);
        // One that names an MCP tool keeps the MCP patterns out of the deny list.
        let mcp_named = subagent_tool_options(&ToolResources {
            tools: vec!["read".to_string(), "mcp__db".to_string()],
            ..Default::default()
        });
        assert_eq!(mcp_named.exclude_tools.len(), 4);
        // MCP on: the allowlist admits the tools by name, plus tool_search without codemode.
        let with_mcp = subagent_tool_options(&ToolResources {
            tools: vec!["read".to_string()],
            mcp: true,
            ..Default::default()
        });
        let tools = with_mcp.tools.unwrap();
        assert!(tools.contains(&"tool_search".to_string()));
        assert!(tools.contains(&"mcp__*".to_string()));
        let with_codemode = subagent_tool_options(&ToolResources {
            tools: vec!["read".to_string(), "codemode".to_string()],
            mcp: true,
            ..Default::default()
        });
        assert!(!with_codemode.tools.unwrap().contains(&"tool_search".to_string()));
        // Extensions without `ext:` selectors: no allowlist, built-ins added, the rest excluded.
        let open = subagent_tool_options(&ToolResources {
            tools: vec!["read".to_string(), "bash".to_string(), "codemode".to_string()],
            all_extension_tools: true,
            ..Default::default()
        });
        assert_eq!(open.no_tools.as_deref(), Some("builtin"));
        assert_eq!(
            open.tools,
            Some(vec![
                "+read".to_string(),
                "+bash".to_string(),
                "+codemode".to_string()
            ])
        );
        let excluded = open.exclude_tools;
        assert!(excluded.contains(&"powershell".to_string()));
        assert!(!excluded.contains(&"read".to_string()));
        assert!(!excluded.contains(&"codemode".to_string()));
        // No built-ins at all: no tools field, every built-in excluded.
        let none = subagent_tool_options(&ToolResources {
            tools: vec![],
            all_extension_tools: true,
            ..Default::default()
        });
        assert_eq!(none.tools, None);
        assert!(none.exclude_tools.contains(&"read".to_string()));
    }

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn extension(path: &str, tools: &[&str]) -> SubagentExtensionLike {
        SubagentExtensionLike {
            path: path.to_string(),
            source: None,
            origin: None,
            tool_names: tools.iter().map(|tool| tool.to_string()).collect(),
        }
    }

    fn package_extension(source: &str, path: &str, tools: &[&str]) -> SubagentExtensionLike {
        SubagentExtensionLike {
            path: path.to_string(),
            source: Some(source.to_string()),
            origin: Some("package".to_string()),
            tool_names: tools.iter().map(|tool| tool.to_string()).collect(),
        }
    }

    #[test]
    fn an_extension_answers_to_its_directory_and_its_file() {
        assert_eq!(
            extension_path_parts("/x/extensions/codegraph/index.ts"),
            ("codegraph".to_string(), "index".to_string())
        );
        // A file with no extension, and a path with no directory.
        assert_eq!(
            extension_path_parts("/x/extensions/codegraph"),
            ("extensions".to_string(), "codegraph".to_string())
        );
        assert_eq!(extension_path_parts("tool.ts"), ("tool.ts".to_string(), "tool".to_string()));
        // Windows separators read as one separator.
        assert_eq!(
            extension_path_parts("C:\\x\\extensions\\graph\\main.js"),
            ("graph".to_string(), "main".to_string())
        );
        // A top-level extension is its own source, and answers to both spellings.
        let plain = extension("/x/extensions/codegraph/index.ts", &[]);
        assert_eq!(extension_source_key(&plain), "/x/extensions/codegraph/index.ts");
        assert_eq!(
            extension_candidate_names(&plain),
            vec!["codegraph".to_string(), "index".to_string()]
        );
        // A package also answers to its npm name and that name without its scope.
        let packaged = package_extension("npm:@scope/pkg@1.2.3", "/x/pkg/index.ts", &[]);
        assert_eq!(extension_source_key(&packaged), "npm:@scope/pkg@1.2.3");
        assert_eq!(
            extension_candidate_names(&packaged),
            vec![
                "pkg".to_string(),
                "index".to_string(),
                "@scope/pkg".to_string()
            ]
        );
        // A shared constant is never a candidate.
        let local = SubagentExtensionLike {
            path: "/x/somewhere/index.ts".to_string(),
            source: Some("local".to_string()),
            origin: Some("local".to_string()),
            tool_names: Vec::new(),
        };
        assert!(extension_candidate_names(&local).iter().all(|name| name != "local"));
    }

    #[test]
    fn a_selector_keeps_the_longest_name() {
        let addressable = vec![
            "@scope".to_string(),
            "@scope/pkg".to_string(),
            "codegraph".to_string(),
        ];
        assert_eq!(
            resolve_extension_selector("@scope/pkg/tool", &addressable),
            Some(ExtensionSelectorMatch {
                name: "@scope/pkg".to_string(),
                tool_name: Some("tool".to_string())
            })
        );
        // A trailing slash asks for no particular tool.
        assert_eq!(
            resolve_extension_selector("codegraph/", &addressable),
            Some(ExtensionSelectorMatch {
                name: "codegraph".to_string(),
                tool_name: None
            })
        );
        assert_eq!(
            resolve_extension_selector("CodeGraph", &addressable),
            Some(ExtensionSelectorMatch {
                name: "codegraph".to_string(),
                tool_name: None
            })
        );
        assert_eq!(resolve_extension_selector("nope", &addressable), None);
        // A name that only prefixes another is not a match.
        assert_eq!(resolve_extension_selector("cod", &addressable), None);
    }

    #[test]
    fn a_selection_admits_the_tools_it_names() {
        let extensions = vec![
            extension("/x/extensions/codegraph/index.ts", &["graph_query", "graph_index"]),
            extension("/x/extensions/advisor/index.ts", &["advise"]),
            extension("/x/extensions/shared/index.ts", &["shared_tool"]),
        ];
        // The directory name selects the extension's tools.
        assert_eq!(
            select_subagent_extension_tools(&extensions, &names(&["ext:codegraph"]), &[]),
            names(&["graph_query", "graph_index"])
        );
        // A tool name narrows it, and a deny removes one.
        assert_eq!(
            select_subagent_extension_tools(&extensions, &names(&["ext:codegraph"]), &names(&["ext:codegraph/graph_index"])),
            names(&["graph_query"])
        );
        // A deny of `*` removes everything.
        assert!(select_subagent_extension_tools(
            &extensions,
            &names(&["ext:codegraph", "ext:advisor"]),
            &names(&["ext:*"])
        )
        .is_empty());
        // `*` grants every loaded extension.
        assert_eq!(
            select_subagent_extension_tools(&extensions, &names(&["ext:*"]), &[]),
            names(&["graph_query", "graph_index", "advise", "shared_tool"])
        );
        // An unknown name grants nothing, and so does a non-`ext:` selector.
        assert!(select_subagent_extension_tools(&extensions, &names(&["ext:nope"]), &[]).is_empty());
        assert!(select_subagent_extension_tools(&extensions, &names(&["codegraph"]), &[]).is_empty());
        assert!(select_subagent_extension_tools(&extensions, &[], &[]).is_empty());
        // A name two sources claim is not addressable: `index` is both files' base name.
        assert!(select_subagent_extension_tools(&extensions, &names(&["ext:index"]), &[]).is_empty());
        // Two files of the same source may share a name: they are one unit.
        let same_source = vec![
            package_extension("npm:pkg@1", "/x/pkg/a/index.ts", &["one"]),
            package_extension("npm:pkg@1", "/x/pkg/b/index.ts", &["two"]),
        ];
        assert_eq!(
            select_subagent_extension_tools(&same_source, &names(&["ext:pkg"]), &[]),
            names(&["one", "two"])
        );
        assert_eq!(
            select_subagent_extension_tools(&same_source, &names(&["ext:index"]), &[]),
            names(&["one", "two"])
        );
        // Two packages collapsing to the same unscoped name claim it, so neither answers.
        let colliding = vec![
            package_extension("npm:@a/tool@1", "/x/a/index.ts", &["a_tool"]),
            package_extension("npm:@b/tool@1", "/x/b/index.ts", &["b_tool"]),
        ];
        assert!(select_subagent_extension_tools(&colliding, &names(&["ext:tool"]), &[]).is_empty());
        assert_eq!(
            select_subagent_extension_tools(&colliding, &names(&["ext:@a/tool"]), &[]),
            names(&["a_tool"])
        );
    }

    #[test]
    fn an_extensions_list_scopes_what_loads() {
        let base = LoadExtensionsLike {
            extensions: vec![
                extension("/x/extensions/codegraph/index.ts", &["graph"]),
                extension("/x/extensions/advisor/index.ts", &["advise"]),
                extension("<inline:pi-web>", &["inline"]),
                extension("<inline:pi-web-subagent-mcp>", &["mcp_tool"]),
            ],
            errors: vec![
                ("/x/extensions/codegraph/index.ts".to_string(), "boom".to_string()),
                (
                    "/x/extensions/advisor/index.ts".to_string(),
                    "a.ts conflicts with /x/extensions/advisor/index.ts".to_string(),
                ),
            ],
            pending_registrations: vec![
                "/x/extensions/codegraph/index.ts".to_string(),
                "/x/extensions/advisor/index.ts".to_string(),
            ],
        };
        let scoped = scope_subagent_extensions(&names(&["codegraph"]), &[], &base);
        // The named extension stays, and so do the inline ones.
        assert_eq!(
            scoped
                .extensions
                .iter()
                .map(|extension| extension.path.clone())
                .collect::<Vec<_>>(),
            vec![
                "/x/extensions/codegraph/index.ts".to_string(),
                "<inline:pi-web>".to_string(),
                "<inline:pi-web-subagent-mcp>".to_string()
            ]
        );
        // A dropped extension's errors and pending registrations go with it.
        assert_eq!(scoped.errors.len(), 1);
        assert_eq!(scoped.errors[0].1, "boom");
        assert_eq!(
            scoped.pending_registrations,
            vec!["/x/extensions/codegraph/index.ts".to_string()]
        );
        // Nothing named: only the inline ones stay.
        let scoped = scope_subagent_extensions(&[], &[], &base);
        assert_eq!(scoped.extensions.len(), 2);
        assert!(scoped.errors.is_empty());
        // A package root names its files, the deepest root winning.
        let roots = vec![
            SubagentPackageRoot {
                source: "npm:pkg@1".to_string(),
                root: "/agent/packages/pkg".to_string(),
            },
            SubagentPackageRoot {
                source: "npm:inner@1".to_string(),
                root: "/agent/packages/pkg/inner".to_string(),
            },
        ];
        let packages = LoadExtensionsLike {
            extensions: vec![
                extension("/agent/packages/pkg/index.ts", &["outer"]),
                extension("/agent/packages/pkg/inner/index.ts", &["inner"]),
            ],
            errors: Vec::new(),
            pending_registrations: Vec::new(),
        };
        let scoped = scope_subagent_extensions(&names(&["pkg"]), &roots, &packages);
        assert_eq!(scoped.extensions.len(), 1);
        assert_eq!(scoped.extensions[0].tool_names, names(&["outer"]));
        let scoped = scope_subagent_extensions(&names(&["inner"]), &roots, &packages);
        assert_eq!(scoped.extensions[0].tool_names, names(&["inner"]));
        assert!(is_within("/agent/packages/pkg", "/agent/packages/pkg/index.ts"));
        assert!(!is_within("/agent/packages/pkg", "/agent/packages/other/index.ts"));
    }

    fn run_metadata(extra: Vec<(&str, JsonValue)>) -> JsonValue {
        let mut pairs = vec![
            ("version", JsonValue::Number(1.0)),
            ("parentSessionId", text("parent")),
            ("parentSessionPath", text("/sessions/parent.jsonl")),
            ("parentToolCallId", text("call-1")),
            ("profile", text("explore")),
            ("description", text("Look around")),
            ("task", text("Find the thing")),
            ("runInBackground", JsonValue::Bool(true)),
            ("createdAt", text("2026-01-01T00:00:00.000Z")),
        ];
        pairs.extend(extra);
        fm(pairs)
    }

    #[test]
    fn a_childs_run_says_how_far_it_got() {
        // No lifecycle entry: the session stopped before its end was recorded.
        let entries = vec![entry("m", SUBAGENT_META_TYPE, run_metadata(vec![]))];
        let run = read_subagent_run(&entries, "child", "/sessions/child.jsonl").unwrap();
        assert_eq!(run.session_id, "child");
        assert_eq!(run.session_path, "/sessions/child.jsonl");
        assert_eq!(run.parent_session_id, "parent");
        assert_eq!(run.parent_tool_call_id, "call-1");
        assert_eq!(run.profile, "explore");
        assert_eq!(run.description, "Look around");
        assert_eq!(run.task, "Find the thing");
        assert!(run.run_in_background);
        assert_eq!(run.status, SubagentStatus::Interrupted);
        assert_eq!(run.created_at, "2026-01-01T00:00:00.000Z");
        assert!(!run.resumed);

        // A running status entry.
        let entries = vec![
            entry("m", SUBAGENT_META_TYPE, run_metadata(vec![])),
            entry(
                "s",
                SUBAGENT_STATUS_TYPE,
                fm(vec![("version", JsonValue::Number(1.0)), ("status", text("running"))]),
            ),
        ];
        assert_eq!(
            read_subagent_run(&entries, "child", "/p").unwrap().status,
            SubagentStatus::Running
        );
        // A result entry wins, with what it recorded.
        let entries = vec![
            entry("m", SUBAGENT_META_TYPE, run_metadata(vec![])),
            entry(
                "s",
                SUBAGENT_STATUS_TYPE,
                fm(vec![("version", JsonValue::Number(1.0)), ("status", text("running"))]),
            ),
            entry(
                "r",
                SUBAGENT_RESULT_TYPE,
                fm(vec![
                    ("version", JsonValue::Number(1.0)),
                    ("status", text("completed")),
                    ("completedAt", text("2026-01-01T01:00:00.000Z")),
                    ("result", text("Found it.")),
                    ("worktreeExists", JsonValue::Bool(false)),
                ]),
            ),
        ];
        let run = read_subagent_run(&entries, "child", "/p").unwrap();
        assert_eq!(run.status, SubagentStatus::Completed);
        assert_eq!(run.completed_at.as_deref(), Some("2026-01-01T01:00:00.000Z"));
        assert_eq!(run.result.as_deref(), Some("Found it."));
        assert_eq!(run.worktree_exists, Some(false));
        // A failure names its error.
        let failed = vec![
            entry("m", SUBAGENT_META_TYPE, run_metadata(vec![])),
            entry(
                "r",
                SUBAGENT_RESULT_TYPE,
                fm(vec![
                    ("version", JsonValue::Number(1.0)),
                    ("status", text("failed")),
                    ("error", text("boom")),
                ]),
            ),
        ];
        let run = read_subagent_run(&failed, "child", "/p").unwrap();
        assert_eq!(run.status, SubagentStatus::Failed);
        assert_eq!(run.error.as_deref(), Some("boom"));
        // A metadata entry of another type is no run, and so is a missing one.
        assert_eq!(
            read_subagent_run(&[entry("m", "pi-web:other", run_metadata(vec![]))], "c", "/p"),
            None
        );
        assert_eq!(read_subagent_run(&[], "c", "/p"), None);
    }

    #[test]
    fn a_file_replaces_the_built_in_it_names() {
        let mut shadow = built_in_profiles(&[])[1].clone();
        shadow.description = "Mine".to_string();
        shadow.enabled = false;
        let listed = list_subagent_profiles(&built_in_profiles(&[]), &[shadow.clone()]);
        // The file wins outright, its own `enabled` included.
        let explore = listed.iter().find(|profile| profile.name == "explore").unwrap();
        assert_eq!(explore.description, "Mine");
        assert!(!explore.enabled);
        assert_eq!(listed.len(), 3);
        // By display name.
        let names: Vec<String> = listed.iter().map(|profile| profile.display_name.clone()).collect();
        assert_eq!(names, vec!["Explore", "General purpose", "Plan"]);
        // Every source lists what it has, shadows included.
        let sources = list_subagent_profile_sources(&built_in_profiles(&[]), &[shadow]);
        assert_eq!(sources.len(), 4);
    }

    #[test]
    fn a_childs_loader_is_given_its_scope() {
        let none = subagent_extension_loader_options(false, None, false);
        assert!(none.no_extensions);
        assert!(none.additional_extension_paths.is_empty());
        assert_eq!(none.scoped_extensions, None);
        // MCP adds the built-in paths, whatever the extension switch says.
        let with_mcp = subagent_extension_loader_options(false, None, true);
        assert_eq!(
            with_mcp.additional_extension_paths,
            vec!["<inline:pi-web-subagent-mcp>".to_string()]
        );
        // An `extensions:` list scopes the loader; a child without one loads them all.
        let scoped = subagent_extension_loader_options(true, Some(&["a".to_string()]), false);
        assert!(!scoped.no_extensions);
        assert_eq!(scoped.scoped_extensions, Some(vec!["a".to_string()]));
        let unscoped = subagent_extension_loader_options(true, None, false);
        assert_eq!(unscoped.scoped_extensions, None);
        // Extensions switched off: no override even with a list.
        let off = subagent_extension_loader_options(false, Some(&["a".to_string()]), false);
        assert_eq!(off.scoped_extensions, None);
    }

    #[test]
    fn a_recorded_result_names_a_finished_status() {
        for status in [
            SubagentStatus::Completed,
            SubagentStatus::Failed,
            SubagentStatus::Aborted,
        ] {
            assert_eq!(result_status(status), Some(status));
        }
        for status in [
            SubagentStatus::Starting,
            SubagentStatus::Running,
            SubagentStatus::Queued,
            SubagentStatus::Interrupted,
        ] {
            assert_eq!(result_status(status), None);
        }
        assert_eq!(SUBAGENT_META_TYPE, "pi-web:subagent");
        assert_eq!(SUBAGENT_RESULT_TYPE, "pi-web:subagent-result");
        assert_eq!(SUBAGENT_STATUS_TYPE, "pi-web:subagent-status");
        assert_eq!(MANAGED_FRONTMATTER_KEYS.len(), 16);
        assert_eq!(MANAGED_FRONTMATTER_KEYS_TAIL, ["persist_session"]);
        assert_eq!(OWNED_ALIAS_VALUES, ["none", "all", "true", "false"]);
        assert_eq!(MCP_TOOL_PATTERNS.len(), 4);
    }
}

#[cfg(test)]
mod subagents_depth_tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn strings(values: &[&str]) -> JsonValue {
        JsonValue::Array(values.iter().map(|value| JsonValue::Text(value.to_string())).collect())
    }

    #[test]
    fn a_profile_name_must_start_alphanumeric_and_then_be_safe() {
        for valid in ["a", "A1", "a.b_c-d", "9x"] {
            assert!(is_valid_profile_name(valid), "{valid}");
            assert_eq!(assert_profile_name(&format!(" {valid} ")), Ok(valid.to_string()));
        }
        for invalid in ["", "-a", ".a", "_a", "a b", "a/b", "é"] {
            assert!(!is_valid_profile_name(invalid), "{invalid}");
            assert_eq!(
                assert_profile_name(invalid),
                Err("Agent name may contain only letters, numbers, dots, underscores, and hyphens".to_string())
            );
        }
    }

    #[test]
    fn tools_parse_none_all_and_the_builtin_filter() {
        let fallback = vec!["read".to_string()];
        assert!(parse_tools(Some(&strings(&["none"])), &fallback).is_empty());
        assert_eq!(
            parse_tools(Some(&strings(&["all"])), &fallback),
            DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect::<Vec<_>>()
        );
        assert_eq!(
            parse_tools(Some(&strings(&["*"])), &fallback),
            DEFAULT_TOOLS.iter().map(|tool| tool.to_string()).collect::<Vec<_>>()
        );
        assert_eq!(parse_tools(None, &fallback), fallback);
        // Unknown names drop out; duplicates keep their first place.
        assert_eq!(
            parse_tools(Some(&strings(&["read", "nope", "read", "bash"])), &fallback),
            vec!["read".to_string(), "bash".to_string()]
        );
        // `ext:` selectors survive only in the selector parser.
        assert_eq!(
            parse_tools(Some(&strings(&["read", "ext:x"])), &fallback),
            vec!["read".to_string()]
        );
        assert_eq!(
            parse_extension_tool_selectors(Some(&strings(&["ext:a", "EXT:B", "ext:a", "read"]))),
            vec!["ext:a".to_string(), "EXT:B".to_string()]
        );
    }

    #[test]
    fn composing_tools_carries_extension_selectors_through() {
        let stored = strings(&["read", "ext:one", "EXT:two", "ext:read"]);
        assert_eq!(
            compose_tools_field(&["read".to_string(), "bash".to_string()], Some(&stored)),
            "read, bash, ext:one, EXT:two, ext:read"
        );
        assert_eq!(compose_tools_field(&[], None), "none");
        assert_eq!(
            compose_tools_field(&[], Some(&strings(&["ext:x"]))),
            "ext:x"
        );
    }

    #[test]
    fn an_unmanaged_field_is_preserved_and_managed_ones_are_not() {
        let stored = object(vec![
            ("description", JsonValue::Text("d".into())),
            ("persist_session", JsonValue::Bool(true)),
            ("custom", JsonValue::Number(1.0)),
            ("another", JsonValue::Text("x".into())),
        ]);
        assert_eq!(
            unmanaged_frontmatter(&stored),
            vec![
                ("custom".to_string(), JsonValue::Number(1.0)),
                ("another".to_string(), JsonValue::Text("x".into()))
            ]
        );
        assert!(unmanaged_frontmatter(&JsonValue::Array(vec![])).is_empty());
    }

    #[test]
    fn a_switch_alias_is_rewritten_only_while_the_ui_owns_it() {
        let base = object(vec![("name", JsonValue::Text("n".into()))]);
        let synced = sync_flag_alias(&base, "load_skills", None, true);
        assert_eq!(
            json_field(&synced, "load_skills"),
            Some(&JsonValue::Bool(true))
        );
        // A whitelist stays as authored.
        let stored = JsonValue::Text("pi-advisor-flow".into());
        let synced = sync_flag_alias(&base, "load_skills", Some(&stored), true);
        assert_eq!(json_field(&synced, "load_skills"), None);
        // A boolean or one of the switch spellings is ours.
        for owned in [
            JsonValue::Bool(false),
            JsonValue::Text(" none ".into()),
            JsonValue::Text("ALL".into()),
        ] {
            let synced = sync_flag_alias(&base, "load_skills", Some(&owned), true);
            assert_eq!(
                json_field(&synced, "load_skills"),
                Some(&JsonValue::Bool(true))
            );
        }
        // A number is not ours.
        let synced = sync_flag_alias(&base, "load_skills", Some(&JsonValue::Number(1.0)), true);
        assert_eq!(json_field(&synced, "load_skills"), None);
    }

    #[test]
    fn a_disabled_builtin_is_case_insensitively_matched() {
        let profiles = built_in_profiles(&["GENERAL-PURPOSE".to_string()]);
        let general = profiles
            .iter()
            .find(|profile| profile.name == "general-purpose")
            .unwrap();
        assert!(!general.enabled);
        // Another built-in stays on.
        assert!(profiles.iter().any(|profile| profile.enabled));
        // Profiles resolve by trimmed, case-insensitive name and only while enabled.
        let resolved = resolve_subagent_profile(&profiles, "  GENERAL-purpose  ");
        assert!(resolved.is_none());
        let mut enabled = profiles.clone();
        for profile in &mut enabled {
            profile.enabled = true;
        }
        assert_eq!(
            resolve_subagent_profile(&enabled, " GENERAL-PURPOSE ").unwrap().name,
            "general-purpose"
        );
    }
}

/// `settleOrphanedSubagentStatus`: a persisted running/queued status with
/// no live child was left by a process that stopped mid-run.
pub fn settle_orphaned_subagent_status(status: SubagentStatus) -> SubagentStatus {
    match status {
        SubagentStatus::Running | SubagentStatus::Queued => SubagentStatus::Interrupted,
        other => other,
    }
}

/// `configuredPackageRoots`: the configured packages with an installed
/// path, roots resolved; uninstalled ones drop out. `packages` is
/// `listConfiguredPackages()`' (source, installedPath) pairs.
pub fn configured_package_roots(
    packages: &[(String, Option<String>)],
) -> Vec<SubagentPackageRoot> {
    packages
        .iter()
        .filter_map(|(source, installed)| {
            installed.as_ref().map(|path| SubagentPackageRoot {
                source: source.clone(),
                root: crate::lib::session_reader::resolve_path(path),
            })
        })
        .collect()
}

/// `assertWritableProfileDirectory` for the project scope: the nearest
/// existing ancestor of the profile directory must stay within the project
/// root (a symlinked `.pi` must not write outside it). `exists` and
/// `within_roots` are the filesystem checks.
pub fn assert_writable_profile_directory(
    cwd: &str,
    agent_dir: &str,
    scope: SubagentWritableScope,
    exists: &dyn Fn(&str) -> bool,
    within_roots: &dyn Fn(&str, &str) -> bool,
) -> Result<String, String> {
    let dir = writable_profile_directory(cwd, agent_dir, scope);
    if scope == SubagentWritableScope::Global {
        return Ok(dir);
    }
    let mut ancestor = dir.clone();
    while !exists(&ancestor) {
        let parent = match ancestor.rfind('/') {
            Some(0) | None => "/".to_string(),
            Some(at) => ancestor[..at].to_string(),
        };
        if parent == ancestor {
            return Err("Agent profile directory is outside the project root".to_string());
        }
        ancestor = parent;
    }
    if !within_roots(&ancestor, cwd) {
        return Err("Agent profile directory is outside the project root".to_string());
    }
    Ok(dir)
}

/// Where `saveProjectSubagentProfile` writes: the asserted project
/// directory and `<name>.md` in it, with the profile stamped project-scoped.
/// The document itself is `profile_document(compose_profile_frontmatter(..))`.
pub fn save_project_subagent_profile(
    cwd: &str,
    agent_dir: &str,
    profile: &SubagentProfile,
    exists: &dyn Fn(&str) -> bool,
    within_roots: &dyn Fn(&str, &str) -> bool,
) -> Result<(String, SubagentProfile), String> {
    let name = assert_profile_name(&profile.name)?;
    let dir = assert_writable_profile_directory(
        cwd,
        agent_dir,
        SubagentWritableScope::Project,
        exists,
        within_roots,
    )?;
    let file_path = format!("{}/{}.md", dir, name);
    let mut saved = profile.clone();
    saved.name = name;
    saved.scope = SubagentScope::Project;
    saved.file_path = Some(file_path.clone());
    Ok((file_path, saved))
}

/// `deleteProjectSubagentProfile`: the file to unlink, when it exists.
pub fn delete_project_subagent_profile(
    cwd: &str,
    agent_dir: &str,
    name: &str,
    exists: &dyn Fn(&str) -> bool,
    within_roots: &dyn Fn(&str, &str) -> bool,
) -> Result<Option<String>, String> {
    let safe_name = assert_profile_name(name)?;
    let dir = assert_writable_profile_directory(
        cwd,
        agent_dir,
        SubagentWritableScope::Project,
        exists,
        within_roots,
    )?;
    let file_path = format!("{}/{}.md", dir, safe_name);
    Ok(if exists(&file_path) { Some(file_path) } else { None })
}

#[cfg(test)]
mod subagents_depth2_tests {
    use super::*;

    #[test]
    fn orphaned_statuses_settle_and_roots_resolve() {
        assert_eq!(
            settle_orphaned_subagent_status(SubagentStatus::Running),
            SubagentStatus::Interrupted
        );
        assert_eq!(
            settle_orphaned_subagent_status(SubagentStatus::Queued),
            SubagentStatus::Interrupted
        );
        assert_eq!(
            settle_orphaned_subagent_status(SubagentStatus::Completed),
            SubagentStatus::Completed
        );
        let roots = configured_package_roots(&[
            ("npm:a".to_string(), Some("/pkgs/./a".to_string())),
            ("npm:b".to_string(), None),
        ]);
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].root, "/pkgs/a");
    }

    #[test]
    fn project_profile_paths_stay_inside_the_project() {
        let exists = |path: &str| path == "/proj" || path == "/proj/.pi/agents/rev.md";
        let within = |path: &str, root: &str| path == root || path.starts_with(&format!("{}/", root));
        let profile = SubagentProfile {
            name: "rev".to_string(),
            ..Default::default()
        };
        let (path, saved) =
            save_project_subagent_profile("/proj", "/agent", &profile, &exists, &within).unwrap();
        assert_eq!(path, "/proj/.pi/agents/rev.md");
        assert_eq!(saved.scope, SubagentScope::Project);
        assert_eq!(saved.file_path.as_deref(), Some("/proj/.pi/agents/rev.md"));
        assert_eq!(
            delete_project_subagent_profile("/proj", "/agent", "rev", &exists, &within).unwrap(),
            Some("/proj/.pi/agents/rev.md".to_string())
        );
        assert_eq!(
            delete_project_subagent_profile("/proj", "/agent", "gone", &exists, &within).unwrap(),
            None
        );
        // A symlinked ancestor escaping the root is refused.
        let escapes = |_: &str, _: &str| false;
        assert!(save_project_subagent_profile("/proj", "/agent", &profile, &exists, &escapes).is_err());
    }
}
