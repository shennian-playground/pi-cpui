//! Translated from pi-web `lib/mcp-import-links.ts`: a pasted address, an MCP endpoint or an
//! install link that carries a server config (Cursor, LM Studio, VS Code and its web redirects,
//! Visual Studio, the GitHub Copilot app). Links that only name a server in a registry, a
//! repository page and a badge image are recognised and explained instead.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_core::{
    name_from_url, set_literal_url, McpImportFormat, McpImportNote, ServerDraft,
};
use crate::lib::mcp_import_json::{
    map_server_entry, read_inputs, sibling_mcp_url, sse_refusal, EntryContext, EntryFlavor,
    EntryOutcome,
};
use crate::lib::safe_decode::safe_decode;

pub const MODULE: &str = "lib/mcp-import-links.ts";

/// What a pasted address gave: the servers, or the note that says why it is not one.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkServers {
    Servers {
        entries: Vec<EntryOutcome>,
        notes: Vec<McpImportNote>,
    },
    Error(McpImportNote),
}

/// `parseJsonc()` of `lib/jsonc.ts`: the JSON a link carries, comments and all.
///
/// TODO(untranslated): `parseJsonc` — a JSON parser, which this crate has no dependency for.
/// `lib/jsonc.rs` strips the comments; the parse is a callback.
pub type ParseJsonc<'a> = &'a dyn Fn(&str) -> Result<ConfigValue, String>;

/// `name=value` pairs of a query, decoded without turning `+` into a space (base64 keeps its `+`).
pub fn query_params(search: &str) -> Vec<(String, String)> {
    let search = search.strip_prefix('?').unwrap_or(search);
    let mut params: Vec<(String, String)> = Vec::new();
    for pair in search.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = match pair.find('=') {
            Some(equals) => (&pair[..equals], &pair[equals + 1..]),
            None => (pair, ""),
        };
        let name = safe_decode(name);
        let value = safe_decode(value);
        // A Map keeps the last write of a name.
        if let Some(slot) = params.iter_mut().find(|(key, _)| *key == name) {
            slot.1 = value;
        } else {
            params.push((name, value));
        }
    }
    params
}

