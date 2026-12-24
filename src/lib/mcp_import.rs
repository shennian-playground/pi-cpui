//! Translated from pi-web `lib/mcp-import.ts`: the paste box of Settings › MCP (ADR 0006). Turns a
//! URL, a command line, `pi | claude | codex | gemini mcp add …`, Claude / Cursor / VS Code / Zed /
//! opencode JSON, or a Cursor or VS Code install link into pi `mcp.json` entries. Pure, so the
//! browser preview and the server's re-parse agree; the server still validates the filled-in result
//! with the SDK's `validateMcpServerConfig` before writing.
//!
//! Safety rules every format follows:
//! - A fresh pi object is built from known keys only; every dropped key gets a note. The SDK
//!   validator returns whatever object it is given.
//! - Other clients store literal values. pi resolves `${NAME}`, `$NAME` and a leading `!command` in
//!   env values, header values and `oauth.clientSecret`, so literals there are escaped (`$` → `$$`,
//!   a leading `!` → `$!`); copied unchanged, a value starting with `!` would run as a shell command
//!   on the Pi Web host at every connection. command, args, url and cwd are used raw by the SDK and
//!   are never escaped. Only `pi mcp add` and the "this is a pi config" toggle keep values as
//!   written, and a `!command` is then noted.
//! - References are translated into pi's `${NAME}` (`${env:X}`, `{env:X}`, `%X%`, Gemini's `$X`)
//!   only in those resolved fields; anywhere else pi substitutes nothing, so a reference there
//!   becomes a field to fill in.
//! - Which values are literal secrets, and which fields are password fields, follows
//!   `lib/mcp-secrets.ts`, the helper the Settings panel masks with, so the preview, the server's
//!   project-scope refusal and the panel agree.
//! - A server name pi accepts is kept as written; an invalid one is sanitized. A derived name avoids
//!   `takenNames`; a name the source chose that is already taken is kept and noted (`name-taken`).
//! - Notes are `{ code, params }`, rendered by the panel through i18n.
//!
//! TODO(untranslated): `parseJsonc` is a callback (`ParseJsonc`), as everywhere in this crate;
//! `parse_mcp_import` and the two functions that look for literal secrets take it as a parameter.

use crate::lib::mcp_add::McpImportFieldValue;
use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_cli::{
    is_mcp_remote, read_command_line, split_shell_words, url_word, CommandLineServers,
    ShellWordsError,
};
// Everything `mcp_import_core` exports is re-exported below, so it is used through that glob.
use crate::lib::mcp_import_json::{read_json_servers, EntryOutcome, JsonServers};
use crate::lib::mcp_import_links::{read_link, LinkServers, ParseJsonc};
use crate::lib::mcp_secrets::{literal_secret_fields, mask_args, LiteralSecretField};

pub use crate::lib::mcp_import_core::*;
pub use crate::lib::mcp_import_links::decode_base64_utf8;

pub const MODULE: &str = "lib/mcp-import.ts";

/// `PATH_ORDER`: the order `findLiteralSecretPaths()` sorts its paths in.
pub const PATH_ORDER: [&str; 7] = ["command", "args", "env", "cwd", "url", "headers", "oauth"];

pub const PATH_ORDER_LEN: usize = PATH_ORDER.len();

/// What reading the paste gave: entries to finish, or the note that says why nothing can be.
#[derive(Clone, Debug, PartialEq)]
pub enum ReadResult {
    Entries {
        entries: Vec<EntryOutcome>,
        notes: Vec<McpImportNote>,
    },
    Error(McpImportNote),
}

/// `INVISIBLE`: zero-width characters a copy from a page adds.
const INVISIBLE: [char; 5] = ['\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{feff}'];

/// Strips what copying from a page adds: a code fence, a Markdown link around the address, `<…>`.
pub fn normalize_paste(text: &str) -> String {
    let mut input: String = text
        .chars()
        .filter(|character| !INVISIBLE.contains(character))
        .map(|character| if character == '\u{a0}' { ' ' } else { character })
        .collect();
    input = input.trim().to_string();
    if let Some(fenced) = fenced_content(&input) {
        input = fenced.trim().to_string();
    } else if is_inline_code(&input) {
        input = input[1..input.len() - 1].trim().to_string();
    }
    // `[![Install](badge.svg)](https://…)`: the link is the last target.
    if input.starts_with('[') {
        if let Some(link) = markdown_link_target(&input) {
            input = link;
        }
    }
    if is_angle_wrapped(&input) {
        input = input[1..input.len() - 1].to_string();
    }
    input
}

/// `/```[^\n]*\n([\s\S]*?)(?:```|$)/`: the inside of the first code fence, if there is one.
fn fenced_content(input: &str) -> Option<String> {
    let start = input.find("```")?;
    let after = &input[start + 3..];
    let body_start = after.find('\n').map(|at| at + 1)?;
    let body = &after[body_start..];
    let end = body.find("```").unwrap_or(body.len());
    Some(body[..end].to_string())
}

/// `/^`[^`\n]+`$/`: the whole paste is one inline code span.
fn is_inline_code(input: &str) -> bool {
    let chars: Vec<char> = input.chars().collect();
    if chars.len() < 3 || chars[0] != '`' || chars[chars.len() - 1] != '`' {
        return false;
    }
    chars[1..chars.len() - 1]
        .iter()
        .all(|character| *character != '`' && *character != '\n')
}

/// `/\]\(([^()\s]+)\)\s*$/`: the target of a Markdown link at the very end.
fn markdown_link_target(input: &str) -> Option<String> {
    let trimmed = input.trim_end();
    let inner = trimmed.strip_suffix(')')?;
    let open = inner.rfind('(')?;
    if !inner[..open].ends_with(']') {
        return None;
    }
    let target = &inner[open + 1..];
    if target.is_empty()
        || target
            .chars()
            .any(|character| matches!(character, '(' | ')') || character.is_whitespace())
    {
        return None;
    }
    Some(target.to_string())
}

/// `/^<\S+>$/`: an address copied with its angle brackets.
fn is_angle_wrapped(input: &str) -> bool {
    let chars: Vec<char> = input.chars().collect();
    chars.len() >= 3
        && chars[0] == '<'
        && chars[chars.len() - 1] == '>'
        && !chars[1..chars.len() - 1]
            .iter()
            .any(|character| character.is_whitespace())
}

/// `{` or `[`, or `"key":` — a JSON fragment copied from inside `mcpServers`.
pub fn looks_like_json(input: &str) -> bool {
    if input.starts_with('{') || input.starts_with('[') {
        return true;
    }
    let chars: Vec<char> = input.chars().collect();
    if chars.first() != Some(&'"') {
        return false;
    }
    let mut index = 1;
    while index < chars.len() && chars[index] != '"' && chars[index] != '\n' {
        index += 1;
    }
    if index >= chars.len() || chars[index] != '"' || index == 1 {
        return false;
    }
    index += 1;
    while chars.get(index).is_some_and(|character| character.is_whitespace()) {
        index += 1;
    }
    chars.get(index) == Some(&':')
}

/// `^(?:localhost|127\.0\.0\.1|\[::1\])(?::\d+)?(?:[/?#]\S*)?$`: a loopback address typed without
/// its scheme.
pub fn is_loopback_without_scheme(input: &str) -> bool {
    let lower = input.to_ascii_lowercase();
    let mut rest = if let Some(rest) = lower.strip_prefix("localhost") {
        rest
    } else if let Some(rest) = lower.strip_prefix("127.0.0.1") {
        rest
    } else if let Some(rest) = lower.strip_prefix("[::1]") {
        rest
    } else {
        return false;
    };
    if let Some(after_colon) = rest.strip_prefix(':') {
        let digits = after_colon
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
        if digits == 0 {
            return false;
        }
        rest = &after_colon[digits..];
    }
    if rest.is_empty() {
        return true;
    }
    match rest.chars().next() {
        Some(first) if matches!(first, '/' | '?' | '#') => {
            rest[first.len_utf8()..]
                .chars()
                .all(|character| !character.is_whitespace())
        }
        _ => false,
    }
}

