//! Translated from pi-web components/ProjectTrustDialog.tsx (dialog core).
//!
//! Asks before trusting a project, and lists what its `.pi/mcp.json` would
//! connect once trusted (ADR 0006: the visibility that replaced per-entry
//! approval). The listing is fetched when the dialog opens, not taken from the
//! status the page loaded with: the file can change in between. Trust waits for
//! it, so the list cannot appear under a click already on its way, but a listing
//! that fails or takes too long stops holding Trust back. The same answer carries
//! the folder's trust as it is now, which goes to `onStatus`; a folder trusted
//! meanwhile, or no longer needing trust, is no longer offered Trust.

/// The component's name.
pub const PROJECT_TRUST_DIALOG_COMPONENT: &str = "ProjectTrustDialog";

/// How long the dialog waits for the listing before it stops holding Trust back.
pub const MCP_LISTING_TIMEOUT_MS: u64 = 10_000;

/// The ids the dialog and its parts are wired together with.
pub const STATUS_ID: &str = "project-trust-mcp-status";
pub const NOTICE_ID: &str = "project-trust-notice";
pub const TITLE_ID: &str = "project-trust-title";
pub const DESCRIPTION_ID: &str = "project-trust-description";
pub const MCP_TITLE_ID: &str = "project-trust-mcp-title";

/// The dialog's class names.
pub const TRUST_BACKDROP_CLASS: &str = "project-trust-backdrop motion-open-backdrop";
pub const TRUST_DIALOG_CLASS: &str = "project-trust-dialog motion-open-dialog";
pub const TRUST_BODY_CLASS: &str = "project-trust-body";
pub const TRUST_CONTENT_CLASS: &str = "project-trust-content";
pub const TRUST_ICON_CLASS: &str = "project-trust-icon";
pub const TRUST_TITLE_CLASS: &str = "project-trust-title";
pub const TRUST_TEXT_CLASS: &str = "project-trust-text";
pub const TRUST_PATH_CLASS: &str = "project-trust-path";
pub const TRUST_NOTICE_CLASS: &str = "project-trust-notice";
pub const TRUST_FOOTER_CLASS: &str = "project-trust-footer";
pub const TRUST_BUTTON_CLASS: &str = "project-trust-button";
pub const TRUST_PRIMARY_BUTTON_CLASS: &str = "project-trust-button is-primary";
pub const TRUST_ERROR_CLASS: &str = "project-trust-error";
pub const TRUST_ERROR_DETAIL_CLASS: &str = "project-trust-error-detail";
pub const TRUST_MCP_CLASS: &str = "project-trust-mcp";
pub const TRUST_MCP_TITLE_CLASS: &str = "project-trust-mcp-title";
pub const TRUST_MCP_INTRO_CLASS: &str = "project-trust-mcp-intro";
pub const TRUST_MCP_STATUS_CLASS: &str = "project-trust-mcp-status";
pub const TRUST_MCP_FAILED_CLASS: &str = "project-trust-mcp-failed";
pub const TRUST_MCP_LINE_CLASS: &str = "project-trust-mcp-line";
pub const TRUST_MCP_WARNING_CLASS: &str = "project-trust-mcp-line is-warning";
pub const TRUST_MCP_DIM_CLASS: &str = "project-trust-mcp-line is-dim";
pub const TRUST_MCP_DETAIL_CLASS: &str = "project-trust-mcp-detail";
pub const TRUST_MCP_PROBLEM_CLASS: &str = "project-trust-mcp-problem";
pub const TRUST_MCP_LIST_CLASS: &str = "project-trust-mcp-list";
pub const TRUST_MCP_SERVER_CLASS: &str = "project-trust-mcp-server";
pub const TRUST_MCP_SERVER_HEAD_CLASS: &str = "project-trust-mcp-server-head";
pub const TRUST_MCP_SERVER_NAME_CLASS: &str = "project-trust-mcp-server-name";
pub const TRUST_MCP_TAG_CLASS: &str = "project-trust-mcp-tag";
pub const TRUST_MCP_TARGET_CLASS: &str = "project-trust-mcp-target";
pub const TRUST_MCP_CHIP_CLASS: &str = "project-trust-mcp-chip";

