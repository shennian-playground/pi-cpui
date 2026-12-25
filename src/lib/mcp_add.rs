//! Translated from pi-web `lib/mcp-add.ts`: what `POST /api/mcp { action: "add" }` checks
//! before it writes anything (ADR 0006, "Adding is one paste box").
//!
//! The browser sends the pasted text and the values it filled in, never a config: the text
//! is parsed again here by the same pure importer the panel previewed it with, so what is
//! written is what the importer makes of the text, escaping included, and the browser cannot
//! slip in a key the importer would have dropped.
//!
//! TODO(untranslated): `parseMcpImport()` / `fillMcpImportFields()` / `suggestFreeName()` —
//! they live in `lib/mcp-import.ts`, which this module keeps out of the crate's compile unit
//! by taking them as the `McpAddImporter` callbacks (one paste, one importer).

use crate::lib::mcp_config_values::{
    find_web_password_field, resolved_config_values, ConfigFieldKind, ConfigValue,
    McpConfigValueParsers,
};

pub const MODULE: &str = "lib/mcp-add.ts";

/// The largest paste the route reads; a whole `mcp.json` of many servers fits easily.
pub const MCP_ADD_MAX_TEXT: usize = 256 * 1024;

/// `MAX_FIELD_VALUE`: the longest value a field may carry.
pub const MAX_FIELD_VALUE: usize = 64 * 1024;
/// `MAX_FIELDS`: the most fields a request may fill in.
pub const MAX_FIELDS: usize = 200;
/// `MAX_FIELD_REFERENCE`: the longest variable name a field may point at.
pub const MAX_FIELD_REFERENCE: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpImportFieldValue {
    Text(String),
    Reference(String),
}

