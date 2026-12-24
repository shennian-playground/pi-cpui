//! Translated from pi-web components/McpAddServer.tsx.
//!
//! Settings › MCP's add pane: one paste box for a URL, a command line,
//! `pi | claude | codex | gemini mcp add …`, another client's JSON or an
//! install link, read in the browser by the importer the route parses it with
//! again. Under the title, where it is saved: the scope, whose Project option
//! says why it is unavailable, and the file. Before Add it shows what would be
//! written; a fresh folder is trusted in the same step, and the button says so.
//!
//! TODO(untranslated): McpAddServer/McpImportNotes/McpAddNames/
//! McpAddFieldInput/McpAddSecretInput the React trees, `ConfigAddSourcePanel`,
//! `ConfigField`, `ConfigSaveTarget`, `ConfigDetailGrid*` (components/
//! SettingsUi.tsx), `useMemo`/`useId` and the DOM events. What is translated:
//! the catalogs, the notes' split and order, why Add waits (in the pane's own
//! words), a refusal's text, the target file, the preview's rows, the button's
//! label and every input's props and decisions.

use crate::lib::display_path::shorten_path;
use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::mcp_server_display::reveal_hidden_characters;

use super::mcp_add_helpers::{
    mcp_add_breadth_key, mcp_add_project_block_text, mcp_import_field_reason_key, mcp_import_note_lines,
    mcp_import_note_text, mcp_import_source_key, mcp_secret_path_takes_variable, McpAddFileInfo, McpAddProjectBlock,
    McpAddSubmitBlock, McpImportField, McpImportNote, McpImportNoteLine, McpScope,
};
use super::settings_ui_helpers::scope_label_key;
use super::mcp_config_helpers::McpActionFailure;

/// The pane's name, kept from the earlier stub.
pub const MCP_ADD_SERVER_COMPONENT: &str = "McpAddServer";

/// MCP server catalogs to browse, linked at the right of the pane's title.
pub const MCP_CATALOGS: [(&str, &str); 5] = [
    ("https://glama.ai/mcp/servers", "glama.ai"),
    ("https://smithery.ai/servers", "smithery.ai"),
    ("https://mcp.so/", "mcp.so"),
    ("https://registry.modelcontextprotocol.io/", "MCP Registry"),
    ("https://github.com/mcp", "github.com/mcp"),
];

pub fn mcp_catalog_labels() -> &'static [&'static str] {
    &["glama.ai", "smithery.ai", "mcp.so", "MCP Registry", "github.com/mcp"]
}

/// The importer's notes about the server's name, shown under the name box
/// instead of with the rest.
pub const NAME_NOTE_CODES: [&str; 4] = ["name-derived", "name-sanitized", "name-deduplicated", "name-taken"];

/// Refusals the add pane words as an Add's, before the generic `mcp.reason.*`
/// words, which were written for switching, testing and connecting.
pub fn mcp_add_refusal_key(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "server-invalid" => "mcp.add.refused.server-invalid",
        "web-password" => "mcp.add.blocked.web-password",
        _ => return None,
    })
}

/// The pane's own texts.
pub const ADD_TITLE_KEY: &str = "mcp.add.title";
pub const ADD_INPUT_LABEL_KEY: &str = "mcp.add.inputLabel";
pub const ADD_PLACEHOLDER_KEY: &str = "mcp.add.placeholder";
pub const ADD_EXAMPLES_KEY: &str = "mcp.add.examples";
pub const ADD_RAW_PI_KEY: &str = "mcp.add.rawPi";
pub const ADD_RAW_PI_ON_KEY: &str = "mcp.add.rawPiOn";
pub const ADD_SERVER_LABEL_KEY: &str = "mcp.add.serverLabel";
pub const ADD_SERVER_COUNT_KEY: &str = "mcp.add.serverCount";
pub const ADD_PREVIEW_KEY: &str = "mcp.add.preview";
pub const ADD_READ_AS_KEY: &str = "mcp.add.readAs";
pub const ADD_PREVIEW_UNFILLED_KEY: &str = "mcp.add.previewUnfilled";
pub const ADD_FIELDS_KEY: &str = "mcp.add.fields";
pub const ADD_SECRETS_KEY: &str = "mcp.add.secrets";
pub const ADD_ADDING_KEY: &str = "mcp.add.adding";
pub const ADD_BUTTON_KEY: &str = "mcp.add.button";
pub const ADD_BUTTON_TRUST_KEY: &str = "mcp.add.buttonTrust";
pub const ADD_AFTER_ADD_KEY: &str = "mcp.add.afterAdd";
pub const ADD_FAILED_KEY: &str = "mcp.add.failed";
pub const ADD_TRUST_EXPLAIN_KEY: &str = "mcp.add.trustExplain";
pub const ADD_TRUST_KEPT_KEY: &str = "mcp.add.trustKept";
pub const ADD_USE_NAME_KEY: &str = "mcp.add.useName";
pub const ADD_HOST_ENV_BODY_KEY: &str = "mcp.add.hostEnv.body";
pub const ADD_HOST_ENV_CONFIRM_KEY: &str = "mcp.add.hostEnv.confirm";
pub const ADD_NAME_INVALID_KEY: &str = "mcp.add.nameInvalid";
pub const ADD_NAME_TAKEN_KEY: &str = "mcp.add.nameTaken";
pub const ADD_BLOCKED_NOTHING_KEY: &str = "mcp.add.blocked.nothing";
pub const ADD_BLOCKED_FIELDS_KEY: &str = "mcp.add.blocked.fields";
pub const ADD_BLOCKED_FIELDS_INVALID_KEY: &str = "mcp.add.blocked.fieldsInvalid";
pub const ADD_BLOCKED_WEB_PASSWORD_KEY: &str = "mcp.add.blocked.web-password";
pub const ADD_PROJECT_SECRET_KEY: &str = "mcp.add.projectBlocked.secret";
pub const ADD_PROJECT_SECRET_FIXED_KEY: &str = "mcp.add.projectBlocked.secretFixed";
pub const ADD_REASON_MCP_OFF_KEY: &str = "mcp.reason.mcp-off";
pub const ADD_ACTION_TIMED_OUT_KEY: &str = "mcp.actionTimedOut";
pub const ADD_FIELD_OPTIONAL_KEY: &str = "mcp.add.field.optional";
pub const ADD_FIELD_OPTIONAL_HEADER_KEY: &str = "mcp.add.field.optionalHeader";
pub const ADD_FIELD_SLOT_KEY: &str = "mcp.add.field.slot";
pub const ADD_FIELD_STORED_AS_KEY: &str = "mcp.add.field.storedAs";
pub const ADD_FIELD_STORED_AS_VARIABLE_KEY: &str = "mcp.add.field.storedAsVariable";
pub const ADD_FIELD_USE_VARIABLE_KEY: &str = "mcp.add.field.useVariable";
pub const ADD_FIELD_VARIABLE_NAME_KEY: &str = "mcp.add.field.variableName";
pub const ADD_FIELD_VARIABLE_HINT_KEY: &str = "mcp.add.field.variableHint";
pub const ADD_FIELD_CHOOSE_KEY: &str = "mcp.add.field.choose";
pub const ADD_SECRET_HOLDS_KEY: &str = "mcp.add.secret.holds";
pub const ADD_SECRET_STORED_AS_KEY: &str = "mcp.add.secret.storedAs";
pub const ADD_SECRET_AS_PASTED_KEY: &str = "mcp.add.secret.asPasted";
pub const VALUES_HIDDEN_KEY: &str = "mcp.detail.valuesHidden";
pub const SAVE_TO_KEY: &str = "config.saveTo";
pub const NAME_KEY: &str = "config.name";
pub const TRUST_BUTTON_KEY: &str = "mcp.trust.trustButton";
pub const COMMAND_FIELDS_KEY: &str = "mcp.server.commandFields";
pub const SENDS_VARIABLES_KEY: &str = "mcp.server.sendsVariables";
pub const PASSES_VARIABLES_KEY: &str = "mcp.server.passesVariables";
pub const VARIABLE_IN_KEY: &str = "mcp.server.variableIn";
pub const MASKED_KEY: &str = "mcp.server.masked";
/// The boxes and lines the pane draws.
pub const ADD_INPUT_CLASS: &str = "mcp-add-input";
pub const ADD_NOTES_CLASS: &str = "mcp-add-notes";
pub const ADD_FIELD_CLASS: &str = "mcp-add-field";
pub const ADD_TOGGLE_CLASS: &str = "mcp-add-toggle";
pub const ADD_FAILURE_CLASS: &str = "mcp-add-failure";
pub const LINES_CLASS: &str = "mcp-config-lines";
pub const LINE_CLASS: &str = "mcp-config-line";
pub const DIM_LINE_CLASS: &str = "mcp-config-line is-dim";
pub const WARNING_LINE_CLASS: &str = "mcp-config-line is-warning";
pub const ERROR_LINE_CLASS: &str = "mcp-config-line is-error";
pub const CHIP_CLASS: &str = "mcp-config-chip";
pub const CHIPS_CLASS: &str = "mcp-config-chips";
/// `inputId="mcp-add-source"`.
pub const ADD_SOURCE_INPUT_ID: &str = "mcp-add-source";