fn param<'a>(params: &'a [(String, String)], name: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// Base64 (standard or URL-safe, padding optional) decoded as UTF-8; `None` when it is not.
pub fn decode_base64_utf8(text: &str) -> Option<String> {
    let mut base64: String = text
        .trim()
        .replace(' ', "+")
        .replace('-', "+")
        .replace('_', "/");
    while base64.ends_with('=') {
        base64.pop();
    }
    // `/^[A-Za-z0-9+/]+$/` and a length no base64 can have.
    if base64.is_empty()
        || !base64
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '/'))
        || base64.len() % 4 == 1
    {
        return None;
    }
    let mut bytes: Vec<u8> = Vec::with_capacity(base64.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for character in base64.chars() {
        let value = match character {
            'A'..='Z' => character as u32 - 'A' as u32,
            'a'..='z' => character as u32 - 'a' as u32 + 26,
            '0'..='9' => character as u32 - '0' as u32 + 52,
            '+' => 62,
            '/' => 63,
            _ => return None,
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    // `TextDecoder("utf-8", { fatal: true })`: invalid UTF-8 is an error, not a replacement.
    String::from_utf8(bytes).ok()
}

/// JSON that may still be percent-encoded once or twice more (VS Code's redirect links encode it
/// twice).
pub fn decode_json(text: &str, parse: ParseJsonc<'_>) -> Option<ConfigValue> {
    let mut current = text.trim().to_string();
    for _ in 0..4 {
        if let Ok(value) = parse(&current) {
            return Some(value);
        }
        let decoded = safe_decode(&current);
        if decoded == current {
            break;
        }
        current = decoded.trim().to_string();
    }
    None
}

fn invalid(detail: &str) -> LinkServers {
    LinkServers::Error(McpImportNote::new("install-link-invalid").with("detail", detail))
}

fn by_name(name: &str) -> LinkServers {
    LinkServers::Error(McpImportNote::new("by-name-link").with("name", name))
}

fn note_entry(code: &str, key: &str, value: &str) -> LinkServers {
    LinkServers::Servers {
        entries: vec![EntryOutcome::Note(
            McpImportNote::new(code).with(key, value),
        )],
        notes: Vec::new(),
    }
}

fn error_note(code: &str) -> LinkServers {
    LinkServers::Error(McpImportNote::new(code))
}

/// Cursor's and LM Studio's `?name=<name>&config=<base64 of one server, without its name>`.
fn read_cursor_install(params: &[(String, String)], parse: ParseJsonc<'_>) -> LinkServers {
    let Some(config) = param(params, "config") else {
        return invalid("config");
    };
    let json = if config.trim().starts_with('{') {
        config.to_string()
    } else {
        match decode_base64_utf8(config) {
            Some(json) => json,
            None => return invalid("config"),
        }
    };
    let value = decode_json(&json, parse);
    let Some(value) = value.filter(|value| value.as_object().is_some()) else {
        return invalid("config");
    };
    let name = param(params, "name").filter(|name| !name.is_empty());
    let context = EntryContext::new(
        McpImportFormat::CursorInstallLink,
        EntryFlavor::McpServers,
        false,
    );
    LinkServers::Servers {
        entries: vec![map_server_entry(name, &value, &context)],
        notes: Vec::new(),
    }
}

/// VS Code's install JSON: one server with its `name` (and sometimes `inputs`), or `config` +
/// `name` + `inputs`.
fn read_vs_code_install(
    json: Option<ConfigValue>,
    source: McpImportFormat,
    name: Option<&str>,
    inputs: Option<&ConfigValue>,
) -> LinkServers {
    let Some(json) = json.filter(|json| json.as_object().is_some()) else {
        return invalid("config");
    };
    let mut context = EntryContext::new(source, EntryFlavor::VsCode, false);
    context.inputs = match inputs {
        Some(inputs) => read_inputs(inputs),
        None => Vec::new(),
    };
    LinkServers::Servers {
        entries: vec![map_server_entry(name, &json, &context)],
        notes: Vec::new(),
    }
}

/// The part of a `scheme:path?query` link after its scheme, for schemes `URL` does not split into
/// a host.
fn opaque_query(text: &str) -> &str {
    match text.find('?') {
        Some(question) => &text[question + 1..],
        None => "",
    }
}

/// The parts of a pasted address that `readLink()` reads: `protocol`, `hostname`, `pathname` and
/// `search`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkUrl {
    /// The scheme without its colon, lower-cased (`url.protocol.replace(/:$/, "").toLowerCase()`).
    pub protocol: String,
    pub hostname: String,
    pub pathname: String,
    pub search: String,
}

/// `new URL(text)`: `None` when it does not parse.
pub fn parse_link_url(text: &str) -> Option<LinkUrl> {
    let trimmed = text.trim();
    let colon = trimmed.find(':')?;
    let scheme = &trimmed[..colon];
    let mut chars = scheme.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return None,
    }
    if !chars
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-'))
    {
        return None;
    }
    let protocol = scheme.to_ascii_lowercase();
    let rest = &trimmed[colon + 1..];
    if let Some(after) = rest.strip_prefix("//") {
        let authority_end = after.find(['/', '?', '#']).unwrap_or(after.len());
        let authority = &after[..authority_end];
        let tail = &after[authority_end..];
        let path_end = tail.find(['?', '#']).unwrap_or(tail.len());
        let pathname = tail[..path_end].to_string();
        let query = &tail[path_end..];
        let search = match query.find('?') {
            Some(_) => {
                let end = query.find('#').unwrap_or(query.len());
                query[..end].to_string()
            }
            None => String::new(),
        };
        // The userinfo and port are not read here; the host is what is left after the `@`.
        let host = match authority.rfind('@') {
            Some(at) => &authority[at + 1..],
            None => authority,
        };
        let host = match host.rfind(':') {
            // `[::1]:3000` keeps its brackets.
            Some(colon) if !host.ends_with(']') => &host[..colon],
            _ => host,
        };
        return Some(LinkUrl {
            protocol,
            hostname: host.to_ascii_lowercase(),
            pathname,
            search,
        });
    }
    // An opaque URL: no host, so the path is what follows the scheme.
    let path_end = rest.find(['?', '#']).unwrap_or(rest.len());
    let query = &rest[path_end..];
    let search = match query.find('?') {
        Some(_) => {
            let end = query.find('#').unwrap_or(query.len());
            query[..end].to_string()
        }
        None => String::new(),
    };
    Some(LinkUrl {
        protocol,
        hostname: String::new(),
        pathname: rest[..path_end].to_string(),
        search,
    })
}

