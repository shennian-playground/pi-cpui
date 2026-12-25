//! Translated from pi-web `lib/mcp-secrets.ts`: secret classification and masking for MCP server
//! entries (ADR 0006).
//!
//! The Settings panel and the trust dialog show a server's command, arguments and URL to a
//! browser that may be on another machine, and a project's `mcp.json` is whatever its repository
//! committed. Env and header values are never sent at all (names only); this module covers what
//! is shown: it masks the parts of a URL or an argument list that look like credentials. The same
//! rules decide which values of an entry are literal secrets, which may only be saved in the
//! global file.
//!
//! It is pure (no Node APIs), so the browser-side importer can use it too. Masked strings are for
//! display only; nothing parses them back. What a mask hid can be listed (`url_secret_parts()`,
//! `command_secret_parts()`, `arg_secret_parts()`), for code that must find those values again in
//! other text, such as a connection test's error message.
//!
//! TODO(untranslated): the source's regular expressions — the crate has no regex engine, so each
//! one is a small scanner below, with the pattern it replaces in a comment.
//! TODO(untranslated): `JSON.parse` in `maskJson()` — the document is checked with the `parse`
//! callback; the masking itself works on the text, as the source does.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::safe_decode::safe_decode;

pub const MODULE: &str = "lib/mcp-secrets.ts";

pub const SECRET_MASK: &str = "•••";

/// Words that name a credential wherever they appear in a name: `OPENAI_API_KEY`, `x-api-key`,
/// `accessToken`.
pub const SECRET_WORDS: [&str; 17] = [
    "key",
    "apikey",
    "token",
    "secret",
    "password",
    "passwd",
    "passphrase",
    "pwd",
    "pass",
    "credential",
    "credentials",
    "authorization",
    "bearer",
    "jwt",
    "cookie",
    "signature",
    "pat",
];

/// A word that ends in one of these is a credential too, as all-caps names run words together:
/// `GITHUBTOKEN`.
pub const SECRET_SUFFIXES: [&str; 5] = ["token", "secret", "password", "passwd", "apikey"];

/// A name that ends in one of these words describes a credential rather than holding one:
/// `API_KEY_FILE`, `TOKEN_URL`, `AWS_ACCESS_KEY_ID`.
pub const QUALIFIER_WORDS: [&str; 20] = [
    "file", "path", "dir", "url", "uri", "endpoint", "id", "name", "type", "header", "env", "var",
    "length", "ttl", "expiry", "expires", "timeout", "mode", "format", "auth",
];

/// Short flags that take a credential as their next argument.
pub const SHORT_SECRET_FLAGS: [&str; 1] = ["-k"];

pub const GENERIC_TOKEN_MIN_LENGTH: usize = 24;
pub const GENERIC_TOKEN_MIN_ENTROPY: f64 = 3.5;

/// The scheme word and its space that start an `Authorization` header value:
/// `^(?:bearer|basic|token)\s+`, case-insensitively.
pub fn strip_authorization_scheme(value: &str) -> &str {
    let lower = value.to_ascii_lowercase();
    for scheme in ["bearer", "basic", "token"] {
        if !lower.starts_with(scheme) {
            continue;
        }
        let rest = &value[scheme.len()..];
        let mut chars = rest.char_indices();
        match chars.next() {
            Some((_, character)) if character.is_whitespace() => {
                return rest[character.len_utf8()..].trim_start_matches(char::is_whitespace);
            }
            _ => return value,
        }
    }
    value
}

/// `([a-z0-9])([A-Z])` → `$1 $2`, `([A-Z]+)([A-Z][a-z])` → `$1 $2`, lowercased, split on
/// `[^a-z0-9]+`.
pub fn name_words(name: &str) -> Vec<String> {
    let mut spaced = String::with_capacity(name.len());
    let chars: Vec<char> = name.chars().collect();
    for (index, character) in chars.iter().enumerate() {
        if index > 0 {
            let previous = chars[index - 1];
            let next = chars.get(index + 1).copied();
            let camel = (previous.is_ascii_lowercase() || previous.is_ascii_digit())
                && character.is_ascii_uppercase();
            let acronym = previous.is_ascii_uppercase()
                && character.is_ascii_uppercase()
                && next.is_some_and(|next| next.is_ascii_lowercase());
            if camel || acronym {
                spaced.push(' ');
            }
        }
        spaced.push(*character);
    }
    spaced
        .to_ascii_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_string())
        .collect()
}

fn names_secret(name: &str, words: &[&str]) -> bool {
    let parts = name_words(name);
    if parts.len() > 1
        && parts
            .last()
            .is_some_and(|last| QUALIFIER_WORDS.contains(&last.as_str()))
    {
        return false;
    }
    parts.iter().any(|word| {
        words.contains(&word.as_str())
            || SECRET_SUFFIXES
                .iter()
                .any(|suffix| word.len() > suffix.len() && word.ends_with(suffix))
    })
}

/// Whether an env variable, header, or flag name names a credential.
pub fn is_secret_name(name: &str) -> bool {
    names_secret(name, &SECRET_WORDS)
}

/// The parameter words: `SECRET_WORDS` plus `auth`, `sig`, `code`, `pw`.
fn is_secret_parameter_name(name: &str) -> bool {
    let mut words: Vec<&str> = SECRET_WORDS.to_vec();
    words.extend(["auth", "sig", "code", "pw"]);
    let decoded = safe_decode(name);
    names_secret(&decoded, &words)
}