/// `displayMcpPath`: the path as the pane shows it, hidden characters escaped.
pub fn display_mcp_path(path: &str) -> String {
    reveal_hidden_characters(&shorten_path(path))
}

/// The notes about the server's name, and the rest.
pub fn split_name_notes(notes: &[McpImportNote]) -> (Vec<McpImportNote>, Vec<McpImportNote>) {
    notes
        .iter()
        .cloned()
        .partition(|note| NAME_NOTE_CODES.contains(&note.code.as_str()))
}

/// `nameEdited`: the name's notes show only while the box holds the importer's
/// name — once edited, they would describe a name no longer there.
pub fn name_edited(draft_name: Option<&str>, server_name: Option<&str>) -> bool {
    draft_name.is_some() && draft_name != server_name
}

/// Why Add waits, as the line its button points at.
pub fn submit_block_text(block: &McpAddSubmitBlock, fields: &[McpImportField]) -> String {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    match block {
        McpAddSubmitBlock::McpOff => text(ADD_REASON_MCP_OFF_KEY),
        McpAddSubmitBlock::Nothing => text(ADD_BLOCKED_NOTHING_KEY),
        McpAddSubmitBlock::NameInvalid => text(ADD_NAME_INVALID_KEY),
        McpAddSubmitBlock::NameTaken { name, path, .. } => {
            let name = reveal_hidden_characters(name);
            let path = path.clone().unwrap_or_else(|| "mcp.json".to_string());
            interpolate_message(
                message(ADD_NAME_TAKEN_KEY).unwrap_or(ADD_NAME_TAKEN_KEY),
                &[("name", &name), ("path", &path)],
            )
        }
        McpAddSubmitBlock::Fields { fields: labels } => {
            let list = labels.iter().map(|label| reveal_hidden_characters(label)).collect::<Vec<_>>().join(", ");
            interpolate_message(message(ADD_BLOCKED_FIELDS_KEY).unwrap_or(ADD_BLOCKED_FIELDS_KEY), &[("fields", &list)])
        }
        McpAddSubmitBlock::FieldInvalid { fields: labels } => {
            let list = labels.iter().map(|label| reveal_hidden_characters(label)).collect::<Vec<_>>().join(", ");
            interpolate_message(
                message(ADD_BLOCKED_FIELDS_INVALID_KEY).unwrap_or(ADD_BLOCKED_FIELDS_INVALID_KEY),
                &[("fields", &list)],
            )
        }
        McpAddSubmitBlock::ConfigInvalid => mcp_import_note_text(
            &McpImportNote::new("invalid-config"),
            fields,
        ),
        McpAddSubmitBlock::WebPassword => text(ADD_BLOCKED_WEB_PASSWORD_KEY),
        McpAddSubmitBlock::Scope { block } => match block {
            McpAddProjectBlock::Secret { fixed, .. } => {
                let key = if *fixed { ADD_PROJECT_SECRET_FIXED_KEY } else { ADD_PROJECT_SECRET_KEY };
                message(key).unwrap_or(key).to_string()
            }
            _ => mcp_add_project_block_text(block),
        },
    }
}

/// `config-invalid`'s own text: the note the analysis carries.
pub fn config_invalid_text(note: &McpImportNote, fields: &[McpImportField]) -> String {
    mcp_import_note_text(note, fields)
}

/// Why the route refused the last Add, in the add pane's words where the reason
/// has them.
pub fn failure_text(failure: &McpActionFailure) -> String {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    if failure.timed_out {
        return text(ADD_ACTION_TIMED_OUT_KEY);
    }
    if failure.reason.as_deref() == Some("trust-too-broad") {
        if let Some((kind, path)) = &failure.breadth {
            let key = mcp_add_breadth_key(kind).unwrap_or("mcp.add.projectBlocked.trust-unreadable");
            return interpolate_message(message(key).unwrap_or(key), &[("path", &display_mcp_path(path))]);
        }
    }
    if failure.reason.as_deref() == Some("secret-global-only") {
        if let Some(fields) = &failure.fields {
            let fixed = !fields.iter().all(|field| mcp_secret_path_takes_variable(field));
            let key = if fixed { ADD_PROJECT_SECRET_FIXED_KEY } else { ADD_PROJECT_SECRET_KEY };
            let list = fields.join(", ");
            return interpolate_message(message(key).unwrap_or(key), &[("fields", &list)]);
        }
    }
    if failure.reason.as_deref() == Some("name-taken") {
        if let Some(name) = &failure.name {
            return interpolate_message(
                message(ADD_NAME_TAKEN_KEY).unwrap_or(ADD_NAME_TAKEN_KEY),
                &[
                    ("name", &reveal_hidden_characters(name)),
                    ("path", &failure.path.as_deref().map(display_mcp_path).unwrap_or_else(|| "mcp.json".to_string())),
                ],
            );
        }
    }
    if let Some(reason) = &failure.reason {
        if let Some(key) = mcp_add_refusal_key(reason) {
            // The SDK validator's words name the field, never a value.
            return interpolate_message(message(key).unwrap_or(key), &[("error", &reveal_hidden_characters(&failure.error))]);
        }
        if reason != "internal" {
            let key = format!("mcp.reason.{}", reason);
            if let Some(text) = message(&key) {
                return text.to_string();
            }
        }
    }
    reveal_hidden_characters(&failure.error)
}