/// The warning icon.
pub const TRUST_ICON_SIZE: f64 = 20.0;
pub const TRUST_ICON_PATHS: [&str; 2] = [
    "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z",
    "m9 12 2 2 4-4",
];
pub const TRUST_ICON_STROKE: &str = "var(--warning)";

/// The i18n keys the dialog renders.
pub const TRUST_KEY_TITLE: &str = "trust.dialogTitle";
pub const TRUST_KEY_BODY: &str = "trust.dialogBody";
pub const TRUST_KEY_CANCEL: &str = "trust.cancel";
pub const TRUST_KEY_CLOSE: &str = "trust.close";
pub const TRUST_KEY_TRUST_PROJECT: &str = "trust.trustProject";
pub const TRUST_KEY_TRUSTING: &str = "trust.trusting";
pub const TRUST_KEY_TRUST_FAILED: &str = "trust.trustFailed";
pub const TRUST_KEY_ALREADY_TRUSTED: &str = "trust.alreadyTrusted";
pub const TRUST_KEY_NOT_REQUIRED: &str = "mcp.reason.trust-not-required";
pub const TRUST_KEY_UNREADABLE: &str = "mcp.reason.trust-unreadable";
pub const TRUST_MCP_KEY_LOADING: &str = "trust.mcp.loading";
pub const TRUST_MCP_KEY_LOAD_FAILED: &str = "trust.mcp.loadFailed";
pub const TRUST_MCP_KEY_TIMED_OUT: &str = "trust.mcp.timedOut";
pub const TRUST_MCP_KEY_TITLE: &str = "trust.mcp.title";
pub const TRUST_MCP_KEY_INTRO: &str = "trust.mcp.intro";
pub const TRUST_MCP_KEY_NONE: &str = "trust.mcp.none";
pub const TRUST_MCP_KEY_UNCHECKED: &str = "trust.mcp.unchecked";
pub const TRUST_MCP_KEY_CWD: &str = "trust.mcp.cwd";

/// The MCP server lines' keys.
pub const MCP_KEY_SERVER_INVALID: &str = "mcp.server.invalid";
pub const MCP_KEY_SERVER_WEB_PASSWORD: &str = "mcp.server.webPassword";
pub const MCP_KEY_SERVER_DISABLED: &str = "mcp.server.disabled";
pub const MCP_KEY_SERVER_COMMAND_FIELDS: &str = "mcp.server.commandFields";
pub const MCP_KEY_SERVER_REPLACES_GLOBAL: &str = "mcp.server.replacesGlobal";
pub const MCP_KEY_SERVER_MASKED: &str = "mcp.server.masked";
pub const MCP_KEY_SERVER_HIDDEN_CHARACTERS: &str = "mcp.server.hiddenCharacters";

/// The reason whose diagnostic is not translated: an internal failure has
/// nothing to translate, its diagnostic is the reason.
pub const REASON_INTERNAL: &str = "internal";

/// The refusal reason a route sends for an unreadable trust store.
pub const REASON_TRUST_UNREADABLE: &str = "trust-unreadable";

/// The `mcp.reason.<reason>` key.
pub fn trust_reason_key(reason: &str) -> String {
    format!("mcp.reason.{}", reason)
}

/// The `mcp.fileProblem.<reason>` key.
pub fn mcp_file_problem_key(reason: &str) -> String {
    format!("mcp.fileProblem.{}", reason)
}

/// The `mcp.transport.<transport>` key.
pub fn mcp_transport_key(transport: &str) -> String {
    format!("mcp.transport.{}", transport)
}

/// The project's trust, as the dialog read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustStatus {
    pub requires_trust: bool,
    pub trusted: bool,
    pub decision: Option<String>,
    pub inherited: bool,
    pub decision_path: Option<String>,
    pub decision_error: Option<String>,
}