/// One word with a scheme of two or more letters, so `C:\path` is not an address.
pub fn looks_like_link(input: &str) -> bool {
    if input.chars().any(char::is_whitespace) {
        return false;
    }
    let chars: Vec<char> = input.chars().collect();
    if !chars.first().is_some_and(|character| character.is_ascii_alphabetic()) {
        return false;
    }
    let mut index = 1;
    while index < chars.len()
        && (chars[index].is_ascii_alphanumeric() || matches!(chars[index], '+' | '.' | '-'))
    {
        index += 1;
    }
    // `[A-Za-z][A-Za-z0-9+.-]+:`: at least two characters before the colon.
    index >= 2 && chars.get(index) == Some(&':')
}

/// Reads JSON, or the fragment of a server copied out of `mcpServers` (`"github": { … },`).
pub fn read_json_paste(input: &str, raw_pi: bool, parse: ParseJsonc<'_>) -> ReadResult {
    let value = match parse(input) {
        Ok(value) => value,
        Err(detail) => {
            let wrapped = format!("{{{}}}", strip_trailing_comma(input));
            match parse(&wrapped) {
                Ok(value) => value,
                Err(_) => {
                    return ReadResult::Error(
                        McpImportNote::new("invalid-json").with("detail", &detail),
                    )
                }
            }
        }
    };
    match read_json_servers(&value, raw_pi) {
        JsonServers::Servers { entries, notes } => ReadResult::Entries { entries, notes },
        JsonServers::Error(note) => ReadResult::Error(note),
    }
}

/// `/,\s*$/`: the comma a fragment keeps from the line it was cut out of.
fn strip_trailing_comma(input: &str) -> &str {
    let trimmed = input.trim_end();
    match trimmed.strip_suffix(',') {
        Some(rest) => rest.trim_end(),
        None => trimmed,
    }
}

/// `SHELL_ERROR_NOTES`: which note a refused line gets.
pub fn shell_error_note(error: &ShellWordsError) -> McpImportNote {
    let code = match error.code {
        "unterminated-quote" => "shell-unterminated-quote",
        "shell-operator" => "shell-operator",
        "command-substitution" => "shell-command-substitution",
        "multiple-commands" => "shell-multiple-commands",
        "shell-parameter" => "shell-parameter",
        _ => "shell-expansion",
    };
    McpImportNote {
        code: code.to_string(),
        params: error.params.clone(),
    }
}

/// Undoes what documentation pages do to a command: a shell prompt, curly quotes, an em dash for
/// `--`.
pub fn normalize_command_line(input: &str) -> String {
    let mut text = strip_shell_prompt(input);
    text = text
        .chars()
        .map(|character| match character {
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{201f}' | '\u{2033}' => '"',
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}' | '\u{2032}' => '\'',
            other => other,
        })
        .collect();
    // An em dash or an en dash standing alone is `--`.
    let mut result = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        let at_start = index == 0 || chars[index - 1].is_whitespace();
        if at_start && matches!(character, '\u{2013}' | '\u{2014}') {
            result.push_str("--");
            index += 1;
            continue;
        }
        result.push(character);
        index += 1;
    }
    result
}

/// `/^(?:\$|%|>|❯|PS [^\n>]*>)[ \t]+/`: the prompt a documentation page shows before the command.
fn strip_shell_prompt(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut start = None;
    match chars.first() {
        Some('$') | Some('%') | Some('>') | Some('❯') => start = Some(1),
        Some('P') if chars.get(1) == Some(&'S') => {
            let mut index = 2;
            while index < chars.len() && chars[index] != '\n' && chars[index] != '>' {
                index += 1;
            }
            if chars.get(index) == Some(&'>') {
                start = Some(index + 1);
            }
        }
        _ => {}
    }
    let Some(mut start) = start else {
        return input.to_string();
    };
    let whitespace = chars[start..]
        .iter()
        .take_while(|character| matches!(character, ' ' | '\t'))
        .count();
    if whitespace == 0 {
        return input.to_string();
    }
    start += whitespace;
    chars[start..].iter().collect()
}

/// Reads a pasted command line: a server's own command, or a management CLI's.
pub fn read_command_line_paste(input: &str, parse: ParseJsonc<'_>) -> ReadResult {
    let words = match split_shell_words(&normalize_command_line(input)) {
        Ok(words) => words,
        Err(error) => return ReadResult::Error(shell_error_note(&error)),
    };
    if words.is_empty() {
        return ReadResult::Error(McpImportNote::new("empty-input"));
    }
    match read_command_line(&words, parse) {
        CommandLineServers::Servers { entries, notes } => ReadResult::Entries { entries, notes },
        CommandLineServers::Error(note) => ReadResult::Error(note),
    }
}

fn read_result_of(servers: LinkServers) -> ReadResult {
    match servers {
        LinkServers::Servers { entries, notes } => ReadResult::Entries { entries, notes },
        LinkServers::Error(note) => ReadResult::Error(note),
    }
}

/// A name for a server its source did not name.
pub fn derive_name(config: &ConfigValue) -> String {
    if let Some(url) = config.get("url").and_then(|url| url.as_str()) {
        return name_from_url(url);
    }
    let args: Vec<String> = match config.get("args") {
        Some(ConfigValue::Array(items)) => items
            .iter()
            .filter_map(|item| item.as_str().map(|item| item.to_string()))
            .collect(),
        _ => Vec::new(),
    };
    let bridged = if args.iter().any(|arg| is_mcp_remote(arg)) {
        args.iter().find(|arg| url_word(arg)).cloned()
    } else {
        None
    };
    if let Some(bridged) = bridged {
        let name = name_from_url(&bridged);
        if !name.is_empty() {
            return name;
        }
    }
    let command = config
        .get("command")
        .and_then(|command| command.as_str())
        .unwrap_or("");
    name_from_command(command, &args)
}

/// The keys of every value a field fills in.
pub fn field_paths(server: &McpImportServer) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for field in &server.fields {
        for target in &field.targets {
            let key = path_key(&target.path);
            if !paths.contains(&key) {
                paths.push(key);
            }
        }
    }
    paths
}

/// The config with addresses that still hold a field replaced by a stand-in, so
/// `https://<your-host>/mcp` is not refused before the user filled it in; the filled-in config is
/// validated again on the server.
pub fn with_filled_placeholders(server: &McpImportServer) -> ConfigValue {
    let paths = field_paths(server);
    let mut config = server.config.clone();
    if paths.contains(&path_key(&McpImportPath::Url)) {
        config.set_key(
            "url",
            ConfigValue::String("https://placeholder.invalid/".to_string()),
        );
    }
    let callback_url = path_key(&McpImportPath::Oauth("callbackUrl"));
    if config
        .get("oauth")
        .is_some_and(|oauth| oauth.as_object().is_some())
        && paths.contains(&callback_url)
    {
        if let Some(ConfigValue::Object(entries)) = config.get_mut("oauth") {
            entries.retain(|(key, _)| key != "callbackUrl");
        }
    }
    config
}

/// Notes that depend on the finished config: literal secrets, header references to the host's
/// environment.
pub fn note_finished_config(server: &mut McpImportServer, parse: ParseJsonc<'_>) {
    let with_fields = field_paths(server);
    for path in find_literal_secret_paths(&server.config, parse) {
        if !with_fields.contains(&path_key(&path)) {
            server.notes.push(
                McpImportNote::new("literal-secret").with("field", &path_label(&path)),
            );
        }
    }
    if server.config.get("url").is_none() {
        return;
    }
    // These values are sent to the server (or its authorization server), so a reference reads the
    // Pi Web host's environment out to a remote party.
    if let Some(ConfigValue::Object(headers)) = server.config.get("headers") {
        for (header, value) in headers {
            let names = match value {
                ConfigValue::String(text) => config_value_env_var_names(text),
                _ => Vec::new(),
            };
            if !names.is_empty() {
                server.notes.push(
                    McpImportNote::new("header-env-reference")
                        .with("header", header)
                        .with("names", &names.join(", ")),
                );
            }
        }
    }
    let client_secret = server
        .config
        .get("oauth")
        .and_then(|oauth| oauth.get("clientSecret"))
        .and_then(|secret| secret.as_str())
        .unwrap_or("");
    let secret_names = config_value_env_var_names(client_secret);
    if !secret_names.is_empty() {
        server.notes.push(
            McpImportNote::new("client-secret-env-reference")
                .with("names", &secret_names.join(", ")),
        );
    }
}