/// The file Add would write: the listing's path for the scope, else the
/// project's own `.pi/mcp.json`, else `mcp.json`.
pub fn target_file(files: &[McpAddFileInfo], scope: McpScope, cwd: Option<&str>) -> String {
    if let Some(path) = files.iter().find(|file| file.scope == Some(scope)).map(|file| file.path.clone()) {
        return path;
    }
    match (scope, cwd) {
        (McpScope::Project, Some(cwd)) if !cwd.is_empty() => {
            let trimmed = cwd.trim_end_matches(['\\', '/']);
            format!("{}/.pi/mcp.json", trimmed)
        }
        _ => "mcp.json".to_string(),
    }
}

/// The resolved `mcpAddAnalysis()` result, as the pane reads it. Its derivation
/// (parse, fill, validate) is `mcp-add-helpers`'s, and the importer behind it
/// has no Rust counterpart yet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpAddAnalysis {
    pub parsed_ok: bool,
    /// The paste's servers, in the importer's order.
    pub servers: Vec<String>,
    /// The picked server, if the paste holds one.
    pub server: Option<McpAddServerPreview>,
    pub name: String,
    pub scope: McpScope,
    /// Whether a project server may be written at all.
    pub project_block: Option<McpAddProjectBlock>,
    pub submit_block: Option<McpAddSubmitBlock>,
    pub preview: Option<McpAddPreview>,
    /// The paste's own literal secrets that can be read from a variable.
    pub paste_secrets: Vec<String>,
    pub field_problems: Vec<(String, McpImportNote)>,
    pub notes: Vec<McpImportNote>,
    /// The box may be read as pi's own syntax (`mcpAddOffersRawPi`).
    pub offers_raw_pi: bool,
    /// A fresh folder trusted in the same step.
    pub trust_folder: bool,
    /// The folder `trust-and-write` trusts.
    pub project_folder: Option<String>,
}

/// The picked server, as the pane reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddServerPreview {
    pub name: String,
    pub fields: Vec<McpImportField>,
    pub notes: Vec<McpImportNote>,
}

/// `mcpAddPreview`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddPreview {
    /// The format the paste was read as.
    pub source: String,
    /// `http` or `stdio`.
    pub transport: String,
    /// The URL or the command line, masked.
    pub target: String,
    pub cwd: Option<String>,
    pub header_names: Vec<String>,
    pub env_names: Vec<String>,
    pub command_fields: Vec<McpImportField>,
    /// The host variables the paste reads, and where.
    pub variable_references: Vec<(String, McpImportField)>,
    /// Values still to fill in show what the paste held.
    pub unfilled: bool,
    /// Parts that look like secrets are hidden.
    pub masked: bool,
}

/// What the pane draws in one pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddServerView {
    pub title: String,
    pub catalogs: Vec<(&'static str, &'static str)>,
    pub input_label: String,
    pub placeholder: String,
    pub examples: Vec<(String, String)>,
    pub shows_raw_pi: bool,
    pub shows_server_picker: bool,
    pub shows_name_field: bool,
    /// The importer's notes about the name, under the name box.
    pub name_notes: Vec<McpImportNoteLine>,
    /// The paste could not be read: its notes stand alone.
    pub parse_notes: Vec<McpImportNoteLine>,
    /// The notes under the preview.
    pub notes: Vec<McpImportNoteLine>,
    /// Why Add waits, under the button.
    pub own_block_line: Option<String>,
    pub block_line_class: &'static str,
    pub can_submit: bool,
    pub button_label: String,
    pub shows_after_add: bool,
    pub trust_explanation: Option<String>,
    pub shows_trust_button: bool,
    pub preview_rows: Vec<McpAddPreviewRow>,
    pub field_ids: Vec<String>,
    pub secret_labels: Vec<String>,
}

/// One row of the preview grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddPreviewRow {
    pub label: String,
    pub tone: &'static str,
    pub mono: bool,
    pub text: Option<String>,
    /// Header or environment names, with "Values are not shown here."
    pub names: Option<Vec<String>>,
    pub warning: Option<String>,
    pub chips: Vec<String>,
}

/// The pane's props, as its decisions need them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpAddServerProps {
    pub cwd: Option<String>,
    pub text: String,
    pub raw_pi: bool,
    pub draft_name: Option<String>,
    pub busy: bool,
    pub controls_busy: bool,
    pub failure: Option<McpActionFailure>,
    /// `onTrustProject` is set.
    pub on_trust_project: bool,
}