/// What the dialog knows about the project's `.pi/mcp.json`, and its trust as the
/// same answer read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustListing {
    Loading,
    Failed {
        error: Option<String>,
        reason: Option<String>,
        timed_out: bool,
    },
    Loaded {
        /// `mcpFile` is present.
        has_file: bool,
        /// `mcpFile.exists`.
        file_exists: bool,
        /// `mcpFile.problems.length`.
        problems: usize,
        /// `mcpServers.length`.
        servers: usize,
        /// At least one server is not `validated`.
        any_unvalidated: bool,
        mcp_error: Option<String>,
        /// Absent when `trust.json` could not be read; see `status_error`.
        status: Option<TrustStatus>,
        status_error: Option<String>,
    },
}

/// The GET answer the dialog parses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustResponseInput {
    pub ok: bool,
    pub status: u16,
    pub error: Option<String>,
    pub reason: Option<String>,
    /// `Array.isArray(data.mcpServers)`.
    pub has_mcp_servers: bool,
    pub has_mcp_file: bool,
    pub file_exists: bool,
    pub problems: usize,
    pub servers: usize,
    pub any_unvalidated: bool,
    pub mcp_error: Option<String>,
    /// `typeof data.requiresTrust === "boolean"`.
    pub requires_trust: Option<bool>,
    pub trusted: bool,
    pub decision: Option<String>,
    pub inherited: bool,
    pub decision_path: Option<String>,
    pub decision_error: Option<String>,
}

/// `trustStatusFrom(data)`.
pub fn trust_status_from(input: &TrustResponseInput) -> TrustStatus {
    TrustStatus {
        requires_trust: input.requires_trust.unwrap_or(false),
        trusted: input.trusted,
        decision: input.decision.clone(),
        inherited: input.inherited,
        decision_path: input.decision_path.clone(),
        decision_error: input.decision_error.clone(),
    }
}

/// `HTTP ${status}`.
pub fn trust_http_error(status: u16) -> String {
    format!("HTTP {}", status)
}

/// `projectTrustListingFrom(ok, status, data)`: the listing and the status a GET
/// answer carries; a 500 for an unreadable trust store still carries the
/// listing.
pub fn project_trust_listing_from(input: &TrustResponseInput) -> TrustListing {
    let has_listing = input.has_mcp_servers;
    let loaded = |status: Option<TrustStatus>, status_error: Option<String>| TrustListing::Loaded {
        has_file: input.has_mcp_file,
        file_exists: input.file_exists,
        problems: input.problems,
        servers: input.servers,
        any_unvalidated: input.any_unvalidated,
        mcp_error: input.mcp_error.clone(),
        status,
        status_error,
    };
    if input.ok
        && input.error.is_none()
        && has_listing
        && input.requires_trust.is_some()
    {
        return loaded(Some(trust_status_from(input)), None);
    }
    if input.reason.as_deref() == Some(REASON_TRUST_UNREADABLE) && has_listing {
        return loaded(
            None,
            Some(
                input
                    .error
                    .clone()
                    .unwrap_or_else(|| trust_http_error(input.status)),
            ),
        );
    }
    TrustListing::Failed {
        error: Some(
            input
                .error
                .clone()
                .unwrap_or_else(|| trust_http_error(input.status)),
        ),
        reason: input.reason.clone(),
        timed_out: false,
    }
}

/// A fetch that failed or timed out: a timeout carries no diagnostic.
pub fn project_trust_listing_failure(
    timed_out: bool,
    error_message: Option<&str>,
) -> TrustListing {
    if timed_out {
        TrustListing::Failed {
            error: None,
            reason: None,
            timed_out: true,
        }
    } else {
        TrustListing::Failed {
            error: error_message.map(|message| message.to_string()),
            reason: None,
            timed_out: false,
        }
    }
}

/// The listing's status, when it has one.
pub fn trust_listing_status(listing: &TrustListing) -> Option<&TrustStatus> {
    match listing {
        TrustListing::Loaded { status, .. } => status.as_ref(),
        _ => None,
    }
}