/// The prefixes well-known services give their keys and tokens.
pub fn known_token(value: &str) -> bool {
    fn rest_ok(value: &str, prefix: &str, minimum: usize, allowed: &dyn Fn(char) -> bool) -> bool {
        match value.strip_prefix(prefix) {
            Some(rest) => rest.chars().count() >= minimum && rest.chars().all(allowed),
            None => false,
        }
    }
    let alnum = |character: char| character.is_ascii_alphanumeric();
    let alnum_dash =
        |character: char| character.is_ascii_alphanumeric() || character == '-' || character == '_';
    if rest_ok(value, "sk-", 16, &alnum_dash) {
        return true;
    }
    for prefix in ["sk_", "pk_", "rk_"] {
        for environment in ["live_", "test_"] {
            if rest_ok(value, &format!("{prefix}{environment}"), 16, &alnum) {
                return true;
            }
        }
    }
    for prefix in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
        if rest_ok(value, prefix, 20, &alnum) {
            return true;
        }
    }
    let underscore = |character: char| character.is_ascii_alphanumeric() || character == '_';
    if rest_ok(value, "github_pat_", 20, &underscore)
        || rest_ok(value, "glpat-", 16, &alnum_dash)
        || rest_ok(value, "npm_", 30, &alnum)
        || rest_ok(value, "hf_", 30, &alnum)
        || rest_ok(value, "lin_api_", 20, &alnum)
    {
        return true;
    }
    for prefix in ["xoxa-", "xoxb-", "xoxp-", "xoxo-", "xoxs-", "xoxr-"] {
        if rest_ok(value, prefix, 10, &alnum_dash) {
            return true;
        }
    }
    let upper = |character: char| character.is_ascii_digit() || character.is_ascii_uppercase();
    if rest_ok(value, "AKIA", 16, &upper) || rest_ok(value, "ASIA", 16, &upper) {
        return true;
    }
    let mixed =
        |character: char| character.is_ascii_alphanumeric() || character == '_' || character == '-';
    if rest_ok(value, "AIza", 30, &mixed) || rest_ok(value, "ya29.", 20, &mixed) {
        return true;
    }
    for prefix in ["shpat_", "shpss_", "shpca_", "shppa_"] {
        if rest_ok(value, prefix, 20, &|character: char| {
            character.is_ascii_hexdigit()
        }) {
            return true;
        }
    }
    if rest_ok(value, "dop_v1_", 40, &|character: char| {
        character.is_ascii_hexdigit()
    }) {
        return true;
    }
    false
}

/// `^eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]*$`.
pub fn is_jwt(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("eyJ") else {
        return false;
    };
    let alnum_dash =
        |character: char| character.is_ascii_alphanumeric() || character == '_' || character == '-';
    let parts: Vec<&str> = rest.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts[0].chars().count() >= 8
        && parts[0].chars().all(alnum_dash)
        && parts[1].chars().count() >= 8
        && parts[1].chars().all(alnum_dash)
        && parts[2].chars().all(alnum_dash)
}

/// `^[A-Za-z0-9_\-+/=.~]+$`.
fn token_characters(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '_' | '-' | '+' | '/' | '=' | '.' | '~')
        })
}

fn entropy_per_character(value: &str) -> f64 {
    let mut counts: Vec<(char, usize)> = Vec::new();
    for character in value.chars() {
        match counts.iter_mut().find(|(seen, _)| *seen == character) {
            Some((_, count)) => *count += 1,
            None => counts.push((character, 1)),
        }
    }
    let length = value.chars().count() as f64;
    counts.iter().fold(0.0, |entropy, (_, count)| {
        let probability = *count as f64 / length;
        entropy - probability * probability.log2()
    })
}

/// Whether a bare value looks like a key or a token: a well-known prefix, a JWT, or a long
/// random-looking string. Paths, file names, package names and URLs do not count, and neither
/// does a value made only of `${VAR}` references.
pub fn looks_like_secret_value(value: &str) -> bool {
    if value.chars().any(char::is_whitespace) || is_reference_only(value) {
        return false;
    }
    if known_token(value) || is_jwt(value) {
        return true;
    }
    if value.chars().count() < GENERIC_TOKEN_MIN_LENGTH || !token_characters(value) {
        return false;
    }
    // Paths, relative paths, home paths, and file names.
    let first = value.chars().next();
    if matches!(first, Some('.') | Some('/') | Some('~')) {
        return false;
    }
    if has_file_extension(value) || value.split('/').count() > 2 {
        return false;
    }
    let has_digit = value.chars().any(|character| character.is_ascii_digit());
    let has_letter = value
        .chars()
        .any(|character| character.is_ascii_alphabetic());
    if !has_digit || !has_letter {
        return false;
    }
    // Random keys mix cases, are hex, or run without separators; dashed words with dates and
    // versions (`mcp-server-postgres-2024-10-01`) are names.
    let mixed_case = value
        .chars()
        .any(|character| character.is_ascii_lowercase())
        && value
            .chars()
            .any(|character| character.is_ascii_uppercase());
    let hex = value.chars().all(|character| character.is_ascii_hexdigit());
    let unseparated = !value.contains(['-', '_', '.']);
    let opaque = mixed_case || hex || unseparated;
    opaque && entropy_per_character(value) >= GENERIC_TOKEN_MIN_ENTROPY
}

/// `\.[A-Za-z][A-Za-z0-9]{0,4}$`.
fn has_file_extension(value: &str) -> bool {
    let Some(dot) = value.rfind('.') else {
        return false;
    };
    let extension = &value[dot + 1..];
    let mut chars = extension.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {
            extension.chars().count() <= 5
                && chars.all(|character| character.is_ascii_alphanumeric())
        }
        _ => false,
    }
}

fn is_name_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_'
}

fn is_name_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

/// One reference at `chars[from]`: `${NAME}` or `$NAME`, with its end.
fn reference_at(chars: &[char], from: usize) -> Option<usize> {
    if chars.get(from) != Some(&'$') {
        return None;
    }
    match chars.get(from + 1) {
        Some('{') => {
            let mut index = from + 2;
            if !chars.get(index).copied().is_some_and(is_name_start) {
                return None;
            }
            index += 1;
            while chars.get(index).copied().is_some_and(is_name_character) {
                index += 1;
            }
            if chars.get(index) == Some(&'}') {
                Some(index + 1)
            } else {
                None
            }
        }
        Some(character) if is_name_start(*character) => {
            let mut index = from + 1;
            while chars.get(index).copied().is_some_and(is_name_character) {
                index += 1;
            }
            Some(index)
        }
        _ => None,
    }
}

/// One placeholder at `chars[from]`: `${NAME}`, or `$NAME` spelled as an environment variable
/// (`$GITHUB_TOKEN`), which a following name character must not continue.
fn placeholder_at(chars: &[char], from: usize) -> Option<usize> {
    if chars.get(from) != Some(&'$') {
        return None;
    }
    match chars.get(from + 1) {
        Some('{') => {
            let mut index = from + 2;
            if !chars.get(index).copied().is_some_and(is_name_start) {
                return None;
            }
            index += 1;
            while chars.get(index).copied().is_some_and(is_name_character) {
                index += 1;
            }
            if chars.get(index) == Some(&'}') {
                Some(index + 1)
            } else {
                None
            }
        }
        Some(character) if character.is_ascii_uppercase() || *character == '_' => {
            let mut index = from + 1;
            while chars.get(index).copied().is_some_and(|character| {
                character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
            }) {
                index += 1;
            }
            if chars
                .get(index)
                .copied()
                .is_some_and(|character| is_name_character(character))
            {
                return None;
            }
            Some(index)
        }
        _ => None,
    }
}