/// The resolved view.
pub fn mcp_add_server_view(analysis: &McpAddAnalysis, props: &McpAddServerProps) -> McpAddServerView {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    let server_name = analysis.server.as_ref().map(|server| server.name.as_str());
    // The paste's secrets that can be read from a variable have their own rows
    // below, which say it.
    let all_notes: Vec<McpImportNote> = analysis
        .server
        .as_ref()
        .map(|server| {
            let mut notes = server.notes.clone();
            notes.extend(analysis.notes.clone());
            notes
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|note| {
            note.code != "literal-secret"
                || !note
                    .param("field")
                    .map(|field| analysis.paste_secrets.iter().any(|label| label == field))
                    .unwrap_or(false)
        })
        .collect();
    let edited = name_edited(props.draft_name.as_deref(), server_name);
    let (name_notes, notes) = if edited { (Vec::new(), all_notes.clone()) } else { split_name_notes(&all_notes) };
    let fields = analysis.server.as_ref().map(|server| server.fields.clone()).unwrap_or_default();
    let can_submit = !props.busy && !props.controls_busy && analysis.submit_block.is_none();
    // Project picked, then blocked (a secret typed since) is said here too.
    let own_block_line = analysis.submit_block.as_ref().and_then(|block| {
        if !props.text.trim().is_empty() || block.kind() == "mcp-off" {
            Some(submit_block_text(block, &fields))
        } else {
            None
        }
    });
    let trustable = matches!(
        analysis.project_block,
        Some(McpAddProjectBlock::ProjectUntrusted { trustable: true })
    ) && props.on_trust_project;
    let trust_explanation = if analysis.trust_folder {
        analysis.project_folder.as_ref().map(|folder| {
            interpolate_message(
                message(ADD_TRUST_EXPLAIN_KEY).unwrap_or(ADD_TRUST_EXPLAIN_KEY),
                &[("path", &display_mcp_path(folder))],
            )
        })
    } else {
        None
    };
    let button_label = if props.busy {
        text(ADD_ADDING_KEY)
    } else if analysis.trust_folder {
        text(ADD_BUTTON_TRUST_KEY)
    } else {
        text(ADD_BUTTON_KEY)
    };
    let preview_rows = analysis.preview.as_ref().map(preview_rows).unwrap_or_default();
    let block_line_class = match analysis.submit_block.as_ref().map(McpAddSubmitBlock::kind) {
        Some("scope") => WARNING_LINE_CLASS,
        _ => DIM_LINE_CLASS,
    };
    McpAddServerView {
        title: text(ADD_TITLE_KEY),
        catalogs: MCP_CATALOGS.to_vec(),
        input_label: text(ADD_INPUT_LABEL_KEY),
        placeholder: text(ADD_PLACEHOLDER_KEY),
        // Only while the box is empty: clicking one replaces the paste.
        examples: if props.text.trim().is_empty() {
            super::mcp_add_helpers::MCP_ADD_EXAMPLES
                .iter()
                .map(|(source, example)| {
                    let key = mcp_import_source_key(source).unwrap_or("mcp.add.source.url");
                    (message(key).unwrap_or(key).to_string(), example.to_string())
                })
                .collect()
        } else {
            Vec::new()
        },
        shows_raw_pi: analysis.offers_raw_pi,
        shows_server_picker: analysis.parsed_ok && analysis.servers.len() > 1,
        shows_name_field: analysis.server.is_some(),
        name_notes: mcp_import_note_lines(&name_notes, &fields),
        parse_notes: if !analysis.parsed_ok && !props.text.trim().is_empty() {
            mcp_import_note_lines(&analysis.notes, &[])
        } else {
            Vec::new()
        },
        notes: mcp_import_note_lines(&notes, &fields),
        own_block_line,
        block_line_class,
        can_submit,
        button_label,
        shows_after_add: analysis.server.is_some() && analysis.submit_block.is_none(),
        trust_explanation,
        shows_trust_button: trustable,
        preview_rows,
        field_ids: fields.iter().map(|field| field.id.clone()).collect(),
        secret_labels: analysis.paste_secrets.clone(),
    }
}

/// The preview's rows: the transport, the URL or command line, the working
/// directory, the names, the shell commands and the host variables.
pub fn preview_rows(preview: &McpAddPreview) -> Vec<McpAddPreviewRow> {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    let http = preview.transport == "http";
    let mut rows = Vec::new();
    let source_key = mcp_import_source_key(&preview.source).unwrap_or("mcp.add.source.url");
    rows.push(McpAddPreviewRow {
        label: text(ADD_READ_AS_KEY),
        tone: "",
        mono: false,
        text: Some(if preview.source == "url" { "URL".to_string() } else { message(source_key).unwrap_or(source_key).to_string() }),
        names: None,
        warning: None,
        chips: Vec::new(),
    });
    let transport_key = format!("mcp.transport.{}", preview.transport);
    rows.push(McpAddPreviewRow {
        label: "Transport".to_string(),
        tone: "",
        mono: false,
        text: Some(message(&transport_key).unwrap_or(&transport_key).to_string()),
        names: None,
        warning: None,
        chips: Vec::new(),
    });
    rows.push(McpAddPreviewRow {
        label: text(if http { "mcp.detail.url" } else { "mcp.detail.command" }),
        tone: "plain",
        mono: true,
        text: Some(preview.target.clone()),
        names: None,
        warning: None,
        chips: Vec::new(),
    });
    if !http {
        if let Some(cwd) = &preview.cwd {
            rows.push(McpAddPreviewRow {
                label: text("mcp.detail.cwd"),
                tone: "",
                mono: true,
                text: Some(cwd.clone()),
                names: None,
                warning: None,
                chips: Vec::new(),
            });
        }
    }
    let names = if http { &preview.header_names } else { &preview.env_names };
    if !names.is_empty() {
        rows.push(McpAddPreviewRow {
            label: text(if http { "mcp.detail.headers" } else { "mcp.detail.env" }),
            tone: "",
            mono: false,
            text: None,
            names: Some(names.iter().map(|name| reveal_hidden_characters(name)).collect()),
            warning: None,
            chips: Vec::new(),
        });
    }
    if !preview.command_fields.is_empty() {
        rows.push(McpAddPreviewRow {
            label: text("mcp.detail.shellCommands"),
            tone: "plain",
            mono: false,
            text: None,
            names: None,
            warning: Some(text(COMMAND_FIELDS_KEY)),
            chips: preview
                .command_fields
                .iter()
                .map(|field| reveal_hidden_characters(&field.label))
                .collect(),
        });
    }
    if !preview.variable_references.is_empty() {
        rows.push(McpAddPreviewRow {
            label: text("mcp.detail.variables"),
            tone: "plain",
            mono: false,
            text: None,
            names: None,
            warning: Some(text(if http { SENDS_VARIABLES_KEY } else { PASSES_VARIABLES_KEY })),
            chips: preview
                .variable_references
                .iter()
                .map(|(variable, field)| {
                    interpolate_message(
                        message(VARIABLE_IN_KEY).unwrap_or(VARIABLE_IN_KEY),
                        &[
                            ("variable", &reveal_hidden_characters(variable)),
                            ("field", &reveal_hidden_characters(&field.label)),
                        ],
                    )
                })
                .collect(),
        });
    }
    rows
}

/// The preview's two closing lines.
pub fn preview_lines(preview: &McpAddPreview) -> Vec<(&'static str, String)> {
    let mut lines = Vec::new();
    if preview.unfilled {
        lines.push((DIM_LINE_CLASS, message(ADD_PREVIEW_UNFILLED_KEY).unwrap_or(ADD_PREVIEW_UNFILLED_KEY).to_string()));
    }
    if preview.masked {
        lines.push((DIM_LINE_CLASS, message(MASKED_KEY).unwrap_or(MASKED_KEY).to_string()));
    }
    lines
}

/// The names row's own line: their values are never shown.
pub fn names_hidden_line() -> &'static str {
    VALUES_HIDDEN_KEY
}

/// One value the paste left to fill in, as the pane draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddFieldInputView {
    pub label: String,
    pub class: &'static str,
    pub input_type: &'static str,
    pub value: String,
    /// The variable box, when the field may be answered with one.
    pub reference: Option<String>,
    pub placeholder: Option<String>,
    pub choose_option: Option<String>,
    pub options: Vec<String>,
    /// Why it is asked for.
    pub reason: Option<String>,
    pub description: Option<String>,
    pub optional_line: Option<String>,
    /// What is stored around the value.
    pub stored_as: Option<String>,
    pub stored_line: Option<String>,
    pub takes_variable: bool,
    pub use_variable: bool,
    pub problem: Option<String>,
    pub invalid: bool,
}

/// The suggested variable's fallback placeholder, per kind of box.
pub const FIELD_VARIABLE_PLACEHOLDER: &str = "GITHUB_TOKEN";
pub const SECRET_VARIABLE_PLACEHOLDER: &str = "API_TOKEN";