/// Why the dialog no longer offers Trust: the folder's trust changed since the
/// page read it.
pub fn settled_trust_notice(status: Option<&TrustStatus>) -> Option<&'static str> {
    let status = status?;
    if !status.requires_trust {
        return Some(TRUST_KEY_NOT_REQUIRED);
    }
    if status.trusted {
        return Some(TRUST_KEY_ALREADY_TRUSTED);
    }
    None
}

/// Why trusting failed: a route refusal carries its `reason`; a network failure
/// has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTrustFailure {
    pub error: String,
    pub reason: Option<String>,
}

/// The error block: `reason !== undefined && reason !== "internal"` means the
/// reason is translated, and its diagnostic is not shown.
pub fn trust_failure_translated(failure: &ProjectTrustFailure) -> bool {
    failure
        .reason
        .as_deref()
        .is_some_and(|reason| reason != REASON_INTERNAL)
}

/// The error's text key: the translated reason, or `trust.trustFailed` for an
/// internal or network failure.
pub fn trust_failure_key(failure: &ProjectTrustFailure) -> String {
    match &failure.reason {
        Some(reason) if reason != REASON_INTERNAL => trust_reason_key(reason),
        _ => TRUST_KEY_TRUST_FAILED.to_string(),
    }
}

/// The error's detail is shown only when the reason is not translated.
pub fn trust_failure_shows_detail(failure: &ProjectTrustFailure) -> bool {
    !trust_failure_translated(failure)
}

/// The footer's Cancel button: `notice ? t("trust.close") : t("trust.cancel")`.
pub fn trust_cancel_key(has_notice: bool) -> &'static str {
    if has_notice {
        TRUST_KEY_CLOSE
    } else {
        TRUST_KEY_CANCEL
    }
}

/// The Trust button is shown only while no settled notice replaces it.
pub fn trust_confirm_shown(has_notice: bool) -> bool {
    !has_notice
}

/// `disabled={busy || loading}`.
pub fn trust_confirm_disabled(busy: bool, loading: bool) -> bool {
    busy || loading
}

/// `aria-busy={busy || undefined}`.
pub fn trust_confirm_busy(busy: bool) -> Option<bool> {
    if busy {
        Some(true)
    } else {
        None
    }
}

/// `aria-describedby={loading ? STATUS_ID : undefined}` — Trust waits for the
/// listing, so the status line is what explains the disabled button.
pub fn trust_confirm_described_by(loading: bool) -> Option<&'static str> {
    if loading {
        Some(STATUS_ID)
    } else {
        None
    }
}

/// The Trust button's label key: `busy ? trusting : trustProject`.
pub fn trust_confirm_key(busy: bool) -> &'static str {
    if busy {
        TRUST_KEY_TRUSTING
    } else {
        TRUST_KEY_TRUST_PROJECT
    }
}

/// Escape is ignored while trusting, like Cancel and the backdrop.
pub fn trust_escape_cancels(busy: bool) -> bool {
    !busy
}

/// The backdrop closes only when the click was on the backdrop itself, and not
/// while trusting.
pub fn trust_backdrop_cancels(busy: bool, target_is_backdrop: bool) -> bool {
    !busy && target_is_backdrop
}

/// `useBackToClose(!busy, onCancel)`.
pub fn trust_back_to_close_enabled(busy: bool) -> bool {
    !busy
}

/// The status line the MCP section shows for a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustMcpSection {
    /// A status line: the listing is still loading.
    Status,
    /// The failure block, with the line key and an optional detail.
    Failed {
        line_key: &'static str,
        detail: Option<String>,
    },
    /// Nothing about MCP to say: no file and nothing wrong with one.
    Nothing,
    /// The section's body.
    Section {
        show_intro: bool,
        problems: usize,
        show_none: bool,
        show_unchecked: bool,
        show_list: bool,
    },
}

