//! Translated from pi-web `lib/mcp-transport.ts`.
//!
//! MCP servers are started on behalf of a project like its bash commands, so they get the same
//! environment: the server's own, without the variables that configure or guard this process
//! (ADR 0006, "Safety → Environment"). The SDK's default stdio transport passes the whole
//! `process.env` instead.
//!
//! The resolved-value walk and the PI_WEB_PASSWORD rule are client-safe (`lib/mcp-config-values.rs`,
//! re-exported here as the source re-exports them).

use std::collections::BTreeMap;

use crate::lib::mcp_config_values::{
    find_web_password_field, resolved_config_values, ConfigValue, McpConfigFieldRef,
    McpConfigValueParsers, WEB_PASSWORD_VARIABLE,
};
use crate::lib::mcp_import_core::parse_value;
use crate::lib::mcp_import_core::UNION_GRAMMAR;
use crate::lib::project_command_env::sanitize_project_command_environment;

pub use crate::lib::mcp_config_values::McpResolvedConfigValue;

pub const MODULE: &str = "lib/mcp-transport.ts";

/// `env "KEY"`, `header "Name"` or `oauth.clientSecret`, for messages.
pub fn describe_config_field(field: &McpConfigFieldRef) -> String {
    if field.kind.as_str() == "oauth-client-secret" {
        return "oauth.clientSecret".to_string();
    }
    format!(
        "{} \"{}\"",
        field.kind.as_str(),
        field.name.clone().unwrap_or_default()
    )
}

/// `find_web_password_field()` as the field's description, for messages.
pub fn find_web_password_reference(
    config: &ConfigValue,
    parsers: &McpConfigValueParsers<'_>,
) -> Option<String> {
    find_web_password_field(config, parsers).map(|field| describe_config_field(&field))
}

/// The sanitized environment with the server's own `env` on top; a Windows name replaces any
/// casing of itself.
///
/// `sanitizeProjectCommandEnvironment()` is `lib/project-command-env.rs`'s, as the source imports
/// it: the variables that configure or guard this process are dropped, the rest is kept.
pub fn server_environment(
    base_environment: &BTreeMap<String, String>,
    configured: &[(String, String)],
    platform: &str,
) -> BTreeMap<String, String> {
    let base: Vec<(String, String)> = base_environment
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let mut environment: BTreeMap<String, String> =
        sanitize_project_command_environment(&base, platform)
            .into_iter()
            .collect();
    for (name, value) in configured {
        if platform == "win32" {
            let upper = name.to_ascii_uppercase();
            let clashing: Vec<String> = environment
                .keys()
                .filter(|existing| existing.to_ascii_uppercase() == upper)
                .cloned()
                .collect();
            for existing in clashing {
                environment.remove(&existing);
            }
        }
        environment.insert(name.clone(), value.clone());
    }
    environment
}

/// What the SDK's `StdioTransport` carries besides `env`: the options the SDK itself built
/// (command and args with `~` expanded, cwd resolved against the session, piped stderr).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StdioOptions {
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub stderr: Option<String>,
    /// The SDK's `env`, which must hold only the entry's own values.
    pub env: Vec<(String, String)>,
}

/// The transport the SDK builds for an entry: `createDefaultTransport()`, and whether it is the
/// SDK's `StdioTransport`.
///
/// TODO(untranslated): `createDefaultTransport()` / `StdioTransport` / `getConfigValueEnvVarNames`
/// / `isCommandConfigValue` — the SDK's internals (`pi-sdk-internals.ts`). They are a seam here:
/// the factory calls `create_default_transport()` and inspects what it returns.
pub trait TransportInternals {
    /// `createDefaultTransport(entry, cwd, authProvider)`, as the transport it made.
    fn create_default_transport(&self, entry: &McpTransportEntry) -> DefaultTransport;
}

/// The transport `createDefaultTransport()` made: the SDK's stdio transport with its options, an
/// HTTP transport, or something else (which the factory refuses).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultTransport {
    /// The SDK's `StdioTransport`, with the options it was given.
    Stdio(StdioOptions),
    /// Any other transport, which an HTTP server keeps unchanged.
    Other,
}

/// One server as the factory sees it: `entry.name` and `entry.config`.
#[derive(Clone, Debug, PartialEq)]
pub struct McpTransportEntry {
    pub name: String,
    pub config: ConfigValue,
}

impl McpTransportEntry {
    pub fn new(name: &str, config: ConfigValue) -> Self {
        Self {
            name: name.to_string(),
            config,
        }
    }

    /// The names of the variables the entry declares: `Object.keys(entry.config.env ?? {})`.
    pub fn declared_env_names(&self) -> Vec<String> {
        match self.config.get("env") {
            Some(env) => env.entries().into_iter().map(|(name, _)| name).collect(),
            None => Vec::new(),
        }
    }
}

