//! Translated from pi-web `lib/mcp-server-display.ts`: display helpers for MCP server
//! descriptions (`McpServerInfo`), shared by the trust dialog and Settings › MCP.
//!
//! Client-safe: what they format was masked on the server already; nothing here reveals or
//! resolves a value.
//!
//! `MessageKey` (`lib/i18n/types.ts`) is `lib_i18n_types::MessageKey`, which the crate already
//! translates; the keys are the same strings the source's message table holds.

use crate::lib::display_path::shorten_path;
use crate::lib::lib_i18n_types::MessageKey;
use crate::lib::mcp_config_read::McpConfigFileProblem;
use crate::lib::mcp_config_read::TransportKind;
use crate::lib::mcp_config_read::{FileProblemReason, McpConfigFileInfo, McpServerInfo};
use crate::lib::mcp_config_values::{ConfigFieldKind, McpConfigFieldRef};

pub const MODULE: &str = "lib/mcp-server-display.ts";

/// Whether `text` holds a character `reveal_hidden_characters()` would replace.
///
/// Characters that would make the text shown differ from the text that runs, in a value a
/// repository wrote: controls (a newline can push the rest of an argument out of view), format
/// characters (bidi overrides that reorder what follows, zero-width spaces, word joiners, tag
/// characters), line and paragraph separators, variation selectors, the blank fillers Hangul and
/// Braille define, and every space but U+0020, which reads as an ordinary space.
pub fn is_hidden_character(character: char) -> bool {
    let code = character as u32;
    matches!(
        code,
        0x00..=0x1F
            | 0x7F..=0x9F
            | 0x00AD
            | 0x0600..=0x0605
            | 0x061C
            | 0x06DD
            | 0x070F
            | 0x0890..=0x0891
            | 0x08E2
            | 0x180E
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x2064
            | 0x2066..=0x206F
            | 0xFEFF
            | 0xFFF9..=0xFFFB
            | 0x110BD
            | 0x110CD
            | 0x13430..=0x1343F
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0001
            | 0xE0020..=0xE007F
            | 0x2028
            | 0x2029
            | 0x00A0
            | 0x1680
            | 0x2000..=0x200A
            | 0x202F
            | 0x205F
            | 0x3000
            | 0xFE00..=0xFE0F
            | 0xE0100..=0xE01EF
            | 0x115F
            | 0x1160
            | 0x3164
            | 0xFFA0
            | 0x2800
    )
}

pub fn has_hidden_characters(text: &str) -> bool {
    text.chars().any(is_hidden_character)
}

/// `text` with each invisible, control or unusual space character replaced by a visible
/// `\u{XXXX}` escape. Backslashes are left alone, so a Windows path such as `C:\new\tools`
/// reads as written.
pub fn reveal_hidden_characters(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for character in text.chars() {
        if is_hidden_character(character) {
            shown.push_str(&format!("\\u{{{:04X}}}", character as u32));
        } else {
            shown.push(character);
        }
    }
    shown
}

/// `[\s"'`$|&;<>()*?#~]`: characters a reader would misread unquoted.
fn needs_quotes(text: &str) -> bool {
    text.chars().any(|character| {
        character.is_whitespace()
            || matches!(
                character,
                '"' | '\''
                    | '`'
                    | '$'
                    | '|'
                    | '&'
                    | ';'
                    | '<'
                    | '>'
                    | '('
                    | ')'
                    | '*'
                    | '?'
                    | '#'
                    | '~'
            )
    })
}

/// One argument as a reader would retype it: double-quoted when it is empty or holds
/// whitespace, shell syntax or a hidden character, which is shown escaped.
pub fn display_argument(argument: &str) -> String {
    let hidden = has_hidden_characters(argument);
    let shown = reveal_hidden_characters(argument);
    if !shown.is_empty() && !hidden && !needs_quotes(&shown) {
        return shown;
    }
    format!("\"{}\"", shown.replace('"', "\\\""))
}