/// `ProjectTrustMcpSection`'s decision.
pub fn trust_mcp_section(listing: &TrustListing) -> TrustMcpSection {
    match listing {
        TrustListing::Loading => TrustMcpSection::Status,
        TrustListing::Failed {
            error,
            reason,
            timed_out,
        } => {
            // An internal failure has nothing to translate: its diagnostic is the
            // reason.
            let detail = match reason {
                Some(reason) if reason != REASON_INTERNAL => {
                    Some(trust_reason_key(reason))
                }
                _ => error.clone(),
            };
            TrustMcpSection::Failed {
                line_key: if *timed_out {
                    TRUST_MCP_KEY_TIMED_OUT
                } else {
                    TRUST_MCP_KEY_LOAD_FAILED
                },
                detail,
            }
        }
        TrustListing::Loaded {
            has_file,
            file_exists,
            problems,
            servers,
            any_unvalidated,
            mcp_error,
            ..
        } => {
            if !has_file || mcp_error.is_some() {
                return TrustMcpSection::Failed {
                    line_key: TRUST_MCP_KEY_LOAD_FAILED,
                    detail: mcp_error.clone(),
                };
            }
            if !file_exists && *problems == 0 {
                return TrustMcpSection::Nothing;
            }
            TrustMcpSection::Section {
                show_intro: *servers > 0,
                problems: *problems,
                show_none: *servers == 0 && *problems == 0,
                show_unchecked: *any_unvalidated,
                show_list: *servers > 0,
            }
        }
    }
}

/// The unreadable trust store's block: the warning line plus the diagnostic.
pub fn trust_unreadable_detail(listing: &TrustListing) -> Option<&str> {
    match listing {
        TrustListing::Loaded {
            status_error: Some(status_error),
            ..
        } => Some(status_error.as_str()),
        _ => None,
    }
}

/// A refused entry never connects, so nothing in it runs or is sent:
/// `connects = server.invalidError === undefined`.
pub fn mcp_server_connects(has_invalid_error: bool) -> bool {
    !has_invalid_error
}

/// The warning lines a server adds, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerLine {
    Cwd,
    HiddenCharacters,
    Invalid,
    WebPassword,
    Disabled,
    CommandFields,
    VariableReferences,
    ReplacesGlobal,
    Override,
    Masked,
}

/// The lines a server shows. `commandFields` and `variableReferences` are
/// warning lines only while the entry connects; the rest keep their own style.
pub fn mcp_server_lines(
    has_cwd: bool,
    has_hidden_characters: bool,
    has_invalid_error: bool,
    has_web_password_field: bool,
    enabled: bool,
    command_fields: usize,
    variable_references: usize,
    replaces_global: bool,
    has_override: bool,
    masked: bool,
) -> Vec<McpServerLine> {
    let connects = mcp_server_connects(has_invalid_error);
    let mut lines = Vec::new();
    if has_cwd {
        lines.push(McpServerLine::Cwd);
    }
    if has_hidden_characters {
        lines.push(McpServerLine::HiddenCharacters);
    }
    if has_invalid_error {
        lines.push(McpServerLine::Invalid);
    }
    if has_web_password_field {
        lines.push(McpServerLine::WebPassword);
    }
    if !enabled {
        lines.push(McpServerLine::Disabled);
    }
    if connects && command_fields > 0 {
        lines.push(McpServerLine::CommandFields);
    }
    if connects && variable_references > 0 {
        lines.push(McpServerLine::VariableReferences);
    }
    if replaces_global {
        lines.push(McpServerLine::ReplacesGlobal);
    }
    if has_override {
        lines.push(McpServerLine::Override);
    }
    if masked {
        lines.push(McpServerLine::Masked);
    }
    lines
}

/// The line's class: the masked line is dim, the warnings carry `is-warning`.
pub fn mcp_server_line_class(line: McpServerLine) -> &'static str {
    match line {
        McpServerLine::Masked => TRUST_MCP_DIM_CLASS,
        McpServerLine::Cwd => TRUST_MCP_LINE_CLASS,
        _ => TRUST_MCP_WARNING_CLASS,
    }
}