/// The config a paste's field values make, the secrets it still holds literally, or the notes that
/// say why it cannot be saved.
#[derive(Clone, Debug, PartialEq)]
pub enum McpImportFillResult {
    Ok {
        config: ConfigValue,
        secret_paths: Vec<String>,
    },
    Err {
        notes: Vec<McpImportNote>,
    },
}

/// A field's value as the encoder produced it: literal text, or the name of a host environment
/// variable stored as a `${NAME}` reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilledValue {
    Text(String),
    Reference(String),
}

/// The config key a path belongs to (`command`, `args`, `env`, …).
pub fn path_root(path: &McpImportPath) -> &'static str {
    match path {
        McpImportPath::Command => "command",
        McpImportPath::Args(_) => "args",
        McpImportPath::Cwd => "cwd",
        McpImportPath::Url => "url",
        McpImportPath::Env(_) => "env",
        McpImportPath::Headers(_) => "headers",
        McpImportPath::Oauth(_) => "oauth",
    }
}

/// Where a config holds a credential as literal text rather than a `${NAME}` reference or a
/// `!command`, by the rules of `lib/mcp-secrets.ts` (`literalSecretFields`), which the Settings panel
/// also masks by: secret-named or secret-looking env and header values, a literal
/// `oauth.clientSecret`, credentials in the URL (userinfo, query, a token in the path) and in the
/// command or its arguments (`--token X`, `-e TOKEN=x`, `--header "Authorization: Bearer …"`, a
/// connection URL with a password). Such an entry is saved globally only.
pub fn find_literal_secret_paths(config: &ConfigValue, parse: ParseJsonc<'_>) -> Vec<McpImportPath> {
    let mut paths: Vec<McpImportPath> = Vec::new();
    for field in literal_secret_fields(config, parse) {
        match field {
            LiteralSecretField::Env(name) => paths.push(McpImportPath::Env(name)),
            LiteralSecretField::Header(name) => paths.push(McpImportPath::Headers(name)),
            LiteralSecretField::OauthClientSecret => {
                paths.push(McpImportPath::Oauth("clientSecret"))
            }
            LiteralSecretField::Url => paths.push(McpImportPath::Url),
            LiteralSecretField::Command => paths.push(McpImportPath::Command),
            LiteralSecretField::Args => {
                let args: Vec<String> = match config.get("args") {
                    Some(ConfigValue::Array(items)) => items
                        .iter()
                        .map(|item| item.as_str().unwrap_or("").to_string())
                        .collect(),
                    _ => Vec::new(),
                };
                let masked = mask_args(&args, parse).0;
                for (index, value) in masked.iter().enumerate() {
                    if value != &args[index] {
                        paths.push(McpImportPath::Args(index));
                    }
                }
            }
        }
    }
    // A stable sort, as `Array.prototype.sort` is: paths of one key keep their order.
    paths.sort_by_key(|path| {
        PATH_ORDER
            .iter()
            .position(|key| *key == path_root(path))
            .unwrap_or(PATH_ORDER.len())
    });
    paths
}

/// Writes one value into a config, as `setPath()` does: a record entry that empties removes its
/// record.
pub fn set_path(config: &mut ConfigValue, path: &McpImportPath, value: Option<String>) {
    match path {
        McpImportPath::Command | McpImportPath::Url | McpImportPath::Cwd => {
            if let Some(value) = value {
                config.set_key(path_root(path), ConfigValue::String(value));
            }
        }
        McpImportPath::Args(index) => {
            if let Some(ConfigValue::Array(args)) = config.get_mut("args") {
                if let Some(slot) = args.get_mut(*index) {
                    *slot = ConfigValue::String(value.unwrap_or_default());
                }
            }
        }
        McpImportPath::Env(name) => set_record_entry(config, "env", name, value),
        McpImportPath::Headers(name) => set_record_entry(config, "headers", name, value),
        McpImportPath::Oauth(field) => set_record_entry(config, "oauth", field, value),
    }
}

fn set_record_entry(config: &mut ConfigValue, key: &str, sub: &str, value: Option<String>) {
    let mut record: Vec<(String, ConfigValue)> = config
        .get(key)
        .and_then(|value| value.as_object().map(|entries| entries.to_vec()))
        .unwrap_or_default();
    match value {
        Some(value) => match record.iter_mut().find(|(name, _)| name == sub) {
            Some(slot) => slot.1 = ConfigValue::String(value),
            None => record.push((sub.to_string(), ConfigValue::String(value))),
        },
        None => record.retain(|(name, _)| name != sub),
    }
    if record.is_empty() {
        config.remove_key(key);
    } else {
        config.set_key(key, ConfigValue::Object(record));
    }
}

/// Reads one value back out of a config, as `readPath()` does.
pub fn read_path(config: &ConfigValue, path: &McpImportPath) -> Option<ConfigValue> {
    match path {
        McpImportPath::Command | McpImportPath::Url | McpImportPath::Cwd => {
            config.get(path_root(path)).cloned()
        }
        McpImportPath::Args(index) => match config.get("args") {
            Some(ConfigValue::Array(items)) => items.get(*index).cloned(),
            _ => None,
        },
        McpImportPath::Env(name) => config.get("env").and_then(|env| env.get(name)).cloned(),
        McpImportPath::Headers(name) => config
            .get("headers")
            .and_then(|headers| headers.get(name))
            .cloned(),
        McpImportPath::Oauth(field) => config.get("oauth").and_then(|oauth| oauth.get(field)).cloned(),
    }
}

/// The literal secrets of a server that no field fills, in a value pi resolves: these may become a
/// `${NAME}` reference.
pub fn referenceable_secret_paths(server: &McpImportServer, parse: ParseJsonc<'_>) -> Vec<McpImportPath> {
    let with_fields = field_paths(server);
    find_literal_secret_paths(&server.config, parse)
        .into_iter()
        .filter(|path| is_resolved_path(path) && !with_fields.contains(&path_key(path)))
        .collect()
}

/// The paste's own literal secrets that may be stored as a `${NAME}` reference instead (ADR 0006,
/// "Secrets typed in the panel"), by label (`env.API_KEY`, `headers.Authorization`,
/// `oauth.clientSecret`): those in a value pi resolves that no field fills. A secret in the URL, the
/// command or its arguments cannot be, since pi reads no variable there; a field's value takes a
/// reference through the field.
pub fn referenceable_literal_secrets(server: &McpImportServer, parse: ParseJsonc<'_>) -> Vec<String> {
    referenceable_secret_paths(server, parse)
        .iter()
        .map(path_label)
        .collect()
}

/// Why a variable name given for a reference is refused: `missing` while nothing is typed yet (the
/// box was just shown), `name` for text that is not a variable name.
pub fn reference_name_problem(given: &str) -> &'static str {
    if given.trim().is_empty() {
        "missing"
    } else {
        "name"
    }
}