/// A stdio entry's command line, for display only, each part quoted when needed so `["a b"]` and
/// `["a", "b"]` read differently. The command is quoted by the same rule: the SDK spawns it
/// without a shell, so it is one executable path, and `./tools/lint --check` names a file called
/// `lint --check`, not `lint` with an option.
pub fn format_mcp_command_line(command: &str, args: &[String]) -> String {
    let mut parts = vec![display_argument(command)];
    parts.extend(args.iter().map(|argument| display_argument(argument)));
    parts.join(" ")
}

/// What an entry would connect to: the URL of an HTTP entry, the command line of a stdio entry,
/// and for an entry the validator refused (no transport) its URL or command, whichever it has.
/// Hidden characters are shown escaped.
pub fn mcp_server_target(server: &McpServerInfo) -> Option<String> {
    let command_line = server
        .command
        .as_ref()
        .map(|command| format_mcp_command_line(command, server.args.as_deref().unwrap_or(&[])));
    let url = server.url.as_ref().map(|url| reveal_hidden_characters(url));
    match server.transport {
        Some(TransportKind::Http) => url,
        Some(TransportKind::Stdio) => command_line,
        None => url.or(command_line),
    }
}

/// Whether anything the entry names — its name, command, arguments, working directory, URL, env
/// and header names — holds a hidden character, so the reader can be told that the escapes they
/// see are not literal text.
pub fn mcp_server_has_hidden_characters(server: &McpServerInfo) -> bool {
    let mut texts: Vec<&str> = Vec::new();
    if let Some(name) = Some(server.name.as_str()) {
        texts.push(name);
    }
    if let Some(command) = &server.command {
        texts.push(command);
    }
    if let Some(cwd) = &server.cwd {
        texts.push(cwd);
    }
    if let Some(url) = &server.url {
        texts.push(url);
    }
    if let Some(args) = &server.args {
        texts.extend(args.iter().map(|argument| argument.as_str()));
    }
    texts.extend(server.env_names.iter().map(|name| name.as_str()));
    texts.extend(server.header_names.iter().map(|name| name.as_str()));
    texts.iter().any(|text| has_hidden_characters(text))
}

/// The i18n key and params naming a value the SDK resolves: `env NAME`, `header NAME`,
/// `oauth.clientSecret`.
pub fn mcp_field_label(field: &McpConfigFieldRef) -> (MessageKey, Option<String>) {
    match field.kind {
        ConfigFieldKind::OauthClientSecret => ("mcp.field.oauthClientSecret", None),
        ConfigFieldKind::Env => (
            "mcp.field.env",
            Some(reveal_hidden_characters(
                field.name.as_deref().unwrap_or(""),
            )),
        ),
        ConfigFieldKind::Header => (
            "mcp.field.header",
            Some(reveal_hidden_characters(
                field.name.as_deref().unwrap_or(""),
            )),
        ),
    }
}

/// The i18n key for the line above an entry's variable references: an HTTP entry sends them to
/// its URL, a stdio entry hands them to its process.
pub fn mcp_variable_references_key(server: &McpServerInfo) -> MessageKey {
    if server.transport == Some(TransportKind::Http) {
        "mcp.server.sendsVariables"
    } else {
        "mcp.server.passesVariables"
    }
}

/// What a project override changes of the global server of its name, as a message key.
pub fn mcp_override_notice(keys: &[String]) -> (MessageKey, Option<String>) {
    if keys.is_empty() {
        ("mcp.server.overridesGlobalNothing", None)
    } else {
        ("mcp.server.overridesGlobal", Some(keys.join(", ")))
    }
}

/// One chip per variable: the variable, and the field that reads it.
pub fn mcp_variable_chips(
    references: &[crate::lib::mcp_config_read::McpVariableReference],
) -> Vec<(String, McpConfigFieldRef)> {
    let mut chips = Vec::new();
    for reference in references {
        for variable in &reference.variables {
            chips.push((variable.clone(), reference.field.clone()));
        }
    }
    chips
}