/// The line's i18n key.
pub fn mcp_server_line_key(line: McpServerLine) -> &'static str {
    match line {
        McpServerLine::Cwd => TRUST_MCP_KEY_CWD,
        McpServerLine::HiddenCharacters => MCP_KEY_SERVER_HIDDEN_CHARACTERS,
        McpServerLine::Invalid => MCP_KEY_SERVER_INVALID,
        McpServerLine::WebPassword => MCP_KEY_SERVER_WEB_PASSWORD,
        McpServerLine::Disabled => MCP_KEY_SERVER_DISABLED,
        McpServerLine::CommandFields => MCP_KEY_SERVER_COMMAND_FIELDS,
        McpServerLine::ReplacesGlobal => MCP_KEY_SERVER_REPLACES_GLOBAL,
        McpServerLine::Masked => MCP_KEY_SERVER_MASKED,
        // The last two are produced by `mcpVariableReferencesKey` and
        // `mcpOverrideNotice`, which this line does not own.
        McpServerLine::VariableReferences | McpServerLine::Override => "",
    }
}

// TODO(untranslated): the JSX tree, the fetch with `AbortController`,
// `openStackedDialog`/`useBackToClose` (lib/stacked-dialog,
// hooks/useBackToClose), `errorMessage` (lib/errors), and
// `mcpFieldLabel`/`mcpFileProblemDetail`/`mcpOverrideNotice`/
// `mcpServerHasHiddenCharacters`/`mcpServerTarget`/`mcpVariableChips`/
// `mcpVariableReferencesKey`/`revealHiddenCharacters`
// (lib/mcp-server-display) — React rendering and those lookups are not
// translated here.

#[cfg(test)]
mod tests {
    use super::*;

    fn loaded_input() -> TrustResponseInput {
        TrustResponseInput {
            ok: true,
            status: 200,
            has_mcp_servers: true,
            has_mcp_file: true,
            file_exists: true,
            servers: 2,
            any_unvalidated: true,
            requires_trust: Some(true),
            trusted: false,
            inherited: false,
            ..TrustResponseInput::default()
        }
    }