fn scan_removing(value: &str, matcher: &dyn Fn(&[char], usize) -> Option<usize>) -> (bool, String) {
    let chars: Vec<char> = value.chars().collect();
    let mut found = false;
    let mut kept = String::with_capacity(value.len());
    let mut index = 0;
    while index < chars.len() {
        if let Some(end) = matcher(&chars, index) {
            found = true;
            index = end;
            continue;
        }
        kept.push(chars[index]);
        index += 1;
    }
    (found, kept)
}

pub fn contains_reference(value: &str) -> bool {
    scan_removing(value, &reference_at).0
}

fn contains_placeholder(value: &str) -> bool {
    scan_removing(value, &placeholder_at).0
}

fn without_references(value: &str) -> String {
    scan_removing(value, &reference_at).1
}

fn without_placeholders(value: &str) -> String {
    scan_removing(value, &placeholder_at).1
}

fn separators_only(value: &str) -> bool {
    value
        .chars()
        .all(|character| !character.is_ascii_alphanumeric())
}

/// `onlyMatches()`: `value`, after an optional authorization scheme, is only pattern matches and
/// separators.
fn only_matches(
    value: &str,
    matcher: &dyn Fn(&str) -> bool,
    remove: &dyn Fn(&str) -> String,
) -> bool {
    let without_scheme = strip_authorization_scheme(value);
    // Separators between references (`${USER}:${PASS}`) add nothing secret.
    matcher(without_scheme) && separators_only(&remove(without_scheme))
}

/// Whether a value the SDK resolves (an env value, a header value, `oauth.clientSecret`) is only
/// `${VAR}` / `$VAR` references, optionally after an authorization scheme (`Bearer ${TOKEN}`): it
/// names where the secret lives, not the secret.
pub fn is_reference_only(value: &str) -> bool {
    // `$$` and `$!` are escapes for a literal `$` and `!`, never a reference.
    let escaped = value.replace("$$", "_x").replace("$!", "_x");
    only_matches(&escaped, &contains_reference, &without_references)
}