/// The parts of a field `McpImportField` carries in pi-web but not in the Rust
/// type yet: why it is asked for, its placeholder and its description.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpAddFieldExtras {
    pub reason: Option<String>,
    pub placeholder: Option<String>,
    pub description: Option<String>,
}

pub fn mcp_add_field_input_view(
    field: &McpImportField,
    fields: &[McpImportField],
    value: Option<&str>,
    reference: Option<&str>,
    suggested_name: Option<&str>,
    problem: Option<&McpImportNote>,
    extras: &McpAddFieldExtras,
) -> McpAddFieldInputView {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    let takes_variable = super::mcp_add_helpers::mcp_field_takes_variable(field);
    let uses_variable = takes_variable && reference.is_some();
    let label = reveal_hidden_characters(&field.label);
    let value = value.or(field.default_value.as_deref()).unwrap_or("").to_string();
    let reason = extras
        .reason
        .as_deref()
        .and_then(mcp_import_field_reason_key)
        .and_then(|key| message(key).map(str::to_string));
    let optional_header = if field.optional { super::mcp_add_helpers::mcp_field_optional_header(field) } else { None };
    let slot = format!("\u{2039}{}\u{203a}", text(ADD_FIELD_SLOT_KEY));
    let stored_as = if uses_variable {
        match (reference, problem.is_none()) {
            (Some(reference), true) => {
                let slot = format!("${{{}}}", reference);
                super::mcp_add_helpers::mcp_field_stored_as(field, fields, &slot, true)
            }
            _ => None,
        }
    } else {
        super::mcp_add_helpers::mcp_field_stored_as(field, fields, &slot, false)
    };
    let stored_line = if uses_variable {
        Some(match &stored_as {
            Some(value) => interpolate_message(message(ADD_FIELD_STORED_AS_VARIABLE_KEY).unwrap_or(ADD_FIELD_STORED_AS_VARIABLE_KEY), &[("value", value)]),
            None => text(ADD_FIELD_VARIABLE_HINT_KEY),
        })
    } else {
        stored_as
            .as_ref()
            .map(|value| interpolate_message(message(ADD_FIELD_STORED_AS_KEY).unwrap_or(ADD_FIELD_STORED_AS_KEY), &[("value", value)]))
    };
    let optional_line = if uses_variable || !field.optional {
        None
    } else {
        Some(match &optional_header {
            Some(name) => interpolate_message(
                message(ADD_FIELD_OPTIONAL_HEADER_KEY).unwrap_or(ADD_FIELD_OPTIONAL_HEADER_KEY),
                &[("name", &reveal_hidden_characters(name))],
            ),
            None => text(ADD_FIELD_OPTIONAL_KEY),
        })
    };
    McpAddFieldInputView {
        label: label.clone(),
        class: ADD_INPUT_CLASS,
        input_type: if uses_variable {
            "text"
        } else if field.kind == "select" {
            "select"
        } else if field.kind == "password" {
            "password"
        } else {
            "text"
        },
        value: value.clone(),
        reference: if uses_variable { reference.map(str::to_string) } else { None },
        placeholder: if uses_variable {
            Some(suggested_name.unwrap_or(FIELD_VARIABLE_PLACEHOLDER).to_string())
        } else {
            extras.placeholder.clone().map(|text| reveal_hidden_characters(&text))
        },
        choose_option: if field.kind == "select" && !field.options.iter().any(|option| *option == value) {
            Some(text(ADD_FIELD_CHOOSE_KEY))
        } else {
            None
        },
        options: field.options.iter().map(|option| reveal_hidden_characters(option)).collect(),
        reason,
        description: extras.description.clone().map(|text| reveal_hidden_characters(&text)),
        optional_line,
        stored_as,
        stored_line,
        takes_variable,
        use_variable: uses_variable,
        problem: problem.map(|problem| mcp_import_note_text(problem, std::slice::from_ref(field))),
        invalid: problem.is_some(),
    }
}

/// One of the paste's own literal secrets, as the pane draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddSecretInputView {
    pub shown: String,
    pub holds_line: String,
    pub use_variable: bool,
    pub variable_label: Option<String>,
    pub reference: Option<String>,
    pub placeholder: Option<String>,
    pub stored_line: String,
    pub problem: Option<String>,
    pub invalid: bool,
}

pub fn mcp_add_secret_input_view(
    label: &str,
    reference: Option<&str>,
    suggested_name: Option<&str>,
    stored: Option<&str>,
    problem: Option<&McpImportNote>,
) -> McpAddSecretInputView {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    let uses_variable = reference.is_some();
    let shown = reveal_hidden_characters(label);
    McpAddSecretInputView {
        shown: shown.clone(),
        holds_line: text(ADD_SECRET_HOLDS_KEY),
        use_variable: uses_variable,
        variable_label: uses_variable.then(|| {
            interpolate_message(
                message(ADD_FIELD_VARIABLE_NAME_KEY).unwrap_or(ADD_FIELD_VARIABLE_NAME_KEY),
                &[("field", &shown)],
            )
        }),
        reference: reference.map(str::to_string),
        placeholder: uses_variable.then(|| suggested_name.unwrap_or(SECRET_VARIABLE_PLACEHOLDER).to_string()),
        stored_line: if uses_variable {
            match stored {
                Some(stored) => interpolate_message(
                    message(ADD_SECRET_STORED_AS_KEY).unwrap_or(ADD_SECRET_STORED_AS_KEY),
                    &[("value", &reveal_hidden_characters(stored))],
                ),
                None => text(ADD_FIELD_VARIABLE_HINT_KEY),
            }
        } else {
            text(ADD_SECRET_AS_PASTED_KEY)
        },
        problem: problem.map(|problem| mcp_import_note_text(problem, &[])),
        invalid: problem.is_some(),
    }
}

/// The refusal block: what it says, and the two optional answers under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddFailureView {
    pub text: String,
    pub trust_kept: Option<String>,
    pub notes: Vec<McpImportNoteLine>,
    pub use_name: Option<String>,
    pub host_env_body: Option<String>,
    pub host_env_confirm: Option<String>,
}