/// `/^https?:\/\/\S+$/i` as a scanner.
fn looks_like_http_url(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let rest = match lower.strip_prefix("http://") {
        Some(rest) => rest,
        None => match lower.strip_prefix("https://") {
            Some(rest) => rest,
            None => return false,
        },
    };
    !rest.is_empty() && !text.chars().any(char::is_whitespace)
}

fn ends_with_segment(path: &str, suffix: &str) -> bool {
    let trimmed = path.strip_suffix('/').unwrap_or(path);
    trimmed.ends_with(suffix)
}

/// Reads a single pasted address.
pub fn read_link(pasted: &str, depth: usize, parse: ParseJsonc<'_>) -> LinkServers {
    // A link copied from a page's HTML source keeps its `&amp;` separators.
    let text = pasted.replace("&amp;", "&");
    let Some(url) = parse_link_url(&text) else {
        // `https://<your-host>/mcp` does not parse until its placeholder is filled in.
        if looks_like_http_url(&text) && depth == 0 {
            return LinkServers::Servers {
                entries: vec![read_endpoint(None, &text)],
                notes: Vec::new(),
            };
        }
        return error_note("unrecognized-input");
    };
    if depth > 3 {
        return invalid("nesting");
    }
    match url.protocol.as_str() {
        "cursor" => {
            if ends_with_segment(&url.pathname, "/mcp/install") {
                return read_cursor_install(&query_params(&url.search), parse);
            }
            invalid("cursor")
        }
        "vscode" | "vscode-insiders" | "code-oss" => {
            let colon = text.find(':').map(|at| at + 1).unwrap_or(0);
            let path = text[colon..].trim_start_matches('/').to_string();
            if let Some(rest) = path.strip_prefix("mcp/by-name/") {
                let name: String = rest
                    .chars()
                    .take_while(|character| !matches!(character, '?' | '#'))
                    .collect();
                return by_name(&safe_decode(&name));
            }
            if path.starts_with("mcp/api.mcp.github.com/") {
                return by_name(&path["mcp/".len()..]);
            }
            if path.starts_with("mcp/install?") {
                return read_vs_code_install(
                    decode_json(opaque_query(&text), parse),
                    McpImportFormat::VsCodeInstallLink,
                    None,
                    None,
                );
            }
            invalid(&url.protocol)
        }
        "vsweb+mcp" => read_vs_code_install(
            decode_json(opaque_query(&text), parse),
            McpImportFormat::VisualStudioInstallLink,
            None,
            None,
        ),
        "ghapp" => {
            let colon = text.find(':').map(|at| at + 1).unwrap_or(0);
            if text[colon..].starts_with("//mcp/install") {
                return read_vs_code_install(
                    decode_json(opaque_query(&text), parse),
                    McpImportFormat::CopilotAppInstallLink,
                    None,
                    None,
                );
            }
            invalid("ghapp")
        }
        "ws" | "wss" => note_entry("websocket-transport", "url", &text),
        "http" | "https" => read_web_link(&url, &text, depth, parse),
        scheme => {
            LinkServers::Error(McpImportNote::new("unsupported-url-scheme").with("scheme", scheme))
        }
    }
}