/// Whether a value used as written is only placeholders, optionally after an authorization scheme.
fn is_placeholder_only(value: &str) -> bool {
    only_matches(value, &contains_placeholder, &without_placeholders)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskedValue {
    pub value: String,
    pub masked: bool,
}

fn unmasked(value: &str) -> MaskedValue {
    MaskedValue {
        value: value.to_string(),
        masked: false,
    }
}

/// Where the maskers note the raw text each mask replaced, and its percent-decoded form when that
/// differs.
type HiddenParts = Vec<String>;

fn hide(hidden: &mut Option<&mut HiddenParts>, raw: &str) {
    let Some(hidden) = hidden.as_mut() else {
        return;
    };
    if raw.is_empty() {
        return;
    }
    hidden.push(raw.to_string());
    let decoded = safe_decode(raw);
    if decoded != raw {
        hidden.push(decoded);
    }
}

/// `^([A-Za-z][A-Za-z0-9+.-]*:\/\/)([^/?#]*)`: the scheme with its slashes, and the authority.
fn split_authority(url: &str) -> Option<(String, String, String)> {
    let scheme_end = url.find("://")?;
    let scheme = &url[..scheme_end];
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
    let scheme_end = scheme_end + 3;
    let rest = &url[scheme_end..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some((
        url[..scheme_end + authority_end].to_string(),
        url[..scheme_end].to_string(),
        rest[..authority_end].to_string(),
    ))
}

fn mask_url_with(
    url: &str,
    is_reference: &dyn Fn(&str) -> bool,
    mut hidden: Option<&mut HiddenParts>,
) -> MaskedValue {
    let mut masked = false;
    let mut rest = url;
    let mut prefix = String::new();
    if let Some((whole, scheme, host)) = split_authority(url) {
        match host.rfind('@') {
            Some(at) if !is_reference(&safe_decode(&host[..at])) => {
                prefix = format!("{scheme}{SECRET_MASK}{}", &host[at..]);
                masked = true;
                let userinfo = &host[..at];
                hide(&mut hidden, userinfo);
                // The password alone, as a server may quote it.
                if let Some(colon) = userinfo.find(':') {
                    hide(&mut hidden, &userinfo[colon + 1..]);
                }
            }
            _ => prefix = whole.clone(),
        }
        rest = &url[whole.len()..];
    }
    let query_start = rest.find(['?', '#']);
    let path = match query_start {
        Some(index) => &rest[..index],
        None => rest,
    };
    let mut query = match query_start {
        Some(index) => rest[index..].to_string(),
        None => String::new(),
    };
    let masked_path = path
        .split('/')
        .map(|segment| {
            if !looks_like_secret_value(&safe_decode(segment)) {
                return segment.to_string();
            }
            masked = true;
            hide(&mut hidden, segment);
            SECRET_MASK.to_string()
        })
        .collect::<Vec<String>>()
        .join("/");
    query = mask_query(&query, is_reference, &mut masked, &mut hidden);
    MaskedValue {
        value: format!("{prefix}{masked_path}{query}"),
        masked,
    }
}

/// `([?&#;])([^&#;]*)`: each query part after its separator.
fn mask_query(
    query: &str,
    is_reference: &dyn Fn(&str) -> bool,
    masked: &mut bool,
    hidden: &mut Option<&mut HiddenParts>,
) -> String {
    let mut result = String::with_capacity(query.len());
    let mut separator = None;
    let mut part = String::new();
    let flush = |separator: Option<char>,
                 part: &str,
                 result: &mut String,
                 masked: &mut bool,
                 hidden: &mut Option<&mut HiddenParts>| {
        let Some(separator) = separator else {
            return;
        };
        result.push(separator);
        let Some(equals) = part.find('=') else {
            // A bare key (`?ghp_…`), as some servers take it.
            let decoded = safe_decode(part);
            if !looks_like_secret_value(&decoded) || is_reference(&decoded) {
                result.push_str(part);
                return;
            }
            *masked = true;
            hide(hidden, part);
            result.push_str(SECRET_MASK);
            return;
        };
        let name = &part[..equals];
        let decoded = safe_decode(&part[equals + 1..]);
        if decoded.is_empty()
            || is_reference(&decoded)
            || (!is_secret_parameter_name(name) && !looks_like_secret_value(&decoded))
        {
            result.push_str(part);
            return;
        }
        *masked = true;
        hide(hidden, &part[equals + 1..]);
        result.push_str(name);
        result.push('=');
        result.push_str(SECRET_MASK);
    };
    for character in query.chars() {
        if matches!(character, '?' | '&' | '#' | ';') {
            flush(separator, &part, &mut result, masked, hidden);
            separator = Some(character);
            part.clear();
        } else {
            part.push(character);
        }
    }
    flush(separator, &part, &mut result, masked, hidden);
    result
}

/// A URL with its credentials masked: userinfo, query and fragment parameters whose name names a
/// credential or whose value looks like one, bare query parts and path segments that look like a
/// token (servers that put the key there). The rest is kept character for character; a string that
/// is not a URL is masked the same way.
pub fn mask_url(url: &str) -> MaskedValue {
    mask_url_with(url, &is_placeholder_only, None)
}

/// The raw parts `mask_url()` hides (userinfo, its password alone, secret query values and bare
/// parts, token-like path segments), each also percent-decoded, for finding them where a message
/// quotes them on their own.
pub fn url_secret_parts(url: &str) -> Vec<String> {
    let mut hidden: HiddenParts = Vec::new();
    mask_url_with(url, &is_placeholder_only, Some(&mut hidden));
    let mut unique: Vec<String> = Vec::new();
    for part in hidden {
        if !unique.contains(&part) {
            unique.push(part);
        }
    }
    unique
}

fn is_url(value: &str) -> bool {
    split_authority(value).is_some()
}

/// `^(\s*[A-Za-z][A-Za-z0-9 _.-]*=)([\s\S]*)$`: `Name=value`, as ADO.NET and Azure write
/// connection strings.
fn connection_string_segment(segment: &str) -> Option<(String, String)> {
    let mut index = 0;
    let chars: Vec<char> = segment.chars().collect();
    while chars
        .get(index)
        .is_some_and(|character| character.is_whitespace())
    {
        index += 1;
    }
    match chars.get(index) {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return None,
    }
    index += 1;
    while chars.get(index).is_some_and(|character| {
        character.is_ascii_alphanumeric() || matches!(character, ' ' | '_' | '.' | '-')
    }) {
        index += 1;
    }
    if chars.get(index) != Some(&'=') {
        return None;
    }
    let key: String = chars[..=index].iter().collect();
    let value: String = chars[index + 1..].iter().collect();
    Some((key, value))
}

fn mask_connection_string(
    value: &str,
    is_reference: &dyn Fn(&str) -> bool,
    mut hidden: Option<&mut HiddenParts>,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Option<MaskedValue> {
    let segments: Vec<&str> = value.split(';').collect();
    if segments.len() < 2
        || !segments.iter().all(|segment| {
            segment.trim().is_empty() || connection_string_segment(segment).is_some()
        })
    {
        return None;
    }
    let mut masked = false;
    let mut result: Vec<String> = Vec::new();
    for segment in segments {
        let Some((key, segment_value)) = connection_string_segment(segment) else {
            result.push(segment.to_string());
            continue;
        };
        if segment_value.trim().is_empty() || is_reference(&segment_value) {
            result.push(segment.to_string());
            continue;
        }
        let key_name = key.trim_end_matches('=').trim();
        if is_secret_name(key_name) {
            masked = true;
            hide(&mut hidden, segment_value.trim());
            result.push(format!("{key}{SECRET_MASK}"));
            continue;
        }
        let inner = mask_value(&segment_value, is_reference, hidden.as_deref_mut(), parse);
        masked |= inner.masked;
        result.push(format!("{key}{}", inner.value));
    }
    Some(MaskedValue {
        value: result.join(";"),
        masked,
    })
}

/// A JSON object or array (Smithery's `--config '{"braveApiKey":"…"}'`, a `--headers` object):
/// each string member is masked like an env or header value, and the rest of the text is kept as
/// written.
fn mask_json(
    value: &str,
    is_reference: &dyn Fn(&str) -> bool,
    mut hidden: Option<&mut HiddenParts>,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Option<MaskedValue> {
    let trimmed = value.trim_start();
    if !trimmed.starts_with('[') && !trimmed.starts_with('{') {
        return None;
    }
    let Ok(parsed) = parse(value) else {
        return None;
    };
    if parsed.as_object().is_none() && !matches!(parsed, ConfigValue::Array(_)) {
        return None;
    }
    let chars: Vec<char> = value.chars().collect();
    let mut result = String::with_capacity(value.len());
    let mut masked = false;
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '"' {
            result.push(chars[index]);
            index += 1;
            continue;
        }
        let Some((raw_name, after_name)) = read_json_string(&chars, index) else {
            result.push(chars[index]);
            index += 1;
            continue;
        };
        // The name's closing quote, then `\s*:\s*`, then a string value.
        let mut cursor = after_name;
        while chars
            .get(cursor)
            .is_some_and(|character| character.is_whitespace())
        {
            cursor += 1;
        }
        if chars.get(cursor) != Some(&':') {
            result.push(chars[index]);
            index += 1;
            continue;
        }
        let colon_start = cursor;
        cursor += 1;
        while chars
            .get(cursor)
            .is_some_and(|character| character.is_whitespace())
        {
            cursor += 1;
        }
        if chars.get(cursor) != Some(&'"') {
            result.push(chars[index]);
            index += 1;
            continue;
        }
        let Some((raw_value, after_value)) = read_json_string(&chars, cursor) else {
            result.push(chars[index]);
            index += 1;
            continue;
        };
        let colon: String = chars[after_name..colon_start + 1].iter().collect();
        let name = unescape_json(&raw_name);
        let member_value = unescape_json(&raw_value);
        if member_value.is_empty() || is_reference(&member_value) {
            result.push(chars[index]);
            index += 1;
            continue;
        }
        let replacement = if is_secret_name(&name) {
            hide(&mut hidden, &member_value);
            Some(SECRET_MASK.to_string())
        } else {
            let inner = mask_value(&member_value, is_reference, hidden.as_deref_mut(), parse);
            if inner.masked {
                Some(inner.value)
            } else {
                None
            }
        };
        match replacement {
            Some(replacement) => {
                masked = true;
                result.push_str(&format!(
                    "\"{raw_name}\"{colon}{}",
                    json_quote(&replacement)
                ));
            }
            None => result.push_str(&chars[index..after_value].iter().collect::<String>()),
        }
        index = after_value;
    }
    Some(MaskedValue {
        value: result,
        masked,
    })
}

/// A JSON string at `chars[from]` (a `"`): its raw text, and the index after its closing quote.
fn read_json_string(chars: &[char], from: usize) -> Option<(String, usize)> {
    if chars.get(from) != Some(&'"') {
        return None;
    }
    let mut index = from + 1;
    let mut raw = String::new();
    while index < chars.len() {
        match chars[index] {
            '\\' => {
                raw.push(chars[index]);
                if let Some(next) = chars.get(index + 1) {
                    raw.push(*next);
                }
                index += 2;
            }
            '"' => return Some((raw, index + 1)),
            character => {
                raw.push(character);
                index += 1;
            }
        }
    }
    None
}

/// `JSON.parse('"…"')`: the escapes a JSON string holds, resolved.
fn unescape_json(raw: &str) -> String {
    let mut result = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(character) = chars.next() {
        if character != '\\' {
            result.push(character);
            continue;
        }
        match chars.next() {
            Some('n') => result.push('\n'),
            Some('t') => result.push('\t'),
            Some('r') => result.push('\r'),
            Some('b') => result.push('\u{8}'),
            Some('f') => result.push('\u{c}'),
            Some('"') => result.push('"'),
            Some('\\') => result.push('\\'),
            Some('/') => result.push('/'),
            Some('u') => {
                let digits: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&digits, 16)
                    .ok()
                    .and_then(char::from_u32)
                {
                    Some(character) => result.push(character),
                    None => {
                        result.push('\\');
                        result.push('u');
                        result.push_str(&digits);
                    }
                }
            }
            Some(other) => {
                result.push('\\');
                result.push(other);
            }
            None => result.push('\\'),
        }
    }
    result
}

/// `JSON.stringify(string)`.
fn json_quote(value: &str) -> String {
    let mut quoted = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                quoted.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

/// One value on its own: a JSON object, a `Name: value` header, a connection string, a
/// `NAME=value` pair, a phrase of several words (`Bearer …`, a whole command line), a URL, or a
/// bare token. `parse` is `JSON.parse`, for the JSON object or array a value may hold.
pub fn mask_value(
    value: &str,
    is_reference: &dyn Fn(&str) -> bool,
    mut hidden: Option<&mut HiddenParts>,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> MaskedValue {
    if let Some(json) = mask_json(value, is_reference, hidden.as_deref_mut(), parse) {
        return json;
    }
    if let Some((name, space, header_value)) = split_header(value) {
        if !header_value.is_empty() && !header_value.starts_with("//") && is_secret_name(&name) {
            if is_reference(header_value) {
                return unmasked(value);
            }
            hide(&mut hidden, header_value.trim());
            return MaskedValue {
                value: format!("{name}:{space}{SECRET_MASK}"),
                masked: true,
            };
        }
    }
    if value.contains(';') {
        if let Some(connection_string) =
            mask_connection_string(value, is_reference, hidden.as_deref_mut(), parse)
        {
            return connection_string;
        }
    }
    let pair = split_pair(value);
    if let Some((name, pair_value)) = &pair {
        if !pair_value.is_empty() && is_secret_name(name) {
            if is_reference(pair_value) {
                return unmasked(value);
            }
            hide(&mut hidden, pair_value);
            return MaskedValue {
                value: format!("{name}={SECRET_MASK}"),
                masked: true,
            };
        }
    }
    if value.chars().any(char::is_whitespace) {
        return mask_phrase(value, is_reference, hidden.as_deref_mut(), parse);
    }
    if is_url(value) {
        return mask_url_with(value, is_reference, hidden);
    }
    if let Some((name, pair_value)) = &pair {
        if !pair_value.is_empty() {
            let inner = mask_value(pair_value, is_reference, hidden, parse);
            return MaskedValue {
                value: format!("{name}={}", inner.value),
                masked: inner.masked,
            };
        }
    }
    if looks_like_secret_value(value) && !is_reference(value) {
        hide(&mut hidden, value);
        return MaskedValue {
            value: SECRET_MASK.to_string(),
            masked: true,
        };
    }
    unmasked(value)
}

/// `^([A-Za-z0-9_-]+):(\s*)([\s\S]*)$`.
fn split_header(value: &str) -> Option<(String, String, &str)> {
    let colon = value.find(':')?;
    let name = &value[..colon];
    if name.is_empty()
        || !name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        return None;
    }
    let rest = &value[colon + 1..];
    let space_len = rest.len() - rest.trim_start_matches(char::is_whitespace).len();
    Some((
        name.to_string(),
        rest[..space_len].to_string(),
        &rest[space_len..],
    ))
}

/// `^([A-Za-z_][A-Za-z0-9_]*)=([\s\S]*)$`.
fn split_pair(value: &str) -> Option<(String, String)> {
    let equals = value.find('=')?;
    let name = &value[..equals];
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if is_name_start(first) => {}
        _ => return None,
    }
    if !chars.all(is_name_character) {
        return None;
    }
    Some((name.to_string(), value[equals + 1..].to_string()))
}

/// Several words in one value, masked word by word as an argument list, with the whitespace
/// between them kept: a whole command line in `command`, or `Bearer …` as one argument.
fn mask_phrase(
    value: &str,
    is_reference: &dyn Fn(&str) -> bool,
    mut hidden: Option<&mut HiddenParts>,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> MaskedValue {
    // `split(/(\s+)/)`: words at the even indexes, the whitespace between them at the odd ones.
    let mut parts: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut space = String::new();
    for character in value.chars() {
        if character.is_whitespace() {
            if !word.is_empty() {
                parts.push(std::mem::take(&mut word));
            }
            space.push(character);
        } else {
            if !space.is_empty() {
                parts.push(std::mem::take(&mut space));
            }
            word.push(character);
        }
    }
    if !word.is_empty() {
        parts.push(word);
    } else if !space.is_empty() {
        parts.push(space);
    }
    let words: Vec<String> = parts
        .iter()
        .enumerate()
        .filter(|(index, _)| index % 2 == 0)
        .map(|(_, part)| part.clone())
        .collect();
    let result = mask_sequence(&words, is_reference, true, hidden.as_deref_mut(), parse);
    let value = parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            if index % 2 == 0 {
                result.values[index / 2].clone()
            } else {
                part.clone()
            }
        })
        .collect::<String>();
    MaskedValue {
        value,
        masked: result.masked,
    }
}

/// A command, masked like a single argument: a key passed as the executable, or a whole command
/// line, still holds a key.
pub fn mask_command(
    command: &str,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> MaskedValue {
    mask_value(command, &is_placeholder_only, None, parse)
}

/// The raw parts `mask_command()` hides, as `url_secret_parts()` lists a URL's.
pub fn command_secret_parts(
    command: &str,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Vec<String> {
    let mut hidden: HiddenParts = Vec::new();
    mask_value(command, &is_placeholder_only, Some(&mut hidden), parse);
    deduplicate(hidden)
}

fn deduplicate(parts: Vec<String>) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    for part in parts {
        if !unique.contains(&part) {
            unique.push(part);
        }
    }
    unique
}

fn flag_takes_secret(flag: &str) -> bool {
    if SHORT_SECRET_FLAGS.contains(&flag) {
        return true;
    }
    let Some(rest) = flag.strip_prefix('-') else {
        return false;
    };
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    if !rest
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
    {
        return false;
    }
    let name = flag.trim_start_matches('-');
    // `--auth user:password`, `--basic-auth …`.
    is_secret_name(name) || name_words(name).last().map(|word| word.as_str()) == Some("auth")
}

fn scheme_word(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "bearer" | "basic" | "token"
    )
}

/// `^(--?[A-Za-z][A-Za-z0-9_.-]*)=([\s\S]*)$`.
fn split_flag(value: &str) -> Option<(String, String)> {
    let rest = value.strip_prefix('-')?;
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let name_end = rest.find('=')?;
    let name = &rest[..name_end];
    let mut chars = name.chars();
    if !chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
    {
        return None;
    }
    if !chars
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-'))
    {
        return None;
    }
    let prefix_len = value.len() - rest.len();
    Some((
        value[..prefix_len + name_end].to_string(),
        rest[name_end + 1..].to_string(),
    ))
}

/// `^--?[A-Za-z][A-Za-z0-9_.-]*$`.
fn is_flag(value: &str) -> bool {
    split_flag(&format!("{value}=")).is_some_and(|(_, rest)| rest.is_empty())
}

struct MaskedSequence {
    values: Vec<String>,
    masked: bool,
}

fn mask_sequence(
    items: &[String],
    is_reference: &dyn Fn(&str) -> bool,
    phrase: bool,
    mut hidden: Option<&mut HiddenParts>,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> MaskedSequence {
    let mut masked = false;
    let mut secret_next = false;
    let mut values: Vec<String> = Vec::new();
    for item in items {
        if item.is_empty() {
            values.push(item.clone());
            continue;
        }
        if secret_next {
            // `Authorization: Bearer <token>`: the scheme stays readable.
            if phrase && scheme_word(item) {
                values.push(item.clone());
                continue;
            }
            secret_next = false;
            if !is_flag_like(item) {
                if is_reference(item) {
                    values.push(item.clone());
                    continue;
                }
                masked = true;
                hide(&mut hidden, item);
                values.push(SECRET_MASK.to_string());
                continue;
            }
        }
        if let Some((name, value)) = split_flag(item) {
            if !value.is_empty() && flag_takes_secret(&name) && !is_reference(&value) {
                masked = true;
                hide(&mut hidden, &value);
                values.push(format!("{name}={SECRET_MASK}"));
                continue;
            }
            let inner = mask_value(&value, is_reference, hidden.as_deref_mut(), parse);
            masked |= inner.masked;
            values.push(format!("{name}={}", inner.value));
            continue;
        }
        if is_flag(item) {
            secret_next = flag_takes_secret(item);
            values.push(item.clone());
            continue;
        }
        if phrase {
            let header_name = item.strip_suffix(':').filter(|name| {
                !name.is_empty()
                    && name.chars().all(|character| {
                        character.is_ascii_alphanumeric() || matches!(character, '_' | '-')
                    })
            });
            if scheme_word(item) || header_name.is_some_and(is_secret_name) {
                secret_next = true;
                values.push(item.clone());
                continue;
            }
        }
        let inner = mask_value(item, is_reference, hidden.as_deref_mut(), parse);
        masked |= inner.masked;
        values.push(inner.value);
    }
    MaskedSequence { values, masked }
}

/// `^-[A-Za-z-]`: a value that starts like a flag is not taken for a secret.
fn is_flag_like(value: &str) -> bool {
    match value.strip_prefix('-') {
        Some(rest) => rest
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '-'),
        None => false,
    }
}

/// Arguments with credentials masked: the value of a flag that names one (`--api-key=…`,
/// `--token X`, `-k X`, `--auth X`), a `Name: value` header whose name names one, a `NAME=value`
/// pair or a connection string likewise, URLs, the credential after `Bearer` in an argument of
/// several words, and values that look like tokens on their own. A value made only of `${VAR}`
/// placeholders is kept: it says where the secret comes from.
pub fn mask_args(
    args: &[String],
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> (Vec<String>, bool) {
    let result = mask_sequence(args, &is_placeholder_only, false, None, parse);
    (result.values, result.masked)
}

/// The raw parts `mask_args()` hides (a flag's value, the argument after a secret flag, …), as
/// `url_secret_parts()` lists a URL's.
pub fn arg_secret_parts(
    args: &[String],
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Vec<String> {
    let mut hidden: HiddenParts = Vec::new();
    mask_sequence(args, &is_placeholder_only, false, Some(&mut hidden), parse);
    deduplicate(hidden)
}

/// `LiteralSecretField`: the field a literal secret sits in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiteralSecretField {
    Env(String),
    Header(String),
    OauthClientSecret,
    Url,
    Args,
    Command,
}

impl LiteralSecretField {
    /// `{ kind, name? }`, as `lib/mcp-add.ts` and the routes read it.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Env(_) => "env",
            Self::Header(_) => "header",
            Self::OauthClientSecret => "oauth-client-secret",
            Self::Url => "url",
            Self::Args => "args",
            Self::Command => "command",
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Env(name) | Self::Header(name) => Some(name),
            _ => None,
        }
    }
}