pub fn mcp_add_failure_view(
    failure: &McpActionFailure,
    fields: &[McpImportField],
    submit_block_kind: Option<&str>,
    cwd: Option<&str>,
    busy: bool,
    controls_busy: bool,
) -> McpAddFailureView {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    let trust_kept = failure.trust_kept.then(|| {
        let folder = failure
            .path
            .clone()
            .or_else(|| cwd.map(str::to_string))
            .unwrap_or_default();
        interpolate_message(message(ADD_TRUST_KEPT_KEY).unwrap_or(ADD_TRUST_KEPT_KEY), &[("folder", &display_mcp_path(&folder))])
    });
    let use_name = if failure.reason.as_deref() == Some("name-taken") && submit_block_kind != Some("name-taken") {
        failure.suggested_name.as_ref().map(|name| {
            interpolate_message(
                message(ADD_USE_NAME_KEY).unwrap_or(ADD_USE_NAME_KEY),
                &[("name", &reveal_hidden_characters(name))],
            )
        })
    } else {
        None
    };
    let (host_env_body, host_env_confirm) = match (&failure.names, failure.reason.as_deref()) {
        (Some(names), Some("host-env-confirm")) if !names.is_empty() => {
            let list = names.iter().map(|name| reveal_hidden_characters(name)).collect::<Vec<_>>().join(", ");
            (
                Some(interpolate_message(message(ADD_HOST_ENV_BODY_KEY).unwrap_or(ADD_HOST_ENV_BODY_KEY), &[("names", &list)])),
                // The button is drawn but disabled while a change is on its way.
                Some(if busy || controls_busy { String::new() } else { text(ADD_HOST_ENV_CONFIRM_KEY) }),
            )
        }
        _ => (None, None),
    };
    McpAddFailureView {
        text: format!(
            "{} {}",
            text(ADD_FAILED_KEY),
            failure_text(failure)
        ),
        trust_kept,
        notes: failure.notes.as_deref().map(|notes| {
            mcp_import_note_lines(
                &notes.iter().map(|code| McpImportNote::new(code)).collect::<Vec<_>>(),
                fields,
            )
        }).unwrap_or_default(),
        use_name,
        host_env_body,
        host_env_confirm,
    }
}

/// The scope switch's two options: Project says why it is unavailable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeOption {
    pub value: McpScope,
    pub label: String,
    pub disabled: bool,
}

pub fn scope_options(analysis: &McpAddAnalysis) -> Vec<ScopeOption> {
    vec![
        ScopeOption {
            value: McpScope::Global,
            label: message(scope_label_key("global")).unwrap_or("Global").to_string(),
            disabled: false,
        },
        ScopeOption {
            value: McpScope::Project,
            label: message(scope_label_key("project")).unwrap_or("Project").to_string(),
            disabled: analysis.project_block.is_some() && analysis.scope != McpScope::Project,
        },
    ]
}