/// What the factory returns, or the error it throws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportOutcome {
    /// The SDK's transport, unchanged (an HTTP server).
    Unchanged(DefaultTransport),
    /// A stdio transport the factory built itself: `inheritEnv: false`, the sanitized environment.
    Stdio {
        options: StdioOptions,
        env: BTreeMap<String, String>,
        inherit_env: bool,
    },
    /// The error `new Error(...)` carried.
    Error(String),
}

/// The options of the factory: the environment stdio servers start from, before sanitizing
/// (`process.env` at connect time), and the platform.
pub struct PiWebMcpTransportOptions {
    pub base_environment: BTreeMap<String, String>,
    pub platform: String,
}

/// The transport factory pi-web gives the SDK's MCP connections. HTTP servers use the SDK's
/// transport unchanged. A stdio server gets the transport the SDK would build, with every option
/// it passes (command and args with `~` expanded, cwd resolved against the session, piped stderr)
/// and its `env` values resolved by the SDK, but started with `inheritEnv: false` from the
/// sanitized environment. It never falls back to the SDK's stdio transport.
pub fn create_pi_web_mcp_transport_factory(
    internals: &dyn TransportInternals,
    options: &PiWebMcpTransportOptions,
    parsers: &McpConfigValueParsers<'_>,
    entry: &McpTransportEntry,
) -> TransportOutcome {
    if let Some(field) = find_web_password_reference(&entry.config, parsers) {
        return TransportOutcome::Error(format!(
            "MCP server \"{}\" {field} references {WEB_PASSWORD_VARIABLE}, which Pi Web does not pass to MCP servers",
            entry.name
        ));
    }
    let transport = internals.create_default_transport(entry);
    if entry.config.get("url").is_some() {
        return TransportOutcome::Unchanged(transport);
    }
    let DefaultTransport::Stdio(stdio) = transport else {
        return TransportOutcome::Error(format!(
            "MCP server \"{}\": the SDK did not create a stdio transport",
            entry.name
        ));
    };
    // `env` must hold only the entry's own values; anything else would be the SDK passing
    // environment that pi-web has not sanitized.
    let declared = entry.declared_env_names();
    if let Some(unexpected) = stdio
        .env
        .iter()
        .map(|(name, _)| name)
        .find(|name| !declared.contains(name))
    {
        return TransportOutcome::Error(format!(
            "MCP server \"{}\": the SDK set environment variable {unexpected}, which its config does not declare",
            entry.name
        ));
    }
    let env = server_environment(&options.base_environment, &stdio.env, &options.platform);
    TransportOutcome::Stdio {
        options: StdioOptions {
            env: Vec::new(),
            ..stdio
        },
        env,
        inherit_env: false,
    }
}

/// `WEB_PASSWORD_VARIABLE`, re-exported as the source re-exports it.
pub use crate::lib::mcp_config_values::WEB_PASSWORD_VARIABLE as PASSWORD_VARIABLE;

/// `resolvedConfigValues()`, re-exported as the source re-exports it.
pub fn resolved_values(config: &ConfigValue) -> Vec<McpResolvedConfigValue> {
    resolved_config_values(config)
}