/// A resolved value (env, header, `oauth.clientSecret`) written out rather than referenced or
/// computed.
fn is_literal(value: &str) -> bool {
    !value.starts_with('!') && !is_reference_only(value)
}

fn literal_secret_value(
    name: &str,
    value: &str,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> bool {
    if !is_literal(value) || value.is_empty() {
        return false;
    }
    if is_secret_name(name) {
        return true;
    }
    let without_scheme = strip_authorization_scheme(value);
    if without_scheme.len() < value.len() {
        let rest = without_scheme;
        if rest
            .chars()
            .next()
            .is_some_and(|first| !first.is_whitespace())
        {
            return true;
        }
    }
    mask_value(value, &is_reference_only, None, parse).masked
}

/// The parts of an entry that carry a credential written into the file itself: env and header
/// values that are not `${VAR}` references or `!command`s and are named like or look like a
/// secret, a literal `oauth.clientSecret`, and credentials in the URL, the command, or the
/// arguments. The entry need not be valid; values that are not strings are skipped.
pub fn literal_secret_fields(
    config: &ConfigValue,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Vec<LiteralSecretField> {
    if config.as_object().is_none() {
        return Vec::new();
    }
    let mut fields: Vec<LiteralSecretField> = Vec::new();
    for (key, kind) in [("env", "env"), ("headers", "header")] {
        let Some(ConfigValue::Object(entries)) = config.get(key) else {
            continue;
        };
        for (name, value) in entries {
            if let ConfigValue::String(value) = value {
                if literal_secret_value(name, value, parse) {
                    fields.push(if kind == "env" {
                        LiteralSecretField::Env(name.clone())
                    } else {
                        LiteralSecretField::Header(name.clone())
                    });
                }
            }
        }
    }
    if let Some(client_secret) = config
        .get("oauth")
        .and_then(|oauth| oauth.as_object().and_then(|_| oauth.get("clientSecret")))
    {
        if let ConfigValue::String(client_secret) = client_secret {
            if !client_secret.is_empty() && is_literal(client_secret) {
                fields.push(LiteralSecretField::OauthClientSecret);
            }
        }
    }
    if let Some(ConfigValue::String(url)) = config.get("url") {
        if mask_url(url).masked {
            fields.push(LiteralSecretField::Url);
        }
    }
    if let Some(ConfigValue::String(command)) = config.get("command") {
        if mask_command(command, parse).masked {
            fields.push(LiteralSecretField::Command);
        }
    }
    if let Some(ConfigValue::Array(args)) = config.get("args") {
        let args: Vec<String> = args
            .iter()
            .filter_map(|arg| arg.as_str().map(|arg| arg.to_string()))
            .collect();
        if mask_args(&args, parse).1 {
            fields.push(LiteralSecretField::Args);
        }
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cv(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn names_are_read_as_words() {
        assert_eq!(
            name_words("OPENAI_API_KEY"),
            vec!["openai".to_string(), "api".to_string(), "key".to_string()]
        );
        assert_eq!(
            name_words("accessToken"),
            vec!["access".to_string(), "token".to_string()]
        );
        assert_eq!(
            name_words("x-api-key"),
            vec!["x".to_string(), "api".to_string(), "key".to_string()]
        );
        assert_eq!(
            name_words("HTTPServerURL"),
            vec!["http".to_string(), "server".to_string(), "url".to_string()]
        );
        assert!(is_secret_name("OPENAI_API_KEY"));
        assert!(
            is_secret_name("GITHUBTOKEN"),
            "a suffix counts in all-caps names"
        );
        assert!(is_secret_name("Authorization"));
        assert!(
            !is_secret_name("API_KEY_FILE"),
            "a qualifier describes, it does not hold"
        );
        assert!(!is_secret_name("TOKEN_URL"));
        assert!(!is_secret_name("AWS_ACCESS_KEY_ID"));
        assert!(!is_secret_name("PATH"));
    }

    #[test]
    fn a_bare_value_looks_like_a_token_or_does_not() {
        assert!(looks_like_secret_value("sk-abcdefghijklmnopqrstuvwx"));
        assert!(looks_like_secret_value("ghp_abcdefghijklmnopqrstuvwxyz"));
        assert!(looks_like_secret_value("AKIAABCDEFGHIJKLMNOP"));
        assert!(looks_like_secret_value(
            "npm_abcdefghijklmnopqrstuvwxyz1234"
        ));
        assert!(looks_like_secret_value(
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.signature"
        ));
        assert!(
            looks_like_secret_value("aB3dE6gH9jK2mN5pQ8sT1vW4"),
            "random-looking, mixed case"
        );
        assert!(
            !looks_like_secret_value("mcp-server-postgres-2024-10-01"),
            "dashed words are names"
        );
        assert!(!looks_like_secret_value("/usr/local/lib"), "a path");
        assert!(!looks_like_secret_value("config.json"), "a file name");
        assert!(!looks_like_secret_value("${API_KEY}"), "a reference");
        assert!(!looks_like_secret_value("two words"));
        assert!(
            looks_like_secret_value("aB3dE6gH9jK2mN5pQ8sT1vW4x"),
            "mixed case and long enough: a random key"
        );
    }

    #[test]
    fn a_url_loses_its_credentials() {
        assert_eq!(
            mask_url("https://user:pass@example.com/mcp"),
            MaskedValue {
                value: "https://•••@example.com/mcp".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_url("https://${USER}:${PASS}@example.com/mcp"),
            MaskedValue {
                value: "https://${USER}:${PASS}@example.com/mcp".to_string(),
                masked: false
            },
            "a reference is not a secret"
        );
        assert_eq!(
            mask_url("https://example.com/mcp?key=abcdef&x=1"),
            MaskedValue {
                value: "https://example.com/mcp?key=•••&x=1".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_url("https://example.com/mcp?ghp_abcdefghijklmnopqrstuvwxyz"),
            MaskedValue {
                value: "https://example.com/mcp?•••".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_url("https://example.com/mcp/ghp_abcdefghijklmnopqrstuvwxyz"),
            MaskedValue {
                value: "https://example.com/mcp/•••".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_url("https://example.com/mcp"),
            MaskedValue {
                value: "https://example.com/mcp".to_string(),
                masked: false
            }
        );
        assert_eq!(
            url_secret_parts("https://user:pass@example.com/mcp?key=abcdef"),
            vec![
                "user:pass".to_string(),
                "pass".to_string(),
                "abcdef".to_string()
            ]
        );
    }

    fn no_json(_text: &str) -> Result<ConfigValue, String> {
        Err("no parser".to_string())
    }

    #[test]
    fn an_argument_list_loses_its_credentials() {
        let args = vec![
            "--api-key=abcdef123456".to_string(),
            "--token".to_string(),
            "secret-value".to_string(),
            "--other".to_string(),
            "kept".to_string(),
        ];
        assert_eq!(
            mask_args(&args, &no_json),
            (
                vec![
                    "--api-key=•••".to_string(),
                    "--token".to_string(),
                    "•••".to_string(),
                    "--other".to_string(),
                    "kept".to_string()
                ],
                true
            )
        );
        assert_eq!(
            mask_args(&["--token".to_string(), "${TOKEN}".to_string()], &no_json),
            (vec!["--token".to_string(), "${TOKEN}".to_string()], false),
            "a placeholder says where the secret comes from"
        );
        assert_eq!(
            arg_secret_parts(&["--api-key=abcdef123456".to_string()], &no_json),
            vec!["abcdef123456".to_string()]
        );
    }

    #[test]
    fn a_header_and_a_pair_and_a_connection_string_are_masked() {
        assert_eq!(
            mask_command("Authorization: Bearer abcdef123456", &no_json),
            MaskedValue {
                value: "Authorization: •••".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_command("API_KEY=abcdef123456", &no_json),
            MaskedValue {
                value: "API_KEY=•••".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_command("Bearer ${TOKEN}", &no_json),
            MaskedValue {
                value: "Bearer ${TOKEN}".to_string(),
                masked: false
            }
        );
        assert_eq!(
            mask_command("Server=x;Password=abcdef;Database=db", &no_json),
            MaskedValue {
                value: "Server=x;Password=•••;Database=db".to_string(),
                masked: true
            }
        );
        assert_eq!(
            mask_command("npx", &no_json),
            MaskedValue {
                value: "npx".to_string(),
                masked: false
            }
        );
    }

    #[test]
    fn literal_secret_fields_name_what_was_written_out() {
        let config = ConfigValue::object(vec![
            (
                "env",
                ConfigValue::object(vec![
                    ("API_KEY", cv("abcdef123456")),
                    ("TOKEN", cv("${TOKEN}")),
                    ("RUN", cv("!date")),
                    ("MODE", cv("fast")),
                ]),
            ),
            (
                "headers",
                ConfigValue::object(vec![("Authorization", cv("Bearer abcdef123456"))]),
            ),
            (
                "oauth",
                ConfigValue::object(vec![("clientSecret", cv("abcdef123456"))]),
            ),
            ("url", cv("https://user:pass@example.com/mcp")),
            ("command", cv("npx")),
            (
                "args",
                ConfigValue::Array(vec![cv("--api-key=abcdef123456")]),
            ),
        ]);
        assert_eq!(
            literal_secret_fields(&config, &no_json),
            vec![
                LiteralSecretField::Env("API_KEY".to_string()),
                LiteralSecretField::Header("Authorization".to_string()),
                LiteralSecretField::OauthClientSecret,
                LiteralSecretField::Url,
                LiteralSecretField::Args
            ]
        );
        assert_eq!(LiteralSecretField::Url.kind(), "url");
        assert_eq!(LiteralSecretField::Args.kind(), "args");
        assert_eq!(LiteralSecretField::Env("A".to_string()).name(), Some("A"));
        assert!(literal_secret_fields(&ConfigValue::Array(vec![]), &no_json).is_empty());
    }
}


#[cfg(test)]
mod mcp_secrets_depth_tests {
    use super::*;

    #[test]
    fn header_schemes_are_stripped_case_insensitively() {
        assert_eq!(strip_authorization_scheme("Bearer abc"), "abc");
        assert_eq!(strip_authorization_scheme("basic   abc"), "abc");
        assert_eq!(strip_authorization_scheme("plain abc"), "plain abc");
        assert_eq!(strip_authorization_scheme("Bearer"), "Bearer");
    }

    #[test]
    fn names_are_split_and_secret_names_skip_qualifiers() {
        assert_eq!(name_words("x-api-key"), vec!["x", "api", "key"]);
        assert_eq!(name_words("GITHUBTOKEN"), vec!["githubtoken"]);
        assert!(is_secret_name("GITHUBTOKEN"));
        assert!(is_secret_name("X-Api-Key"));
        assert!(!is_secret_name("API_KEY_FILE"));
        assert!(!is_secret_name("TOKEN_URL"));
    }

    #[test]
    fn known_prefixed_tokens_and_jwts_are_recognized() {
        assert!(known_token("sk-live-abcdefghijklmnop"));
        assert!(known_token("ghp_abcdefghijklmnopqrst"));
        assert!(!known_token("normal"));
        assert!(is_jwt("eyJabcdefgh.abcdefgh.abc"));
        assert!(!is_jwt("eyJshort.short."));
        assert!(looks_like_secret_value("sk-live-abcdefghijklmnop"));
        assert!(!looks_like_secret_value("${TOKEN}"));
        assert!(!looks_like_secret_value("https://example.test/path"));
    }

    #[test]
    fn references_are_recognized_but_escaped_literals_are_not() {
        assert!(is_reference_only("${TOKEN}"));
        assert!(is_reference_only("Bearer ${TOKEN}"));
        assert!(!is_reference_only("$$TOKEN"));
        assert!(!is_reference_only("token-value"));
        assert!(contains_reference("prefix-${TOKEN}"));
    }

    #[test]
    fn url_masking_hides_credentials_and_keeps_the_rest() {
        let masked = mask_url("https://user:pass@example.test/path?token=secret");
        assert!(masked.masked);
        assert!(masked.value.contains("example.test"));
        assert!(!masked.value.contains("pass"));
        assert!(!masked.value.contains("secret"));
        assert!(masked.value.contains(SECRET_MASK) || masked.value.contains("%E2%80%A2"));
        let parts = url_secret_parts("https://user:pass@example.test/path");
        assert!(parts.iter().any(|part| part == "pass"));
    }

    #[test]
    fn literal_secret_fields_find_env_headers_urls_and_oauth_secrets() {
        let config = ConfigValue::object(vec![
            (
                "env".to_string(),
                ConfigValue::object(vec![("API_KEY".to_string(), ConfigValue::String("literal".to_string()))]),
            ),
            (
                "headers".to_string(),
                ConfigValue::object(vec![("Authorization".to_string(), ConfigValue::String("Bearer abc".to_string()))]),
            ),
            (
                "oauth".to_string(),
                ConfigValue::object(vec![("clientSecret".to_string(), ConfigValue::String("secret".to_string()))]),
            ),
            ("url".to_string(), ConfigValue::String("https://user:pass@example.test".to_string())),
        ]);
        let parse = |_text: &str| Err("not needed".to_string());
        let fields = literal_secret_fields(&config, &parse);
        assert!(fields.contains(&LiteralSecretField::Env("API_KEY".to_string())));
        assert!(fields.contains(&LiteralSecretField::Header("Authorization".to_string())));
        assert!(fields.contains(&LiteralSecretField::OauthClientSecret));
        assert!(fields.contains(&LiteralSecretField::Url));
    }
}