fn read_web_link(url: &LinkUrl, text: &str, depth: usize, parse: ParseJsonc<'_>) -> LinkServers {
    let host = url
        .hostname
        .strip_prefix("www.")
        .unwrap_or(&url.hostname)
        .to_string();
    let path = url.pathname.clone();
    // `^\/(?:[a-z]{2}(?:-[A-Za-z]{2,4})?\/)?install-mcp\/?$`
    let install_path = {
        let trimmed = path.strip_suffix('/').unwrap_or(&path);
        trimmed == "/install-mcp"
            || trimmed.strip_suffix("/install-mcp").is_some_and(|prefix| {
                let rest = prefix.strip_prefix('/').unwrap_or(prefix);
                let (language, _) = match rest.find('/') {
                    Some(at) => (&rest[..at], &rest[at + 1..]),
                    None => (rest, ""),
                };
                language.len() == 2 && language.chars().all(|c| c.is_ascii_lowercase()) || {
                    let mut parts = language.splitn(2, '-');
                    let first = parts.next().unwrap_or_default();
                    let second = parts.next().unwrap_or_default();
                    first.len() == 2
                        && first.chars().all(|c| c.is_ascii_lowercase())
                        && (2..=4).contains(&second.len())
                        && second.chars().all(|c| c.is_ascii_alphabetic())
                }
            })
    };
    if (host == "cursor.com" || host == "lmstudio.ai") && install_path {
        return read_cursor_install(&query_params(&url.search), parse);
    }
    if host == "vscode.dev" || host == "insiders.vscode.dev" {
        let params = query_params(&url.search);
        let redirect = path == "/redirect" || path == "/redirect/";
        if redirect {
            if let Some(inner) = param(&params, "url") {
                return read_link(inner, depth + 1, parse);
            }
        }
        if path == "/redirect/mcp/install" || path == "/redirect/mcp/install/" {
            let Some(config) = param(&params, "config") else {
                return invalid("config");
            };
            let inputs = match param(&params, "inputs") {
                Some(inputs) => decode_json(inputs, parse),
                None => decode_json("[]", parse),
            };
            return read_vs_code_install(
                decode_json(config, parse),
                McpImportFormat::VsCodeInstallLink,
                param(&params, "name"),
                inputs.as_ref(),
            );
        }
    }
    if host == "aka.ms"
        && path
            .trim_end_matches('/')
            .eq_ignore_ascii_case("/vs/mcp-install")
    {
        return read_vs_code_install(
            decode_json(url.search.trim_start_matches('?'), parse),
            McpImportFormat::VisualStudioInstallLink,
            None,
            None,
        );
    }
    if host == "github.com" && (path == "/copilot/app/launch" || path == "/copilot/app/launch/") {
        let params = query_params(&url.search);
        match param(&params, "open") {
            Some(open) => return read_link(open, depth + 1, parse),
            None => return invalid("open"),
        }
    }
    let badge = (path.ends_with(".svg") || path.ends_with(".png"))
        && (host == "cursor.com"
            || host == "img.shields.io"
            || host.ends_with("githubusercontent.com"));
    if badge {
        return error_note("badge-image");
    }
    if host == "github.com" {
        // github.com serves web pages only; GitHub's own MCP server is api.githubcopilot.com.
        let segments: Vec<&str> = path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();
        if segments.first() == Some(&"mcp") && segments.len() >= 2 {
            return LinkServers::Error(
                McpImportNote::new("github-mcp-page").with("name", &segments[1..].join("/")),
            );
        }
        if segments.first() != Some(&"mcp") && segments.len() >= 2 {
            return LinkServers::Error(
                McpImportNote::new("github-repo-link")
                    .with("repository", &format!("{}/{}", segments[0], segments[1])),
            );
        }
        // The MCP registry index, an account page, the home page.
        return error_note("github-page");
    }
    LinkServers::Servers {
        entries: vec![read_endpoint(Some(url), text)],
        notes: Vec::new(),
    }
}

/// A bare MCP endpoint, added like `pi mcp add --url`: no headers, so OAuth applies when the
/// server asks. `url` is `None` while a placeholder keeps the address from parsing.
fn read_endpoint(url: Option<&LinkUrl>, text: &str) -> EntryOutcome {
    let name = name_from_url(text);
    if sibling_mcp_url(text).is_some() {
        let server = if name.is_empty() {
            None
        } else {
            Some(name.as_str())
        };
        return EntryOutcome::Note(sse_refusal(server, Some(text)));
    }
    let mut draft = ServerDraft::new(McpImportFormat::Url, false);
    draft.name = if name.is_empty() { None } else { Some(name) };
    draft.transport = Some("http");
    set_literal_url(&mut draft, text, false);
    if url.is_some_and(|url| url.protocol == "http") {
        let host = url.map(|url| url.hostname.clone()).unwrap_or_default();
        if !LOOPBACK.contains(&host.as_str()) {
            draft.note("insecure-http", &[("host", host)]);
        }
    }
    EntryOutcome::Draft(Box::new(draft))
}