/// `encodeURIComponent`: the characters a URI component keeps as they are.
pub fn encode_uri_component(text: &str) -> String {
    let mut encoded = String::new();
    for character in text.chars() {
        if character.is_ascii_alphanumeric()
            || matches!(character, '-' | '_' | '.' | '!' | '~' | '*' | '\'' | '(' | ')')
        {
            encoded.push(character);
            continue;
        }
        let mut buffer = [0u8; 4];
        for byte in character.encode_utf8(&mut buffer).as_bytes() {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// `AUTHORIZATION_SCHEME` (`/^(?:bearer|basic|token)\s+/i`): the scheme as written, with the
/// whitespace that follows it, so a reference is stored after it (`Bearer ${NAME}`).
pub fn authorization_scheme(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    for scheme in ["bearer", "basic", "token"] {
        if let Some(rest) = lower.strip_prefix(scheme) {
            let rest_start = text.len() - rest.len();
            let whitespace: String = text[rest_start..]
                .chars()
                .take_while(|character| character.is_whitespace())
                .collect();
            if !whitespace.is_empty() {
                return format!("{}{}", &text[..rest_start], whitespace);
            }
        }
    }
    String::new()
}

fn encode_field_value(
    value: &FilledValue,
    path: &McpImportPath,
    first: bool,
    encoding: Option<&'static str>,
) -> String {
    match value {
        FilledValue::Reference(name) => format!("${{{name}}}"),
        FilledValue::Text(text) => {
            if encoding == Some("uri-component") {
                return encode_uri_component(text);
            }
            if !is_resolved_path(path) {
                return text.clone();
            }
            escape_config_value(text, first)
        }
    }
}

fn filled_at<'a>(
    filled: &'a [(String, Option<FilledValue>)],
    id: &str,
) -> Option<&'a Option<FilledValue>> {
    filled
        .iter()
        .find(|(field, _)| field == id)
        .map(|(_, value)| value)
}

fn push_unique(paths: &mut Vec<String>, value: String) {
    if !paths.contains(&value) {
        paths.push(value);
    }
}

/// The server's config with the user's values filled in. Values typed into a field pi resolves are
/// escaped like any literal, so a password containing `$` or starting with `!` is stored as typed; a
/// `{ reference }` is stored as `${NAME}` instead. A blank optional field removes the value it
/// belongs to. `secret_references` stores one of the paste's own literal secrets
/// (`referenceable_literal_secrets()`, by label) as `${NAME}` instead of the secret, after the
/// authorization scheme of a header value (`Bearer ${NAME}`). `secret_paths` lists every literal
/// secret in the result (typed password fields included, references not), which keeps the entry
/// global.
pub fn fill_mcp_import_fields(
    server: &McpImportServer,
    values: &[(String, McpImportFieldValue)],
    secret_references: &[(String, String)],
    parse: ParseJsonc<'_>,
) -> McpImportFillResult {
    let mut config = server.config.clone();
    let mut filled: Vec<(String, Option<FilledValue>)> = Vec::new();
    let mut notes: Vec<McpImportNote> = Vec::new();
    let referenceable: Vec<(String, McpImportPath)> = referenceable_secret_paths(server, parse)
        .into_iter()
        .map(|path| (path_label(&path), path))
        .collect();
    let mut stored: Vec<(McpImportPath, String)> = Vec::new();
    for (label, given) in secret_references {
        let name = given.trim().to_string();
        match referenceable.iter().find(|(known, _)| known == label) {
            None => notes.push(
                McpImportNote::new("field-reference-invalid")
                    .with("field", label)
                    .with("problem", "target"),
            ),
            Some((_, path)) => {
                if !crate::lib::mcp_import_core::is_env_name(&name) {
                    notes.push(
                        McpImportNote::new("field-reference-invalid")
                            .with("field", label)
                            .with("problem", reference_name_problem(given)),
                    );
                } else {
                    stored.push((path.clone(), name));
                }
            }
        }
    }
    for field in &server.fields {
        let given = values
            .iter()
            .find(|(id, _)| id == &field.id)
            .map(|(_, value)| value);
        if let Some(McpImportFieldValue::Reference(reference)) = given {
            let name = reference.trim().to_string();
            if !crate::lib::mcp_import_core::is_env_name(&name) {
                notes.push(
                    McpImportNote::new("field-reference-invalid")
                        .with("field", &field.id)
                        .with("problem", reference_name_problem(reference)),
                );
            } else if field.kind == "select"
                || !field
                    .targets
                    .iter()
                    .all(|target| is_resolved_path(&target.path) && target.encoding.is_none())
            {
                // pi substitutes nothing in command, args, url or cwd.
                notes.push(
                    McpImportNote::new("field-reference-invalid")
                        .with("field", &field.id)
                        .with("problem", "target"),
                );
            } else {
                filled.push((field.id.clone(), Some(FilledValue::Reference(name))));
            }
            continue;
        }
        let value = match given {
            Some(McpImportFieldValue::Text(text)) => text.trim().to_string(),
            _ => field
                .default_value
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
        };
        if value.is_empty() {
            if field.optional {
                filled.push((field.id.clone(), None));
            } else {
                notes.push(McpImportNote::new("field-required").with("field", &field.id));
            }
        } else if field.kind == "select" && !field.options.contains(&value) {
            notes.push(McpImportNote::new("field-invalid-option").with("field", &field.id));
        } else {
            filled.push((field.id.clone(), Some(FilledValue::Text(value))));
        }
    }
    if !notes.is_empty() {
        return McpImportFillResult::Err { notes };
    }

    let mut secret_paths: Vec<String> = Vec::new();
    let mut done: Vec<String> = Vec::new();
    for field in &server.fields {
        for target in &field.targets {
            let value = filled_at(&filled, &field.id);
            if field.kind == "password" {
                if let Some(Some(FilledValue::Text(_))) = value {
                    push_unique(&mut secret_paths, path_label(&target.path));
                }
            }
            let key = path_key(&target.path);
            if done.contains(&key) {
                continue;
            }
            done.push(key);
            let blank = target
                .parts
                .iter()
                .any(|part| matches!(part, TargetPart::Field(id) if filled_at(&filled, id) == Some(&None)));
            if blank {
                set_path(&mut config, &target.path, None);
                continue;
            }
            let mut output = String::new();
            for part in &target.parts {
                match part {
                    TargetPart::Text(text) => output.push_str(text),
                    TargetPart::Field(id) => {
                        let Some(Some(value)) = filled_at(&filled, id) else {
                            continue;
                        };
                        let first = output.is_empty();
                        output.push_str(&encode_field_value(
                            value,
                            &target.path,
                            first,
                            target.encoding,
                        ));
                    }
                }
            }
            set_path(&mut config, &target.path, Some(output));
        }
    }
    for (path, name) in stored {
        let current = read_path(&config, &path);
        let scheme = match &path {
            McpImportPath::Headers(_) => current
                .as_ref()
                .and_then(|value| value.as_str())
                .map(authorization_scheme)
                .unwrap_or_default(),
            _ => String::new(),
        };
        set_path(&mut config, &path, Some(format!("{scheme}${{{name}}}")));
    }
    for path in find_literal_secret_paths(&config, parse) {
        push_unique(&mut secret_paths, path_label(&path));
    }
    McpImportFillResult::Ok {
        config,
        secret_paths,
    }
}

/// Parses pasted text into pi MCP server entries. `Err` means nothing could be imported; `Ok` may
/// still carry top-level notes about entries that were skipped (each names its `server`). Never
/// panics, whatever the text: the server route re-runs it on the request body.
pub fn parse_mcp_import(
    text: &str,
    options: &McpImportOptions,
    parse: ParseJsonc<'_>,
) -> McpImportResult {
    let input = normalize_paste(text);
    if input.is_empty() {
        return McpImportResult::Err {
            notes: vec![McpImportNote::new("empty-input")],
        };
    }
    let read = if looks_like_json(&input) {
        read_json_paste(&input, options.raw_pi, parse)
    } else if is_loopback_without_scheme(&input) {
        let mut read = read_result_of(read_link(&format!("http://{input}"), 0, parse));
        if let ReadResult::Entries { entries, .. } = &mut read {
            for entry in entries.iter_mut() {
                if let EntryOutcome::Draft(draft) = entry {
                    draft.note(
                        "scheme-assumed",
                        &[("url", format!("http://{input}"))],
                    );
                }
            }
        }
        read
    } else if looks_like_link(&input) {
        read_result_of(read_link(&input, 0, parse))
    } else {
        read_command_line_paste(&input, parse)
    };
    let (entries, mut notes) = match read {
        ReadResult::Entries { entries, notes } => (entries, notes),
        ReadResult::Error(note) => {
            return McpImportResult::Err { notes: vec![note] };
        }
    };

    let taken = options.taken_names.clone();
    let mut in_paste: Vec<String> = Vec::new();
    let mut servers: Vec<McpImportServer> = Vec::new();
    for entry in entries {
        let draft: ServerDraft = match entry {
            EntryOutcome::Draft(draft) => *draft,
            EntryOutcome::Note(note) => {
                notes.push(note);
                continue;
            }
        };
        let mut server = match finish_draft(draft, parse) {
            Ok(server) => server,
            Err(note) => {
                notes.push(note);
                continue;
            }
        };
        let mut original = server.name.clone();
        let derived = original.is_empty();
        if derived {
            original = derive_name(&server.config);
            if !original.is_empty() {
                server
                    .notes
                    .push(McpImportNote::new("name-derived").with("name", &original));
            }
        }
        // A name pi accepts is kept as written (`pi mcp add _x` writes `_x`); only an invalid one is
        // rewritten.
        let mut name = if is_valid_server_name(&original) {
            original.clone()
        } else {
            let sanitized = sanitize_server_name(&original);
            if sanitized.is_empty() {
                "server".to_string()
            } else {
                sanitized
            }
        };
        if name != original && !original.is_empty() {
            if server.original_name.is_none() {
                server.original_name = Some(original.clone());
            }
            server.notes.push(
                McpImportNote::new("name-sanitized")
                    .with("original", &original)
                    .with("name", &name),
            );
        }
        // A derived name avoids every name in use. A name the source chose only avoids the others in
        // this paste: one already in mcp.json is reported, so the panel can ask for another instead
        // of silently adding `name-2`.
        let avoid: Vec<String> = if derived {
            taken.iter().chain(in_paste.iter()).cloned().collect()
        } else {
            in_paste.clone()
        };
        let free = suggest_free_name(&name, &avoid);
        if free != name {
            server.notes.push(
                McpImportNote::new("name-deduplicated")
                    .with("original", &name)
                    .with("name", &free),
            );
            name = free;
        }
        if !derived && taken.contains(&name) {
            let suggested = suggest_free_name(
                &name,
                &taken.iter().chain(in_paste.iter()).cloned().collect::<Vec<String>>(),
            );
            server.notes.push(
                McpImportNote::new("name-taken")
                    .with("name", &name)
                    .with("suggestedName", &suggested),
            );
        }
        server.name = name.clone();
        if let Some((problem, params)) = validation_problem(&name, &with_filled_placeholders(&server))
        {
            let mut note = McpImportNote::new("invalid-config");
            note.params.push(("server".to_string(), name));
            note.params.push(("problem".to_string(), problem));
            note.params.extend(params);
            notes.push(note);
            continue;
        }
        note_finished_config(&mut server, parse);
        in_paste.push(name);
        servers.push(server);
    }
    if servers.is_empty() {
        return McpImportResult::Err {
            notes: if notes.is_empty() {
                vec![McpImportNote::new("no-servers-found")]
            } else {
                notes
            },
        };
    }
    McpImportResult::Ok { servers, notes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_import_core::{
        DraftOAuth, McpImportFieldReason, Segment,
    };

    // ---- a small JSON parser, so a JSON paste can be read end to end (the crate has none)

    struct Parser {
        chars: Vec<char>,
        index: usize,
    }

    fn parse_json(text: &str) -> Result<ConfigValue, String> {
        let mut parser = Parser {
            chars: text.chars().collect(),
            index: 0,
        };
        let value = parser.value()?;
        parser.skip_ws();
        if parser.index != parser.chars.len() {
            return Err("trailing characters".to_string());
        }
        Ok(value)
    }

    impl Parser {
        fn skip_ws(&mut self) {
            while self
                .chars
                .get(self.index)
                .is_some_and(|character| character.is_whitespace())
            {
                self.index += 1;
            }
        }

        fn expect(&mut self, character: char) -> Result<(), String> {
            self.skip_ws();
            if self.chars.get(self.index) != Some(&character) {
                return Err(format!("expected {character}"));
            }
            self.index += 1;
            Ok(())
        }

        fn value(&mut self) -> Result<ConfigValue, String> {
            self.skip_ws();
            match self.chars.get(self.index) {
                Some('{') => self.object(),
                Some('[') => self.array(),
                Some('"') => Ok(ConfigValue::String(self.string()?)),
                Some('t') => {
                    self.literal("true")?;
                    Ok(ConfigValue::Bool(true))
                }
                Some('f') => {
                    self.literal("false")?;
                    Ok(ConfigValue::Bool(false))
                }
                Some('n') => {
                    self.literal("null")?;
                    Ok(ConfigValue::Null)
                }
                Some(_) => self.number(),
                None => Err("unexpected end".to_string()),
            }
        }

        fn literal(&mut self, text: &str) -> Result<(), String> {
            for character in text.chars() {
                if self.chars.get(self.index) != Some(&character) {
                    return Err(format!("expected {text}"));
                }
                self.index += 1;
            }
            Ok(())
        }

        fn string(&mut self) -> Result<String, String> {
            self.expect('"')?;
            let mut text = String::new();
            while let Some(character) = self.chars.get(self.index).copied() {
                self.index += 1;
                match character {
                    '"' => return Ok(text),
                    '\\' => {
                        let escaped = *self.chars.get(self.index).ok_or("bad escape")?;
                        self.index += 1;
                        text.push(match escaped {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            other => other,
                        });
                    }
                    other => text.push(other),
                }
            }
            Err("unterminated string".to_string())
        }

        fn number(&mut self) -> Result<ConfigValue, String> {
            let start = self.index;
            while self.chars.get(self.index).is_some_and(|character| {
                character.is_ascii_digit() || matches!(character, '-' | '+' | '.' | 'e' | 'E')
            }) {
                self.index += 1;
            }
            let text: String = self.chars[start..self.index].iter().collect();
            text.parse::<f64>()
                .map(ConfigValue::Number)
                .map_err(|_| format!("bad number {text}"))
        }

        fn array(&mut self) -> Result<ConfigValue, String> {
            self.expect('[')?;
            let mut items: Vec<ConfigValue> = Vec::new();
            self.skip_ws();
            if self.chars.get(self.index) == Some(&']') {
                self.index += 1;
                return Ok(ConfigValue::Array(items));
            }
            loop {
                items.push(self.value()?);
                self.skip_ws();
                match self.chars.get(self.index) {
                    Some(',') => self.index += 1,
                    Some(']') => {
                        self.index += 1;
                        return Ok(ConfigValue::Array(items));
                    }
                    _ => return Err("expected , or ]".to_string()),
                }
            }
        }

        fn object(&mut self) -> Result<ConfigValue, String> {
            self.expect('{')?;
            let mut entries: Vec<(String, ConfigValue)> = Vec::new();
            self.skip_ws();
            if self.chars.get(self.index) == Some(&'}') {
                self.index += 1;
                return Ok(ConfigValue::Object(entries));
            }
            loop {
                let key = self.string()?;
                self.expect(':')?;
                let value = self.value()?;
                entries.push((key, value));
                self.skip_ws();
                match self.chars.get(self.index) {
                    Some(',') => self.index += 1,
                    Some('}') => {
                        self.index += 1;
                        return Ok(ConfigValue::Object(entries));
                    }
                    _ => return Err("expected , or }".to_string()),
                }
            }
        }
    }

    fn text(value: &str) -> Segment {
        Segment::Text {
            text: value.to_string(),
        }
    }

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn options() -> McpImportOptions {
        McpImportOptions::default()
    }

    fn servers(result: McpImportResult) -> Vec<McpImportServer> {
        match result {
            McpImportResult::Ok { servers, .. } => servers,
            McpImportResult::Err { notes } => panic!("no servers: {notes:?}"),
        }
    }

    fn top_notes(result: &McpImportResult) -> Vec<McpImportNote> {
        match result {
            McpImportResult::Ok { notes, .. } | McpImportResult::Err { notes } => notes.clone(),
        }
    }

    fn codes(notes: &[McpImportNote]) -> Vec<String> {
        notes.iter().map(|note| note.code.clone()).collect()
    }

    #[test]
    fn a_paste_is_cleaned_before_it_is_read() {
        assert_eq!(normalize_paste("  https://x.invalid/mcp  "), "https://x.invalid/mcp");
        assert_eq!(
            normalize_paste("```\nhttps://x.invalid/mcp\n```"),
            "https://x.invalid/mcp"
        );
        assert_eq!(normalize_paste("`https://x.invalid/mcp`"), "https://x.invalid/mcp");
        assert_eq!(
            normalize_paste("[![Install](https://x.invalid/badge.svg)](https://x.invalid/mcp)"),
            "https://x.invalid/mcp"
        );
        assert_eq!(normalize_paste("<https://x.invalid/mcp>"), "https://x.invalid/mcp");
        // What copying from a page adds: a zero-width space and a non-breaking space.
        assert_eq!(
            normalize_paste("https://x.invalid/\u{200b}mcp\u{a0}"),
            "https://x.invalid/mcp"
        );
    }

    #[test]
    fn a_paste_is_told_apart_by_its_shape() {
        assert!(looks_like_json(r#"{"mcpServers":{}}"#));
        assert!(looks_like_json("[\n{}]"));
        assert!(looks_like_json(r#""docs": {"url": "x"}"#));
        assert!(!looks_like_json("npx -y server"));
        assert!(is_loopback_without_scheme("localhost:3000/mcp"));
        assert!(is_loopback_without_scheme("127.0.0.1"));
        assert!(is_loopback_without_scheme("[::1]:8080"));
        assert!(!is_loopback_without_scheme("example.com:3000"));
        assert!(!is_loopback_without_scheme("localhost:port"));
        assert!(looks_like_link("https://x.invalid/mcp"));
        assert!(looks_like_link("cursor://anysphere.cursor-deeplink/mcp/install?name=x"));
        assert!(!looks_like_link("C:\\path\\server.exe"));
        assert!(!looks_like_link("npx -y server"));
    }

    #[test]
    fn a_documented_command_loses_its_prompt_and_curly_quotes() {
        assert_eq!(normalize_command_line("$ npx -y server"), "npx -y server");
        assert_eq!(normalize_command_line("❯ npx server"), "npx server");
        assert_eq!(
            normalize_command_line("PS C:\\repo> npx server"),
            "npx server"
        );
        assert_eq!(
            normalize_command_line("npx \u{201c}@foo/server\u{201d}"),
            "npx \"@foo/server\""
        );
        assert_eq!(
            normalize_command_line("npx server \u{2014}port 3000"),
            "npx server --port 3000"
        );
        assert_eq!(normalize_command_line("npx server --local"), "npx server --local");
    }

    #[test]
    fn a_refused_line_names_its_own_note() {
        let error = ShellWordsError::with("shell-operator", "operator", "|");
        assert_eq!(
            shell_error_note(&error),
            McpImportNote::new("shell-operator").with("operator", "|")
        );
        let error = ShellWordsError::with("unterminated-quote", "quote", "'");
        assert_eq!(
            shell_error_note(&error),
            McpImportNote::new("shell-unterminated-quote").with("quote", "'")
        );
        let error = ShellWordsError::with("multiple-commands", "x", "y");
        assert_eq!(shell_error_note(&error).code, "shell-multiple-commands");
        let error = ShellWordsError::with("unsupported-expansion", "expansion", "${A:?}");
        assert_eq!(shell_error_note(&error).code, "shell-expansion");
    }

    #[test]
    fn a_paste_of_nothing_is_an_empty_input() {
        let result = parse_mcp_import("   ", &options(), &parse_json);
        assert_eq!(codes(&top_notes(&result)), ["empty-input"]);
        assert!(matches!(result, McpImportResult::Err { .. }));
        let result = parse_mcp_import("echo a | b", &options(), &parse_json);
        assert_eq!(codes(&top_notes(&result)), ["shell-operator"]);
    }

    #[test]
    fn a_command_line_becomes_a_server_named_after_its_package() {
        let result = parse_mcp_import(
            "npx -y @modelcontextprotocol/server-git",
            &options(),
            &parse_json,
        );
        let servers = servers(result);
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].name, "git");
        assert_eq!(servers[0].source, McpImportFormat::CommandLine);
        assert_eq!(
            servers[0].config.get("command").and_then(|value| value.as_str()),
            Some("npx")
        );
        assert!(servers[0]
            .notes
            .iter()
            .any(|note| note.code == "name-derived"));
    }

    #[test]
    fn a_json_paste_becomes_its_servers() {
        let result = parse_mcp_import(
            r#"{"mcpServers":{"docs":{"url":"https://example.com/mcp","headers":{"X-Key":"v"}}}}"#,
            &options(),
            &parse_json,
        );
        let servers = servers(result);
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].name, "docs");
        assert_eq!(servers[0].source, McpImportFormat::McpServersJson);
        assert_eq!(
            servers[0]
                .config
                .get("url")
                .and_then(|value| value.as_str()),
            Some("https://example.com/mcp")
        );
    }

    #[test]
    fn a_bad_json_paste_says_what_the_parser_said() {
        let result = parse_mcp_import("{not json", &options(), &parse_json);
        let notes = top_notes(&result);
        assert_eq!(notes[0].code, "invalid-json");
        assert_eq!(notes[0].params[0].0, "detail");
    }

    #[test]
    fn a_fragment_copied_from_a_config_is_read_as_an_entry() {
        // The comma the line was cut out with is dropped, and the fragment is wrapped in braces.
        let result = parse_mcp_import(
            r#""docs": {"url": "https://example.com/mcp"},"#,
            &options(),
            &parse_json,
        );
        let servers = servers(result);
        assert_eq!(servers[0].name, "docs");
    }

    #[test]
    fn a_name_in_use_is_reported_and_a_derived_one_avoids_it() {
        let mut taken = options();
        taken.taken_names = vec!["docs".to_string()];
        let result = parse_mcp_import(
            r#"{"mcpServers":{"docs":{"url":"https://example.com/mcp"}}}"#,
            &taken,
            &parse_json,
        );
        let servers = servers(result);
        // The source chose the name: it is kept, and the panel is told.
        assert_eq!(servers[0].name, "docs");
        let taken_note = servers[0]
            .notes
            .iter()
            .find(|note| note.code == "name-taken")
            .expect("name-taken");
        assert_eq!(
            taken_note.params,
            vec![
                ("name".to_string(), "docs".to_string()),
                ("suggestedName".to_string(), "docs-2".to_string()),
            ]
        );
    }

    #[test]
    fn two_servers_of_one_paste_do_not_share_a_name() {
        let result = parse_mcp_import(
            r#"{"mcpServers":{"docs":{"url":"https://example.com/mcp"},"docs":{"url":"https://example.com/mcp"}}}"#,
            &options(),
            &parse_json,
        );
        let servers = servers(result);
        assert_eq!(
            servers.iter().map(|server| server.name.as_str()).collect::<Vec<&str>>(),
            ["docs", "docs-2"]
        );
    }

    #[test]
    fn a_name_is_derived_from_the_command_or_the_url() {
        let config = ConfigValue::object(vec![(
            "url",
            s("https://mcp.notion.com/mcp"),
        )]);
        assert_eq!(derive_name(&config), "notion");
        let config = ConfigValue::object(vec![
            ("command", s("npx")),
            (
                "args",
                ConfigValue::Array(vec![s("-y"), s("@modelcontextprotocol/server-git")]),
            ),
        ]);
        assert_eq!(derive_name(&config), "git");
        // `npx mcp-remote <url>` bridges a remote server: the URL names it.
        let config = ConfigValue::object(vec![
            ("command", s("npx")),
            ("args", ConfigValue::Array(vec![s("mcp-remote"), s("https://mcp.notion.com/mcp")])),
        ]);
        assert_eq!(derive_name(&config), "notion");
        // Nothing names it.
        let config = ConfigValue::object(vec![("command", s("node")), ("args", ConfigValue::Array(vec![s("server.py")]))]);
        assert_eq!(derive_name(&config), "");
    }

    #[test]
    fn a_placeholder_address_is_validated_with_a_stand_in() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://<your-host>/mcp")]);
        draft.oauth.callback_url = Some(vec![text("http://localhost:<port>/callback")]);
        let server = finish_draft(draft, &parse_json).unwrap();
        let paths = field_paths(&server);
        assert!(paths.contains(&path_key(&McpImportPath::Url)));
        assert!(paths.contains(&path_key(&McpImportPath::Oauth("callbackUrl"))));
        let filled = with_filled_placeholders(&server);
        assert_eq!(
            filled.get("url").and_then(|value| value.as_str()),
            Some("https://placeholder.invalid/")
        );
        assert!(filled
            .get("oauth")
            .and_then(|oauth| oauth.get("callbackUrl"))
            .is_none());
        assert_eq!(
            server.config.get("url").and_then(|value| value.as_str()),
            Some("https://<your-host>/mcp"),
            "the paste itself is untouched"
        );
    }

    #[test]
    fn a_literal_secret_is_found_in_the_order_of_its_key() {
        let config = ConfigValue::object(vec![
            ("command", s("deploy --token abc")),
            (
                "args",
                ConfigValue::Array(vec![s("--token"), s("abc"), s("--port"), s("3000")]),
            ),
            (
                "env",
                ConfigValue::object(vec![("API_KEY", s("abc")), ("MODE", s("fast"))]),
            ),
            (
                "headers",
                ConfigValue::object(vec![("Authorization", s("Bearer abc"))]),
            ),
            ("url", s("https://x.invalid/mcp?token=abc")),
            (
                "oauth",
                ConfigValue::object(vec![("clientSecret", s("abc"))]),
            ),
        ]);
        let paths = find_literal_secret_paths(&config, &parse_json);
        assert_eq!(
            paths,
            vec![
                McpImportPath::Command,
                McpImportPath::Args(1),
                McpImportPath::Env("API_KEY".to_string()),
                McpImportPath::Url,
                McpImportPath::Headers("Authorization".to_string()),
                McpImportPath::Oauth("clientSecret"),
            ]
        );
        // A reference and a `!command` are not literal secrets.
        let config = ConfigValue::object(vec![(
            "env",
            ConfigValue::object(vec![("API_KEY", s("${API_KEY}")), ("OTHER", s("!op read"))]),
        )]);
        assert!(find_literal_secret_paths(&config, &parse_json).is_empty());
    }

    fn placeholder_server() -> McpImportServer {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.headers = vec![(
            "Authorization".to_string(),
            vec![text("Bearer YOUR_TOKEN")],
        )];
        draft.oauth = DraftOAuth::default();
        finish_draft(draft, &parse_json).unwrap()
    }

    #[test]
    fn a_filled_field_is_escaped_where_pi_resolves_it() {
        let server = placeholder_server();
        let result = fill_mcp_import_fields(
            &server,
            &[(
                "headers.Authorization".to_string(),
                McpImportFieldValue::Text("a$b".to_string()),
            )],
            &[],
            &parse_json,
        );
        let McpImportFillResult::Ok {
            config,
            secret_paths,
        } = result
        else {
            panic!("{result:?}");
        };
        assert_eq!(
            config
                .get("headers")
                .and_then(|headers| headers.get("Authorization"))
                .and_then(|value| value.as_str()),
            Some("Bearer a$$b")
        );
        assert_eq!(secret_paths, ["headers.Authorization"]);
    }

    #[test]
    fn a_reference_is_stored_as_a_variable() {
        let server = placeholder_server();
        let result = fill_mcp_import_fields(
            &server,
            &[(
                "headers.Authorization".to_string(),
                McpImportFieldValue::Reference("HOST_TOKEN".to_string()),
            )],
            &[],
            &parse_json,
        );
        let McpImportFillResult::Ok {
            config,
            secret_paths,
        } = result
        else {
            panic!("{result:?}");
        };
        assert_eq!(
            config
                .get("headers")
                .and_then(|headers| headers.get("Authorization"))
                .and_then(|value| value.as_str()),
            Some("Bearer ${HOST_TOKEN}")
        );
        assert!(
            secret_paths.is_empty(),
            "a reference is not a literal secret"
        );
    }

    #[test]
    fn a_blank_optional_field_removes_its_value() {
        let server = placeholder_server();
        let result = fill_mcp_import_fields(
            &server,
            &[(
                "headers.Authorization".to_string(),
                McpImportFieldValue::Text("  ".to_string()),
            )],
            &[],
            &parse_json,
        );
        let McpImportFillResult::Ok { config, .. } = result else {
            panic!("{result:?}");
        };
        assert!(
            config.get("headers").is_none(),
            "an empty Authorization header is removed, so pi signs in with OAuth"
        );
    }

    #[test]
    fn a_reference_needs_a_variable_name_and_a_value_pi_resolves() {
        let server = placeholder_server();
        let result = fill_mcp_import_fields(
            &server,
            &[
                (
                    "headers.Authorization".to_string(),
                    McpImportFieldValue::Reference("  ".to_string()),
                ),
            ],
            &[],
            &parse_json,
        );
        assert_eq!(
            match &result {
                McpImportFillResult::Err { notes } => codes(notes),
                other => panic!("{other:?}"),
            },
            ["field-reference-invalid"]
        );

        // A server whose field fills the URL: pi substitutes nothing there.
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp?key=<your key>")]);
        let server = finish_draft(draft, &parse_json).unwrap();
        let result = fill_mcp_import_fields(
            &server,
            &[(
                "url".to_string(),
                McpImportFieldValue::Reference("HOST_KEY".to_string()),
            )],
            &[],
            &parse_json,
        );
        let McpImportFillResult::Err { notes } = result else {
            panic!("{result:?}");
        };
        assert_eq!(
            notes[0].params,
            vec![
                ("field".to_string(), "url".to_string()),
                ("problem".to_string(), "target".to_string()),
            ]
        );
    }

    #[test]
    fn a_required_field_left_blank_is_a_note() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.headers = vec![("X-Key".to_string(), vec![text("YOUR_KEY")])];
        let server = finish_draft(draft, &parse_json).unwrap();
        let field = &server.fields[0];
        assert_eq!(field.reason, McpImportFieldReason::Placeholder);
        assert!(!field.optional, "only an Authorization header is optional");
        let result = fill_mcp_import_fields(&server, &[], &[], &parse_json);
        assert_eq!(
            match &result {
                McpImportFillResult::Err { notes } => codes(notes),
                other => panic!("{other:?}"),
            },
            ["field-required"]
        );
    }

    #[test]
    fn a_url_placeholder_is_encoded_for_the_url() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp?key=<your key>")]);
        let server = finish_draft(draft, &parse_json).unwrap();
        let result = fill_mcp_import_fields(
            &server,
            &[(
                "url".to_string(),
                McpImportFieldValue::Text("a b/c".to_string()),
            )],
            &[],
            &parse_json,
        );
        let McpImportFillResult::Ok { config, .. } = result else {
            panic!("{result:?}");
        };
        assert_eq!(
            config.get("url").and_then(|value| value.as_str()),
            Some("https://example.com/mcp?key=a%20b%2Fc")
        );
        assert_eq!(encode_uri_component("a b/c"), "a%20b%2Fc");
        assert_eq!(encode_uri_component("A-z_0.9!~*'()"), "A-z_0.9!~*'()");
    }

    #[test]
    fn a_pastes_own_secret_can_become_a_reference() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.headers = vec![(
            "Authorization".to_string(),
            vec![text("Bearer abc123")],
        )];
        let server = finish_draft(draft, &parse_json).unwrap();
        assert!(server.fields.is_empty());
        assert_eq!(
            referenceable_literal_secrets(&server, &parse_json),
            ["headers.Authorization"]
        );
        let result = fill_mcp_import_fields(
            &server,
            &[],
            &[(
                "headers.Authorization".to_string(),
                "HOST_TOKEN".to_string(),
            )],
            &parse_json,
        );
        let McpImportFillResult::Ok {
            config,
            secret_paths,
        } = result
        else {
            panic!("{result:?}");
        };
        assert_eq!(
            config
                .get("headers")
                .and_then(|headers| headers.get("Authorization"))
                .and_then(|value| value.as_str()),
            Some("Bearer ${HOST_TOKEN}"),
            "the scheme stays before the reference"
        );
        assert!(secret_paths.is_empty());
        // A label that is not a referenceable secret is refused.
        let result = fill_mcp_import_fields(
            &server,
            &[],
            &[("env.NOPE".to_string(), "X".to_string())],
            &parse_json,
        );
        assert_eq!(
            match &result {
                McpImportFillResult::Err { notes } => codes(notes),
                other => panic!("{other:?}"),
            },
            ["field-reference-invalid"]
        );
    }

    #[test]
    fn a_literal_secret_in_the_result_is_noted() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp?token=abc")]);
        let mut server = finish_draft(draft, &parse_json).unwrap();
        note_finished_config(&mut server, &parse_json);
        assert_eq!(codes(&server.notes), ["literal-secret"]);
        assert_eq!(
            server.notes[0].params,
            vec![("field".to_string(), "url".to_string())]
        );
    }

    #[test]
    fn a_header_reference_to_the_hosts_environment_is_noted() {
        // pi syntax: the references are kept as written, not escaped as literal `$`.
        let mut draft = ServerDraft::new(McpImportFormat::PiMcpAdd, true);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![Segment::Pi {
            text: "https://example.com/mcp".to_string(),
        }]);
        draft.headers = vec![
            (
                "Authorization".to_string(),
                vec![Segment::Pi {
                    text: "Bearer ${HOST_TOKEN}".to_string(),
                }],
            ),
            (
                "X-Client".to_string(),
                vec![Segment::Pi {
                    text: "${CLIENT}".to_string(),
                }],
            ),
        ];
        let mut server = finish_draft(draft, &parse_json).unwrap();
        note_finished_config(&mut server, &parse_json);
        assert_eq!(
            codes(&server.notes),
            ["header-env-reference", "header-env-reference"]
        );
        assert_eq!(
            server.notes[0].params,
            vec![
                ("header".to_string(), "Authorization".to_string()),
                ("names".to_string(), "HOST_TOKEN".to_string()),
            ]
        );
    }

    #[test]
    fn the_path_helpers_read_and_write_a_config() {
        let mut config = ConfigValue::object(vec![
            ("url", s("https://example.com/mcp")),
            ("headers", ConfigValue::object(vec![("X-Key", s("v"))])),
        ]);
        set_path(
            &mut config,
            &McpImportPath::Headers("X-Key".to_string()),
            Some("w".to_string()),
        );
        assert_eq!(
            read_path(&config, &McpImportPath::Headers("X-Key".to_string())),
            Some(s("w"))
        );
        set_path(&mut config, &McpImportPath::Headers("X-Key".to_string()), None);
        assert!(config.get("headers").is_none(), "the record emptied");
        set_path(&mut config, &McpImportPath::Url, None);
        assert_eq!(
            read_path(&config, &McpImportPath::Url),
            Some(s("https://example.com/mcp")),
            "url is only written when it has a value"
        );
        assert_eq!(path_root(&McpImportPath::Oauth("scope")), "oauth");
        assert_eq!(PATH_ORDER_LEN, 7);
    }

    #[test]
    fn a_reference_name_problem_is_missing_or_name() {
        assert_eq!(reference_name_problem(""), "missing");
        assert_eq!(reference_name_problem("  "), "missing");
        assert_eq!(reference_name_problem("a-b"), "name");
    }

    #[test]
    fn an_authorization_scheme_keeps_its_whitespace() {
        assert_eq!(authorization_scheme("Bearer abc"), "Bearer ");
        assert_eq!(authorization_scheme("bearer\tabc"), "bearer\t");
        assert_eq!(authorization_scheme("Basic abc"), "Basic ");
        assert_eq!(authorization_scheme("abc"), "");
        assert_eq!(authorization_scheme("Bearer"), "");
    }
}