impl McpImportFieldValue {
    pub fn reference_name(&self) -> Option<&str> {
        match self {
            Self::Text(_) => None,
            Self::Reference(name) => Some(name),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpScope {
    Global,
    Project,
}

impl McpScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Project => "project",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpAddRequest {
    pub text: String,
    /// Field values by field id: the text, or `{ reference }` for a `${NAME}` instead.
    pub values: Vec<(String, McpImportFieldValue)>,
    /// The paste's own literal secrets to store as `${NAME}` instead, by label
    /// (`headers.Authorization`): the way into a project (ADR 0006).
    pub secret_references: Vec<(String, String)>,
    /// Which of the paste's servers, in the importer's order.
    pub server: usize,
    /// The name to save it under; the importer's name when absent.
    pub name: Option<String>,
    pub scope: McpScope,
    /// Take JSON values as pi syntax (`${VAR}`, `$$`, `!command` kept as written).
    pub raw_pi: bool,
    /// The host variables the user agreed to send (`host-env-confirm`).
    pub confirm_host_env: Vec<String>,
}

/// `McpRefusalReason` from `lib/api-types.ts`, as this route uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpRefusalReason {
    ImportFailed,
    InvalidRequest,
    NameInvalid,
    NameTaken,
    FieldsIncomplete,
    ServerInvalid,
    WebPassword,
    SecretGlobalOnly,
    HostEnvConfirm,
}

impl McpRefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ImportFailed => "import-failed",
            Self::InvalidRequest => "invalid-request",
            Self::NameInvalid => "name-invalid",
            Self::NameTaken => "name-taken",
            Self::FieldsIncomplete => "fields-incomplete",
            Self::ServerInvalid => "server-invalid",
            Self::WebPassword => "web-password",
            Self::SecretGlobalOnly => "secret-global-only",
            Self::HostEnvConfirm => "host-env-confirm",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpAddRefusal {
    pub status: u16,
    pub reason: McpRefusalReason,
    pub error: String,
    pub name: Option<String>,
    pub suggested_name: Option<String>,
    pub notes: Vec<String>,
    pub names: Vec<String>,
    pub fields: Vec<String>,
}

impl McpAddRefusal {
    fn new(status: u16, reason: McpRefusalReason, error: String) -> Self {
        Self {
            status,
            reason,
            error,
            name: None,
            suggested_name: None,
            notes: Vec::new(),
            names: Vec::new(),
            fields: Vec::new(),
        }
    }

    fn with_name(mut self, name: &str) -> Self {
        self.name = Some(name.to_string());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpAddPrepared {
    pub name: String,
    /// The entry to write: the importer's fresh object with the values filled in.
    pub entry: ConfigValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum McpAddOutcome {
    Prepared(McpAddPrepared),
    Refused(McpAddRefusal),
}

/// A server as the importer parsed it.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedServer {
    pub name: String,
    pub raw_pi: bool,
    pub config: ConfigValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedPaste {
    pub servers: Vec<ParsedServer>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilledEntry {
    pub config: ConfigValue,
    /// The fields that hold a literal secret, by path (`headers.Authorization`).
    pub secret_paths: Vec<String>,
}

/// The importer's functions, and the SDK's validator and value parsers.
pub struct McpAddImporter<'a> {
    /// `parseMcpImport(text, { rawPi, takenNames })`: `Err(notes)` is a paste it could not read.
    pub parse: &'a dyn Fn(&str, bool, &[String]) -> Result<ParsedPaste, Vec<String>>,
    /// `fillMcpImportFields(server, values, secretReferences)`.
    pub fill: &'a dyn Fn(
        &ParsedServer,
        &[(String, McpImportFieldValue)],
        &[(String, String)],
    ) -> Result<FilledEntry, Vec<String>>,
    /// `isValidServerName()`.
    pub is_valid_server_name: &'a dyn Fn(&str) -> bool,
    /// `suggestFreeName()`.
    pub suggest_free_name: &'a dyn Fn(&str, &[String]) -> String,
    /// `validateMcpServerConfig()`: `Err(message)` is the validator's refusal.
    pub validate: &'a dyn Fn(&str, &ConfigValue) -> Result<ConfigValue, String>,
    /// `getConfigValueEnvVarNames()`.
    pub get_env_var_names: &'a dyn Fn(&str) -> Vec<String>,
    /// `isCommandConfigValue()`.
    pub is_command_config_value: &'a dyn Fn(&str) -> bool,
}

/// Reads the request's `values`: field ids to text, or to `{ reference: NAME }`; anything
/// else is not a request.
pub fn read_mcp_add_values(
    value: Option<&ConfigValue>,
) -> Option<Vec<(String, McpImportFieldValue)>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    let entries = value.as_object()?;
    if entries.len() > MAX_FIELDS {
        return None;
    }
    let mut values = Vec::new();
    for (id, given) in entries {
        match given {
            ConfigValue::String(text) => {
                if text.len() > MAX_FIELD_VALUE {
                    return None;
                }
                values.push((id.clone(), McpImportFieldValue::Text(text.clone())));
            }
            ConfigValue::Object(_) => {
                let reference = given.get("reference").and_then(|value| value.as_str())?;
                if reference.len() > MAX_FIELD_REFERENCE {
                    return None;
                }
                values.push((
                    id.clone(),
                    McpImportFieldValue::Reference(reference.to_string()),
                ));
            }
            _ => return None,
        }
    }
    Some(values)
}

/// Reads the request's `secretReferences`: secret labels to the variable names typed for
/// them; anything else is not a request.
pub fn read_mcp_add_secret_references(
    value: Option<&ConfigValue>,
) -> Option<Vec<(String, String)>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    let entries = value.as_object()?;
    if entries.len() > MAX_FIELDS {
        return None;
    }
    let mut references = Vec::new();
    for (label, name) in entries {
        let name = name.as_str()?;
        if name.len() > MAX_FIELD_REFERENCE {
            return None;
        }
        references.push((label.clone(), name.to_string()));
    }
    Some(references)
}

/// The host variables the user chose by name, for a field or for one of the paste's secrets.
fn chosen_variable_names(request: &McpAddRequest) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (_, value) in &request.values {
        if let McpImportFieldValue::Reference(name) = value {
            let name = name.trim().to_string();
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    for (_, name) in &request.secret_references {
        let name = name.trim().to_string();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The variables of the Pi Web host a server would be sent: the `${NAME}` / `$NAME`
/// references in an HTTP entry's header values and `oauth.clientSecret`, which pi resolves
/// from the whole `process.env` of the process connecting it, for those names set there. A
/// stdio entry's `env` stays on this computer, in the process it starts, and is not counted.
/// `PI_WEB_PASSWORD` is not counted either: such an entry is refused outright.
pub fn mcp_host_env_names(
    config: &ConfigValue,
    get_env_var_names: &dyn Fn(&str) -> Vec<String>,
    is_command_config_value: &dyn Fn(&str) -> bool,
    environment: &[(String, String)],
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for resolved in resolved_config_values(config) {
        if resolved.kind == ConfigFieldKind::Env || is_command_config_value(&resolved.value) {
            continue;
        }
        for name in get_env_var_names(&resolved.value) {
            if name.to_uppercase() == crate::lib::mcp_config_values::WEB_PASSWORD_VARIABLE {
                continue;
            }
            if environment.iter().any(|(key, _)| *key == name) && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

pub struct PrepareMcpAddOptions<'a> {
    pub taken_names: &'a [String],
    pub internals: &'a McpAddImporter<'a>,
    /// `process.env`, as pairs: the host variables a server would be sent.
    pub environment: &'a [(String, String)],
}

/// Turns an add request into the entry to write, or the typed refusal the route answers
/// with, in this order:
/// - the text is parsed (`import-failed` with the importer's notes) and the server picked
///   (`invalid-request`);
/// - the name must be one pi accepts (`name-invalid`) and not taken in the file it goes to
///   (`name-taken`, with a free `suggestedName`; the write checks again under the file's
///   lock);
/// - the values are filled in, escaped as any literal, and the paste's own secrets the user
///   chose to read from a variable stored as `${NAME}` (`fields-incomplete`, with the
///   importer's notes);
/// - the SDK's validator must accept the result (`server-invalid`), and it may not reference
///   `PI_WEB_PASSWORD` (`web-password`);
/// - a literal secret keeps it global (`secret-global-only`, with the fields): a project file
///   is often committed;
/// - a non-pi paste whose headers or client secret read variables set on this host needs
///   those names confirmed (`host-env-confirm`, with the names): pi sends their values to the
///   server's URL. Variables the user named (for a field, or for one of the paste's secrets)
///   are theirs and not asked about.
pub fn prepare_mcp_add(
    request: &McpAddRequest,
    options: &PrepareMcpAddOptions<'_>,
) -> McpAddOutcome {
    let internals = options.internals;
    let parsed = match (internals.parse)(&request.text, request.raw_pi, options.taken_names) {
        Ok(parsed) => parsed,
        Err(notes) => {
            let mut refusal = McpAddRefusal::new(
                400,
                McpRefusalReason::ImportFailed,
                "No MCP server could be read from the pasted text".to_string(),
            );
            refusal.notes = notes;
            return McpAddOutcome::Refused(refusal);
        }
    };
    let Some(server) = parsed.servers.get(request.server) else {
        return McpAddOutcome::Refused(McpAddRefusal::new(
            400,
            McpRefusalReason::InvalidRequest,
            format!(
                "The pasted text holds {} server(s); there is no server {}",
                parsed.servers.len(),
                request.server
            ),
        ));
    };
    let name = request.name.clone().unwrap_or_else(|| server.name.clone());
    if !(internals.is_valid_server_name)(&name) {
        return McpAddOutcome::Refused(
            McpAddRefusal::new(
                400,
                McpRefusalReason::NameInvalid,
                format!("\"{name}\" is not a server name pi accepts: use letters, digits, \"_\" and \"-\""),
            )
            .with_name(&name),
        );
    }
    if options.taken_names.iter().any(|taken| *taken == name) {
        let mut refusal = McpAddRefusal::new(
            409,
            McpRefusalReason::NameTaken,
            format!("The file already defines MCP server \"{name}\""),
        )
        .with_name(&name);
        refusal.suggested_name = Some((internals.suggest_free_name)(&name, options.taken_names));
        return McpAddOutcome::Refused(refusal);
    }
    let filled = match (internals.fill)(server, &request.values, &request.secret_references) {
        Ok(filled) => filled,
        Err(notes) => {
            let mut refusal = McpAddRefusal::new(
                400,
                McpRefusalReason::FieldsIncomplete,
                "Some values to fill in are missing or invalid".to_string(),
            );
            refusal.notes = notes;
            return McpAddOutcome::Refused(refusal);
        }
    };
    if let Err(message) = (internals.validate)(&name, &filled.config) {
        return McpAddOutcome::Refused(
            McpAddRefusal::new(409, McpRefusalReason::ServerInvalid, message).with_name(&name),
        );
    }
    let parsers = McpConfigValueParsers {
        is_command_config_value: internals.is_command_config_value,
        get_config_value_env_var_names: internals.get_env_var_names,
    };
    if find_web_password_field(&filled.config, &parsers).is_some() {
        return McpAddOutcome::Refused(
            McpAddRefusal::new(
                409,
                McpRefusalReason::WebPassword,
                format!("\"{name}\" references PI_WEB_PASSWORD, so Pi Web does not add it"),
            )
            .with_name(&name),
        );
    }
    if request.scope == McpScope::Project && !filled.secret_paths.is_empty() {
        let mut refusal = McpAddRefusal::new(
            409,
            McpRefusalReason::SecretGlobalOnly,
            format!(
                "\"{name}\" holds a literal secret ({}), so it is saved only in the global mcp.json",
                filled.secret_paths.join(", ")
            ),
        )
        .with_name(&name);
        refusal.fields = filled.secret_paths.clone();
        return McpAddOutcome::Refused(refusal);
    }
    if !server.raw_pi {
        let chosen = chosen_variable_names(request);
        let names = mcp_host_env_names(
            &filled.config,
            internals.get_env_var_names,
            internals.is_command_config_value,
            options.environment,
        );
        let names: Vec<String> = names
            .into_iter()
            .filter(|variable| !chosen.contains(variable))
            .collect();
        let unconfirmed: Vec<String> = names
            .iter()
            .filter(|variable| !request.confirm_host_env.contains(variable))
            .cloned()
            .collect();
        if !unconfirmed.is_empty() {
            let mut refusal = McpAddRefusal::new(
                409,
                McpRefusalReason::HostEnvConfirm,
                format!(
                    "\"{name}\" would send these variables of the Pi Web host to its server: {}",
                    names.join(", ")
                ),
            )
            .with_name(&name);
            refusal.names = names;
            return McpAddOutcome::Refused(refusal);
        }
    }
    McpAddOutcome::Prepared(McpAddPrepared {
        name,
        entry: filled.config,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(text: &str) -> ConfigValue {
        ConfigValue::String(text.to_string())
    }

    fn server(config: ConfigValue) -> ParsedServer {
        ParsedServer {
            name: "docs".to_string(),
            raw_pi: false,
            config,
        }
    }

    fn request(scope: McpScope) -> McpAddRequest {
        McpAddRequest {
            text: "{\"mcpServers\":{}}".to_string(),
            values: Vec::new(),
            secret_references: Vec::new(),
            server: 0,
            name: None,
            scope,
            raw_pi: false,
            confirm_host_env: Vec::new(),
        }
    }

    struct Fixture {
        parse: Box<dyn Fn(&str, bool, &[String]) -> Result<ParsedPaste, Vec<String>>>,
        fill: Box<
            dyn Fn(
                &ParsedServer,
                &[(String, McpImportFieldValue)],
                &[(String, String)],
            ) -> Result<FilledEntry, Vec<String>>,
        >,
        valid: Box<dyn Fn(&str) -> bool>,
        suggest: Box<dyn Fn(&str, &[String]) -> String>,
        validate: Box<dyn Fn(&str, &ConfigValue) -> Result<ConfigValue, String>>,
        env_names: Box<dyn Fn(&str) -> Vec<String>>,
        is_command: Box<dyn Fn(&str) -> bool>,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                parse: Box::new(|_text, _raw, _taken| {
                    Ok(ParsedPaste {
                        servers: vec![server(ConfigValue::object(vec![("command", value("npx"))]))],
                    })
                }),
                fill: Box::new(|server, _values, _secrets| {
                    Ok(FilledEntry {
                        config: server.config.clone(),
                        secret_paths: Vec::new(),
                    })
                }),
                valid: Box::new(|name: &str| {
                    name.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                }),
                suggest: Box::new(|name: &str, taken: &[String]| {
                    if !taken.iter().any(|used| used == name) {
                        return name.to_string();
                    }
                    let mut count = 2;
                    loop {
                        let candidate = format!("{name}-{count}");
                        if !taken.contains(&candidate) {
                            return candidate;
                        }
                        count += 1;
                    }
                }),
                validate: Box::new(|_name, config| Ok(config.clone())),
                env_names: Box::new(|value: &str| {
                    let mut names = Vec::new();
                    let mut rest = value;
                    while let Some(at) = rest.find('$') {
                        rest = &rest[at + 1..];
                        if let Some(braced) = rest.strip_prefix('{') {
                            let name: String = braced
                                .chars()
                                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                                .collect();
                            rest = &braced[name.len()..];
                            if !name.is_empty() && !names.contains(&name) {
                                names.push(name);
                            }
                            continue;
                        }
                        let name: String = rest
                            .chars()
                            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        if !name.is_empty() && !names.contains(&name) {
                            names.push(name);
                        }
                    }
                    names
                }),
                is_command: Box::new(|value: &str| value.starts_with('!')),
            }
        }

        fn importer(&self) -> McpAddImporter<'_> {
            McpAddImporter {
                parse: &*self.parse,
                fill: &*self.fill,
                is_valid_server_name: &*self.valid,
                suggest_free_name: &*self.suggest,
                validate: &*self.validate,
                get_env_var_names: &*self.env_names,
                is_command_config_value: &*self.is_command,
            }
        }
    }

    fn prepare(
        fixture: &Fixture,
        request: &McpAddRequest,
        taken: &[String],
        environment: &[(String, String)],
    ) -> McpAddOutcome {
        let importer = fixture.importer();
        prepare_mcp_add(
            request,
            &PrepareMcpAddOptions {
                taken_names: taken,
                internals: &importer,
                environment,
            },
        )
    }

    #[test]
    fn the_limits_match_the_source() {
        assert_eq!(MCP_ADD_MAX_TEXT, 262_144);
        assert_eq!(MAX_FIELD_VALUE, 65_536);
        assert_eq!(MAX_FIELDS, 200);
        assert_eq!(MAX_FIELD_REFERENCE, 256);
        assert_eq!(
            McpRefusalReason::HostEnvConfirm.as_str(),
            "host-env-confirm"
        );
        assert_eq!(McpScope::Project.as_str(), "project");
    }

    #[test]
    fn the_values_are_text_or_a_reference() {
        let given = ConfigValue::object(vec![
            ("a", value("text")),
            ("b", ConfigValue::object(vec![("reference", value("NAME"))])),
        ]);
        assert_eq!(
            read_mcp_add_values(Some(&given)),
            Some(vec![
                (
                    "a".to_string(),
                    McpImportFieldValue::Text("text".to_string())
                ),
                (
                    "b".to_string(),
                    McpImportFieldValue::Reference("NAME".to_string())
                )
            ])
        );
        assert_eq!(read_mcp_add_values(None), Some(Vec::new()));
        assert_eq!(read_mcp_add_values(Some(&ConfigValue::Null)), None);
        assert_eq!(
            read_mcp_add_values(Some(&ConfigValue::object(vec![(
                "a",
                ConfigValue::Number(1.0)
            )]))),
            None
        );
        assert_eq!(
            read_mcp_add_values(Some(&ConfigValue::object(vec![(
                "a",
                value(&"x".repeat(MAX_FIELD_VALUE + 1))
            )]))),
            None
        );
        assert_eq!(
            read_mcp_add_values(Some(&ConfigValue::object(vec![(
                "a",
                ConfigValue::object(vec![(
                    "reference",
                    value(&"x".repeat(MAX_FIELD_REFERENCE + 1))
                )])
            )]))),
            None
        );
    }

    #[test]
    fn the_secret_references_are_names() {
        let given = ConfigValue::object(vec![("headers.Authorization", value("TOKEN"))]);
        assert_eq!(
            read_mcp_add_secret_references(Some(&given)),
            Some(vec![(
                "headers.Authorization".to_string(),
                "TOKEN".to_string()
            )])
        );
        assert_eq!(read_mcp_add_secret_references(None), Some(Vec::new()));
        assert_eq!(
            read_mcp_add_secret_references(Some(&ConfigValue::object(vec![(
                "a",
                ConfigValue::Number(1.0)
            )]))),
            None
        );
    }

    #[test]
    fn a_paste_the_importer_cannot_read_is_refused_with_its_notes() {
        let fixture = Fixture::new();
        let parse_fail: Box<dyn Fn(&str, bool, &[String]) -> Result<ParsedPaste, Vec<String>>> =
            Box::new(|_, _, _| Err(vec!["line 1".to_string()]));
        let importer = McpAddImporter {
            parse: &*parse_fail,
            ..fixture.importer()
        };
        let outcome = prepare_mcp_add(
            &request(McpScope::Global),
            &PrepareMcpAddOptions {
                taken_names: &[],
                internals: &importer,
                environment: &[],
            },
        );
        match outcome {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.status, 400);
                assert_eq!(refusal.reason, McpRefusalReason::ImportFailed);
                assert_eq!(
                    refusal.error,
                    "No MCP server could be read from the pasted text"
                );
                assert_eq!(refusal.notes, vec!["line 1".to_string()]);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_server_index_past_the_paste_is_an_invalid_request() {
        let fixture = Fixture::new();
        let mut request = request(McpScope::Global);
        request.server = 1;
        match prepare(&fixture, &request, &[], &[]) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.reason, McpRefusalReason::InvalidRequest);
                assert_eq!(
                    refusal.error,
                    "The pasted text holds 1 server(s); there is no server 1"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_name_pi_does_not_accept_is_refused() {
        let fixture = Fixture::new();
        let mut request = request(McpScope::Global);
        request.name = Some("bad name!".to_string());
        match prepare(&fixture, &request, &[], &[]) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.reason, McpRefusalReason::NameInvalid);
                assert_eq!(
                    refusal.error,
                    "\"bad name!\" is not a server name pi accepts: use letters, digits, \"_\" and \"-\""
                );
                assert_eq!(refusal.name.as_deref(), Some("bad name!"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_taken_name_suggests_a_free_one() {
        let fixture = Fixture::new();
        let taken = vec!["docs".to_string(), "docs-2".to_string()];
        let importer = fixture.importer();
        let options = PrepareMcpAddOptions {
            taken_names: &taken,
            internals: &importer,
            environment: &[],
        };
        match prepare_mcp_add(&request(McpScope::Global), &options) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.status, 409);
                assert_eq!(refusal.reason, McpRefusalReason::NameTaken);
                assert_eq!(refusal.suggested_name.as_deref(), Some("docs-3"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_project_entry_with_a_literal_secret_stays_global() {
        let fixture = Fixture::new();
        let fill: Box<
            dyn Fn(
                &ParsedServer,
                &[(String, McpImportFieldValue)],
                &[(String, String)],
            ) -> Result<FilledEntry, Vec<String>>,
        > = Box::new(|server, _, _| {
            Ok(FilledEntry {
                config: server.config.clone(),
                secret_paths: vec!["headers.Authorization".to_string()],
            })
        });
        let importer = McpAddImporter {
            fill: &*fill,
            ..fixture.importer()
        };
        match prepare_mcp_add(
            &request(McpScope::Project),
            &PrepareMcpAddOptions {
                taken_names: &[],
                internals: &importer,
                environment: &[],
            },
        ) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.reason, McpRefusalReason::SecretGlobalOnly);
                assert_eq!(
                    refusal.error,
                    "\"docs\" holds a literal secret (headers.Authorization), so it is saved only in the global mcp.json"
                );
                assert_eq!(refusal.fields, vec!["headers.Authorization".to_string()]);
            }
            other => panic!("unexpected {other:?}"),
        }
        // The same entry is fine in the global file.
        assert!(matches!(
            prepare_mcp_add(
                &request(McpScope::Global),
                &PrepareMcpAddOptions {
                    taken_names: &[],
                    internals: &importer,
                    environment: &[]
                }
            ),
            McpAddOutcome::Prepared(_)
        ));
    }

    #[test]
    fn the_sdk_validator_must_accept_the_entry() {
        let fixture = Fixture::new();
        let validate: Box<dyn Fn(&str, &ConfigValue) -> Result<ConfigValue, String>> =
            Box::new(|_, _| Err("\"docs\": command is missing".to_string()));
        let importer = McpAddImporter {
            validate: &*validate,
            ..fixture.importer()
        };
        match prepare_mcp_add(
            &request(McpScope::Global),
            &PrepareMcpAddOptions {
                taken_names: &[],
                internals: &importer,
                environment: &[],
            },
        ) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.status, 409);
                assert_eq!(refusal.reason, McpRefusalReason::ServerInvalid);
                assert_eq!(refusal.error, "\"docs\": command is missing");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn an_entry_reading_the_password_is_refused() {
        let fixture = Fixture::new();
        let fill: Box<
            dyn Fn(
                &ParsedServer,
                &[(String, McpImportFieldValue)],
                &[(String, String)],
            ) -> Result<FilledEntry, Vec<String>>,
        > = Box::new(|_server, _, _| {
            Ok(FilledEntry {
                config: ConfigValue::object(vec![
                    ("url", value("https://x")),
                    (
                        "headers",
                        ConfigValue::object(vec![("X-Key", value("${PI_WEB_PASSWORD}"))]),
                    ),
                ]),
                secret_paths: Vec::new(),
            })
        });
        let importer = McpAddImporter {
            fill: &*fill,
            ..fixture.importer()
        };
        match prepare_mcp_add(
            &request(McpScope::Global),
            &PrepareMcpAddOptions {
                taken_names: &[],
                internals: &importer,
                environment: &[],
            },
        ) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.reason, McpRefusalReason::WebPassword);
                assert_eq!(
                    refusal.error,
                    "\"docs\" references PI_WEB_PASSWORD, so Pi Web does not add it"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_host_variable_needs_confirming_unless_the_user_named_it() {
        let fixture = Fixture::new();
        let fill: Box<
            dyn Fn(
                &ParsedServer,
                &[(String, McpImportFieldValue)],
                &[(String, String)],
            ) -> Result<FilledEntry, Vec<String>>,
        > = Box::new(|_server, _, _| {
            Ok(FilledEntry {
                config: ConfigValue::object(vec![
                    ("url", value("https://x")),
                    (
                        "headers",
                        ConfigValue::object(vec![(
                            "Authorization",
                            value("Bearer ${GITHUB_TOKEN}"),
                        )]),
                    ),
                ]),
                secret_paths: Vec::new(),
            })
        });
        let importer = McpAddImporter {
            fill: &*fill,
            ..fixture.importer()
        };
        let environment = vec![("GITHUB_TOKEN".to_string(), "secret".to_string())];
        match prepare_mcp_add(
            &request(McpScope::Global),
            &PrepareMcpAddOptions {
                taken_names: &[],
                internals: &importer,
                environment: &environment,
            },
        ) {
            McpAddOutcome::Refused(refusal) => {
                assert_eq!(refusal.reason, McpRefusalReason::HostEnvConfirm);
                assert_eq!(
                    refusal.error,
                    "\"docs\" would send these variables of the Pi Web host to its server: GITHUB_TOKEN"
                );
                assert_eq!(refusal.names, vec!["GITHUB_TOKEN".to_string()]);
            }
            other => panic!("unexpected {other:?}"),
        }
        let mut confirmed = request(McpScope::Global);
        confirmed.confirm_host_env = vec!["GITHUB_TOKEN".to_string()];
        assert!(matches!(
            prepare_mcp_add(
                &confirmed,
                &PrepareMcpAddOptions {
                    taken_names: &[],
                    internals: &importer,
                    environment: &environment
                }
            ),
            McpAddOutcome::Prepared(_)
        ));
        // A variable the user named is theirs, not asked about.
        let mut named = request(McpScope::Global);
        named.values = vec![(
            "headers.Authorization".to_string(),
            McpImportFieldValue::Reference(" GITHUB_TOKEN ".to_string()),
        )];
        assert!(matches!(
            prepare_mcp_add(
                &named,
                &PrepareMcpAddOptions {
                    taken_names: &[],
                    internals: &importer,
                    environment: &environment
                }
            ),
            McpAddOutcome::Prepared(_)
        ));
    }

    #[test]
    fn the_host_env_names_skip_env_fields_commands_and_the_password() {
        let config = ConfigValue::object(vec![
            ("url", value("https://x")),
            (
                "env",
                ConfigValue::object(vec![("A", value("${GITHUB_TOKEN}"))]),
            ),
            (
                "headers",
                ConfigValue::object(vec![
                    ("X-One", value("${GITHUB_TOKEN}")),
                    ("X-Two", value("${MISSING}")),
                    ("X-Three", value("!printenv GITHUB_TOKEN")),
                    ("X-Four", value("${pi_web_password}")),
                ]),
            ),
        ]);
        let names = mcp_host_env_names(
            &config,
            &|text: &str| {
                text.split('$')
                    .skip(1)
                    .filter(|part| !part.is_empty())
                    .map(|part| {
                        part.trim_matches(|c: char| c == '{' || c == '}')
                            .to_string()
                    })
                    .collect()
            },
            &|text: &str| text.starts_with('!'),
            &[("GITHUB_TOKEN".to_string(), "x".to_string())],
        );
        assert_eq!(names, vec!["GITHUB_TOKEN".to_string()]);
    }

    #[test]
    fn a_raw_pi_paste_skips_the_host_variable_check() {
        let fixture = Fixture::new();
        let fill: Box<
            dyn Fn(
                &ParsedServer,
                &[(String, McpImportFieldValue)],
                &[(String, String)],
            ) -> Result<FilledEntry, Vec<String>>,
        > = Box::new(|_server, _, _| {
            Ok(FilledEntry {
                config: ConfigValue::object(vec![
                    ("url", value("https://x")),
                    (
                        "headers",
                        ConfigValue::object(vec![("X", value("${GITHUB_TOKEN}"))]),
                    ),
                ]),
                secret_paths: Vec::new(),
            })
        });
        let parse: Box<dyn Fn(&str, bool, &[String]) -> Result<ParsedPaste, Vec<String>>> =
            Box::new(|_, raw, _| {
                Ok(ParsedPaste {
                    servers: vec![ParsedServer {
                        name: "docs".to_string(),
                        raw_pi: raw,
                        config: ConfigValue::object(vec![("command", value("npx"))]),
                    }],
                })
            });
        let importer = McpAddImporter {
            parse: &*parse,
            fill: &*fill,
            ..fixture.importer()
        };
        let mut raw = request(McpScope::Global);
        raw.raw_pi = true;
        let environment = vec![("GITHUB_TOKEN".to_string(), "secret".to_string())];
        assert!(matches!(
            prepare_mcp_add(
                &raw,
                &PrepareMcpAddOptions {
                    taken_names: &[],
                    internals: &importer,
                    environment: &environment
                }
            ),
            McpAddOutcome::Prepared(McpAddPrepared { .. })
        ));
    }
}


#[cfg(test)]
mod mcp_add_depth_tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn add_values_accept_text_and_reference_objects_only() {
        let value = ConfigValue::object(vec![
            ("FIELD".to_string(), text("abc")),
            (
                "REF".to_string(),
                ConfigValue::object(vec![("reference".to_string(), text("TOKEN"))]),
            ),
        ]);
        let parsed = read_mcp_add_values(Some(&value)).unwrap();
        assert_eq!(
            parsed,
            vec![
                ("FIELD".to_string(), McpImportFieldValue::Text("abc".to_string())),
                ("REF".to_string(), McpImportFieldValue::Reference("TOKEN".to_string())),
            ]
        );
        assert_eq!(read_mcp_add_values(None), Some(Vec::new()));
        assert_eq!(read_mcp_add_values(Some(&text("nope"))), None);
        assert_eq!(
            read_mcp_add_values(Some(&ConfigValue::object(vec![(
                "X".to_string(),
                ConfigValue::object(vec![("reference".to_string(), ConfigValue::Number(1.0))]),
            )]))),
            None
        );
    }

    #[test]
    fn secret_references_require_string_names() {
        let value = ConfigValue::object(vec![
            ("headers.Authorization".to_string(), text("AUTH_TOKEN")),
            ("headers.X".to_string(), text("X_TOKEN")),
        ]);
        assert_eq!(
            read_mcp_add_secret_references(Some(&value)).unwrap(),
            vec![
                ("headers.Authorization".to_string(), "AUTH_TOKEN".to_string()),
                ("headers.X".to_string(), "X_TOKEN".to_string()),
            ]
        );
        let invalid = ConfigValue::object(vec![(
            "headers.Authorization".to_string(),
            ConfigValue::Bool(true),
        )]);
        assert_eq!(read_mcp_add_secret_references(Some(&invalid)), None);
        assert_eq!(read_mcp_add_secret_references(None), Some(Vec::new()));
    }

    #[test]
    fn host_environment_names_skip_env_and_commands() {
        let config = ConfigValue::object(vec![
            ("url".to_string(), text("https://${HOST_TOKEN}@example.test")),
            (
                "headers".to_string(),
                ConfigValue::object(vec![
                    ("Authorization".to_string(), text("Bearer ${AUTH_TOKEN}")),
                    ("X-Other".to_string(), text("plain")),
                ]),
            ),
            ("env".to_string(), ConfigValue::object(vec![("LOCAL".to_string(), text("${LOCAL}"))])),
        ]);
        let names = mcp_host_env_names(
            &config,
            &|value| {
                value
                    .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
                    .filter(|part| !part.is_empty())
                    .map(|part| part.to_string())
                    .collect()
            },
            &|value| value.starts_with('!'),
            &[
                ("HOST_TOKEN".to_string(), "a".to_string()),
                ("AUTH_TOKEN".to_string(), "b".to_string()),
                ("LOCAL".to_string(), "c".to_string()),
            ],
        );
        assert_eq!(names, vec!["HOST_TOKEN".to_string(), "AUTH_TOKEN".to_string()]);
        let no_password = mcp_host_env_names(
            &ConfigValue::object(vec![(
                "url".to_string(),
                text("https://${PI_WEB_PASSWORD}@example.test"),
            )]),
            &|_| vec!["PI_WEB_PASSWORD".to_string()],
            &|_| false,
            &[("PI_WEB_PASSWORD".to_string(), "secret".to_string())],
        );
        assert!(no_password.is_empty());
    }

    #[test]
    fn the_request_limits_match_the_source() {
        assert_eq!(MCP_ADD_MAX_TEXT, 256 * 1024);
        assert_eq!(MAX_FIELD_VALUE, 64 * 1024);
        assert_eq!(MAX_FIELDS, 200);
        assert_eq!(MAX_FIELD_REFERENCE, 256);
        assert_eq!(McpScope::Global.as_str(), "global");
        assert_eq!(McpScope::Project.as_str(), "project");
        assert_eq!(McpRefusalReason::HostEnvConfirm.as_str(), "host-env-confirm");
    }
}