/// The scope switch's own line: why Project is unavailable.
pub fn project_block_line(analysis: &McpAddAnalysis) -> Option<String> {
    analysis.project_block.as_ref().map(mcp_add_project_block_text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    fn sample_analysis() -> McpAddAnalysis {
        McpAddAnalysis {
            parsed_ok: true,
            servers: vec!["github".to_string()],
            server: Some(McpAddServerPreview { name: "github".to_string(), fields: Vec::new(), notes: Vec::new() }),
            name: "github".to_string(),
            scope: McpScope::Global,
            ..McpAddAnalysis::default()
        }
    }

    #[test]
    fn mcp_add_server_matches_source() {
        assert_eq!(MCP_ADD_SERVER_COMPONENT, "McpAddServer");
        assert_eq!(MCP_CATALOGS.len(), 5);
        assert_eq!(MCP_CATALOGS[0], ("https://glama.ai/mcp/servers", "glama.ai"));
        assert_eq!(MCP_CATALOGS[3].1, "MCP Registry");
        assert_eq!(mcp_catalog_labels().len(), 5);
        assert_eq!(NAME_NOTE_CODES.len(), 4);
        assert_eq!(message(ADD_TITLE_KEY), Some("Add MCP"));
        assert_eq!(message(ADD_BUTTON_KEY), Some("Add"));
        assert_eq!(message(ADD_BUTTON_TRUST_KEY), Some("Add and trust this folder"));
        assert_eq!(message(ADD_ADDING_KEY), Some("Adding…"));
        assert_eq!(message(ADD_NAME_TAKEN_KEY), Some("{path} already has a server named {name}."));
        assert_eq!(message(ADD_USE_NAME_KEY), Some("Use {name}"));
        assert_eq!(message(ADD_AFTER_ADD_KEY), Some("Adding tests the connection once."));
        assert_eq!(message(ADD_FIELD_SLOT_KEY), Some("your value"));
        assert_eq!(ADD_SOURCE_INPUT_ID, "mcp-add-source");
    }

    #[test]
    fn name_notes_split_and_hide_once_edited() {
        let notes = vec![
            McpImportNote::new("name-sanitized"),
            McpImportNote::new("literal-secret"),
            McpImportNote::new("sse-transport"),
        ];
        let (name_notes, rest) = split_name_notes(&notes);
        assert_eq!(name_notes.len(), 1);
        assert_eq!(name_notes[0].code, "name-sanitized");
        assert_eq!(rest.len(), 2);
        assert!(!name_edited(None, Some("github")));
        assert!(!name_edited(Some("github"), Some("github")));
        assert!(name_edited(Some("mine"), Some("github")));
        assert!(name_edited(Some("mine"), None));
    }

    #[test]
    fn why_add_waits() {
        let fields = Vec::new();
        assert_eq!(submit_block_text(&McpAddSubmitBlock::McpOff, &fields), "MCP is off on this Pi Web server, so it changes no server.");
        assert_eq!(
            submit_block_text(&McpAddSubmitBlock::Nothing, &fields),
            "Nothing to add yet: the paste holds no server pi can use."
        );
        assert_eq!(
            submit_block_text(&McpAddSubmitBlock::NameInvalid, &fields),
            "A server name uses letters, digits, _ and - only."
        );
        assert_eq!(
            submit_block_text(
                &McpAddSubmitBlock::NameTaken {
                    name: "github".into(),
                    suggested_name: "github-2".into(),
                    path: Some("/home/ada/.pi/mcp.json".into())
                },
                &fields
            ),
            "/home/ada/.pi/mcp.json already has a server named github."
        );
        assert_eq!(
            submit_block_text(&McpAddSubmitBlock::Fields { fields: vec!["Token".into(), "URL".into()] }, &fields),
            "Fill in Token, URL first."
        );
        assert_eq!(
            submit_block_text(&McpAddSubmitBlock::FieldInvalid { fields: vec!["Token".into()] }, &fields),
            "Correct Token first."
        );
        assert_eq!(
            submit_block_text(&McpAddSubmitBlock::WebPassword, &fields),
            "It references PI_WEB_PASSWORD, so Pi Web does not add it."
        );
        assert_eq!(
            submit_block_text(&McpAddSubmitBlock::Scope { block: McpAddProjectBlock::NoProject }, &fields),
            "Open a project to add a server to its .pi/mcp.json."
        );
        assert_eq!(
            submit_block_text(
                &McpAddSubmitBlock::Scope {
                    block: McpAddProjectBlock::Secret { fields: vec!["headers.Authorization".into()], fixed: false }
                },
                &fields
            ),
            message(ADD_PROJECT_SECRET_KEY).unwrap()
        );
        assert_eq!(submit_block_text(&McpAddSubmitBlock::ConfigInvalid, &fields).starts_with("pi would refuse it:"), true);
    }

    #[test]
    fn refusals_are_worded_as_an_add() {
        let failure = McpActionFailure { reason: Some("server-invalid".into()), error: "url: missing".into(), ..McpActionFailure::default() };
        assert_eq!(failure_text(&failure), "pi refuses it as filled in: url: missing");
        let failure = McpActionFailure { reason: Some("web-password".into()), error: String::new(), ..McpActionFailure::default() };
        assert_eq!(failure_text(&failure), "It references PI_WEB_PASSWORD, so Pi Web does not add it.");
        // The generic table for other reasons, the raw error for none.
        let failure = McpActionFailure { reason: Some("mcp-off".into()), ..McpActionFailure::default() };
        assert_eq!(failure_text(&failure), "MCP is off on this Pi Web server, so it changes no server.");
        let failure = McpActionFailure { error: "network down".into(), ..McpActionFailure::default() };
        assert_eq!(failure_text(&failure), "network down");
        let failure = McpActionFailure { timed_out: true, ..McpActionFailure::default() };
        assert_eq!(failure_text(&failure), message(ADD_ACTION_TIMED_OUT_KEY).unwrap());
        // A name that is taken names the file it is in.
        let failure = McpActionFailure {
            reason: Some("name-taken".into()),
            name: Some("github".into()),
            path: None,
            ..McpActionFailure::default()
        };
        assert_eq!(failure_text(&failure), "mcp.json already has a server named github.");
    }

    #[test]
    fn the_target_file() {
        let files = vec![McpAddFileInfo { scope: Some(McpScope::Global), path: "/home/ada/.pi/mcp.json".into(), problems: Vec::new() }];
        assert_eq!(target_file(&files, McpScope::Global, None), "/home/ada/.pi/mcp.json");
        // No project file listed: the project's own path, without a trailing slash.
        assert_eq!(target_file(&files, McpScope::Project, Some("/work/repo/")), "/work/repo/.pi/mcp.json");
        assert_eq!(target_file(&files, McpScope::Project, None), "mcp.json");
    }

    #[test]
    fn the_view_before_anything_is_typed() {
        let view = mcp_add_server_view(&McpAddAnalysis::default(), &McpAddServerProps::default());
        assert_eq!(view.title, "Add MCP");
        assert_eq!(view.catalogs.len(), 5);
        assert!(view.can_submit);
        assert_eq!(view.button_label, "Add");
        // The examples show only while the box is empty.
        assert!(!view.examples.is_empty());
        assert!(view.parse_notes.is_empty());
        assert!(view.notes.is_empty());
        assert!(view.own_block_line.is_none());
        assert!(!view.shows_name_field);

        let typed = mcp_add_server_view(&McpAddAnalysis::default(), &McpAddServerProps { text: "npx -y x".into(), ..McpAddServerProps::default() });
        assert!(typed.examples.is_empty());
    }

    #[test]
    fn the_view_of_a_read_paste() {
        let mut analysis = sample_analysis();
        analysis.preview = Some(McpAddPreview {
            source: "url".into(),
            transport: "http".into(),
            target: "https://mcp.example.com/mcp".into(),
            cwd: None,
            header_names: vec!["Authorization".into()],
            env_names: Vec::new(),
            command_fields: Vec::new(),
            variable_references: Vec::new(),
            unfilled: true,
            masked: true,
        });
        analysis.trust_folder = true;
        analysis.project_folder = Some("/work/repo".into());
        analysis.scope = McpScope::Project;
        let view = mcp_add_server_view(&analysis, &McpAddServerProps { cwd: Some("/work/repo".into()), ..McpAddServerProps::default() });
        assert!(view.shows_name_field);
        assert!(!view.shows_server_picker);
        assert!(view.shows_after_add);
        // A fresh folder trusted in the same step says so on the button.
        assert_eq!(view.button_label, "Add and trust this folder");
        assert!(view.trust_explanation.unwrap().contains("/work/repo"));
        // Preview rows: read as, transport, URL, headers.
        assert_eq!(view.preview_rows.len(), 4);
        assert_eq!(view.preview_rows[0].text.as_deref(), Some("URL"));
        assert_eq!(view.preview_rows[1].text.as_deref(), Some("HTTP"));
        assert_eq!(view.preview_rows[2].label, "URL");
        assert_eq!(view.preview_rows[2].tone, "plain");
        assert_eq!(view.preview_rows[3].label, "Headers");
        assert_eq!(view.preview_rows[3].names.as_deref(), Some(&["Authorization".to_string()][..]));
        let lines = preview_lines(analysis.preview.as_ref().unwrap());
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].1, "Values still to fill in show what the paste holds there.");
        assert_eq!(names_hidden_line(), "mcp.detail.valuesHidden");
    }

    #[test]
    fn a_block_sits_under_the_button() {
        let mut analysis = sample_analysis();
        analysis.submit_block = Some(McpAddSubmitBlock::Fields { fields: vec!["Token".into()] });
        let view = mcp_add_server_view(&analysis, &McpAddServerProps { text: "https://x".into(), ..McpAddServerProps::default() });
        assert!(!view.can_submit);
        assert_eq!(view.own_block_line.as_deref(), Some("Fill in Token first."));
        assert_eq!(view.block_line_class, DIM_LINE_CLASS);
        assert!(!view.shows_after_add);

        // A scope block is a warning.
        analysis.submit_block = Some(McpAddSubmitBlock::Scope { block: McpAddProjectBlock::NoProject });
        let view = mcp_add_server_view(&analysis, &McpAddServerProps { text: "https://x".into(), ..McpAddServerProps::default() });
        assert_eq!(view.block_line_class, WARNING_LINE_CLASS);

        // With nothing typed, only MCP off is said.
        let mut analysis = sample_analysis();
        analysis.submit_block = Some(McpAddSubmitBlock::Nothing);
        let view = mcp_add_server_view(&analysis, &McpAddServerProps::default());
        assert!(view.own_block_line.is_none());
        analysis.submit_block = Some(McpAddSubmitBlock::McpOff);
        let view = mcp_add_server_view(&analysis, &McpAddServerProps::default());
        assert!(view.own_block_line.is_some());

        // Busy: the button says so, and Add waits.
        let view = mcp_add_server_view(&sample_analysis(), &McpAddServerProps { busy: true, ..McpAddServerProps::default() });
        assert_eq!(view.button_label, "Adding…");
        assert!(!view.can_submit);
    }

    #[test]
    fn the_trust_button_needs_a_trustable_folder() {
        let mut analysis = sample_analysis();
        analysis.project_block = Some(McpAddProjectBlock::ProjectUntrusted { trustable: true });
        let view = mcp_add_server_view(&analysis, &McpAddServerProps { on_trust_project: true, ..McpAddServerProps::default() });
        assert!(view.shows_trust_button);
        let view = mcp_add_server_view(&analysis, &McpAddServerProps { on_trust_project: false, ..McpAddServerProps::default() });
        assert!(!view.shows_trust_button);
        analysis.project_block = Some(McpAddProjectBlock::ProjectUntrusted { trustable: false });
        let view = mcp_add_server_view(&analysis, &McpAddServerProps { on_trust_project: true, ..McpAddServerProps::default() });
        assert!(!view.shows_trust_button);
        assert_eq!(
            project_block_line(&analysis).as_deref(),
            message("mcp.add.projectBlocked.project-untrusted")
        );
        let options = scope_options(&analysis);
        assert_eq!(options.len(), 2);
        assert!(!options[0].disabled);
        assert!(options[1].disabled);
    }

    #[test]
    fn a_field_box_and_a_secret_box() {
        let field = McpImportField {
            id: "token".into(),
            kind: "password".into(),
            label: "Access token".into(),
            targets: vec![super::super::mcp_add_helpers::McpImportFieldTarget {
                path: vec!["headers".into(), "Authorization".into()],
                parts: vec![
                    super::super::mcp_add_helpers::McpFieldPart::Str("Bearer ".into()),
                    super::super::mcp_add_helpers::McpFieldPart::Field("token".into()),
                ],
                encoding: None,
            }],
            optional: false,
            default_value: None,
            options: Vec::new(),
        };
        let extras = McpAddFieldExtras { reason: Some("input".into()), ..McpAddFieldExtras::default() };
        let view = mcp_add_field_input_view(&field, std::slice::from_ref(&field), None, None, Some("API_TOKEN"), None, &extras);
        assert_eq!(view.reason.as_deref(), Some("The config asks for this when it is installed."));
        assert_eq!(view.label, "Access token");
        assert_eq!(view.input_type, "password");
        assert!(view.takes_variable);
        assert!(!view.use_variable);
        assert_eq!(view.value, "");
        // Stored as `Bearer ‹your value›`.
        assert_eq!(view.stored_line.as_deref(), Some("Stored as Bearer ‹your value›."));
        assert!(view.optional_line.is_none());

        // Answered with a variable: the box is the variable's name.
        let view = mcp_add_field_input_view(&field, std::slice::from_ref(&field), None, Some("API_TOKEN"), Some("API_TOKEN"), None, &extras);
        assert_eq!(view.input_type, "text");
        assert!(view.use_variable);
        assert_eq!(view.reference.as_deref(), Some("API_TOKEN"));
        assert_eq!(view.placeholder.as_deref(), Some("API_TOKEN"));
        assert_eq!(
            view.stored_line.as_deref(),
            Some("Stored as Bearer ${API_TOKEN}: pi reads the variable each time it connects, and the value stays out of mcp.json.")
        );

        let problem = McpImportNote::new("field-reference-invalid").with_param("problem", "missing").with_param("field", "token");
        let view = mcp_add_field_input_view(&field, std::slice::from_ref(&field), None, Some("API_TOKEN"), None, Some(&problem), &extras);
        assert!(view.invalid);
        assert!(view.problem.unwrap().contains("Access token"));

        let secret = mcp_add_secret_input_view("headers.Authorization", None, Some("AUTH"), None, None);
        assert_eq!(secret.shown, "headers.Authorization");
        assert!(!secret.use_variable);
        assert!(secret.variable_label.is_none());
        assert_eq!(
            secret.stored_line,
            "Saved in mcp.json as pasted, so the server can be saved only in the global file."
        );
        let secret = mcp_add_secret_input_view("headers.Authorization", Some("AUTH"), Some("AUTH"), Some("Bearer ${AUTH}"), None);
        assert!(secret.use_variable);
        assert_eq!(secret.variable_label.as_deref(), Some("Variable for headers.Authorization"));
        assert_eq!(secret.placeholder.as_deref(), Some("AUTH"));
        assert!(secret.stored_line.starts_with("Stored as Bearer ${AUTH}"));
    }

    #[test]
    fn the_failure_block() {
        let failure = McpActionFailure {
            reason: Some("host-env-confirm".into()),
            names: Some(vec!["GITHUB_TOKEN".into()]),
            ..McpActionFailure::default()
        };
        let view = mcp_add_failure_view(&failure, &[], None, Some("/work/repo"), false, false);
        assert_eq!(view.text, format!("Not added: {}", failure_text(&failure)));
        assert!(view.host_env_body.unwrap().contains("GITHUB_TOKEN"));
        assert_eq!(view.host_env_confirm.as_deref(), Some("Add and send these values"));
        // A change on its way disables the confirmation.
        let view = mcp_add_failure_view(&failure, &[], None, None, true, false);
        assert_eq!(view.host_env_confirm.as_deref(), Some(""));

        // Trust kept, and the free name to use.
        let failure = McpActionFailure {
            reason: Some("name-taken".into()),
            suggested_name: Some("github-2".into()),
            trust_kept: true,
            ..McpActionFailure::default()
        };
        let view = mcp_add_failure_view(&failure, &[], None, Some("/work/repo"), false, false);
        assert!(view.trust_kept.unwrap().contains("/work/repo"));
        assert_eq!(view.use_name.as_deref(), Some("Use github-2"));
        // The button is already offered under the name box then.
        let view = mcp_add_failure_view(&failure, &[], Some("name-taken"), None, false, false);
        assert!(view.use_name.is_none());
    }
}

