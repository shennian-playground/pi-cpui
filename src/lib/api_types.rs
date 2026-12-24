//! Translated from pi-web lib/api-types.ts.
//!
//! The JSON contracts of the settings/MCP/plugins routes. TypeScript-only
//! `ResourceDiagnostic`, `SubagentProfile` and `McpImportNote` shapes are
//! represented by `ApiValue`, since their owners live in the SDK.

use crate::lib::codemode_settings::{CodemodeInlineBudgetSetting, CodemodeMode, CodemodeModeSetting, SettingsValue};

pub type ApiValue = SettingsValue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentProfilesResponse { pub profiles: Vec<ApiValue> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentSettingsResponse { pub enabled: bool, pub max_concurrent: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpProxySources { pub http: String, pub https: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpProxySettingsResponse {
    pub enabled: bool,
    pub display_address: Option<String>,
    pub sources: HttpProxySources,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpCodemodePreference { Automatic, Always }

impl McpCodemodePreference {
    pub fn id(self) -> &'static str { match self { Self::Automatic => "automatic", Self::Always => "always" } }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSettingsResponse {
    pub is_windows: bool,
    pub power_shell_enabled: bool,
    pub builtin_tools: Vec<String>,
    pub codemode: McpCodemodePreference,
    pub codemode_mode: CodemodeModeSetting,
    pub codemode_inline_budget: CodemodeInlineBudgetSetting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillSearchResult { pub package: String, pub installs: String, pub url: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillInstallScope { Global, Project }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillInstallInfo {
    pub package: String,
    pub scope: SkillInstallScope,
    pub source: String,
    pub source_type: Option<String>,
    pub skills_sh_url: Option<String>,
    pub skill_path: Option<String>,
    pub reference: Option<String>,
    pub version_hash: Option<String>,
    pub can_check_for_updates: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillUpdateState { UpToDate, UpdateAvailable, Unsupported, Error }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillUpdateResult {
    pub package: String,
    pub scope: SkillInstallScope,
    pub state: SkillUpdateState,
    pub current_version: Option<String>,
    pub latest_version: Option<String>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillSourceInfo { pub source: Option<String>, pub scope: Option<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    pub file_path: String,
    pub base_dir: String,
    pub disable_model_invocation: bool,
    pub source_info: SkillSourceInfo,
    pub install: Option<SkillInstallInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillsResponse {
    pub skills: Vec<SkillInfo>,
    pub diagnostics: Vec<ApiValue>,
    pub project_resources_loaded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillContentResponse { pub content: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillToggleResult {
    pub file_path: String,
    pub error: Option<String>,
    pub code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectTrustStatus {
    pub requires_trust: bool,
    pub trusted: bool,
    pub decision: Option<bool>,
    pub decision_path: Option<String>,
    pub inherited: bool,
    pub decision_error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreshFolderTrustBreadth { pub kind: String, pub path: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpTrustFolderInfo {
    Allowed,
    TrustTooBroad { breadth: FreshFolderTrustBreadth },
    FolderNotFresh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpScope { Global, Project }

impl McpScope { pub fn id(self) -> &'static str { match self { Self::Global => "global", Self::Project => "project" } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpTransportKind { Stdio, Http }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpOverrideKey { Enabled, Exposure, ToolExposure }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigFieldRef { pub kind: String, pub name: Option<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpVariableReference { pub field: McpConfigFieldRef, pub variables: Vec<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigFileProblem { pub reason: String, pub error: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigFileInfo {
    pub scope: McpScope,
    pub path: String,
    pub real_path: Option<String>,
    pub exists: bool,
    pub problems: Vec<McpConfigFileProblem>,
    pub auto_enable_codemode: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpServerInfo {
    pub name: String,
    pub scope: McpScope,
    pub source_path: String,
    pub config_key: String,
    pub enabled: bool,
    pub validated: bool,
    pub invalid_error: Option<String>,
    pub not_an_object: bool,
    pub transport: Option<McpTransportKind>,
    pub exposure: Option<String>,
    pub tool_exposure_count: Option<u32>,
    pub description: Option<String>,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub env_names: Vec<String>,
    pub url: Option<String>,
    pub header_names: Vec<String>,
    pub uses_oauth: bool,
    pub auth_provider: Option<String>,
    pub signed_in: Option<bool>,
    pub oauth_state_stored: Option<bool>,
    pub command_fields: Vec<McpConfigFieldRef>,
    pub variable_references: Vec<McpVariableReference>,
    pub web_password_field: Option<McpConfigFieldRef>,
    pub masked: bool,
    pub shadowed_by_project: Option<bool>,
    pub replaces_global: Option<bool>,
    pub override_keys: Option<Vec<McpOverrideKey>>,
    pub overridden_by_project: Option<bool>,
    pub status: Option<McpServerStatus>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpTestState { Connected, NeedsAuth, Failed }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpTestTool { pub name: String, pub description: Option<String>, pub read_only: bool, pub exposure: String }

#[derive(Clone, Debug, PartialEq)]
pub struct McpTestResult {
    pub state: McpTestState,
    pub error: Option<String>,
    pub stderr: Option<String>,
    pub timed_out: bool,
    pub queue_timed_out: bool,
    pub tools: Vec<McpTestTool>,
    pub tool_count: u32,
    pub resources: bool,
    pub server_info: Option<String>,
    pub cwd: Option<String>,
    pub duration_ms: f64,
    pub queued_ms: Option<f64>,
    pub tested_at: f64,
    pub after_sign_in: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpSessionState { Connecting, Connected, NeedsAuth, Failed, Disconnected, Conflict, NotTrusted }

#[derive(Clone, Debug, PartialEq)]
pub struct McpSessionStatus {
    pub state: McpSessionState,
    pub session_id: String,
    pub cwd: String,
    pub updated_at: f64,
    pub error: Option<String>,
    pub stderr: Option<String>,
    pub conflict: Option<String>,
    pub closed_at: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum McpServerStatus {
    Test(McpTestResult),
    Session(McpSessionStatus),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpHostInactiveInfo { pub owner: String, pub cwd: String, pub updated_at: u64 }

#[derive(Clone, Debug, PartialEq)]
pub struct McpTestResponse { pub scope: McpScope, pub name: String, pub config_key: String, pub result: McpTestResult }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpUnavailableReason { OperatorDisabled, InternalsUnavailable, BuiltinDisabled }

#[derive(Clone, Debug, PartialEq)]
pub enum McpAvailability {
    Active,
    Unavailable { reason: McpUnavailableReason },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodemodeSandboxStatus { Disabled, Available, Unavailable }

#[derive(Clone, Debug, PartialEq)]
pub struct McpCodemodeInfo {
    pub preference: Option<McpCodemodePreference>,
    pub preference_error: Option<String>,
    pub sandbox: CodemodeSandboxStatus,
    pub builtin_disabled: bool,
    pub builtin_settings_path: Option<String>,
    pub global_builtin_settings_path: Option<String>,
    pub project_override: Option<McpCodemodeProjectOverride>,
    pub mode: Option<CodemodeModeSetting>,
    pub mode_error: Option<String>,
    pub inline_budget: Option<CodemodeInlineBudgetSetting>,
    pub inline_budget_error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpCodemodeMode { pub value: CodemodeMode, pub invalid: Option<String>, pub settings_path: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpCodemodeInlineBudget {
    pub value: Option<u64>,
    pub invalid: Option<String>,
    pub settings_path: String,
    pub default: u64,
    pub max: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpCodemodeProjectOverride { pub settings_path: String, pub preference: McpCodemodePreference }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpProjectInfo { pub cwd: String, pub trust: Option<ProjectTrustStatus>, pub trust_error: Option<String>, pub trust_folder: Option<McpTrustFolderInfo> }

#[derive(Clone, Debug, PartialEq)]
pub struct McpResponse {
    pub mcp: McpAvailability,
    pub codemode: McpCodemodeInfo,
    pub tool_search_disabled: Option<ApiValue>,
    pub files: Vec<McpConfigFileInfo>,
    pub servers: Vec<McpServerInfo>,
    pub project: Option<McpProjectInfo>,
    pub host_inactive: Option<McpHostInactiveInfo>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpErrorResponse {
    pub error: String,
    pub reason: String,
    pub path: Option<String>,
    pub name: Option<String>,
    pub suggested_name: Option<String>,
    pub notes: Option<Vec<ApiValue>>,
    pub names: Option<Vec<String>>,
    pub fields: Option<Vec<String>>,
    pub breadth: Option<FreshFolderTrustBreadth>,
    pub trust: Option<ProjectTrustStatus>,
    pub trust_kept: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpServerRef { pub scope: McpScope, pub name: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpUndoInfo { pub server: McpServerRef, pub token: String, pub path: String, pub expires_in_ms: u64 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpActionItemResult { pub server: McpServerRef, pub error: Option<String>, pub reason: Option<String> }

#[derive(Clone, Debug, PartialEq)]
pub struct McpActionResponse {
    pub response: McpResponse,
    pub undo: Option<McpUndoInfo>,
    pub restored: Option<McpServerRef>,
    pub results: Option<Vec<McpActionItemResult>>,
    pub signed_out: Option<(McpServerRef, bool)>,
    pub added: Option<(McpServerRef, String)>,
    pub trust: Option<ProjectTrustStatus>,
    pub trusted_folder: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpSignInPhase { Connecting, Starting, Authorize, Finishing, Done, Failed, Cancelled, Expired }

#[derive(Clone, Debug, PartialEq)]
pub struct McpSignInFlowInfo {
    pub server: McpServerRef,
    pub flow_id: String,
    pub config_key: String,
    pub phase: McpSignInPhase,
    pub authorization_url: Option<String>,
    pub redirect_url: Option<String>,
    pub expires_in_ms: u64,
    pub already_signed_in: bool,
    pub refreshed: bool,
    pub result: Option<McpTestResult>,
    pub failure: Option<String>,
    pub error: Option<String>,
    pub joined: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectMcpListing { pub mcp_file: Option<McpConfigFileInfo>, pub mcp_servers: Vec<McpServerInfo>, pub mcp_error: Option<String> }

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectTrustResponse { pub trust: ProjectTrustStatus, pub listing: ProjectMcpListing }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppUpdateResponse { pub current_version: String, pub latest_version: String, pub update_available: bool, pub release_url: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushConfigResponse { pub public_key: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginScope { Global, Project }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginResourceKind { Extension, Skill, Prompt, Theme }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginResourceCounts { pub extensions: u32, pub skills: u32, pub prompts: u32, pub themes: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginDiagnostic { pub kind: String, pub message: String, pub source: Option<String>, pub path: Option<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginResourceInfo { pub kind: PluginResourceKind, pub name: String, pub path: String, pub relative_path: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginStandaloneExtensionInfo {
    pub resource: PluginResourceInfo,
    pub scope: PluginScope,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginUpdateState { UpToDate, UpdateAvailable, Unsupported, Error }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginUpdateResult {
    pub source: String,
    pub scope: PluginScope,
    pub display_name: String,
    pub kind: String,
    pub state: PluginUpdateState,
    pub message: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginPackageInfo {
    pub source: String,
    pub scope: PluginScope,
    pub can_check_for_updates: bool,
    pub filtered: bool,
    pub disabled: bool,
    pub installed_path: Option<String>,
    pub package_name: Option<String>,
    pub version: Option<String>,
    pub configured_version: Option<String>,
    pub description: Option<String>,
    pub counts: PluginResourceCounts,
    pub resources: Vec<PluginResourceInfo>,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginsResponse {
    pub packages: Vec<PluginPackageInfo>,
    pub standalone_extensions: Vec<PluginStandaloneExtensionInfo>,
    pub totals: PluginResourceCounts,
    pub diagnostics: Vec<PluginDiagnostic>,
    pub project_resources_loaded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginToggleResult { pub source: String, pub scope: PluginScope, pub error: Option<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginsBulkResponse { pub response: PluginsResponse, pub results: Vec<PluginToggleResult> }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_ids_match_source() {
        assert_eq!(McpCodemodePreference::Always.id(), "always");
        assert_eq!(McpScope::Project.id(), "project");
    }

    #[test]
    fn core_responses_carry_the_named_fields() {
        let response = AppUpdateResponse {
            current_version: "1".into(),
            latest_version: "2".into(),
            update_available: true,
            release_url: "https://x".into(),
        };
        assert!(response.update_available);
        let counts = PluginResourceCounts { extensions: 1, skills: 2, prompts: 3, themes: 4 };
        assert_eq!(counts.themes, 4);
        let trust = ProjectTrustStatus {
            requires_trust: true,
            trusted: false,
            decision: None,
            decision_path: None,
            inherited: false,
            decision_error: None,
        };
        assert!(trust.requires_trust);
    }

    #[test]
    fn mcp_server_refs_and_status_variants() {
        let reference = McpServerRef { scope: McpScope::Global, name: "x".into() };
        assert_eq!(reference.name, "x");
        let status = McpServerStatus::Session(McpSessionStatus {
            state: McpSessionState::Connected,
            session_id: "s".into(),
            cwd: "/".into(),
            updated_at: 1.0,
            error: None,
            stderr: None,
            conflict: None,
            closed_at: None,
        });
        assert!(matches!(status, McpServerStatus::Session(_)));
    }
}