    #[test]
    fn project_trust_dialog_matches_source() {
        assert_eq!(PROJECT_TRUST_DIALOG_COMPONENT, "ProjectTrustDialog");
        assert_eq!(MCP_LISTING_TIMEOUT_MS, 10_000);
        assert_eq!(STATUS_ID, "project-trust-mcp-status");
        assert_eq!(NOTICE_ID, "project-trust-notice");
        assert_eq!(TRUST_ICON_SIZE, 20.0);
    }
    #[test]
    fn listing_parsing() {
        let listing = project_trust_listing_from(&loaded_input());
        match &listing {
            TrustListing::Loaded { status, .. } => {
                let status = status.as_ref().unwrap();
                assert!(status.requires_trust);
                assert!(!status.trusted);
            }
            other => panic!("expected loaded, got {other:?}"),
        }
        // Not ok: a failure carrying the HTTP status.
        let input = TrustResponseInput {
            ok: false,
            status: 500,
            ..TrustResponseInput::default()
        };
        assert_eq!(
            project_trust_listing_from(&input),
            TrustListing::Failed {
                error: Some("HTTP 500".to_string()),
                reason: None,
                timed_out: false
            }
        );
        // An unreadable trust store still carries the listing.
        let input = TrustResponseInput {
            ok: false,
            status: 500,
            reason: Some("trust-unreadable".to_string()),
            has_mcp_servers: true,
            has_mcp_file: true,
            ..TrustResponseInput::default()
        };
        match project_trust_listing_from(&input) {
            TrustListing::Loaded {
                status,
                status_error,
                ..
            } => {
                assert!(status.is_none());
                assert_eq!(status_error.as_deref(), Some("HTTP 500"));
            }
            other => panic!("expected loaded, got {other:?}"),
        }
        // A boolean requiresTrust is required for the loaded status.
        let input = TrustResponseInput {
            requires_trust: None,
            ..loaded_input()
        };
        assert!(matches!(
            project_trust_listing_from(&input),
            TrustListing::Failed { .. }
        ));
        // Without a server array there is no listing at all.
        let input = TrustResponseInput {
            has_mcp_servers: false,
            ..loaded_input()
        };
        assert!(matches!(
            project_trust_listing_from(&input),
            TrustListing::Failed { .. }
        ));
    }
    #[test]
    fn failures() {
        assert_eq!(
            project_trust_listing_failure(true, Some("ignored")),
            TrustListing::Failed {
                error: None,
                reason: None,
                timed_out: true
            }
        );
        assert_eq!(
            project_trust_listing_failure(false, Some("boom")),
            TrustListing::Failed {
                error: Some("boom".to_string()),
                reason: None,
                timed_out: false
            }
        );
        let failure = ProjectTrustFailure {
            error: "detail".to_string(),
            reason: Some("session-busy".to_string()),
        };
        assert!(trust_failure_translated(&failure));
        assert_eq!(trust_failure_key(&failure), "mcp.reason.session-busy");
        assert!(!trust_failure_shows_detail(&failure));
        let internal = ProjectTrustFailure {
            error: "detail".to_string(),
            reason: Some("internal".to_string()),
        };
        assert!(!trust_failure_translated(&internal));
        assert_eq!(trust_failure_key(&internal), "trust.trustFailed");
        assert!(trust_failure_shows_detail(&internal));
        let network = ProjectTrustFailure {
            error: "offline".to_string(),
            reason: None,
        };
        assert_eq!(trust_failure_key(&network), "trust.trustFailed");
        assert!(trust_failure_shows_detail(&network));
    }
    #[test]
    fn notices_and_buttons() {
        let status = |requires_trust, trusted| TrustStatus {
            requires_trust,
            trusted,
            decision: None,
            inherited: false,
            decision_path: None,
            decision_error: None,
        };
        assert_eq!(settled_trust_notice(None), None);
        assert_eq!(
            settled_trust_notice(Some(&status(false, false))),
            Some("mcp.reason.trust-not-required")
        );
        assert_eq!(
            settled_trust_notice(Some(&status(true, true))),
            Some("trust.alreadyTrusted")
        );
        assert_eq!(settled_trust_notice(Some(&status(true, false))), None);
        assert_eq!(trust_cancel_key(true), "trust.close");
        assert_eq!(trust_cancel_key(false), "trust.cancel");
        assert!(!trust_confirm_shown(true));
        assert!(trust_confirm_shown(false));
        assert!(trust_confirm_disabled(false, true));
        assert!(trust_confirm_disabled(true, false));
        assert!(!trust_confirm_disabled(false, false));
        assert_eq!(trust_confirm_busy(true), Some(true));
        assert_eq!(trust_confirm_busy(false), None);
        assert_eq!(trust_confirm_described_by(true), Some(STATUS_ID));
        assert_eq!(trust_confirm_described_by(false), None);
        assert_eq!(trust_confirm_key(true), "trust.trusting");
        assert_eq!(trust_confirm_key(false), "trust.trustProject");
        assert!(!trust_escape_cancels(true));
        assert!(trust_escape_cancels(false));
        assert!(!trust_backdrop_cancels(true, true));
        assert!(trust_backdrop_cancels(false, true));
        assert!(!trust_backdrop_cancels(false, false));
        assert!(!trust_back_to_close_enabled(true));
        assert!(trust_back_to_close_enabled(false));
    }
    #[test]
    fn mcp_section() {
        assert_eq!(trust_mcp_section(&TrustListing::Loading), TrustMcpSection::Status);
        assert_eq!(
            trust_mcp_section(&TrustListing::Failed {
                error: Some("boom".to_string()),
                reason: None,
                timed_out: false
            }),
            TrustMcpSection::Failed {
                line_key: "trust.mcp.loadFailed",
                detail: Some("boom".to_string())
            }
        );
        // A translated reason replaces the diagnostic with its key.
        assert_eq!(
            trust_mcp_section(&TrustListing::Failed {
                error: Some("boom".to_string()),
                reason: Some("session-busy".to_string()),
                timed_out: false
            }),
            TrustMcpSection::Failed {
                line_key: "trust.mcp.loadFailed",
                detail: Some("mcp.reason.session-busy".to_string())
            }
        );
        assert_eq!(
            trust_mcp_section(&TrustListing::Failed {
                error: None,
                reason: None,
                timed_out: true
            }),
            TrustMcpSection::Failed {
                line_key: "trust.mcp.timedOut",
                detail: None
            }
        );
        let loaded = |file_exists, problems, servers, any_unvalidated, mcp_error: Option<&str>| {
            TrustListing::Loaded {
                has_file: true,
                file_exists,
                problems,
                servers,
                any_unvalidated,
                mcp_error: mcp_error.map(|error| error.to_string()),
                status: None,
                status_error: None,
            }
        };
        // No file and nothing wrong with one: nothing about MCP to say.
        assert_eq!(
            trust_mcp_section(&loaded(false, 0, 0, false, None)),
            TrustMcpSection::Nothing
        );
        assert_eq!(
            trust_mcp_section(&loaded(true, 0, 0, false, None)),
            TrustMcpSection::Section {
                show_intro: false,
                problems: 0,
                show_none: true,
                show_unchecked: false,
                show_list: false
            }
        );
        assert_eq!(
            trust_mcp_section(&loaded(true, 1, 2, true, None)),
            TrustMcpSection::Section {
                show_intro: true,
                problems: 1,
                show_none: false,
                show_unchecked: true,
                show_list: true
            }
        );
        // An unreadable file wins over the section.
        assert_eq!(
            trust_mcp_section(&loaded(true, 0, 2, false, Some("bad json"))),
            TrustMcpSection::Failed {
                line_key: "trust.mcp.loadFailed",
                detail: Some("bad json".to_string())
            }
        );
        assert_eq!(
            trust_unreadable_detail(&TrustListing::Loaded {
                has_file: true,
                file_exists: true,
                problems: 0,
                servers: 0,
                any_unvalidated: false,
                mcp_error: None,
                status: None,
                status_error: Some("HTTP 500".to_string()),
            }),
            Some("HTTP 500")
        );
        assert_eq!(trust_unreadable_detail(&TrustListing::Loading), None);
    }
    #[test]
    fn server_lines() {
        assert!(mcp_server_connects(false));
        assert!(!mcp_server_connects(true));
        let lines = mcp_server_lines(
            true, true, false, false, true, 1, 2, true, true, false,
        );
        assert_eq!(
            lines,
            vec![
                McpServerLine::Cwd,
                McpServerLine::HiddenCharacters,
                McpServerLine::CommandFields,
                McpServerLine::VariableReferences,
                McpServerLine::ReplacesGlobal,
                McpServerLine::Override,
            ]
        );
        // A refused entry never connects: its fields and variables are not
        // warned about.
        let lines = mcp_server_lines(false, false, true, false, false, 3, 3, false, false, true);
        assert_eq!(
            lines,
            vec![McpServerLine::Invalid, McpServerLine::Disabled, McpServerLine::Masked]
        );
        assert_eq!(mcp_server_line_class(McpServerLine::Masked), "project-trust-mcp-line is-dim");
        assert_eq!(mcp_server_line_class(McpServerLine::Cwd), "project-trust-mcp-line");
        assert_eq!(
            mcp_server_line_class(McpServerLine::Invalid),
            "project-trust-mcp-line is-warning"
        );
        assert_eq!(mcp_server_line_key(McpServerLine::Invalid), "mcp.server.invalid");
        assert_eq!(mcp_server_line_key(McpServerLine::Masked), "mcp.server.masked");
        assert_eq!(mcp_transport_key("stdio"), "mcp.transport.stdio");
        assert_eq!(mcp_file_problem_key("missing"), "mcp.fileProblem.missing");
        assert_eq!(trust_reason_key("internal"), "mcp.reason.internal");
    }
}