#[cfg(test)]
mod mcp_add_server_depth_tests {
    use super::*;

    fn simple_field(kind: &str) -> McpImportField {
        McpImportField {
            id: "token".into(),
            kind: kind.into(),
            label: "Token".into(),
            targets: Vec::new(),
            optional: false,
            default_value: None,
            options: Vec::new(),
        }
    }

    #[test]
    fn catalogs_and_refusals_match_the_source() {
        assert_eq!(
            mcp_catalog_labels(),
            &["glama.ai", "smithery.ai", "mcp.so", "MCP Registry", "github.com/mcp"]
        );
        assert_eq!(MCP_CATALOGS.len(), 5);
        assert_eq!(mcp_add_refusal_key("server-invalid"), Some("mcp.add.refused.server-invalid"));
        assert_eq!(mcp_add_refusal_key("web-password"), Some("mcp.add.blocked.web-password"));
        assert_eq!(mcp_add_refusal_key("other"), None);
        assert_eq!(NAME_NOTE_CODES, ["name-derived", "name-sanitized", "name-deduplicated", "name-taken"]);
        assert_eq!(names_hidden_line(), "mcp.detail.valuesHidden");
    }

    #[test]
    fn name_editing_and_input_kinds() {
        assert!(!name_edited(None, Some("s")));
        assert!(name_edited(Some("typed"), Some("s")));
        assert!(!name_edited(Some("s"), Some("s")));
        assert!(name_edited(Some(""), None));

        let field = simple_field("password");
        let extras = McpAddFieldExtras::default();
        let typing = mcp_add_field_input_view(&field, &[field.clone()], None, None, None, None, &extras);
        assert_eq!(typing.input_type, "password");
        assert_eq!(typing.class, "mcp-add-input");
        assert_eq!(typing.label, "Token");
        assert!(!typing.takes_variable);

        let select = true;
        let _ = select;
        let mut kind = simple_field("select");
        kind.options = vec!["a".into(), "b".into()];
        let view = mcp_add_field_input_view(&kind, &[kind.clone()], Some("custom"), None, None, None, &extras);
        assert_eq!(view.input_type, "select");
        assert!(view.choose_option.is_some());
        assert_eq!(view.options, vec!["a".to_string(), "b".to_string()]);
    }
}