#[cfg(test)]
mod mcp_import_depth_tests {
    use super::*;

    #[test]
    fn normalization_strips_fences_invisible_characters_and_links() {
        assert_eq!(
            normalize_paste("\u{200b}```json\nhttps://example.test/mcp\n```\u{200b}"),
            "https://example.test/mcp"
        );
        assert_eq!(normalize_paste("`https://example.test/mcp`"), "https://example.test/mcp");
        assert_eq!(normalize_paste("<https://example.test/mcp>"), "https://example.test/mcp");
        assert_eq!(
            normalize_paste("[install](https://example.test/install)"),
            "https://example.test/install"
        );
    }

    #[test]
    fn pasted_text_shape_recognizers_follow_the_source() {
        assert!(looks_like_json("{}"));
        assert!(looks_like_json("[\"x\"]"));
        assert!(looks_like_json("\"key\": {"));
        assert!(!looks_like_json("not json"));
        assert!(is_loopback_without_scheme("localhost:3000/path"));
        assert!(is_loopback_without_scheme("127.0.0.1"));
        assert!(is_loopback_without_scheme("[::1]?x=1"));
        assert!(!is_loopback_without_scheme("localhost:abc"));
        assert!(looks_like_link("https://example.test"));
        assert!(!looks_like_link("C:\\path"));
    }