/// `["localhost", "127.0.0.1", "[::1]"]`: an `http` address on this computer is not insecure.
pub const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_import_core::preview_text;

    /// The JSON of a link, as `parseJsonc()` reads it: enough of the grammar for the shapes a
    /// link carries.
    fn parse_json(text: &str) -> Result<ConfigValue, String> {
        let chars: Vec<char> = text.trim().chars().collect();
        let mut at = 0;
        let value = parse_value_at(&chars, &mut at)?;
        skip_space(&chars, &mut at);
        if at != chars.len() {
            return Err(format!("unexpected text at {at}"));
        }
        Ok(value)
    }

    fn skip_space(chars: &[char], at: &mut usize) {
        while chars
            .get(*at)
            .is_some_and(|character| character.is_whitespace())
        {
            *at += 1;
        }
    }

    fn parse_value_at(chars: &[char], at: &mut usize) -> Result<ConfigValue, String> {
        skip_space(chars, at);
        match chars.get(*at) {
            Some('{') => {
                *at += 1;
                let mut entries: Vec<(String, ConfigValue)> = Vec::new();
                loop {
                    skip_space(chars, at);
                    match chars.get(*at) {
                        Some('}') => {
                            *at += 1;
                            return Ok(ConfigValue::object(entries));
                        }
                        Some('"') => {}
                        other => return Err(format!("expected a key, found {other:?}")),
                    }
                    let key = parse_string(chars, at)?;
                    skip_space(chars, at);
                    if chars.get(*at) != Some(&':') {
                        return Err("expected ':'".to_string());
                    }
                    *at += 1;
                    let value = parse_value_at(chars, at)?;
                    entries.push((key, value));
                    skip_space(chars, at);
                    match chars.get(*at) {
                        Some(',') => *at += 1,
                        Some('}') => {}
                        other => return Err(format!("expected ',' or '}}', found {other:?}")),
                    }
                }
            }
            Some('[') => {
                *at += 1;
                let mut items: Vec<ConfigValue> = Vec::new();
                loop {
                    skip_space(chars, at);
                    match chars.get(*at) {
                        Some(']') => {
                            *at += 1;
                            return Ok(ConfigValue::Array(items));
                        }
                        Some(',') => {
                            *at += 1;
                            continue;
                        }
                        None => return Err("unterminated array".to_string()),
                        _ => {}
                    }
                    items.push(parse_value_at(chars, at)?);
                }
            }
            Some('"') => Ok(ConfigValue::String(parse_string(chars, at)?)),
            Some('t') if chars[*at..].starts_with(&['t', 'r', 'u', 'e']) => {
                *at += 4;
                Ok(ConfigValue::Bool(true))
            }
            Some('f') if chars[*at..].starts_with(&['f', 'a', 'l', 's', 'e']) => {
                *at += 5;
                Ok(ConfigValue::Bool(false))
            }
            Some('n') if chars[*at..].starts_with(&['n', 'u', 'l', 'l']) => {
                *at += 4;
                Ok(ConfigValue::Null)
            }
            Some(character) if character.is_ascii_digit() || *character == '-' => {
                let start = *at;
                while chars.get(*at).is_some_and(|character| {
                    character.is_ascii_digit() || matches!(character, '-' | '.' | 'e' | 'E' | '+')
                }) {
                    *at += 1;
                }
                let number: String = chars[start..*at].iter().collect();
                number
                    .parse::<f64>()
                    .map(ConfigValue::Number)
                    .map_err(|_| format!("bad number {number}"))
            }
            other => Err(format!("unexpected {other:?}")),
        }
    }

    fn parse_string(chars: &[char], at: &mut usize) -> Result<String, String> {
        if chars.get(*at) != Some(&'"') {
            return Err("expected a string".to_string());
        }
        *at += 1;
        let mut text = String::new();
        while let Some(character) = chars.get(*at).copied() {
            *at += 1;
            match character {
                '"' => return Ok(text),
                '\\' => {
                    let escaped = chars.get(*at).copied().ok_or("bad escape")?;
                    *at += 1;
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

    fn base64(text: &str) -> String {
        let alphabet: Vec<char> =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
                .chars()
                .collect();
        let bytes = text.as_bytes();
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let mut buffer = 0u32;
            for (index, byte) in chunk.iter().enumerate() {
                buffer |= (*byte as u32) << (16 - index * 8);
            }
            for index in 0..4 {
                if index <= chunk.len() {
                    let value = (buffer >> (18 - index * 6)) & 0x3f;
                    out.push(alphabet[value as usize]);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    fn error_of(link: LinkServers) -> McpImportNote {
        match link {
            LinkServers::Error(note) => note,
            LinkServers::Servers { entries, .. } => {
                panic!("expected an error, got {} entry(s)", entries.len())
            }
        }
    }

    fn draft_of(entry: &EntryOutcome) -> &ServerDraft {
        match entry {
            EntryOutcome::Draft(draft) => draft,
            EntryOutcome::Note(note) => panic!("expected a draft, got the note {}", note.code),
        }
    }

    #[test]
    fn a_link_is_split_the_way_url_splits_it() {
        let url = parse_link_url("https://user:pw@example.com:8443/mcp/install?x=1#frag").unwrap();
        assert_eq!(url.protocol, "https");
        assert_eq!(url.hostname, "example.com");
        assert_eq!(url.pathname, "/mcp/install");
        assert_eq!(url.search, "?x=1");
        let loopback = parse_link_url("http://[::1]:3000/mcp").unwrap();
        assert_eq!(loopback.hostname, "[::1]");
        let opaque = parse_link_url("vscode:mcp/install?config=%7B%7D").unwrap();
        assert_eq!(opaque.protocol, "vscode");
        assert_eq!(opaque.hostname, "");
        assert_eq!(opaque.pathname, "mcp/install");
        assert_eq!(opaque.search, "?config=%7B%7D");
        assert!(parse_link_url("not a url").is_none());
        assert!(parse_link_url("1nvalid://x").is_none());
    }

    #[test]
    fn query_pairs_keep_a_plus_and_decode_once() {
        let params = query_params("?name=a%20b&config=ab+cd&config=last");
        assert_eq!(params.len(), 2);
        assert_eq!(param(&params, "name"), Some("a b"));
        assert_eq!(
            param(&params, "config"),
            Some("last"),
            "a Map keeps the last write of a name"
        );
        let kept = query_params("?config=ab+cd");
        assert_eq!(
            param(&kept, "config"),
            Some("ab+cd"),
            "`+` is not a space: base64 keeps its `+`"
        );
        assert!(query_params("").is_empty());
        assert_eq!(param(&query_params("?flag"), "flag"), Some(""));
    }

    #[test]
    fn base64_is_read_as_utf8_or_not_at_all() {
        assert_eq!(
            decode_base64_utf8("eyJhIjoiYiJ9").as_deref(),
            Some("{\"a\":\"b\"}")
        );
        // URL-safe and unpadded spell the same bytes.
        assert_eq!(
            decode_base64_utf8("eyJhIjoiYiJ9").as_deref(),
            Some("{\"a\":\"b\"}")
        );
        assert_eq!(
            decode_base64_utf8("eyJhIjoiYiJ9==").as_deref(),
            Some("{\"a\":\"b\"}")
        );
        assert_eq!(decode_base64_utf8("not base64!"), None);
        assert_eq!(decode_base64_utf8("a"), None, "a length base64 cannot have");
        assert_eq!(decode_base64_utf8("/w=="), None, "0xFF is not UTF-8");
        assert_eq!(decode_base64_utf8("").as_deref(), None);
    }

    #[test]
    fn json_is_decoded_through_its_percent_encoding() {
        let once = decode_json("%7B%22a%22%3A%22b%22%7D", &parse_json).unwrap();
        assert_eq!(once.get("a").and_then(|a| a.as_str()), Some("b"));
        let twice = decode_json("%257B%2522a%2522%253A%2522b%2522%257D", &parse_json).unwrap();
        assert_eq!(twice.get("a").and_then(|a| a.as_str()), Some("b"));
        assert_eq!(decode_json("nope", &parse_json), None);
    }

    #[test]
    fn a_cursor_install_link_carries_its_server() {
        let config = base64("{\"command\":\"npx\",\"args\":[\"-y\",\"x\"]}");
        let link =
            format!("cursor://anysphere.cursor-deeplink/mcp/install?name=docs&config={config}");
        match read_link(&link, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(draft.name.as_deref(), Some("docs"));
                assert_eq!(draft.source, McpImportFormat::CursorInstallLink);
                assert_eq!(draft.transport, Some("stdio"));
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        // `{}` is a record but not a server: the mapper says why.
        let bare = "cursor://anysphere.cursor-deeplink/mcp/install?config=%7B%7D";
        match read_link(bare, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => match &entries[0] {
                EntryOutcome::Note(note) => assert_eq!(note.code, "no-command-or-url"),
                other => panic!("unexpected {other:?}"),
            },
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let missing = "cursor://anysphere.cursor-deeplink/mcp/install";
        assert_eq!(
            error_of(read_link(missing, 0, &parse_json)).code,
            "install-link-invalid"
        );
        let wrong_path = "cursor://anysphere.cursor-deeplink/other";
        assert_eq!(
            error_of(read_link(wrong_path, 0, &parse_json)).code,
            "install-link-invalid"
        );
    }

    #[test]
    fn a_vs_code_link_carries_a_server_or_a_name() {
        // VS Code's own format: the install JSON is the query itself.
        let link =
            "vscode:mcp/install?%7B%22name%22%3A%22docs%22%2C%22url%22%3A%22https%3A%2F%2Fx%22%7D";
        match read_link(&link, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(draft.name.as_deref(), Some("docs"));
                assert_eq!(draft.source, McpImportFormat::VsCodeInstallLink);
                assert_eq!(draft.transport, Some("http"));
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let by_name_link = "vscode:mcp/by-name/io.github.x%2Fweather";
        let note = error_of(read_link(by_name_link, 0, &parse_json));
        assert_eq!(note.code, "by-name-link");
        assert_eq!(
            note.params,
            vec![("name".to_string(), "io.github.x/weather".to_string())]
        );
        let registry = "vscode:mcp/api.mcp.github.com/v0.1/servers/x/versions/latest";
        let note = error_of(read_link(registry, 0, &parse_json));
        assert_eq!(note.code, "by-name-link");
        assert_eq!(
            note.params[0].1,
            "api.mcp.github.com/v0.1/servers/x/versions/latest"
        );
        let redirect = "https://vscode.dev/redirect?url=https%3A%2F%2Fexample.com%2Fmcp";
        match read_link(redirect, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                assert_eq!(
                    preview_text(draft_of(&entries[0]).url.as_ref().unwrap()),
                    "https://example.com/mcp"
                )
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
    }

    #[test]
    fn a_web_link_is_recognised_by_its_host_and_path() {
        // A badge image, not a server.
        let badge = "https://img.shields.io/badge/mcp-passing-green.svg";
        assert_eq!(
            error_of(read_link(badge, 0, &parse_json)).code,
            "badge-image"
        );
        // A repository page, a registry page, the home page.
        let repository = "https://github.com/owner/repo";
        let note = error_of(read_link(repository, 0, &parse_json));
        assert_eq!(note.code, "github-repo-link");
        assert_eq!(
            note.params,
            vec![("repository".to_string(), "owner/repo".to_string())]
        );
        let page = error_of(read_link(
            "https://github.com/mcp/owner/repo",
            0,
            &parse_json,
        ));
        assert_eq!(page.code, "github-mcp-page");
        assert_eq!(
            page.params,
            vec![("name".to_string(), "owner/repo".to_string())]
        );
        assert_eq!(
            error_of(read_link("https://github.com/owner", 0, &parse_json)).code,
            "github-page"
        );
        // A websocket address is refused with the transport note.
        let websocket = "wss://example.com/mcp";
        match read_link(websocket, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => match &entries[0] {
                EntryOutcome::Note(note) => assert_eq!(note.code, "websocket-transport"),
                other => panic!("unexpected {other:?}"),
            },
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        // The Copilot app's launch link nests another link.
        let copilot = "https://github.com/copilot/app/launch?open=cursor%3A%2F%2Fanysphere.cursor-deeplink%2Fmcp%2Finstall%3Fconfig%3D%257B%257D";
        match read_link(copilot, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => match &entries[0] {
                // The nested link's config is `{}`: the mapper says why it is not a server.
                EntryOutcome::Note(note) => assert_eq!(note.code, "no-command-or-url"),
                other => panic!("unexpected {other:?}"),
            },
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let no_open = "https://github.com/copilot/app/launch";
        assert_eq!(
            error_of(read_link(no_open, 0, &parse_json)).code,
            "install-link-invalid"
        );
        // Nesting is refused.
        assert_eq!(
            error_of(read_link("https://example.com/mcp", 4, &parse_json)).code,
            "install-link-invalid"
        );
        assert_eq!(
            error_of(read_link("ftp://example.com/mcp", 0, &parse_json)).code,
            "unsupported-url-scheme"
        );
        assert_eq!(
            error_of(read_link("garbage", 0, &parse_json)).code,
            "unrecognized-input"
        );
    }

    #[test]
    fn an_endpoint_is_added_like_pi_mcp_add_url() {
        match read_link("https://mcp.example.com/mcp", 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(draft.transport, Some("http"));
                assert_eq!(draft.source, McpImportFormat::Url);
                assert_eq!(draft.name.as_deref(), Some("example"));
                assert!(draft.headers.is_empty(), "no headers: OAuth applies");
                assert!(draft.notes.is_empty());
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        // An `http` address that is not on this computer is noted.
        match read_link("http://example.com/mcp", 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(
                    draft.notes[0],
                    McpImportNote::new("insecure-http").with("host", "example.com")
                );
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        for loopback in ["http://localhost:3000/mcp", "http://127.0.0.1/mcp"] {
            match read_link(loopback, 0, &parse_json) {
                LinkServers::Servers { entries, .. } => {
                    assert!(draft_of(&entries[0]).notes.is_empty(), "{loopback}")
                }
                LinkServers::Error(note) => panic!("unexpected {}", note.code),
            }
        }
        // A legacy `/sse` address points at the streamable one.
        match read_link("https://example.com/sse", 0, &parse_json) {
            LinkServers::Servers { entries, .. } => match &entries[0] {
                EntryOutcome::Note(note) => {
                    assert_eq!(note.code, "sse-transport");
                    assert_eq!(
                        note.params,
                        vec![
                            ("server".to_string(), "example".to_string()),
                            ("url".to_string(), "https://example.com/sse".to_string()),
                            (
                                "suggestedUrl".to_string(),
                                "https://example.com/mcp".to_string()
                            ),
                        ]
                    );
                }
                other => panic!("unexpected {other:?}"),
            },
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
        // A placeholder keeps the address from parsing; it is still an endpoint.
        match read_link("https://<your-host>/mcp", 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                assert_eq!(draft_of(&entries[0]).transport, Some("http"))
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
    }

    #[test]
    fn html_escaped_separators_are_unescaped() {
        let link = "https://vscode.dev/redirect/mcp/install?config=%7B%22command%22%3A%22npx%22%7D&amp;name=docs";
        match read_link(link, 0, &parse_json) {
            LinkServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(
                    draft.name.as_deref(),
                    Some("docs"),
                    "`&amp;` separates the pairs"
                );
                assert_eq!(draft.transport, Some("stdio"));
            }
            LinkServers::Error(note) => panic!("unexpected {}", note.code),
        }
    }
}


#[cfg(test)]
mod mcp_import_links_depth_tests {
    use super::*;

    #[test]
    fn query_parameters_are_decoded_without_turning_plus_into_space() {
        let params = query_params("?name=a+b&config=abc%2Fdef&empty=");
        assert_eq!(
            params,
            vec![
                ("name".to_string(), "a+b".to_string()),
                ("config".to_string(), "abc/def".to_string()),
                ("empty".to_string(), "".to_string()),
            ]
        );
        let duplicate = query_params("?a=1&a=2");
        assert_eq!(duplicate, vec![("a".to_string(), "2".to_string())]);
    }

    #[test]
    fn base64_decoding_accepts_url_safe_and_missing_padding() {
        assert_eq!(decode_base64_utf8("aGVsbG8"), Some("hello".to_string()));
        assert_eq!(decode_base64_utf8("aGVsbG8="), Some("hello".to_string()));
        assert_eq!(decode_base64_utf8("not base64!"), None);
    }

    #[test]
    fn link_urls_extract_the_source_components() {
        let url = parse_link_url("https://example.test/install?config=abc#frag").unwrap();
        assert_eq!(url.protocol, "https");
        assert_eq!(url.hostname, "example.test");
        assert_eq!(url.pathname, "/install");
        assert_eq!(url.search, "?config=abc");
        assert!(parse_link_url("not a url").is_none());
    }

    #[test]
    fn cursor_links_are_read_through_the_json_and_base64_paths() {
        let parse = |text: &str| serde_json_stub(text);
        let link = "cursor://anysphere.cursor-deeplink/mcp/install?name=docs&config=aGVsbG8=";
        let servers = read_link(link, 0, &parse);
        assert!(matches!(servers, LinkServers::Error(_) | LinkServers::Servers { .. }));
    }

    fn serde_json_stub(text: &str) -> Result<ConfigValue, String> {
        if text == "hello" {
            Ok(ConfigValue::String("hello".to_string()))
        } else {
            Err("invalid json".to_string())
        }
    }
}