/// The env names of a value, as `getConfigValueEnvVarNames()` finds them: `${NAME}` and `$NAME`.
///
/// TODO(untranslated): `getConfigValueEnvVarNames` — the SDK's own walk (`pi-sdk-internals.ts`).
/// This is the importer's walk over the same syntax, for the factory's callers that have no SDK.
pub fn config_value_env_var_names(value: &str) -> Vec<String> {
    parse_value(value, UNION_GRAMMAR, true)
        .into_iter()
        .filter_map(|segment| match segment {
            crate::lib::mcp_import_core::Segment::Env { name, .. } => Some(name),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_config_values::ConfigFieldKind;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn parsers() -> McpConfigValueParsers<'static> {
        McpConfigValueParsers {
            is_command_config_value: &|value| value.starts_with('!'),
            get_config_value_env_var_names: &|value| config_value_env_var_names(value),
        }
    }

    fn base() -> BTreeMap<String, String> {
        let mut base = BTreeMap::new();
        base.insert("PATH".to_string(), "/usr/bin".to_string());
        base.insert("HOME".to_string(), "/home/me".to_string());
        base
    }

    struct Sdk {
        transport: DefaultTransport,
    }

    impl TransportInternals for Sdk {
        fn create_default_transport(&self, _entry: &McpTransportEntry) -> DefaultTransport {
            self.transport.clone()
        }
    }

    #[test]
    fn a_field_is_described_as_the_message_names_it() {
        assert_eq!(
            describe_config_field(&McpConfigFieldRef {
                kind: ConfigFieldKind::Env,
                name: Some("KEY".to_string())
            }),
            "env \"KEY\""
        );
        assert_eq!(
            describe_config_field(&McpConfigFieldRef {
                kind: ConfigFieldKind::Header,
                name: Some("X-Key".to_string())
            }),
            "header \"X-Key\""
        );
        assert_eq!(
            describe_config_field(&McpConfigFieldRef {
                kind: ConfigFieldKind::OauthClientSecret,
                name: None
            }),
            "oauth.clientSecret"
        );
    }

    #[test]
    fn a_password_reference_names_the_field_it_is_read_from() {
        let config = ConfigValue::object(vec![
            ("url", text("https://x")),
            (
                "headers",
                ConfigValue::object(vec![("X-Key", text("${PI_WEB_PASSWORD}"))]),
            ),
        ]);
        assert_eq!(
            find_web_password_reference(&config, &parsers()).as_deref(),
            Some("header \"X-Key\"")
        );
        let clean = ConfigValue::object(vec![("command", text("npx"))]);
        assert_eq!(find_web_password_reference(&clean, &parsers()), None);
        assert_eq!(PASSWORD_VARIABLE, "PI_WEB_PASSWORD");
    }

    #[test]
    fn the_servers_own_values_win_and_windows_casing_is_replaced() {
        let configured = [
            ("PATH".to_string(), "/opt/bin".to_string()),
            ("KEY".to_string(), "v".to_string()),
        ];
        let environment = server_environment(&base(), &configured, "linux");
        assert_eq!(environment.get("PATH").unwrap(), "/opt/bin");
        assert_eq!(environment.get("KEY").unwrap(), "v");
        assert_eq!(
            environment.get("HOME").unwrap(),
            "/home/me",
            "only the host's runtime variables are dropped"
        );
        let base = {
            let mut base = base();
            base.insert("Key".to_string(), "old".to_string());
            base
        };
        let environment =
            server_environment(&base, &[("KEY".to_string(), "new".to_string())], "win32");
        assert_eq!(environment.get("KEY").unwrap(), "new");
        assert_eq!(
            environment.get("Key"),
            None,
            "any casing of itself is replaced"
        );
    }

    #[test]
    fn the_factory_refuses_a_password_and_sanitizes_a_stdio_server() {
        let options = PiWebMcpTransportOptions {
            base_environment: base(),
            platform: "linux".to_string(),
        };
        let password = McpTransportEntry::new(
            "docs",
            ConfigValue::object(vec![
                ("command", text("npx")),
                (
                    "env",
                    ConfigValue::object(vec![("KEY", text("${PI_WEB_PASSWORD}"))]),
                ),
            ]),
        );
        let sdk = Sdk {
            transport: DefaultTransport::Stdio(StdioOptions::default()),
        };
        match create_pi_web_mcp_transport_factory(&sdk, &options, &parsers(), &password) {
            TransportOutcome::Error(message) => assert_eq!(
                message,
                "MCP server \"docs\" env \"KEY\" references PI_WEB_PASSWORD, which Pi Web does not pass to MCP servers"
            ),
            other => panic!("unexpected {other:?}"),
        }

        let entry = McpTransportEntry::new(
            "docs",
            ConfigValue::object(vec![
                ("command", text("npx")),
                ("env", ConfigValue::object(vec![("KEY", text("v"))])),
            ]),
        );
        let sdk = Sdk {
            transport: DefaultTransport::Stdio(StdioOptions {
                command: "npx".to_string(),
                args: vec!["-y".to_string()],
                env: vec![("KEY".to_string(), "v".to_string())],
                ..StdioOptions::default()
            }),
        };
        match create_pi_web_mcp_transport_factory(&sdk, &options, &parsers(), &entry) {
            TransportOutcome::Stdio {
                options: stdio,
                env,
                inherit_env,
            } => {
                assert_eq!(stdio.command, "npx");
                assert_eq!(stdio.args, vec!["-y".to_string()]);
                assert!(stdio.env.is_empty(), "env is the factory's, not the SDK's");
                assert!(!inherit_env, "the SDK's process.env is not inherited");
                assert_eq!(env.get("KEY").unwrap(), "v");
                assert_eq!(env.get("HOME").unwrap(), "/home/me");
            }
            other => panic!("unexpected {other:?}"),
        }

        // An HTTP server keeps the SDK's transport as it is.
        let http =
            McpTransportEntry::new("web", ConfigValue::object(vec![("url", text("https://x"))]));
        assert_eq!(
            create_pi_web_mcp_transport_factory(
                &Sdk {
                    transport: DefaultTransport::Other
                },
                &options,
                &parsers(),
                &http
            ),
            TransportOutcome::Unchanged(DefaultTransport::Other)
        );

        // A stdio server the SDK did not build a stdio transport for is refused.
        let stdio =
            McpTransportEntry::new("docs", ConfigValue::object(vec![("command", text("npx"))]));
        match create_pi_web_mcp_transport_factory(
            &Sdk {
                transport: DefaultTransport::Other,
            },
            &options,
            &parsers(),
            &stdio,
        ) {
            TransportOutcome::Error(message) => assert_eq!(
                message,
                "MCP server \"docs\": the SDK did not create a stdio transport"
            ),
            other => panic!("unexpected {other:?}"),
        }

        // An environment variable the entry does not declare is refused.
        let sdk = Sdk {
            transport: DefaultTransport::Stdio(StdioOptions {
                env: vec![("LEAKED".to_string(), "v".to_string())],
                ..StdioOptions::default()
            }),
        };
        match create_pi_web_mcp_transport_factory(&sdk, &options, &parsers(), &stdio) {
            TransportOutcome::Error(message) => assert_eq!(
                message,
                "MCP server \"docs\": the SDK set environment variable LEAKED, which its config does not declare"
            ),
            other => panic!("unexpected {other:?}"),
        }
    }
}

#[cfg(test)]
mod mcp_transport_depth_tests {
    //! `serverEnvironment()` over the crate's `sanitizeProjectCommandEnvironment()`: the base
    //! environment loses the variables that configure or guard this process (`PORT`, `NODE_ENV`,
    //! `NEXT_*`, `PI_WEB_PASSWORD`) and keeps the rest; the entry's own values go on top, and on
    //! win32 replace any casing of themselves.
    use super::*;
    use crate::lib::mcp_config_values::ConfigFieldKind;

    fn base() -> BTreeMap<String, String> {
        let mut base = BTreeMap::new();
        for (name, value) in [
            ("PATH", "/usr/bin"),
            ("HOME", "/home/me"),
            ("PORT", "3000"),
            ("port", "3001"),
            ("NODE_ENV", "production"),
            ("NEXT_PUBLIC_API", "https://api"),
            ("PI_WEB_PASSWORD", "secret"),
            ("PI_WEB_SESSION_SECRET", "kept"),
        ] {
            base.insert(name.to_string(), value.to_string());
        }
        base
    }

    #[test]
    fn the_host_runtime_variables_are_dropped() {
        let environment = server_environment(&base(), &[], "linux");
        assert_eq!(environment.get("PATH").unwrap(), "/usr/bin");
        assert_eq!(environment.get("HOME").unwrap(), "/home/me");
        assert_eq!(environment.get("PORT"), None);
        assert_eq!(environment.get("NODE_ENV"), None);
        assert_eq!(environment.get("NEXT_PUBLIC_API"), None);
        assert_eq!(environment.get("PI_WEB_PASSWORD"), None);
        // Only the dropped names go: another `PI_WEB_` variable stays.
        assert_eq!(environment.get("PI_WEB_SESSION_SECRET").unwrap(), "kept");
    }

    #[test]
    fn windows_matches_the_dropped_names_in_any_casing() {
        // `platform === "win32"` compares case-insensitively: a lowercase `port` goes too.
        let environment = server_environment(&base(), &[], "win32");
        assert_eq!(environment.get("PORT"), None);
        assert_eq!(environment.get("port"), None);
        assert_eq!(environment.get("HOME").unwrap(), "/home/me");
        // On linux the comparison is exact, so `port` stays.
        assert_eq!(
            server_environment(&base(), &[], "linux")
                .get("port")
                .unwrap(),
            "3001"
        );
    }

    #[test]
    fn the_entries_own_values_are_on_top_and_never_dropped() {
        // The sanitizer runs on the base environment, not on the entry's values: a server that
        // declares `PORT` itself still gets it.
        let environment = server_environment(
            &base(),
            &[
                ("PORT".to_string(), "4000".to_string()),
                ("KEY".to_string(), "v".to_string()),
            ],
            "linux",
        );
        assert_eq!(environment.get("PORT").unwrap(), "4000");
        assert_eq!(environment.get("KEY").unwrap(), "v");
    }

    #[test]
    fn a_field_description_names_the_kind_and_the_name() {
        // `env "KEY"`, `header "Name"`, `oauth.clientSecret`.
        assert_eq!(
            describe_config_field(&McpConfigFieldRef {
                kind: ConfigFieldKind::Env,
                name: Some("KEY".to_string()),
            }),
            "env \"KEY\""
        );
        assert_eq!(
            describe_config_field(&McpConfigFieldRef {
                kind: ConfigFieldKind::Header,
                name: Some("X-Key".to_string()),
            }),
            "header \"X-Key\""
        );
        assert_eq!(
            describe_config_field(&McpConfigFieldRef {
                kind: ConfigFieldKind::OauthClientSecret,
                name: None,
            }),
            "oauth.clientSecret"
        );
    }
}