    #[test]
    fn reference_names_split_missing_from_invalid() {
        assert_eq!(reference_name_problem(""), "missing");
        assert_eq!(reference_name_problem("   "), "missing");
        assert_eq!(reference_name_problem("A B"), "name");
        assert_eq!(encode_uri_component("a b/c"), "a%20b%2Fc");
        assert_eq!(authorization_scheme("Bearer token"), "Bearer ");
        assert_eq!(authorization_scheme("Basic x"), "Basic ");
        assert_eq!(authorization_scheme("plain x"), "");
    }

    #[test]
    fn a_server_name_is_derived_from_url_command_or_args() {
        let url_config = ConfigValue::object(vec![(
            "url".to_string(),
            ConfigValue::String("https://example.test/mcp".to_string()),
        )]);
        assert_eq!(derive_name(&url_config), name_from_url("https://example.test/mcp"));
        let command_config = ConfigValue::object(vec![
            ("command".to_string(), ConfigValue::String("npx".to_string())),
            (
                "args".to_string(),
                ConfigValue::Array(vec![ConfigValue::String("@scope/pkg".to_string())]),
            ),
        ]);
        assert_eq!(derive_name(&command_config), name_from_package("@scope/pkg"));
    }

    #[test]
    fn paths_have_technical_labels_and_keys() {
        assert_eq!(path_key(&McpImportPath::Args(2)), "args\0 2".replace(' ', ""));
        assert_eq!(path_label(&McpImportPath::Args(2)), "args[2]");
        assert_eq!(path_label(&McpImportPath::Headers("Authorization".to_string())), "headers.Authorization");
        assert_eq!(path_key(&McpImportPath::Env("TOKEN".to_string())), "env\0TOKEN");
        assert!(is_resolved_path(&McpImportPath::Oauth("clientSecret")));
        assert!(is_resolved_path(&McpImportPath::Headers("X".to_string())));
        assert!(!is_resolved_path(&McpImportPath::Url));
        assert!(expands_home(&McpImportPath::Cwd));
        assert!(!expands_home(&McpImportPath::Url));
    }
}
}