/// The diagnostic worth showing under a file problem's translated text: the parser's position
/// for an unparsable file, the system's reason for an unreadable one, and where an outside link
/// leads. The other reasons say all there is in their translation.
pub fn mcp_file_problem_detail(
    problem: &McpConfigFileProblem,
    real_path: Option<&str>,
) -> Option<String> {
    match problem.reason {
        FileProblemReason::Unparsable | FileProblemReason::Unreadable => {
            Some(reveal_hidden_characters(&problem.error))
        }
        FileProblemReason::LinkOutside => real_path.map(|path| reveal_hidden_characters(path)),
        _ => None,
    }
}

/// A file path as Settings › MCP shows it: home shortened to `~`, hidden characters made
/// visible.
pub fn display_mcp_path(path: &str) -> String {
    reveal_hidden_characters(&shorten_path(path))
}

/// The file a problem belongs to, for `mcp_file_problem_detail()`'s link case.
pub fn mcp_file_problem_detail_for_file(
    file: &McpConfigFileInfo,
    problem: &McpConfigFileProblem,
) -> Option<String> {
    mcp_file_problem_detail(problem, file.real_path.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_config_read::{McpConfigFileProblem, McpScope, McpVariableReference};

    pub(super) fn text(value: &str) -> crate::lib::mcp_config_values::ConfigValue {
        crate::lib::mcp_config_values::ConfigValue::String(value.to_string())
    }

    pub(super) fn server(entries: Vec<(&str, crate::lib::mcp_config_values::ConfigValue)>) -> McpServerInfo {
        // A listed entry with only what the display helpers read.
        let value = crate::lib::mcp_config_values::ConfigValue::object(entries);
        let mut info = McpServerInfo {
            name: String::new(),
            scope: McpScope::Global,
            source_path: "/agent/mcp.json".to_string(),
            config_key: "k".to_string(),
            enabled: true,
            validated: true,
            invalid_error: None,
            not_an_object: false,
            transport: None,
            exposure: None,
            tool_exposure_count: None,
            description: None,
            command: None,
            args: None,
            cwd: None,
            env_names: Vec::new(),
            url: None,
            header_names: Vec::new(),
            uses_oauth: false,
            auth_provider: None,
            signed_in: None,
            oauth_state_stored: None,
            command_fields: Vec::new(),
            variable_references: Vec::new(),
            web_password_field: None,
            masked: false,
            shadowed_by_project: false,
            replaces_global: false,
            override_keys: None,
            overridden_by_project: false,
            status: None,
        };
        info.name = "docs".to_string();
        info.command = value
            .get("command")
            .and_then(|command| command.as_str())
            .map(|command| command.to_string());
        info.args = value.get("args").map(|args| match args {
            crate::lib::mcp_config_values::ConfigValue::Array(items) => items
                .iter()
                .filter_map(|value| value.as_str().map(|value| value.to_string()))
                .collect(),
            _ => Vec::new(),
        });
        info.cwd = value
            .get("cwd")
            .and_then(|cwd| cwd.as_str())
            .map(|cwd| cwd.to_string());
        info.url = value
            .get("url")
            .and_then(|url| url.as_str())
            .map(|url| url.to_string());
        info.transport = value
            .get("transport")
            .and_then(|transport| match transport.as_str() {
                Some("http") => Some(TransportKind::Http),
                Some("stdio") => Some(TransportKind::Stdio),
                _ => None,
            });
        info.env_names = match value.get("envNames") {
            Some(crate::lib::mcp_config_values::ConfigValue::Array(items)) => items
                .iter()
                .filter_map(|name| name.as_str().map(|name| name.to_string()))
                .collect(),
            _ => Vec::new(),
        };
        info
    }

    #[test]
    fn hidden_characters_are_found_and_shown_escaped() {
        assert!(has_hidden_characters("a\nb"));
        assert!(has_hidden_characters("a\u{202E}b"));
        assert!(has_hidden_characters("a\u{00A0}b"));
        assert!(!has_hidden_characters("plain text"));
        assert!(
            !has_hidden_characters("C:\\new\\tools"),
            "backslashes are left alone"
        );
        assert_eq!(reveal_hidden_characters("a\nb"), "a\\u{000A}b");
        assert_eq!(reveal_hidden_characters("a\u{202E}b"), "a\\u{202E}b");
        assert_eq!(reveal_hidden_characters("a b"), "a b");
    }

    #[test]
    fn an_argument_is_quoted_when_it_would_read_otherwise() {
        assert_eq!(display_argument("--check"), "--check");
        assert_eq!(display_argument(""), "\"\"");
        assert_eq!(display_argument("a b"), "\"a b\"");
        assert_eq!(display_argument("a$b"), "\"a$b\"");
        assert_eq!(display_argument("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(display_argument("a\u{200B}b"), "\"a\\u{200B}b\"");
        assert_eq!(
            format_mcp_command_line("npx", &["-y".to_string()]),
            "npx -y"
        );
        assert_eq!(
            format_mcp_command_line("./tools/lint --check", &[]),
            "\"./tools/lint --check\"",
            "the command is one executable path"
        );
        assert_eq!(format_mcp_command_line("node", &[]), "node");
    }

    #[test]
    fn a_target_follows_the_transport() {
        let http = server(vec![
            ("url", text("https://x/a")),
            ("transport", text("http")),
            ("command", text("npx")),
        ]);
        assert_eq!(mcp_server_target(&http).as_deref(), Some("https://x/a"));
        let stdio = server(vec![
            ("command", text("npx")),
            (
                "args",
                crate::lib::mcp_config_values::ConfigValue::Array(vec![text("chrome")]),
            ),
            ("transport", text("stdio")),
            ("url", text("https://x/a")),
        ]);
        assert_eq!(mcp_server_target(&stdio).as_deref(), Some("npx chrome"));
        let refused = server(vec![("command", text("npx")), ("url", text("https://x/a"))]);
        assert_eq!(mcp_server_target(&refused).as_deref(), Some("https://x/a"));
        let command_only = server(vec![("command", text("npx"))]);
        assert_eq!(mcp_server_target(&command_only).as_deref(), Some("npx"));
        let empty = server(vec![]);
        assert_eq!(mcp_server_target(&empty), None);
    }

    #[test]
    fn a_server_reports_a_hidden_character_anywhere_it_names() {
        let plain = server(vec![("command", text("npx"))]);
        assert!(!mcp_server_has_hidden_characters(&plain));
        let with_env = server(vec![
            ("command", text("npx")),
            (
                "envNames",
                crate::lib::mcp_config_values::ConfigValue::Array(vec![text("A\u{202E}B")]),
            ),
        ]);
        assert!(mcp_server_has_hidden_characters(&with_env));
        let with_cwd = server(vec![("cwd", text("/a\nb"))]);
        assert!(mcp_server_has_hidden_characters(&with_cwd));
    }

    #[test]
    fn a_field_is_labelled_by_its_kind() {
        assert_eq!(
            mcp_field_label(&McpConfigFieldRef {
                kind: ConfigFieldKind::OauthClientSecret,
                name: None
            }),
            ("mcp.field.oauthClientSecret", None)
        );
        assert_eq!(
            mcp_field_label(&McpConfigFieldRef {
                kind: ConfigFieldKind::Env,
                name: Some("A\u{200B}B".to_string())
            }),
            ("mcp.field.env", Some("A\\u{200B}B".to_string()))
        );
        assert_eq!(
            mcp_field_label(&McpConfigFieldRef {
                kind: ConfigFieldKind::Header,
                name: Some("Authorization".to_string())
            }),
            ("mcp.field.header", Some("Authorization".to_string()))
        );
    }

    #[test]
    fn variables_and_overrides_have_their_keys() {
        let http = server(vec![("transport", text("http"))]);
        assert_eq!(
            mcp_variable_references_key(&http),
            "mcp.server.sendsVariables"
        );
        let stdio = server(vec![("transport", text("stdio"))]);
        assert_eq!(
            mcp_variable_references_key(&stdio),
            "mcp.server.passesVariables"
        );
        assert_eq!(
            mcp_override_notice(&["enabled".to_string(), "exposure".to_string()]),
            (
                "mcp.server.overridesGlobal",
                Some("enabled, exposure".to_string())
            )
        );
        assert_eq!(
            mcp_override_notice(&[]),
            ("mcp.server.overridesGlobalNothing", None)
        );
        let references = vec![McpVariableReference {
            field: McpConfigFieldRef {
                kind: ConfigFieldKind::Env,
                name: Some("A".to_string()),
            },
            variables: vec!["TOKEN".to_string(), "OTHER".to_string()],
        }];
        let chips = mcp_variable_chips(&references);
        assert_eq!(chips.len(), 2);
        assert_eq!(chips[1].0, "OTHER");
        assert_eq!(chips[1].1.name.as_deref(), Some("A"));
    }

    #[test]
    fn a_file_problem_shows_its_detail_only_where_it_has_one() {
        let unparsable = McpConfigFileProblem {
            reason: FileProblemReason::Unparsable,
            error: "Unexpected token at position 3".to_string(),
        };
        assert_eq!(
            mcp_file_problem_detail(&unparsable, None).as_deref(),
            Some("Unexpected token at position 3")
        );
        let outside = McpConfigFileProblem {
            reason: FileProblemReason::LinkOutside,
            error: "outside".to_string(),
        };
        assert_eq!(
            mcp_file_problem_detail(&outside, Some("/etc/.pi/mcp.json")).as_deref(),
            Some("/etc/.pi/mcp.json")
        );
        assert_eq!(mcp_file_problem_detail(&outside, None), None);
        let too_large = McpConfigFileProblem {
            reason: FileProblemReason::TooLarge,
            error: "larger than 1048576 bytes".to_string(),
        };
        assert_eq!(mcp_file_problem_detail(&too_large, Some("/x")), None);
    }

    #[test]
    fn a_path_is_shortened_and_revealed() {
        assert_eq!(
            display_mcp_path("/home/me/repo/.pi/mcp.json"),
            "~/repo/.pi/mcp.json"
        );
        assert_eq!(
            display_mcp_path("/srv/\u{200B}mcp.json"),
            "/srv/\\u{200B}mcp.json"
        );
    }
}

#[cfg(test)]
mod mcp_server_display_depth_tests {
    //! The `HIDDEN_CHARACTERS` character classes of the source regex, read back through
    //! `is_hidden_character()`: `\p{Cc}`, `\p{Cf}`, `\p{Zl}`, `\p{Zp}`, the spaces but U+0020,
    //! the variation selectors, the Hangul and Braille fillers.
    use super::*;
    use super::tests::*;

    #[test]
    fn every_class_of_the_source_regex_is_hidden() {
        // \p{Cc}: C0 and C1 controls (the regex escapes each as \u{XXXX}).
        assert!(is_hidden_character('\u{0000}'));
        assert!(is_hidden_character('\u{001F}'));
        assert!(is_hidden_character('\u{007F}'));
        assert!(is_hidden_character('\u{009F}'));
        // \p{Cf}: format characters.
        assert!(is_hidden_character('\u{00AD}'), "soft hyphen");
        assert!(is_hidden_character('\u{061C}'), "Arabic letter mark");
        assert!(is_hidden_character('\u{200E}'), "left-to-right mark");
        assert!(is_hidden_character('\u{2066}'), "left-to-right isolate");
        assert!(is_hidden_character('\u{FEFF}'), "zero width no-break space");
        assert!(is_hidden_character('\u{E0001}'), "language tag");
        // \p{Zl} and \p{Zp}.
        assert!(is_hidden_character('\u{2028}'));
        assert!(is_hidden_character('\u{2029}'));
        // Every space but U+0020.
        assert!(is_hidden_character('\u{00A0}'));
        assert!(is_hidden_character('\u{1680}'));
        assert!(is_hidden_character('\u{2000}'));
        assert!(is_hidden_character('\u{200A}'));
        assert!(is_hidden_character('\u{202F}'));
        assert!(is_hidden_character('\u{205F}'));
        assert!(is_hidden_character('\u{3000}'));
        assert!(
            !is_hidden_character(' '),
            "U+0020 reads as an ordinary space"
        );
        // Variation selectors.
        assert!(is_hidden_character('\u{FE00}'));
        assert!(is_hidden_character('\u{FE0F}'));
        assert!(is_hidden_character('\u{E0100}'));
        assert!(is_hidden_character('\u{E01EF}'));
        // The Hangul and Braille fillers.
        assert!(is_hidden_character('\u{115F}'));
        assert!(is_hidden_character('\u{1160}'));
        assert!(is_hidden_character('\u{3164}'));
        assert!(is_hidden_character('\u{FFA0}'));
        assert!(is_hidden_character('\u{2800}'));
        // Ordinary text is not.
        assert!(!is_hidden_character('a'));
        assert!(!is_hidden_character('\u{00E9}'));
    }

    #[test]
    fn escapes_pad_to_four_hex_digits_and_uppercase() {
        assert_eq!(reveal_hidden_characters("\u{0000}"), "\\u{0000}");
        assert_eq!(reveal_hidden_characters("\u{000A}"), "\\u{000A}");
        assert_eq!(reveal_hidden_characters("\u{E0001}"), "\\u{E0001}");
        assert_eq!(reveal_hidden_characters("\u{00AD}"), "\\u{00AD}");
    }

    #[test]
    fn message_keys_are_the_sources_strings() {
        let secret = McpConfigFieldRef {
            kind: ConfigFieldKind::OauthClientSecret,
            name: None,
        };
        let env = McpConfigFieldRef {
            kind: ConfigFieldKind::Env,
            name: Some("KEY".to_string()),
        };
        let header = McpConfigFieldRef {
            kind: ConfigFieldKind::Header,
            name: Some("X-Key".to_string()),
        };
        // The source: `mcp.field.oauthClientSecret`, `mcp.field.env`, `mcp.field.header`.
        assert_eq!(mcp_field_label(&secret).0, "mcp.field.oauthClientSecret");
        assert_eq!(mcp_field_label(&env).0, "mcp.field.env");
        assert_eq!(mcp_field_label(&header).0, "mcp.field.header");
        // `mcp.server.sendsVariables` / `mcp.server.passesVariables` / the two override keys.
        let http = server(vec![("transport", text("http"))]);
        assert_eq!(
            mcp_variable_references_key(&http),
            "mcp.server.sendsVariables"
        );
        assert_eq!(
            mcp_override_notice(&["enabled".to_string()]).0,
            "mcp.server.overridesGlobal"
        );
        assert_eq!(
            mcp_override_notice(&[]).0,
            "mcp.server.overridesGlobalNothing"
        );
    }

    #[test]
    fn the_override_param_is_the_joined_keys() {
        // `params: { keys: keys.join(", ") }`.
        assert_eq!(
            mcp_override_notice(&["a".to_string(), "b".to_string(), "c".to_string()]),
            ("mcp.server.overridesGlobal", Some("a, b, c".to_string()))
        );
    }

    #[test]
    fn a_command_line_quotes_only_what_reads_wrong() {
        // `[command, ...args].map(displayArgument).join(" ")`.
        assert_eq!(
            format_mcp_command_line(
                "npx",
                &[
                    "-y".to_string(),
                    "@scope/pkg".to_string(),
                    "a b".to_string()
                ]
            ),
            "npx -y @scope/pkg \"a b\""
        );
        assert_eq!(
            format_mcp_command_line("C:\\Program Files\\node.exe", &[]),
            "\"C:\\Program Files\\node.exe\""
        );
        // A single quote needs quoting too, but is not escaped.
        assert_eq!(display_argument("it's"), "\"it's\"");
        assert_eq!(display_argument("~"), "\"~\"");
        assert_eq!(display_argument("a#b"), "\"a#b\"");
        assert_eq!(display_argument("a?b"), "\"a?b\"");
        assert_eq!(display_argument("a*b"), "\"a*b\"");
        assert_eq!(display_argument("a(b)"), "\"a(b)\"");
        assert_eq!(display_argument("a;b"), "\"a;b\"");
        assert_eq!(display_argument("a&b"), "\"a&b\"");
        assert_eq!(display_argument("a|b"), "\"a|b\"");
        assert_eq!(display_argument("a>b"), "\"a>b\"");
        assert_eq!(display_argument("a<b"), "\"a<b\"");
        assert_eq!(display_argument("a`b"), "\"a`b\"");
    }
}
