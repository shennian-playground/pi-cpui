//! Translated from pi-web `lib/mcp-import-cli.ts`: command lines, both a server's own
//! (`npx -y @foo/server`, with `NAME=value` prefixes) and `pi | claude | codex | gemini mcp add …`,
//! plus `code --add-mcp '<json>'`. The words come from `lib/shell-words.ts`, so quoting is already
//! removed; a `$NAME` the shell would have expanded is kept as a variable part.
//!
//! The shell-word splitter itself lives at the top of this file: `lib/shell-words.ts` belongs to no
//! line of the parallel translation manifest, and this module is its only reader in the importer.
//! `lib/shell-words.ts` also exports `quoteShellWord` / `formatShellCommand`, which
//! `crate::lib::shell_words` already holds.
//!
//! TODO(untranslated): `JSON.parse`/`parseJsonc` is a callback here (`ParseJsonc`), as everywhere in
//! this crate; the CLI readers that read JSON words take it as a parameter.

use crate::lib::mcp_import_core::{
    parse_value, resolve_mcp_exposure, timeout_from_milliseconds, validation_problem,
    McpImportFieldReason, McpImportFormat, McpImportNote, Segment, ServerDraft,
    ValueGrammar, GEMINI_GRAMMAR, LITERAL_GRAMMAR, UNION_GRAMMAR,
};
use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_json::{
    map_server_entry, map_tool_filters, sibling_mcp_url, sse_refusal, EntryContext, EntryFlavor,
    EntryOutcome,
};
use crate::lib::mcp_import_links::ParseJsonc;

pub const MODULE: &str = "lib/mcp-import-cli.ts";

// ---------------------------------------------------------------------------
// Shell words (`lib/shell-words.ts`)

/// How a text part was quoted; the shell removes the quotes and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellQuote {
    None,
    Single,
    Double,
    Ansi,
}

impl ShellQuote {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Single => "single",
            Self::Double => "double",
            Self::Ansi => "ansi",
        }
    }
}

/// One part of a word: literal text after quote removal, or a `$NAME`, `${NAME}` or
/// `${NAME:-fallback}` the shell would have expanded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellWordPart {
    Text {
        value: String,
        quote: ShellQuote,
    },
    Variable {
        name: String,
        /// As written, for example `${HOME}`.
        raw: String,
        quote: ShellQuote,
        /// The literal word of `${NAME:-word}` / `${NAME-word}`.
        fallback: Option<String>,
    },
}

impl ShellWordPart {
    pub fn is_text(&self) -> bool {
        matches!(self, Self::Text { .. })
    }

    /// The text of a text part, `""` for a variable.
    pub fn text_value(&self) -> &str {
        match self {
            Self::Text { value, .. } => value,
            Self::Variable { .. } => "",
        }
    }

    /// `part.type === "text" ? part.value : part.raw`.
    pub fn written(&self) -> &str {
        match self {
            Self::Text { value, .. } => value,
            Self::Variable { raw, .. } => raw,
        }
    }

    pub fn quote(&self) -> ShellQuote {
        match self {
            Self::Text { quote, .. } | Self::Variable { quote, .. } => *quote,
        }
    }
}

/// A word: its parts, and the text they spell (text parts as their values, variables as written).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellWord {
    pub parts: Vec<ShellWordPart>,
    pub text: String,
}

/// Why a line needs a shell: pi starts servers through cross-spawn with no shell, so a pipe, `&&`,
/// a redirect, `$(…)` or an expansion it does not read is refused rather than run half-way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellWordsError {
    pub code: &'static str,
    pub params: Vec<(String, String)>,
}

impl ShellWordsError {
    pub fn new(code: &'static str) -> Self {
        Self {
            code,
            params: Vec::new(),
        }
    }

    pub fn with(code: &'static str, key: &str, value: &str) -> Self {
        Self {
            code,
            params: vec![(key.to_string(), value.to_string())],
        }
    }
}

pub type ShellWordsResult = Result<Vec<ShellWord>, ShellWordsError>;

/// Characters an unquoted backslash escapes; before anything else it is kept, as cmd and
/// PowerShell keep it.
const ESCAPABLE: [char; 21] = [
    ' ', '\t', '\n', '\'', '"', '\\', '$', '`', '|', '&', ';', '<', '>', '(', ')', '#', '*', '?',
    '[', ']', '{',
];

const ESCAPABLE_REST: [char; 4] = ['}', '!', '~', '='];
const OPERATOR_START: [char; 7] = ['|', '&', ';', '<', '>', '(', ')'];
const TWO_CHAR_OPERATORS: [&str; 11] = [
    "||", "&&", ";;", ">>", "<<", ">&", "<&", ">|", "<(", ">(", "&>",
];

fn is_escapable(character: char) -> bool {
    ESCAPABLE.contains(&character) || ESCAPABLE_REST.contains(&character)
}

/// `^` or `` ` `` (or `\`) with only spaces before the end of the line.
fn continuation_length(input: &[char], index: usize) -> usize {
    let mut end = index + 1;
    while matches!(input.get(end), Some(' ') | Some('\t')) {
        end += 1;
    }
    if input.get(end) == Some(&'\r') && input.get(end + 1) == Some(&'\n') {
        return end + 2 - index;
    }
    if input.get(end) == Some(&'\n') {
        return end + 1 - index;
    }
    0
}

/// Whether the word starting here looks like a Windows path, whose backslashes are not escapes.
fn starts_windows_path(input: &[char], index: usize) -> bool {
    let window: Vec<char> = input.iter().skip(index).take(4).copied().collect();
    if window.len() < 3 {
        return false;
    }
    if window[0].is_ascii_alphabetic() && window[1] == ':' && window[2] == '\\' {
        return true;
    }
    window.len() == 4
        && window[0] == '\\'
        && window[1] == '\\'
        && (window[2].is_ascii_alphanumeric() || matches!(window[2], '.' | '$' | '_' | '-'))
}

fn operator_at(input: &[char], index: usize) -> String {
    if index + 1 < input.len() {
        let two: String = input[index..index + 2].iter().collect();
        if TWO_CHAR_OPERATORS.contains(&two.as_str()) {
            return two;
        }
    }
    input[index].to_string()
}

/// `\xHH` or `\uHHHH`: the hex digits after the letter, at most `max`.
fn hex_run(input: &[char], index: usize, max: usize) -> Option<(u32, usize)> {
    let mut digits = String::new();
    for character in input.iter().skip(index) {
        if digits.len() == max || !character.is_ascii_hexdigit() {
            break;
        }
        digits.push(*character);
    }
    if digits.is_empty() {
        return None;
    }
    Some((u32::from_str_radix(&digits, 16).ok()?, digits.len()))
}

fn ansi_escape(character: char) -> Option<&'static str> {
    Some(match character {
        'n' => "\n",
        't' => "\t",
        'r' => "\r",
        'a' => "\u{7}",
        'b' => "\u{8}",
        'e' | 'E' => "\u{1b}",
        'f' => "\u{c}",
        'v' => "\u{b}",
        '\\' => "\\",
        '\'' => "'",
        '"' => "\"",
        '?' => "?",
        _ => return None,
    })
}

/// The splitter: one pasted line in, its words out.
struct Splitter {
    input: Vec<char>,
    index: usize,
    words: Vec<ShellWord>,
    parts: Option<Vec<ShellWordPart>>,
    windows_word: bool,
    line_break: bool,
}

impl Splitter {
    fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            index: 0,
            words: Vec::new(),
            parts: None,
            windows_word: false,
            line_break: false,
        }
    }

    fn run(mut self) -> ShellWordsResult {
        self.scan()?;
        Ok(self.words)
    }

    fn start_word(&mut self) -> Result<(), ShellWordsError> {
        if self.parts.is_some() {
            return Ok(());
        }
        // A newline that does not continue the command and is followed by another word is two
        // commands, which one server cannot be.
        if self.line_break {
            return Err(ShellWordsError::new("multiple-commands"));
        }
        self.parts = Some(Vec::new());
        self.windows_word = starts_windows_path(&self.input, self.index);
        Ok(())
    }

    fn end_word(&mut self) {
        let Some(parts) = self.parts.take() else {
            return;
        };
        // `""` and `''` leave empty text parts; drop them unless the word is empty.
        let non_empty: Vec<ShellWordPart> = parts
            .iter()
            .filter(|part| !matches!(part, ShellWordPart::Text { value, .. } if value.is_empty()))
            .cloned()
            .collect();
        let parts = if non_empty.is_empty() {
            parts.into_iter().take(1).collect()
        } else {
            non_empty
        };
        let text: String = parts.iter().map(|part| part.written()).collect();
        self.words.push(ShellWord { parts, text });
        self.windows_word = false;
    }

    fn append_text(&mut self, value: &str, quote: ShellQuote) -> Result<(), ShellWordsError> {
        self.start_word()?;
        let Some(parts) = self.parts.as_mut() else {
            return Ok(());
        };
        match parts.last_mut() {
            Some(ShellWordPart::Text {
                value: last,
                quote: last_quote,
            }) if *last_quote == quote => last.push_str(value),
            _ => parts.push(ShellWordPart::Text {
                value: value.to_string(),
                quote,
            }),
        }
        Ok(())
    }

    fn scan(&mut self) -> Result<(), ShellWordsError> {
        while self.index < self.input.len() {
            let character = self.input[self.index];
            if character == ' ' || character == '\t' {
                self.end_word();
                self.index += 1;
            } else if character == '\r' && self.input.get(self.index + 1) == Some(&'\n') {
                self.index += 1;
            } else if character == '\n' {
                self.end_word();
                if !self.words.is_empty() {
                    self.line_break = true;
                }
                self.index += 1;
            } else if matches!(character, '\\' | '^' | '`')
                && continuation_length(&self.input, self.index) > 0
            {
                self.index += continuation_length(&self.input, self.index);
            } else if character == '#' && self.parts.is_none() {
                while self.index < self.input.len() && self.input[self.index] != '\n' {
                    self.index += 1;
                }
            } else if character == '\'' {
                self.start_word()?;
                self.single_quoted()?;
            } else if character == '"' {
                self.start_word()?;
                self.double_quoted()?;
            } else if character == '$' {
                self.dollar(ShellQuote::None)?;
            } else if character == '`' {
                return Err(ShellWordsError::with("command-substitution", "syntax", "`"));
            } else if OPERATOR_START.contains(&character) {
                return Err(ShellWordsError::with(
                    "shell-operator",
                    "operator",
                    &operator_at(&self.input, self.index),
                ));
            } else if character == '\\' {
                self.backslash()?;
            } else {
                self.append_text(&character.to_string(), ShellQuote::None)?;
                self.index += 1;
            }
        }
        self.end_word();
        Ok(())
    }

    fn backslash(&mut self) -> Result<(), ShellWordsError> {
        let next = self.input.get(self.index + 1).copied();
        self.start_word()?;
        if next.is_none() || self.windows_word || !next.is_some_and(is_escapable) {
            self.append_text("\\", ShellQuote::None)?;
            self.index += 1;
            return Ok(());
        }
        self.append_text(&next.unwrap().to_string(), ShellQuote::None)?;
        self.index += 2;
        Ok(())
    }

    fn single_quoted(&mut self) -> Result<(), ShellWordsError> {
        let mut end = self.index + 1;
        while end < self.input.len() && self.input[end] != '\'' {
            end += 1;
        }
        if end >= self.input.len() {
            return Err(ShellWordsError::with("unterminated-quote", "quote", "'"));
        }
        let value: String = self.input[self.index + 1..end].iter().collect();
        self.append_text(&value, ShellQuote::Single)?;
        self.index = end + 1;
        Ok(())
    }

    fn double_quoted(&mut self) -> Result<(), ShellWordsError> {
        let windows_path = starts_windows_path(&self.input, self.index + 1);
        self.index += 1;
        // An empty "" still makes a word.
        self.append_text("", ShellQuote::Double)?;
        while self.index < self.input.len() {
            let character = self.input[self.index];
            if character == '"' {
                self.index += 1;
                return Ok(());
            }
            if character == '\\' {
                let next = self.input.get(self.index + 1).copied();
                if next == Some('\n') {
                    self.index += 2;
                } else if next == Some('\r') && self.input.get(self.index + 2) == Some(&'\n') {
                    self.index += 3;
                } else if next == Some('"')
                    || (!windows_path && matches!(next, Some('$') | Some('`') | Some('\\')))
                {
                    self.append_text(&next.unwrap().to_string(), ShellQuote::Double)?;
                    self.index += 2;
                } else {
                    self.append_text("\\", ShellQuote::Double)?;
                    self.index += 1;
                }
            } else if character == '$' {
                self.dollar(ShellQuote::Double)?;
            } else if character == '`' {
                return Err(ShellWordsError::with("command-substitution", "syntax", "`"));
            } else {
                self.append_text(&character.to_string(), ShellQuote::Double)?;
                self.index += 1;
            }
        }
        Err(ShellWordsError::with("unterminated-quote", "quote", "\""))
    }

    fn ansi_quoted(&mut self) -> Result<(), ShellWordsError> {
        self.index += 2;
        let mut value = String::new();
        while self.index < self.input.len() {
            let character = self.input[self.index];
            if character == '\'' {
                self.append_text(&value, ShellQuote::Ansi)?;
                self.index += 1;
                return Ok(());
            }
            if character != '\\' {
                value.push(character);
                self.index += 1;
                continue;
            }
            let next = self.input.get(self.index + 1).copied();
            if next == Some('x') {
                if let Some((code, length)) = hex_run(&self.input, self.index + 2, 2) {
                    value.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    self.index += 2 + length;
                    continue;
                }
            } else if matches!(next, Some('u') | Some('U')) {
                let max = if next == Some('u') { 4 } else { 8 };
                if let Some((code, length)) = hex_run(&self.input, self.index + 2, max) {
                    // Past U+10FFFF or a lone surrogate is no character; bash then prints the
                    // escape as text.
                    let text: String = self.input[self.index..self.index + 2 + length]
                        .iter()
                        .collect();
                    let rendered = if code > 0x10ffff || (0xd800..=0xdfff).contains(&code) {
                        text
                    } else {
                        char::from_u32(code).map(String::from).unwrap_or(text)
                    };
                    value.push_str(&rendered);
                    self.index += 2 + length;
                    continue;
                }
            } else if let Some(escaped) = next.and_then(ansi_escape) {
                value.push_str(escaped);
                self.index += 2;
                continue;
            }
            value.push('\\');
            self.index += 1;
        }
        Err(ShellWordsError::with("unterminated-quote", "quote", "'"))
    }

    fn push_variable(&mut self, name: &str, raw: &str, quote: ShellQuote, fallback: Option<String>) {
        if let Some(parts) = self.parts.as_mut() {
            parts.push(ShellWordPart::Variable {
                name: name.to_string(),
                raw: raw.to_string(),
                quote,
                fallback,
            });
        }
    }

    fn dollar(&mut self, quote: ShellQuote) -> Result<(), ShellWordsError> {
        let next = self.input.get(self.index + 1).copied();
        if next == Some('(') {
            let syntax = if self.input.get(self.index + 2) == Some(&'(') {
                "$(("
            } else {
                "$("
            };
            return Err(ShellWordsError::with("command-substitution", "syntax", syntax));
        }
        if quote == ShellQuote::None && next == Some('\'') {
            self.start_word()?;
            return self.ansi_quoted();
        }
        if quote == ShellQuote::None && next == Some('"') {
            // `$"…"` is a locale-translated string; it reads like `"…"`.
            self.start_word()?;
            self.index += 1;
            return self.double_quoted();
        }
        if next == Some('{') {
            return self.braced(quote);
        }
        if next.is_some_and(|character| character.is_ascii_alphabetic() || character == '_') {
            let mut end = self.index + 1;
            while end < self.input.len()
                && (self.input[end].is_ascii_alphanumeric() || self.input[end] == '_')
            {
                end += 1;
            }
            let name: String = self.input[self.index + 1..end].iter().collect();
            let raw = format!("${name}");
            self.start_word()?;
            self.push_variable(&name, &raw, quote, None);
            self.index = end;
            return Ok(());
        }
        if next.is_some_and(|character| {
            character.is_ascii_digit() || matches!(character, '@' | '*' | '#' | '?' | '$' | '!' | '-')
        }) {
            let parameter = format!("${}", next.unwrap());
            return Err(ShellWordsError::with("shell-parameter", "parameter", &parameter));
        }
        // A `$` before a space, a quote or the end is a literal dollar sign.
        self.append_text("$", quote)?;
        self.index += 1;
        Ok(())
    }

    fn braced(&mut self, quote: ShellQuote) -> Result<(), ShellWordsError> {
        let mut end = self.index + 2;
        while end < self.input.len() && self.input[end] != '}' {
            end += 1;
        }
        if end >= self.input.len() {
            let expansion: String = self.input[self.index..].iter().collect();
            return Err(ShellWordsError::with(
                "unsupported-expansion",
                "expansion",
                &expansion,
            ));
        }
        let raw: String = self.input[self.index..=end].iter().collect();
        let body: String = self.input[self.index + 2..end].iter().collect();
        if body.chars().count() == 1
            && body.chars().next().is_some_and(|character| {
                character.is_ascii_digit()
                    || matches!(character, '@' | '*' | '#' | '?' | '$' | '!' | '-')
            })
        {
            return Err(ShellWordsError::with("shell-parameter", "parameter", &raw));
        }
        if is_env_name(&body) {
            self.start_word()?;
            let name = body.clone();
            self.push_variable(&name, &raw, quote, None);
            self.index = end + 1;
            return Ok(());
        }
        if let Some((name, fallback)) = braced_fallback(&body) {
            self.start_word()?;
            self.push_variable(&name, &raw, quote, Some(fallback));
            self.index = end + 1;
            return Ok(());
        }
        Err(ShellWordsError::with("unsupported-expansion", "expansion", &raw))
    }
}

/// `^[A-Za-z_][A-Za-z0-9_]*$`.
fn is_env_name(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// `/^([A-Za-z_][A-Za-z0-9_]*):?-([\s\S]*)$/` with no `$`, `` ` ``, `{`, `}`, `\`, `'` or `"` in
/// the fallback: the name and its literal default.
fn braced_fallback(body: &str) -> Option<(String, String)> {
    let chars: Vec<char> = body.chars().collect();
    let mut index = 0;
    match chars.first() {
        Some(first) if first.is_ascii_alphabetic() || *first == '_' => index += 1,
        _ => return None,
    }
    while index < chars.len() && (chars[index].is_ascii_alphanumeric() || chars[index] == '_') {
        index += 1;
    }
    let name: String = chars[..index].iter().collect();
    if chars.get(index) == Some(&':') {
        index += 1;
    }
    if chars.get(index) != Some(&'-') {
        return None;
    }
    let fallback: String = chars[index + 1..].iter().collect();
    if fallback
        .chars()
        .any(|character| matches!(character, '$' | '`' | '{' | '}' | '\\' | '\'' | '"'))
    {
        return None;
    }
    Some((name, fallback))
}

/// Split `input` into shell words; see the module comment for what is refused.
pub fn split_shell_words(input: &str) -> ShellWordsResult {
    Splitter::new(input).run()
}

/// The word's value when it holds no variable, else undefined.
pub fn literal_word(word: &ShellWord) -> Option<String> {
    if word.parts.iter().all(ShellWordPart::is_text) {
        Some(word.text.clone())
    } else {
        None
    }
}

/// `NAME=value` as the shell reads an assignment: the name and the `=` are unquoted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellAssignment {
    pub name: String,
    pub value: Vec<ShellWordPart>,
}

pub fn shell_assignment(word: &ShellWord) -> Option<ShellAssignment> {
    let first = word.parts.first()?;
    let ShellWordPart::Text { value, quote } = first else {
        return None;
    };
    if *quote != ShellQuote::None {
        return None;
    }
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0;
    match chars.first() {
        Some(first) if first.is_ascii_alphabetic() || *first == '_' => index += 1,
        _ => return None,
    }
    while index < chars.len() && (chars[index].is_ascii_alphanumeric() || chars[index] == '_') {
        index += 1;
    }
    if chars.get(index) != Some(&'=') {
        return None;
    }
    let name: String = chars[..index].iter().collect();
    let remainder: String = chars[index + 1..].iter().collect();
    let mut value: Vec<ShellWordPart> = Vec::new();
    if !remainder.is_empty() {
        value.push(ShellWordPart::Text {
            value: remainder,
            quote: *quote,
        });
    }
    value.extend(word.parts.iter().skip(1).cloned());
    Some(ShellAssignment { name, value })
}

/// `Number(text)`: a JS number from a string, `NaN` where JS gives one. Binary and octal literals
/// (`0b101`, `0o17`) are not read.
pub fn js_number(text: &str) -> f64 {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16)
            .map(|value| value as f64)
            .unwrap_or(f64::NAN);
    }
    match trimmed {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

// ---------------------------------------------------------------------------
// Command lines: a server's own, and the management CLIs

/// What reading one command line gives: the entries it holds, or the note that says why it cannot
/// be imported.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandLineServers {
    Servers {
        entries: Vec<EntryOutcome>,
        notes: Vec<McpImportNote>,
    },
    Error(McpImportNote),
}

impl CommandLineServers {
    pub fn error(code: &str) -> Self {
        Self::Error(McpImportNote::new(code))
    }
}

/// pi's own reading of a value, or another client's grammar applied after the shell removed its
/// quotes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordGrammar {
    Pi,
    Value(ValueGrammar),
}

/// A shell word as segments: text through the client's grammar, `$NAME` as a variable the shell
/// would expand. Quoted and unquoted text next to each other is one string by the time the CLI reads
/// it (`'A=$'B` is `A=$B`), so adjacent text parts are joined before the grammar reads them.
pub fn word_segments(
    parts: &[ShellWordPart],
    grammar: WordGrammar,
    resolved: bool,
) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    let mut text = String::new();
    let flush = |text: &mut String, segments: &mut Vec<Segment>| {
        if text.is_empty() {
            return;
        }
        match grammar {
            WordGrammar::Pi => segments.push(Segment::Pi {
                text: std::mem::take(text),
            }),
            WordGrammar::Value(grammar) => {
                segments.extend(parse_value(text, grammar, resolved));
                text.clear();
            }
        }
    };
    for part in parts {
        match part {
            ShellWordPart::Variable {
                name,
                raw,
                fallback,
                ..
            } => {
                flush(&mut text, &mut segments);
                segments.push(Segment::Env {
                    name: name.clone(),
                    from: raw.clone(),
                    fallback: fallback.clone(),
                    shell: true,
                });
            }
            ShellWordPart::Text { value, .. } => text.push_str(value),
        }
    }
    flush(&mut text, &mut segments);
    segments
}

/// Splits a word's parts at the first `separator` in its text; undefined when the text has none.
pub fn split_word_parts(
    parts: &[ShellWordPart],
    separator: char,
) -> Option<(String, Vec<ShellWordPart>)> {
    let mut key = String::new();
    for (index, part) in parts.iter().enumerate() {
        let value = match part {
            ShellWordPart::Variable { raw, .. } => {
                key.push_str(raw);
                continue;
            }
            ShellWordPart::Text { value, .. } => value,
        };
        let Some(at) = value.find(separator) else {
            key.push_str(value);
            continue;
        };
        key.push_str(&value[..at]);
        let remainder = &value[at + separator.len_utf8()..];
        let mut rest: Vec<ShellWordPart> = Vec::new();
        if !remainder.is_empty() {
            let mut part = part.clone();
            if let ShellWordPart::Text { value, .. } = &mut part {
                *value = remainder.to_string();
            }
            rest.push(part);
        }
        rest.extend(parts.iter().skip(index + 1).cloned());
        return Some((key, rest));
    }
    None
}

/// The parts without leading and trailing whitespace, as `trimParts()` reads a header value.
pub fn trim_parts(parts: &[ShellWordPart]) -> Vec<ShellWordPart> {
    let mut result = parts.to_vec();
    if let Some(ShellWordPart::Text { value, .. }) = result.first_mut() {
        *value = value.trim_start().to_string();
    }
    if let Some(ShellWordPart::Text { value, .. }) = result.last_mut() {
        *value = value.trim_end().to_string();
    }
    result
}

pub fn url_word(text: &str) -> bool {
    starts_with_scheme(text, &["http://", "https://"])
}

fn ws_word(text: &str) -> bool {
    starts_with_scheme(text, &["ws://", "wss://"])
}

fn starts_with_scheme(text: &str, schemes: &[&str]) -> bool {
    let lower = text.to_ascii_lowercase();
    schemes.iter().any(|scheme| lower.starts_with(scheme))
}

fn program_name(word: Option<&ShellWord>) -> String {
    let text = word.map(|word| word.text.as_str()).unwrap_or("");
    let base = text.rsplit(['\\', '/']).next().unwrap_or("");
    let lower = base.to_ascii_lowercase();
    for suffix in [".cmd", ".exe", ".ps1"] {
        if let Some(stripped) = lower.strip_suffix(suffix) {
            return stripped.to_string();
        }
    }
    lower
}

/// CLIs reached through a package runner: `npx @earendil-works/pi-coding-agent mcp add …`.
pub fn cli_package(name: &str) -> Option<&'static str> {
    Some(match name {
        "@earendil-works/pi-coding-agent" => "pi",
        "@anthropic-ai/claude-code" => "claude",
        "@openai/codex" => "codex",
        "@google/gemini-cli" => "gemini",
        _ => return None,
    })
}

/// `text.replace(/^(@?[^@]+)@.*$/, "$1")`: a package name without its version.
fn package_without_version(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    if chars.first() == Some(&'@') {
        index = 1;
    }
    while index < chars.len() && chars[index] != '@' {
        index += 1;
    }
    if index < chars.len() && index > 0 {
        chars[..index].iter().collect()
    } else {
        text.to_string()
    }
}

/// CLIs whose `mcp` subcommands manage servers; only `claude mcp serve` is a server itself.
pub const MANAGEMENT_CLIS: [&str; 4] = ["pi", "claude", "codex", "gemini"];

/// `pi install npm:…` and the other package commands of pi's own CLI.
pub const PI_PACKAGE_COMMANDS: [&str; 6] =
    ["install", "remove", "uninstall", "update", "list", "config"];

const CODE_CLIS: [&str; 4] = ["code", "code-insiders", "codium", "cursor"];

/// Where a command line's program starts: past `NAME=value` words, an `env` and more of them, as the
/// shell and env(1) read them. env's own options are refused: what they do to the environment is not
/// read here.
pub fn command_start(words: &[ShellWord]) -> Result<usize, McpImportNote> {
    let mut index = 0;
    fn skip_assignments(words: &[ShellWord], index: &mut usize) {
        while words
            .get(*index)
            .is_some_and(|word| shell_assignment(word).is_some())
        {
            *index += 1;
        }
    }
    skip_assignments(words, &mut index);
    if words.get(index).is_some_and(|word| word.text == "env") {
        index += 1;
        if let Some(option) = words.get(index) {
            if option.text.starts_with('-') {
                return Err(McpImportNote::new("cli-unknown-option")
                    .with("cli", "env")
                    .with("option", &option.text));
            }
        }
        skip_assignments(words, &mut index);
    }
    Ok(index)
}

/// Reads one command line already split into words. `parse` is the source's `parseJsonc`.
pub fn read_command_line(words: &[ShellWord], parse: ParseJsonc<'_>) -> CommandLineServers {
    let start = match command_start(words) {
        Ok(start) => start,
        Err(note) => return CommandLineServers::Error(note),
    };
    // `TOKEN=x pi mcp remove foo` runs pi with that environment: a CLI's own line is read past it.
    read_cli_form(&words[start..], parse)
        .unwrap_or_else(|| single(read_server_command(words, start)))
}

/// `single(outcome)`: an error stays an error, anything else becomes the paste's one entry.
fn single(outcome: Result<EntryOutcome, McpImportNote>) -> CommandLineServers {
    match outcome {
        Ok(entry) => CommandLineServers::Servers {
            entries: vec![entry],
            notes: Vec::new(),
        },
        Err(note) => CommandLineServers::Error(note),
    }
}

/// A CLI's own command line (`mcp add`, a management command, `--add-mcp`); undefined for a
/// server's command.
fn read_cli_form(words: &[ShellWord], parse: ParseJsonc<'_>) -> Option<CommandLineServers> {
    let mut start = 0;
    let mut cli = program_name(words.first());
    if ["npx", "bunx", "pnpx"].contains(&cli.as_str()) {
        let mut index = 1;
        while words
            .get(index)
            .is_some_and(|word| word.text.starts_with('-'))
        {
            index += 1;
        }
        let package = words.get(index).map(|word| package_without_version(&word.text));
        if let Some(name) = package
            .as_deref()
            .and_then(cli_package)
            .filter(|_| words.get(index + 1).is_some_and(|word| word.text == "mcp"))
        {
            start = index;
            cli = name.to_string();
        }
    }
    let rest: Vec<ShellWord> = words.iter().skip(start + 1).cloned().collect();
    if rest.first().is_some_and(|word| word.text == "mcp") && rest.len() >= 2 {
        let subcommand = rest[1].text.clone();
        let args: Vec<ShellWord> = rest.iter().skip(2).cloned().collect();
        let mcp_args: Vec<ShellWord> = rest.iter().skip(1).cloned().collect();
        if cli == "pi" && subcommand == "add" {
            return Some(single(read_pi_mcp_add(&args, &mcp_args)));
        }
        if cli == "claude" && subcommand == "add" {
            return Some(single(read_claude_mcp_add(&args)));
        }
        if cli == "claude" && subcommand == "add-json" {
            return Some(single(read_claude_mcp_add_json(&args, parse)));
        }
        if cli == "claude" && subcommand == "add-from-claude-desktop" {
            return Some(CommandLineServers::error("claude-desktop-import"));
        }
        if cli == "codex" && subcommand == "add" {
            return Some(single(read_codex_mcp_add(&args)));
        }
        if cli == "gemini" && subcommand == "add" {
            return Some(single(read_gemini_mcp_add(&args)));
        }
        if subcommand == "add" || subcommand == "install" {
            return Some(CommandLineServers::Error(
                McpImportNote::new("cli-unsupported").with("cli", &cli),
            ));
        }
        // `pi mcp remove x`, `claude mcp login x`…: imported as a server, the Test after Add would
        // run it on the host.
        if MANAGEMENT_CLIS.contains(&cli.as_str())
            && !subcommand.starts_with('-')
            && !(cli == "claude" && subcommand == "serve")
        {
            return Some(CommandLineServers::Error(
                McpImportNote::new("cli-not-a-server")
                    .with("cli", &cli)
                    .with("command", &format!("mcp {subcommand}")),
            ));
        }
    }
    if cli == "pi" {
        if let Some(command) = rest.first() {
            if PI_PACKAGE_COMMANDS.contains(&command.text.as_str()) {
                return Some(CommandLineServers::Error(
                    McpImportNote::new("cli-not-a-server")
                        .with("cli", &cli)
                        .with("command", &command.text),
                ));
            }
        }
    }
    if CODE_CLIS.contains(&cli.as_str())
        && words.iter().any(|word| {
            word.text == "--add-mcp" || word.text.starts_with("--add-mcp=")
        })
    {
        return Some(read_code_add_mcp(&words[1..], parse));
    }
    None
}

// ---------------------------------------------------------------------------
// A server's own command line

/// `index`: the program's word, past the environment `command_start()` found.
pub fn read_server_command(
    words: &[ShellWord],
    index: usize,
) -> Result<EntryOutcome, McpImportNote> {
    let mut draft = ServerDraft::new(McpImportFormat::CommandLine, false);
    draft.transport = Some("stdio");
    for word in words.iter().take(index) {
        if let Some(assignment) = shell_assignment(word) {
            draft.env.push((
                assignment.name,
                word_segments(&assignment.value, WordGrammar::Value(LITERAL_GRAMMAR), true),
            ));
        }
    }
    let Some(command) = words.get(index) else {
        return Err(McpImportNote::new("no-command-or-url"));
    };
    draft.command = Some(word_segments(
        &command.parts,
        WordGrammar::Value(LITERAL_GRAMMAR),
        false,
    ));
    draft.args = words
        .iter()
        .skip(index + 1)
        .map(|word| word_segments(&word.parts, WordGrammar::Value(LITERAL_GRAMMAR), false))
        .collect();
    // `npx mcp-remote <url>` bridges a remote server to stdio; pi can connect to the URL itself.
    let arg_texts: Vec<String> = words.iter().skip(index + 1).map(|word| word.text.clone()).collect();
    let bridged = if arg_texts.iter().any(|arg| is_mcp_remote(arg)) {
        arg_texts.iter().find(|arg| url_word(arg)).cloned()
    } else {
        None
    };
    if let Some(bridged) = bridged {
        draft.note("mcp-remote-bridge", &[("url", bridged)]);
    }
    Ok(EntryOutcome::Draft(Box::new(draft)))
}

/// `/^mcp-remote(?:@|$)/`.
pub fn is_mcp_remote(arg: &str) -> bool {
    arg == "mcp-remote"
        || arg
            .strip_prefix("mcp-remote")
            .is_some_and(|rest| rest.starts_with('@'))
}

// ---------------------------------------------------------------------------
// pi mcp add: a port of the SDK's `parseOptions` / `parsePairs` / `add`
// (dist/extensions/mcp/cli.js), which are module-private and write the file.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PiOptionKind {
    Flag,
    Value,
    List,
}

/// `PI_ADD_OPTIONS`: the options `pi mcp add` reads.
pub fn pi_option_kind(name: &str) -> Option<PiOptionKind> {
    Some(match name {
        "local" => PiOptionKind::Flag,
        "url" | "cwd" | "bearer-token-env-var" | "oauth-client-id" | "oauth-client-secret"
        | "oauth-callback-port" | "oauth-client-name" | "oauth-client-registration"
        | "exposure" | "description" => PiOptionKind::Value,
        "env" | "header" => PiOptionKind::List,
        _ => return None,
    })
}

pub const PI_HTTP_ONLY: [&str; 7] = [
    "header",
    "bearer-token-env-var",
    "oauth-client-id",
    "oauth-client-secret",
    "oauth-callback-port",
    "oauth-client-name",
    "oauth-client-registration",
];
pub const PI_STDIO_ONLY: [&str; 2] = ["env", "cwd"];

/// `values: Map<string, ShellWord | true>`: a flag, or the word it was given.
#[derive(Clone, Debug, PartialEq)]
pub enum OptionValue {
    Flag,
    Word(ShellWord),
}

impl OptionValue {
    pub fn word(&self) -> Option<&ShellWord> {
        match self {
            Self::Flag => None,
            Self::Word(word) => Some(word),
        }
    }
}

/// An ordered map that keeps a key's first position and its last value, as a JavaScript object
/// does.
fn set_value(values: &mut Vec<(String, OptionValue)>, key: &str, value: OptionValue) {
    match values.iter().position(|(name, _)| name == key) {
        Some(at) => values[at].1 = value,
        None => values.push((key.to_string(), value)),
    }
}

fn push_list(lists: &mut Vec<(String, Vec<ShellWord>)>, key: &str, word: ShellWord) {
    match lists.iter().position(|(name, _)| name == key) {
        Some(at) => lists[at].1.push(word),
        None => lists.push((key.to_string(), vec![word])),
    }
}

fn get_value<'a>(values: &'a [(String, OptionValue)], key: &str) -> Option<&'a OptionValue> {
    values
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn has_value(values: &[(String, OptionValue)], key: &str) -> bool {
    values.iter().any(|(name, _)| name == key)
}

fn get_list<'a>(lists: &'a [(String, Vec<ShellWord>)], key: &str) -> &'a [ShellWord] {
    lists
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, words)| words.as_slice())
        .unwrap_or(&[])
}

fn has_list(lists: &[(String, Vec<ShellWord>)], key: &str) -> bool {
    lists.iter().any(|(name, _)| name == key)
}

/// `pi mcp add [--local] <name> --url <url> [options] | <command> [args…]`.
pub fn read_pi_mcp_add(
    args: &[ShellWord],
    mcp_args: &[ShellWord],
) -> Result<EntryOutcome, McpImportNote> {
    // `pi mcp` prints its help for `--help` or `-h` anywhere, even after `--`.
    if mcp_args
        .iter()
        .any(|word| word.text == "--help" || word.text == "-h")
    {
        return Err(McpImportNote::new("pi-help"));
    }
    let mut positional: Vec<ShellWord> = Vec::new();
    let mut values: Vec<(String, OptionValue)> = Vec::new();
    let mut lists: Vec<(String, Vec<ShellWord>)> = Vec::new();
    let mut index = 0;
    while index < args.len() {
        // `-l` is pi's alias for `--local`.
        let arg = if args[index].text == "-l" {
            "--local".to_string()
        } else {
            args[index].text.clone()
        };
        if arg == "--" || positional.len() >= 2 {
            let from = if arg == "--" { index + 1 } else { index };
            positional.extend(args.iter().skip(from).cloned());
            break;
        }
        if !arg.starts_with("--") {
            positional.push(args[index].clone());
            index += 1;
            continue;
        }
        let name = arg[2..].to_string();
        let Some(kind) = pi_option_kind(&name) else {
            return Err(McpImportNote::new("cli-unknown-option")
                .with("cli", "pi")
                .with("option", &arg));
        };
        if kind == PiOptionKind::Flag {
            set_value(&mut values, &name, OptionValue::Flag);
            index += 1;
            continue;
        }
        index += 1;
        let Some(value) = args.get(index) else {
            return Err(McpImportNote::new("cli-option-needs-value")
                .with("cli", "pi")
                .with("option", &arg));
        };
        if kind == PiOptionKind::List {
            push_list(&mut lists, &name, value.clone());
        } else {
            set_value(&mut values, &name, OptionValue::Word(value.clone()));
        }
        index += 1;
    }
    let name_word = positional.first().cloned();
    let command: Vec<ShellWord> = positional.iter().skip(1).cloned().collect();
    let url = get_value(&values, "url");
    // pi checks `!name`, so an empty name (`pi mcp add "" …`) is a usage error too.
    let usage = || McpImportNote::new("cli-usage").with("cli", "pi");
    let Some(name_word) = name_word else {
        return Err(usage());
    };
    if name_word.text.is_empty() || url.is_none() == command.is_empty() {
        return Err(usage());
    }
    let value = |option: &str| get_value(&values, option).and_then(OptionValue::word);
    let misplaced = if url.is_none() {
        PI_HTTP_ONLY
            .iter()
            .find(|option| has_value(&values, option) || has_list(&lists, option))
    } else {
        PI_STDIO_ONLY
            .iter()
            .find(|option| has_value(&values, option) || has_list(&lists, option))
    };
    if let Some(misplaced) = misplaced {
        return Err(McpImportNote::new("cli-option-wrong-transport")
            .with("cli", "pi")
            .with("option", &format!("--{misplaced}"))
            .with("transport", if url.is_none() { "stdio" } else { "http" }));
    }

    let mut draft = ServerDraft::new(McpImportFormat::PiMcpAdd, true);
    draft.name = Some(name_word.text.clone());
    draft.scope_hint = Some(if has_value(&values, "local") {
        "project"
    } else {
        "global"
    });
    let pairs = |option: &str| -> Result<Vec<(String, Vec<ShellWordPart>)>, McpImportNote> {
        let mut result: Vec<(String, Vec<ShellWordPart>)> = Vec::new();
        for word in get_list(&lists, option) {
            let invalid = || {
                McpImportNote::new("cli-invalid-pair")
                    .with("cli", "pi")
                    .with("option", &format!("--{option}"))
                    .with("value", &word.text)
            };
            let Some((key, value)) = split_word_parts(&word.parts, '=') else {
                return Err(invalid());
            };
            if key.is_empty() {
                return Err(invalid());
            }
            // A repeated key keeps its first position and its last value.
            match result.iter().position(|(name, _)| *name == key) {
                Some(at) => result[at] = (key, value),
                None => result.push((key, value)),
            }
        }
        Ok(result)
    };
    let mut config: Vec<(String, ConfigValue)> = Vec::new();
    if let Some(url) = url.and_then(OptionValue::word) {
        draft.transport = Some("http");
        draft.url = Some(word_segments(&url.parts, WordGrammar::Pi, false));
        for (key, parts) in pairs("header")? {
            draft.headers.push((key, word_segments(&parts, WordGrammar::Pi, true)));
        }
        if let Some(bearer) = value("bearer-token-env-var") {
            let authorization = (
                "Authorization".to_string(),
                vec![Segment::Pi {
                    text: format!("Bearer ${{{}}}", bearer.text),
                }],
            );
            match draft
                .headers
                .iter()
                .position(|(key, _)| key == "Authorization")
            {
                Some(at) => draft.headers[at] = authorization,
                None => draft.headers.push(authorization),
            }
        }
        let client_id = value("oauth-client-id");
        let client_secret = value("oauth-client-secret");
        let port = value("oauth-callback-port");
        let client_name = value("oauth-client-name");
        let registration = value("oauth-client-registration");
        if let Some(client_id) = client_id {
            draft.oauth.client_id = Some(word_segments(&client_id.parts, WordGrammar::Pi, false));
        }
        if let Some(client_secret) = client_secret {
            draft.oauth.client_secret =
                Some(word_segments(&client_secret.parts, WordGrammar::Pi, true));
        }
        if let Some(port) = port {
            draft.oauth.callback_port = port_number(js_number(&port.text));
        }
        if let Some(client_name) = client_name {
            draft.oauth.client_name = Some(word_segments(&client_name.parts, WordGrammar::Pi, false));
        }
        // `validation_problem()` refuses any other value below, as pi does.
        if let Some(registration) = registration {
            draft.oauth.client_registration =
                client_registration(&registration.text);
        }
        // A variable the shell would have replaced becomes a field; validate the rest.
        let has_variable = url
            .parts
            .iter()
            .any(|part| !part.is_text());
        config.push((
            "url".to_string(),
            ConfigValue::String(if has_variable {
                "https://placeholder.invalid/".to_string()
            } else {
                url.text.clone()
            }),
        ));
        if port.is_some() || client_name.is_some() || registration.is_some() {
            let mut oauth: Vec<(String, ConfigValue)> = Vec::new();
            if let Some(client_id) = client_id {
                oauth.push(("clientId".to_string(), ConfigValue::String(client_id.text.clone())));
            }
            if let Some(port) = port {
                oauth.push((
                    "callbackPort".to_string(),
                    ConfigValue::Number(js_number(&port.text)),
                ));
            }
            if let Some(client_name) = client_name {
                oauth.push((
                    "clientName".to_string(),
                    ConfigValue::String(client_name.text.clone()),
                ));
            }
            if let Some(registration) = registration {
                oauth.push((
                    "clientRegistration".to_string(),
                    ConfigValue::String(registration.text.clone()),
                ));
            }
            config.push(("oauth".to_string(), ConfigValue::Object(oauth)));
        }
    } else {
        draft.transport = Some("stdio");
        for (key, parts) in pairs("env")? {
            draft.env.push((key, word_segments(&parts, WordGrammar::Pi, true)));
        }
        let executable = command.first().expect("a command was read");
        draft.command = Some(word_segments(&executable.parts, WordGrammar::Pi, false));
        draft.args = command
            .iter()
            .skip(1)
            .map(|word| word_segments(&word.parts, WordGrammar::Pi, false))
            .collect();
        if let Some(cwd) = value("cwd") {
            draft.cwd = Some(word_segments(&cwd.parts, WordGrammar::Pi, false));
        }
        config.push((
            "command".to_string(),
            ConfigValue::String(executable.text.clone()),
        ));
    }
    // pi writes the validator's copy, so an old exposure name (`codemode-deferred`) is written as
    // what it now means.
    if let Some(exposure) = value("exposure") {
        config.push((
            "exposure".to_string(),
            ConfigValue::String(exposure.text.clone()),
        ));
        draft.exposure = resolve_mcp_exposure(Some(&exposure.text));
    }
    if let Some(description) = value("description") {
        config.push((
            "description".to_string(),
            ConfigValue::String(description.text.clone()),
        ));
        draft.description = Some(description.text.clone());
    }
    // pi validates before writing; the name is checked (and sanitized) by the importer like any
    // other.
    if let Some((problem, mut params)) = validation_problem("server", &ConfigValue::Object(config)) {
        // `params: { server: name, ...problem }`: the problem and the fields it names.
        let mut note = McpImportNote::new("invalid-config");
        note.params.push(("server".to_string(), name_word.text.clone()));
        note.params.push(("problem".to_string(), problem));
        note.params.append(&mut params);
        return Ok(EntryOutcome::Note(note));
    }
    Ok(EntryOutcome::Draft(Box::new(draft)))
}

/// pi's `oauth.clientRegistration`, when the text names one of its values: `validation_problem()`
/// refuses anything else, as pi does.
pub fn client_registration(text: &str) -> Option<&'static str> {
    match text {
        "auto" => Some("auto"),
        "dcr" => Some("dcr"),
        "cimd" => Some("cimd"),
        _ => None,
    }
}

/// A `callbackPort` pi accepts; anything else is refused by `validation_problem()` first.
fn port_number(value: f64) -> Option<u16> {
    if value.fract() == 0.0 && (1.0..=65535.0).contains(&value) {
        Some(value as u16)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Options of the other CLIs

/// `flag` takes no value, `value` one, `list` one value per flag and may repeat, `variadic` takes
/// every following value it accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    Flag,
    Value,
    List,
    Variadic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionSpec {
    pub name: &'static str,
    pub kind: OptionKind,
}

/// An option spec list: the flags as written, each with the value it reads.
pub type OptionSpecs = [(&'static str, OptionSpec)];

fn spec_for(specs: &[(&'static str, OptionSpec)], flag: &str) -> Option<OptionSpec> {
    specs
        .iter()
        .find(|(written, _)| *written == flag)
        .map(|(_, spec)| *spec)
}

/// What a CLI's options were read into.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedOptions {
    pub positional: Vec<ShellWord>,
    pub after_dash_dash: Vec<ShellWord>,
    pub values: Vec<(String, OptionValue)>,
    pub lists: Vec<(String, Vec<ShellWord>)>,
    /// Options seen, as written, for notes.
    pub seen: Vec<(String, String)>,
}

fn set_seen(seen: &mut Vec<(String, String)>, key: &str, flag: &str) {
    match seen.iter().position(|(name, _)| name == key) {
        Some(at) => seen[at].1 = flag.to_string(),
        None => seen.push((key.to_string(), flag.to_string())),
    }
}

/// Options anywhere before `--` (commander, clap and yargs all allow that), `--name=value`
/// included; the words after `--` are returned separately. `as_arg_after` positionals in, an
/// unknown option is a server argument rather than an error, which is what the user meant.
/// `stop_after` positionals in, every remaining word is positional, as with pi's own
/// `maxPositionals`.
pub fn parse_cli_options(
    cli: &str,
    words: &[ShellWord],
    specs: &[(&'static str, OptionSpec)],
    as_arg_after: usize,
    stop_after: Option<usize>,
    variadic: Option<&dyn Fn(&str, &ShellWord) -> bool>,
) -> Result<ParsedOptions, McpImportNote> {
    let mut parsed = ParsedOptions::default();
    let mut index = 0;
    while index < words.len() {
        let word = &words[index];
        let text = word.text.clone();
        if text == "--" {
            parsed
                .after_dash_dash
                .extend(words.iter().skip(index + 1).cloned());
            break;
        }
        if stop_after.is_some_and(|stop_after| parsed.positional.len() >= stop_after) {
            parsed.positional.extend(words.iter().skip(index).cloned());
            break;
        }
        if !text.starts_with('-') || text == "-" {
            parsed.positional.push(word.clone());
            index += 1;
            continue;
        }
        let equals = if text.starts_with("--") {
            text.find('=').map(|at| at as isize).unwrap_or(-1)
        } else {
            -1
        };
        let flag = if equals > 0 {
            text[..equals as usize].to_string()
        } else {
            text.clone()
        };
        let Some(spec) = spec_for(specs, &flag) else {
            if parsed.positional.len() >= as_arg_after {
                parsed.positional.push(word.clone());
                set_seen(&mut parsed.seen, &format!("as-arg:{flag}"), &flag);
                index += 1;
                continue;
            }
            return Err(McpImportNote::new("cli-unknown-option")
                .with("cli", cli)
                .with("option", &flag));
        };
        set_seen(&mut parsed.seen, spec.name, &flag);
        if spec.kind == OptionKind::Flag {
            set_value(&mut parsed.values, spec.name, OptionValue::Flag);
            index += 1;
            continue;
        }
        let inline = if equals > 0 {
            Some(inline_value(word, equals as usize + 1))
        } else {
            None
        };
        if matches!(spec.kind, OptionKind::Value | OptionKind::List) {
            index += 1;
            let value = inline.clone().or_else(|| words.get(index).cloned());
            let Some(value) = value else {
                return Err(McpImportNote::new("cli-option-needs-value")
                    .with("cli", cli)
                    .with("option", &flag));
            };
            if spec.kind == OptionKind::Value {
                set_value(&mut parsed.values, spec.name, OptionValue::Word(value));
            } else {
                push_list(&mut parsed.lists, spec.name, value);
            }
            index += 1;
            continue;
        }
        let mut collected: Vec<ShellWord> = Vec::new();
        if let Some(inline) = inline {
            collected.push(inline);
        } else {
            let accepts = variadic.expect("a variadic option needs its test");
            while index + 1 < words.len() && accepts(spec.name, &words[index + 1]) {
                index += 1;
                collected.push(words[index].clone());
            }
        }
        if collected.is_empty() {
            return Err(McpImportNote::new("cli-option-needs-value")
                .with("cli", cli)
                .with("option", &flag));
        }
        for word in collected {
            push_list(&mut parsed.lists, spec.name, word);
        }
        index += 1;
    }
    Ok(parsed)
}

/// The value of `--name=value` as its own word, keeping the parts after the `=`.
pub fn inline_value(word: &ShellWord, offset: usize) -> ShellWord {
    let mut skipped = 0;
    let mut parts: Vec<ShellWordPart> = Vec::new();
    for part in &word.parts {
        let length = part.written().chars().count();
        if skipped >= offset {
            parts.push(part.clone());
        } else if skipped + length > offset {
            if let ShellWordPart::Text { value, quote } = part {
                let rest: String = value.chars().skip(offset - skipped).collect();
                parts.push(ShellWordPart::Text {
                    value: rest,
                    quote: *quote,
                });
            }
        }
        skipped += length;
    }
    let text: String = word.text.chars().skip(offset).collect();
    ShellWord { parts, text }
}

/// `^[A-Za-z_][A-Za-z0-9_]*=`.
pub fn is_env_pair(word: &ShellWord) -> bool {
    let chars: Vec<char> = word.text.chars().collect();
    let mut index = 0;
    match chars.first() {
        Some(first) if first.is_ascii_alphabetic() || *first == '_' => index += 1,
        _ => return false,
    }
    while index < chars.len() && (chars[index].is_ascii_alphanumeric() || chars[index] == '_') {
        index += 1;
    }
    chars.get(index) == Some(&'=')
}

/// `^[^\s:]+:` and not a URL: `Name: value`, not `https://…`.
pub fn is_header_pair(word: &ShellWord) -> bool {
    let chars: Vec<char> = word.text.chars().collect();
    let Some(colon) = chars.iter().position(|character| *character == ':') else {
        return false;
    };
    if colon == 0 || chars[..colon].iter().any(|character| character.is_whitespace()) {
        return false;
    }
    // `^[a-z][a-z0-9+.-]*://`
    let lower: Vec<char> = word.text.to_ascii_lowercase().chars().collect();
    let scheme_end = lower
        .iter()
        .position(|character| {
            !(character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-'))
        })
        .unwrap_or(lower.len());
    let is_url = scheme_end > 0
        && lower[0].is_ascii_lowercase()
        && lower.get(scheme_end) == Some(&':')
        && lower.get(scheme_end + 1) == Some(&'/')
        && lower.get(scheme_end + 2) == Some(&'/');
    !is_url
}

pub fn add_env_pairs(
    draft: &mut ServerDraft,
    words: &[ShellWord],
    grammar: ValueGrammar,
    cli: &str,
) -> Option<McpImportNote> {
    for word in words {
        let invalid = || {
            McpImportNote::new("cli-invalid-pair")
                .with("cli", cli)
                .with("option", "--env")
                .with("value", &word.text)
        };
        let Some((key, parts)) = split_word_parts(&word.parts, '=') else {
            return Some(invalid());
        };
        if !crate::lib::mcp_import_core::is_env_name(&key) {
            return Some(invalid());
        }
        draft
            .env
            .push((key, word_segments(&parts, WordGrammar::Value(grammar), true)));
    }
    None
}

pub fn add_header_pairs(
    draft: &mut ServerDraft,
    words: &[ShellWord],
    grammar: ValueGrammar,
    cli: &str,
) -> Option<McpImportNote> {
    for word in words {
        let invalid = || {
            McpImportNote::new("cli-invalid-pair")
                .with("cli", cli)
                .with("option", "--header")
                .with("value", &word.text)
        };
        let Some((key, parts)) = split_word_parts(&word.parts, ':') else {
            return Some(invalid());
        };
        let key = key.trim().to_string();
        if key.is_empty() {
            return Some(invalid());
        }
        let parts = trim_parts(&parts);
        if key.to_ascii_lowercase() == "authorization"
            && parts
                .iter()
                .all(|part| part.is_text() && part.text_value().is_empty())
        {
            draft.note_plain("empty-authorization-dropped");
            continue;
        }
        draft
            .headers
            .push((key, word_segments(&parts, WordGrammar::Value(grammar), true)));
    }
    None
}

pub fn scope_hint(value: Option<&OptionValue>) -> Option<&'static str> {
    let value = value?.word()?;
    match value.text.as_str() {
        "user" => Some("global"),
        "project" => Some("project"),
        _ => None,
    }
}

pub fn note_arg_options(draft: &mut ServerDraft, parsed: &ParsedOptions, cli: &str) {
    for (key, option) in &parsed.seen {
        if key.starts_with("as-arg:") {
            draft.note("cli-option-as-arg", &[("cli", cli.to_string()), ("option", option.clone())]);
        }
    }
}

/// `claude mcp add` / `gemini mcp add`: `<name> <commandOrUrl> [args…]` after the options.
pub fn remote_or_local(
    draft: &mut ServerDraft,
    cli: &str,
    transport_word: Option<&OptionValue>,
    positional: &[ShellWord],
    grammar: ValueGrammar,
) -> Result<&'static str, McpImportNote> {
    let usage = || McpImportNote::new("cli-usage").with("cli", cli);
    let Some(name_word) = positional.first() else {
        return Err(usage());
    };
    let Some(target) = positional.get(1) else {
        return Err(usage());
    };
    let args: Vec<&ShellWord> = positional.iter().skip(2).collect();
    draft.name = Some(name_word.text.clone());
    let explicit = transport_word
        .and_then(OptionValue::word)
        .map(|word| word.text.to_ascii_lowercase());
    let transport = match &explicit {
        None => {
            let guessed = if url_word(&target.text) {
                "http"
            } else if ws_word(&target.text) {
                "ws"
            } else {
                "stdio"
            };
            // A guessed transport for a legacy `/sse` address is refused like a pasted URL, with
            // `/mcp` offered.
            if guessed == "http" && sibling_mcp_url(&target.text).is_some() {
                return Err(sse_refusal(Some(&name_word.text), Some(&target.text)));
            }
            if guessed == "http" && cli == "gemini" {
                draft.note_plain("transport-assumed-http");
            }
            guessed
        }
        Some(explicit) if explicit == "streamable-http" => "http",
        Some(explicit) => explicit.as_str(),
    };
    if transport == "sse" {
        return Err(sse_refusal(Some(&name_word.text), Some(&target.text)));
    }
    if transport == "ws" {
        return Err(McpImportNote::new("websocket-transport")
            .with("server", &name_word.text)
            .with("url", &target.text));
    }
    if transport == "http" {
        draft.transport = Some("http");
        draft.url = Some(word_segments(&target.parts, WordGrammar::Value(grammar), false));
        if !args.is_empty() {
            draft.note(
                "cli-extra-arguments",
                &[
                    ("cli", cli.to_string()),
                    (
                        "arguments",
                        args.iter()
                            .map(|word| word.text.clone())
                            .collect::<Vec<String>>()
                            .join(" "),
                    ),
                ],
            );
        }
        return Ok("http");
    }
    if transport != "stdio" {
        return Err(McpImportNote::new("unsupported-transport")
            .with("server", &name_word.text)
            .with("type", transport));
    }
    draft.transport = Some("stdio");
    draft.command = Some(word_segments(&target.parts, WordGrammar::Value(grammar), false));
    draft.args = args
        .iter()
        .map(|word| word_segments(&word.parts, WordGrammar::Value(grammar), false))
        .collect();
    Ok("stdio")
}

/// The value of a transport word, as `parsed.values.get("transport")` gives it.
fn transport_value(parsed: &ParsedOptions) -> Option<&OptionValue> {
    get_value(&parsed.values, "transport")
}

// ---------------------------------------------------------------------------
// claude mcp add [options] <name> <commandOrUrl> [args...]

pub const CLAUDE_OPTIONS: [(&str, OptionSpec); 12] = [
    ("-t", OptionSpec { name: "transport", kind: OptionKind::Value }),
    ("--transport", OptionSpec { name: "transport", kind: OptionKind::Value }),
    ("-e", OptionSpec { name: "env", kind: OptionKind::Variadic }),
    ("--env", OptionSpec { name: "env", kind: OptionKind::Variadic }),
    ("-H", OptionSpec { name: "header", kind: OptionKind::Variadic }),
    ("--header", OptionSpec { name: "header", kind: OptionKind::Variadic }),
    ("-s", OptionSpec { name: "scope", kind: OptionKind::Value }),
    ("--scope", OptionSpec { name: "scope", kind: OptionKind::Value }),
    ("--client-id", OptionSpec { name: "client-id", kind: OptionKind::Value }),
    ("--client-secret", OptionSpec { name: "client-secret", kind: OptionKind::Flag }),
    ("--callback-port", OptionSpec { name: "callback-port", kind: OptionKind::Value }),
    ("--no-browser", OptionSpec { name: "no-browser", kind: OptionKind::Flag }),
];

/// Claude's `-e` and `-H` take several values. Its own parser keeps reading them into the server
/// name (anthropics/claude-code#23365); this one stops at a word that is not `KEY=value` (or
/// `Name: value`, and not a URL).
pub fn claude_variadic(name: &str, word: &ShellWord) -> bool {
    if name == "env" {
        is_env_pair(word)
    } else {
        is_header_pair(word)
    }
}

pub fn read_claude_mcp_add(words: &[ShellWord]) -> Result<EntryOutcome, McpImportNote> {
    let parsed = parse_cli_options(
        "claude",
        words,
        &CLAUDE_OPTIONS,
        2,
        None,
        Some(&claude_variadic),
    )?;
    let mut draft = ServerDraft::new(McpImportFormat::ClaudeMcpAdd, false);
    let mut positional = parsed.positional.clone();
    positional.extend(parsed.after_dash_dash.iter().cloned());
    let transport = match remote_or_local(
        &mut draft,
        "claude",
        transport_value(&parsed),
        &positional,
        UNION_GRAMMAR,
    ) {
        Ok(transport) => transport,
        Err(note) if note.code == "cli-usage" => return Err(note),
        Err(note) => return Ok(EntryOutcome::Note(note)),
    };
    note_arg_options(&mut draft, &parsed, "claude");
    draft.scope_hint = scope_hint(get_value(&parsed.values, "scope"));
    if transport == "http" {
        if has_list(&parsed.lists, "env") {
            draft.note(
                "cli-option-wrong-transport",
                &[
                    ("cli", "claude".to_string()),
                    ("option", "--env".to_string()),
                    ("transport", "http".to_string()),
                ],
            );
        }
        if let Some(problem) = add_header_pairs(
            &mut draft,
            get_list(&parsed.lists, "header"),
            UNION_GRAMMAR,
            "claude",
        ) {
            return Err(problem);
        }
        if let Some(client_id) = get_value(&parsed.values, "client-id").and_then(OptionValue::word) {
            draft.oauth.client_id = Some(word_segments(
                &client_id.parts,
                WordGrammar::Value(UNION_GRAMMAR),
                false,
            ));
        }
        if has_value(&parsed.values, "client-secret") {
            add_client_secret_prompt(&mut draft);
        }
        if let Some(port) = get_value(&parsed.values, "callback-port").and_then(OptionValue::word) {
            set_callback_port(&mut draft, &port.text);
        }
    } else {
        for option in ["header", "client-id", "client-secret", "callback-port"] {
            if has_list(&parsed.lists, option) || has_value(&parsed.values, option) {
                let seen = parsed
                    .seen
                    .iter()
                    .find(|(name, _)| name == option)
                    .map(|(_, flag)| flag.clone())
                    .unwrap_or_else(|| format!("--{option}"));
                draft.note(
                    "cli-option-wrong-transport",
                    &[
                        ("cli", "claude".to_string()),
                        ("option", seen),
                        ("transport", "stdio".to_string()),
                    ],
                );
            }
        }
        if let Some(problem) = add_env_pairs(
            &mut draft,
            get_list(&parsed.lists, "env"),
            UNION_GRAMMAR,
            "claude",
        ) {
            return Err(problem);
        }
    }
    Ok(EntryOutcome::Draft(Box::new(draft)))
}

/// Claude's `--client-secret` asks for the secret instead of taking it on the command line.
pub fn add_client_secret_prompt(draft: &mut ServerDraft) {
    draft.oauth.client_secret = Some(vec![Segment::Prompt {
        id: "oauth.clientSecret".to_string(),
        reason: McpImportFieldReason::ClientSecret,
        label: "clientSecret".to_string(),
        from: String::new(),
        secret: true,
        description: None,
        default_value: None,
        optional: false,
        options: Vec::new(),
    }]);
    draft.note_plain("client-secret-prompt");
}

pub fn set_callback_port(draft: &mut ServerDraft, text: &str) {
    let port = js_number(text);
    if port.fract() == 0.0 && (1.0..=65535.0).contains(&port) {
        draft.oauth.callback_port = Some(port as u16);
    } else {
        draft.note("callback-port-dropped", &[("value", text.to_string())]);
    }
}

// claude mcp add-json <name> '<json>' [--scope <scope>] [--client-secret]
pub const CLAUDE_ADD_JSON_OPTIONS: [(&str, OptionSpec); 3] = [
    ("-s", OptionSpec { name: "scope", kind: OptionKind::Value }),
    ("--scope", OptionSpec { name: "scope", kind: OptionKind::Value }),
    ("--client-secret", OptionSpec { name: "client-secret", kind: OptionKind::Flag }),
];

pub fn read_claude_mcp_add_json(
    words: &[ShellWord],
    parse: ParseJsonc<'_>,
) -> Result<EntryOutcome, McpImportNote> {
    let parsed = parse_cli_options(
        "claude",
        words,
        &CLAUDE_ADD_JSON_OPTIONS,
        usize::MAX,
        None,
        None,
    )?;
    let mut positional = parsed.positional.clone();
    positional.extend(parsed.after_dash_dash.iter().cloned());
    let name_word = positional.first();
    let json_word = positional.get(1);
    let extra = positional.len() > 2;
    let (Some(name_word), Some(json_word)) = (name_word, json_word) else {
        return Err(McpImportNote::new("cli-usage").with("cli", "claude"));
    };
    if extra {
        return Err(McpImportNote::new("cli-usage").with("cli", "claude"));
    }
    let json = parse_json_word(json_word, parse)?;
    let context = EntryContext::new(
        McpImportFormat::ClaudeMcpAddJson,
        EntryFlavor::McpServers,
        false,
    );
    let outcome = map_server_entry(Some(&name_word.text), &json, &context);
    let EntryOutcome::Draft(mut draft) = outcome else {
        return Ok(outcome);
    };
    draft.scope_hint = scope_hint(get_value(&parsed.values, "scope"));
    if has_value(&parsed.values, "client-secret")
        && draft.transport == Some("http")
        && draft.oauth.client_secret.is_none()
    {
        add_client_secret_prompt(&mut draft);
    }
    Ok(EntryOutcome::Draft(draft))
}

pub fn parse_json_word(
    word: &ShellWord,
    parse: ParseJsonc<'_>,
) -> Result<ConfigValue, McpImportNote> {
    let text = literal_word(word).unwrap_or_else(|| word.text.clone());
    let value = parse(&text).map_err(|detail| {
        McpImportNote::new("invalid-json").with("detail", &detail)
    })?;
    if value.as_object().is_none() {
        return Err(McpImportNote::new("no-servers-found"));
    }
    Ok(value)
}

// ---------------------------------------------------------------------------
// codex mcp add [OPTIONS] <NAME> (--url <URL> | -- <COMMAND>...)

pub const CODEX_OPTIONS: [(&str, OptionSpec); 9] = [
    ("--env", OptionSpec { name: "env", kind: OptionKind::List }),
    ("--url", OptionSpec { name: "url", kind: OptionKind::Value }),
    ("--bearer-token-env-var", OptionSpec { name: "bearer-token-env-var", kind: OptionKind::Value }),
    ("--oauth-client-id", OptionSpec { name: "oauth-client-id", kind: OptionKind::Value }),
    ("--oauth-resource", OptionSpec { name: "oauth-resource", kind: OptionKind::Value }),
    ("-c", OptionSpec { name: "config", kind: OptionKind::Value }),
    ("--config", OptionSpec { name: "config", kind: OptionKind::Value }),
    ("--enable", OptionSpec { name: "enable", kind: OptionKind::Value }),
    ("--disable", OptionSpec { name: "disable", kind: OptionKind::Value }),
];

pub fn read_codex_mcp_add(words: &[ShellWord]) -> Result<EntryOutcome, McpImportNote> {
    let parsed = parse_cli_options(
        "codex",
        words,
        &CODEX_OPTIONS,
        usize::MAX,
        Some(2),
        None,
    )?;
    let dash_dash = parsed.after_dash_dash.clone();
    let env_words = get_list(&parsed.lists, "env").to_vec();
    let name_word = parsed.positional.first().cloned();
    let extra: Vec<ShellWord> = parsed.positional.iter().skip(1).cloned().collect();
    // `--` is required before the command; a command right after the name is read the same way.
    let command: Vec<ShellWord> = if dash_dash.is_empty() {
        extra.clone()
    } else {
        dash_dash.clone()
    };
    let url = get_value(&parsed.values, "url");
    let usage = || McpImportNote::new("cli-usage").with("cli", "codex");
    let Some(name_word) = name_word else {
        return Err(usage());
    };
    if url.is_none() == command.is_empty() || (!dash_dash.is_empty() && !extra.is_empty()) {
        return Err(usage());
    }
    let mut draft = ServerDraft::new(McpImportFormat::CodexMcpAdd, false);
    draft.name = Some(name_word.text.clone());
    for option in ["config", "enable", "disable"] {
        if has_value(&parsed.values, option) {
            let seen = parsed
                .seen
                .iter()
                .find(|(name, _)| name == option)
                .map(|(_, flag)| flag.clone())
                .unwrap_or_else(|| format!("--{option}"));
            draft.note(
                "cli-option-ignored",
                &[("cli", "codex".to_string()), ("option", seen)],
            );
        }
    }
    if has_value(&parsed.values, "oauth-resource") {
        draft.note(
            "oauth-option-dropped",
            &[("key", "--oauth-resource".to_string())],
        );
    }
    if let Some(url) = url.and_then(OptionValue::word) {
        if !env_words.is_empty() {
            return Err(McpImportNote::new("cli-option-wrong-transport")
                .with("cli", "codex")
                .with("option", "--env")
                .with("transport", "http"));
        }
        // Codex speaks streamable HTTP only; a legacy `/sse` address is refused with `/mcp`
        // offered.
        if sibling_mcp_url(&url.text).is_some() {
            return Ok(EntryOutcome::Note(sse_refusal(
                Some(&name_word.text),
                Some(&url.text),
            )));
        }
        draft.transport = Some("http");
        draft.url = Some(word_segments(
            &url.parts,
            WordGrammar::Value(LITERAL_GRAMMAR),
            false,
        ));
        if let Some(bearer) = get_value(&parsed.values, "bearer-token-env-var")
            .and_then(OptionValue::word)
        {
            draft.headers.push((
                "Authorization".to_string(),
                vec![
                    Segment::Text {
                        text: "Bearer ".to_string(),
                    },
                    Segment::Env {
                        name: bearer.text.clone(),
                        from: format!("${{{}}}", bearer.text),
                        fallback: None,
                        shell: false,
                    },
                ],
            ));
        }
        if let Some(client_id) = get_value(&parsed.values, "oauth-client-id")
            .and_then(OptionValue::word)
        {
            draft.oauth.client_id = Some(word_segments(
                &client_id.parts,
                WordGrammar::Value(LITERAL_GRAMMAR),
                false,
            ));
        }
    } else {
        for option in ["bearer-token-env-var", "oauth-client-id", "oauth-resource"] {
            if has_value(&parsed.values, option) {
                return Err(McpImportNote::new("cli-option-wrong-transport")
                    .with("cli", "codex")
                    .with("option", &format!("--{option}"))
                    .with("transport", "stdio"));
            }
        }
        draft.transport = Some("stdio");
        if let Some(problem) = add_env_pairs(&mut draft, &env_words, LITERAL_GRAMMAR, "codex") {
            return Err(problem);
        }
        draft.command = Some(word_segments(
            &command[0].parts,
            WordGrammar::Value(LITERAL_GRAMMAR),
            false,
        ));
        draft.args = command
            .iter()
            .skip(1)
            .map(|word| word_segments(&word.parts, WordGrammar::Value(LITERAL_GRAMMAR), false))
            .collect();
    }
    Ok(EntryOutcome::Draft(Box::new(draft)))
}

// ---------------------------------------------------------------------------
// gemini mcp add [options] <name> <commandOrUrl> [args...]

pub const GEMINI_OPTIONS: [(&str, OptionSpec); 16] = [
    ("-s", OptionSpec { name: "scope", kind: OptionKind::Value }),
    ("--scope", OptionSpec { name: "scope", kind: OptionKind::Value }),
    ("-t", OptionSpec { name: "transport", kind: OptionKind::Value }),
    ("--transport", OptionSpec { name: "transport", kind: OptionKind::Value }),
    ("--type", OptionSpec { name: "transport", kind: OptionKind::Value }),
    ("-e", OptionSpec { name: "env", kind: OptionKind::List }),
    ("--env", OptionSpec { name: "env", kind: OptionKind::List }),
    ("-H", OptionSpec { name: "header", kind: OptionKind::List }),
    ("--header", OptionSpec { name: "header", kind: OptionKind::List }),
    ("--timeout", OptionSpec { name: "timeout", kind: OptionKind::Value }),
    ("--trust", OptionSpec { name: "trust", kind: OptionKind::Flag }),
    ("--description", OptionSpec { name: "description", kind: OptionKind::Value }),
    ("--include-tools", OptionSpec { name: "include-tools", kind: OptionKind::Value }),
    ("--includeTools", OptionSpec { name: "include-tools", kind: OptionKind::Value }),
    ("--exclude-tools", OptionSpec { name: "exclude-tools", kind: OptionKind::Value }),
    ("--excludeTools", OptionSpec { name: "exclude-tools", kind: OptionKind::Value }),
];

pub fn read_gemini_mcp_add(words: &[ShellWord]) -> Result<EntryOutcome, McpImportNote> {
    // yargs gives `-e` and `-H` one value each (`nargs: 1`); repeating the flag adds more.
    let parsed = parse_cli_options("gemini", words, &GEMINI_OPTIONS, 2, None, None)?;
    let mut draft = ServerDraft::new(McpImportFormat::GeminiMcpAdd, false);
    let mut positional = parsed.positional.clone();
    positional.extend(parsed.after_dash_dash.iter().cloned());
    let transport = match remote_or_local(
        &mut draft,
        "gemini",
        transport_value(&parsed),
        &positional,
        GEMINI_GRAMMAR,
    ) {
        Ok(transport) => transport,
        Err(note) if note.code == "cli-usage" => return Err(note),
        Err(note) => return Ok(EntryOutcome::Note(note)),
    };
    draft.scope_hint = scope_hint(get_value(&parsed.values, "scope"));
    if transport == "http" {
        if has_list(&parsed.lists, "env") {
            draft.note(
                "cli-option-wrong-transport",
                &[
                    ("cli", "gemini".to_string()),
                    ("option", "--env".to_string()),
                    ("transport", "http".to_string()),
                ],
            );
        }
        if let Some(problem) = add_header_pairs(
            &mut draft,
            get_list(&parsed.lists, "header"),
            GEMINI_GRAMMAR,
            "gemini",
        ) {
            return Err(problem);
        }
    } else {
        if has_list(&parsed.lists, "header") {
            draft.note(
                "cli-option-wrong-transport",
                &[
                    ("cli", "gemini".to_string()),
                    ("option", "--header".to_string()),
                    ("transport", "stdio".to_string()),
                ],
            );
        }
        if let Some(problem) = add_env_pairs(
            &mut draft,
            get_list(&parsed.lists, "env"),
            GEMINI_GRAMMAR,
            "gemini",
        ) {
            return Err(problem);
        }
    }
    if let Some(timeout) = get_value(&parsed.values, "timeout").and_then(OptionValue::word) {
        timeout_from_milliseconds(&mut draft, Some(js_number(&timeout.text)));
    }
    for option in ["trust", "description"] {
        if has_value(&parsed.values, option) {
            draft.note(
                "cli-option-ignored",
                &[
                    ("cli", "gemini".to_string()),
                    ("option", format!("--{option}")),
                ],
            );
        }
    }
    let csv = |name: &str| -> Option<ConfigValue> {
        let word = get_value(&parsed.values, name)?.word()?;
        Some(ConfigValue::Array(
            word.text
                .split(',')
                .map(|tool| tool.trim().to_string())
                .filter(|tool| !tool.is_empty())
                .map(ConfigValue::String)
                .collect(),
        ))
    };
    let include = csv("include-tools");
    let exclude = csv("exclude-tools");
    map_tool_filters(&mut draft, include.as_ref(), exclude.as_ref());
    Ok(EntryOutcome::Draft(Box::new(draft)))
}

// ---------------------------------------------------------------------------
// code --add-mcp '{"name": …}' (VS Code's command line)

pub fn read_code_add_mcp(words: &[ShellWord], parse: ParseJsonc<'_>) -> CommandLineServers {
    let mut entries: Vec<EntryOutcome> = Vec::new();
    let mut index = 0;
    while index < words.len() {
        let text = words[index].text.clone();
        let json_word = if text == "--add-mcp" {
            index += 1;
            words.get(index).cloned()
        } else if text.starts_with("--add-mcp=") {
            Some(inline_value(&words[index], "--add-mcp=".chars().count()))
        } else {
            index += 1;
            continue;
        };
        let Some(json_word) = json_word else {
            return CommandLineServers::Error(
                McpImportNote::new("cli-option-needs-value")
                    .with("cli", "code")
                    .with("option", "--add-mcp"),
            );
        };
        let json = match parse_json_word(&json_word, parse) {
            Ok(json) => json,
            Err(note) => return CommandLineServers::Error(note),
        };
        let context = EntryContext::new(McpImportFormat::VsCodeAddMcp, EntryFlavor::VsCode, false);
        entries.push(map_server_entry(None, &json, &context));
        index += 1;
    }
    CommandLineServers::Servers {
        entries,
        notes: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<ShellWord> {
        split_shell_words(text).unwrap_or_else(|error| panic!("{text:?}: {:?}", error.code))
    }

    /// The source's `parseJsonc`: no JSON parser is linked here, so a JSON word is never read.
    fn no_json(_text: &str) -> Result<ConfigValue, String> {
        Err("no JSON parser here".to_string())
    }

    fn draft_of(servers: CommandLineServers) -> ServerDraft {
        match servers {
            CommandLineServers::Servers { mut entries, .. } => match entries.pop() {
                Some(EntryOutcome::Draft(draft)) => *draft,
                other => panic!("not a draft: {other:?}"),
            },
            CommandLineServers::Error(note) => panic!("error: {note:?}"),
        }
    }

    fn note_of(servers: CommandLineServers) -> McpImportNote {
        match servers {
            CommandLineServers::Servers { mut entries, notes } => {
                if let Some(note) = notes.first() {
                    return note.clone();
                }
                match entries.pop() {
                    Some(EntryOutcome::Note(note)) => note,
                    other => panic!("not a note: {other:?}"),
                }
            }
            CommandLineServers::Error(note) => note,
        }
    }

    fn texts(words: &[ShellWord]) -> Vec<String> {
        words.iter().map(|word| word.text.clone()).collect()
    }

    #[test]
    fn a_command_line_splits_into_words() {
        assert_eq!(
            texts(&words("npx -y @foo/server")),
            ["npx", "-y", "@foo/server"]
        );
        assert_eq!(texts(&words("sh -c 'echo hi'")), ["sh", "-c", "echo hi"]);
        assert_eq!(texts(&words("a \"b c\" d")), ["a", "b c", "d"]);
        assert_eq!(texts(&words("  spaced \t words  ")), ["spaced", "words"]);
        assert_eq!(texts(&words("one\\ two")), ["one two"]);
        // `""` still makes a word, but an empty part is dropped when the word has text.
        assert_eq!(words("\"\"").len(), 1);
        assert_eq!(words("a\"\"b")[0].text, "ab");
    }

    #[test]
    fn a_variable_is_its_own_part() {
        let word = &words("KEY=$HOME")[0];
        assert_eq!(word.text, "KEY=$HOME");
        assert_eq!(
            word.parts,
            vec![
                ShellWordPart::Text {
                    value: "KEY=".to_string(),
                    quote: ShellQuote::None
                },
                ShellWordPart::Variable {
                    name: "HOME".to_string(),
                    raw: "$HOME".to_string(),
                    quote: ShellQuote::None,
                    fallback: None,
                },
            ]
        );
        // Single quotes keep a dollar sign literal.
        assert_eq!(
            words("'$HOME'")[0].parts,
            vec![ShellWordPart::Text {
                value: "$HOME".to_string(),
                quote: ShellQuote::Single
            }]
        );
        // A `$` before a space is a dollar sign.
        assert_eq!(words("a$ b")[0].text, "a$");
        let fallback = &words("${NAME:-fallback}")[0];
        assert_eq!(
            fallback.parts,
            vec![ShellWordPart::Variable {
                name: "NAME".to_string(),
                raw: "${NAME:-fallback}".to_string(),
                quote: ShellQuote::None,
                fallback: Some("fallback".to_string()),
            }]
        );
    }

    #[test]
    fn a_windows_path_keeps_its_backslashes() {
        assert_eq!(words(r"C:\Users\me\node.exe")[0].text, r"C:\Users\me\node.exe");
        assert_eq!(words(r"\\host\share\x")[0].text, r"\\host\share\x");
        // Before an ordinary character a backslash is kept as cmd keeps it.
        assert_eq!(words(r"a\b")[0].text, r"a\b");
    }

    #[test]
    fn what_needs_a_shell_is_refused() {
        assert_eq!(
            split_shell_words("echo a | b").unwrap_err(),
            ShellWordsError::with("shell-operator", "operator", "|")
        );
        assert_eq!(
            split_shell_words("a && b").unwrap_err(),
            ShellWordsError::with("shell-operator", "operator", "&&")
        );
        assert_eq!(
            split_shell_words("x $(id)").unwrap_err(),
            ShellWordsError::with("command-substitution", "syntax", "$(")
        );
        assert_eq!(
            split_shell_words("x `id`").unwrap_err(),
            ShellWordsError::with("command-substitution", "syntax", "`")
        );
        assert_eq!(
            split_shell_words("x 'open").unwrap_err(),
            ShellWordsError::with("unterminated-quote", "quote", "'")
        );
        assert_eq!(
            split_shell_words("$1").unwrap_err(),
            ShellWordsError::with("shell-parameter", "parameter", "$1")
        );
        assert_eq!(
            split_shell_words("${A:?x}").unwrap_err(),
            ShellWordsError::with("unsupported-expansion", "expansion", "${A:?x}")
        );
        // A newline followed by another word is two commands; a blank line and a comment are not.
        assert_eq!(
            split_shell_words("npx a\nnpx b").unwrap_err(),
            ShellWordsError::new("multiple-commands")
        );
        assert_eq!(texts(&words("npx a\n\n# note\n")), ["npx", "a"]);
    }

    #[test]
    fn an_assignment_is_read_apart() {
        let word = &words("TOKEN=x")[0];
        assert_eq!(
            shell_assignment(word),
            Some(ShellAssignment {
                name: "TOKEN".to_string(),
                value: vec![ShellWordPart::Text {
                    value: "x".to_string(),
                    quote: ShellQuote::None
                }],
            })
        );
        // A quoted name is not an assignment.
        assert_eq!(shell_assignment(&words("'TOKEN'=x")[0]), None);
        assert_eq!(shell_assignment(&words("1TOKEN=x")[0]), None);
        assert_eq!(literal_word(&words("npx")[0]), Some("npx".to_string()));
        assert_eq!(literal_word(&words("$HOME")[0]), None);
    }

    #[test]
    fn the_program_starts_past_the_environment() {
        let line = words("TOKEN=x env A=1 npx server");
        assert_eq!(command_start(&line).unwrap(), 3);
        assert_eq!(command_start(&words("npx server")).unwrap(), 0);
        assert_eq!(
            command_start(&words("env -i npx server")).unwrap_err(),
            McpImportNote::new("cli-unknown-option")
                .with("cli", "env")
                .with("option", "-i")
        );
    }

    #[test]
    fn a_servers_own_command_line_is_a_stdio_server() {
        let draft = draft_of(read_command_line(
            &words("TOKEN=x npx -y @foo/server"),
            &no_json,
        ));
        assert_eq!(draft.source, McpImportFormat::CommandLine);
        assert_eq!(draft.transport, Some("stdio"));
        assert_eq!(
            draft.command,
            Some(vec![Segment::Text {
                text: "npx".to_string()
            }])
        );
        assert_eq!(draft.args.len(), 2);
        assert_eq!(
            draft.env,
            vec![(
                "TOKEN".to_string(),
                vec![Segment::Text {
                    text: "x".to_string()
                }]
            )]
        );
    }

    #[test]
    fn an_mcp_remote_bridge_is_noted() {
        let draft = draft_of(read_command_line(
            &words("npx mcp-remote https://example.com/mcp"),
            &no_json,
        ));
        assert_eq!(draft.notes[0].code, "mcp-remote-bridge");
        assert_eq!(
            draft.notes[0].params,
            vec![("url".to_string(), "https://example.com/mcp".to_string())]
        );
    }

    #[test]
    fn pi_mcp_add_reads_a_url_server() {
        let servers = read_command_line(
            &words("pi mcp add docs --url https://example.com/mcp --header X-Key=v"),
            &no_json,
        );
        let draft = draft_of(servers);
        assert_eq!(draft.source, McpImportFormat::PiMcpAdd);
        assert!(draft.raw_pi);
        assert_eq!(draft.name.as_deref(), Some("docs"));
        assert_eq!(draft.transport, Some("http"));
        assert_eq!(draft.scope_hint, Some("global"));
        assert_eq!(
            draft.url,
            Some(vec![Segment::Pi {
                text: "https://example.com/mcp".to_string()
            }])
        );
        assert_eq!(
            draft.headers,
            vec![(
                "X-Key".to_string(),
                vec![Segment::Pi {
                    text: "v".to_string()
                }]
            )]
        );
    }

    #[test]
    fn pi_mcp_add_reads_a_local_stdio_server() {
        let draft = draft_of(read_command_line(
            &words("pi mcp add --local docs -- npx -y server"),
            &no_json,
        ));
        assert_eq!(draft.transport, Some("stdio"));
        assert_eq!(draft.scope_hint, Some("project"));
        assert_eq!(
            draft.command,
            Some(vec![Segment::Pi {
                text: "npx".to_string()
            }])
        );
        assert_eq!(draft.args.len(), 2);
    }

    #[test]
    fn pi_mcp_add_turns_a_bearer_token_into_a_header() {
        let draft = draft_of(read_command_line(
            &words("pi mcp add docs --url https://example.com/mcp --bearer-token-env-var TOKEN"),
            &no_json,
        ));
        assert_eq!(
            draft.headers,
            vec![(
                "Authorization".to_string(),
                vec![Segment::Pi {
                    text: "Bearer ${TOKEN}".to_string()
                }]
            )]
        );
    }

    #[test]
    fn pi_mcp_add_refuses_what_pi_refuses() {
        assert_eq!(
            note_of(read_command_line(&words("pi mcp add --help"), &no_json)),
            McpImportNote::new("pi-help")
        );
        assert_eq!(
            note_of(read_command_line(&words("pi mcp add docs"), &no_json)),
            McpImportNote::new("cli-usage").with("cli", "pi")
        );
        assert_eq!(
            note_of(read_command_line(
                &words("pi mcp add docs --url https://x.invalid/mcp --env A=1"),
                &no_json
            )),
            McpImportNote::new("cli-option-wrong-transport")
                .with("cli", "pi")
                .with("option", "--env")
                .with("transport", "http")
        );
        assert_eq!(
            note_of(read_command_line(
                &words("pi mcp add docs --url https://x.invalid/mcp --nope"),
                &no_json
            )),
            McpImportNote::new("cli-unknown-option")
                .with("cli", "pi")
                .with("option", "--nope")
        );
        assert_eq!(
            note_of(read_command_line(
                &words("pi mcp add docs --url https://x.invalid/mcp --header novalue"),
                &no_json
            )),
            McpImportNote::new("cli-invalid-pair")
                .with("cli", "pi")
                .with("option", "--header")
                .with("value", "novalue")
        );
    }

    #[test]
    fn a_management_command_is_not_a_server() {
        assert_eq!(
            note_of(read_command_line(&words("pi mcp remove x"), &no_json)),
            McpImportNote::new("cli-not-a-server")
                .with("cli", "pi")
                .with("command", "mcp remove")
        );
        assert_eq!(
            note_of(read_command_line(&words("pi install npm:x"), &no_json)),
            McpImportNote::new("cli-not-a-server")
                .with("cli", "pi")
                .with("command", "install")
        );
        // `claude mcp serve` is a server itself.
        let draft = draft_of(read_command_line(&words("claude mcp serve"), &no_json));
        assert_eq!(
            draft.command,
            Some(vec![Segment::Text {
                text: "claude".to_string()
            }])
        );
    }

    #[test]
    fn a_package_runner_reaches_the_cli() {
        let draft = draft_of(read_command_line(
            &words("npx @anthropic-ai/claude-code@1.2 mcp add docs npx -y server"),
            &no_json,
        ));
        assert_eq!(draft.source, McpImportFormat::ClaudeMcpAdd);
        assert_eq!(draft.transport, Some("stdio"));
    }

    #[test]
    fn claude_mcp_add_reads_both_transports() {
        let draft = draft_of(read_command_line(
            &words("claude mcp add --transport http docs https://example.com/mcp"),
            &no_json,
        ));
        assert_eq!(draft.transport, Some("http"));
        assert_eq!(draft.name.as_deref(), Some("docs"));
        assert!(!draft.raw_pi);

        let draft = draft_of(read_command_line(
            &words("claude mcp add -e A=1 docs npx -y server"),
            &no_json,
        ));
        assert_eq!(draft.transport, Some("stdio"));
        assert_eq!(draft.env.len(), 1);
        assert_eq!(draft.args.len(), 2);

        // `-e` on a remote server is refused, with the transport it belongs to.
        let draft = draft_of(read_command_line(
            &words("claude mcp add docs https://example.com/mcp -e A=1"),
            &no_json,
        ));
        assert_eq!(draft.notes[0].code, "cli-option-wrong-transport");
        assert_eq!(
            draft.notes[0].params,
            vec![
                ("cli".to_string(), "claude".to_string()),
                ("option".to_string(), "--env".to_string()),
                ("transport".to_string(), "http".to_string()),
            ]
        );
    }

    #[test]
    fn claude_mcp_add_asks_for_the_client_secret() {
        let draft = draft_of(read_command_line(
            &words("claude mcp add docs https://example.com/mcp --client-secret"),
            &no_json,
        ));
        let prompt = draft.oauth.client_secret.as_ref().expect("a prompt");
        assert_eq!(prompt.len(), 1);
        assert!(matches!(
            &prompt[0],
            Segment::Prompt { id, secret, .. } if id == "oauth.clientSecret" && *secret
        ));
        assert!(draft
            .notes
            .iter()
            .any(|note| note.code == "client-secret-prompt"));
    }

    #[test]
    fn claude_mcp_add_json_reads_the_server_object() {
        let json = ConfigValue::object(vec![
            ("command", ConfigValue::String("npx".to_string())),
            (
                "args",
                ConfigValue::Array(vec![ConfigValue::String("-y".to_string())]),
            ),
        ]);
        let parse = move |_text: &str| Ok(json.clone());
        let draft = draft_of(read_command_line(
            &words("claude mcp add-json docs '{\"command\":\"npx\"}'"),
            &parse,
        ));
        assert_eq!(draft.source, McpImportFormat::ClaudeMcpAddJson);
        assert_eq!(draft.name.as_deref(), Some("docs"));
        assert_eq!(draft.args.len(), 1);
        assert_eq!(
            read_command_line(&words("claude mcp add-json docs '{}'"), &no_json),
            CommandLineServers::Error(
                McpImportNote::new("invalid-json").with("detail", "no JSON parser here")
            )
        );
        assert_eq!(
            read_command_line(&words("claude mcp add-json a b c"), &no_json),
            CommandLineServers::Error(McpImportNote::new("cli-usage").with("cli", "claude"))
        );
    }

    #[test]
    fn codex_mcp_add_reads_a_url_or_a_command() {
        let draft = draft_of(read_command_line(
            &words("codex mcp add docs --url https://example.com/mcp --bearer-token-env-var TOKEN"),
            &no_json,
        ));
        assert_eq!(draft.transport, Some("http"));
        assert_eq!(
            draft.headers,
            vec![(
                "Authorization".to_string(),
                vec![
                    Segment::Text {
                        text: "Bearer ".to_string()
                    },
                    Segment::Env {
                        name: "TOKEN".to_string(),
                        from: "${TOKEN}".to_string(),
                        fallback: None,
                        shell: false,
                    },
                ]
            )]
        );

        let draft = draft_of(read_command_line(
            &words("codex mcp add docs -- npx -y server"),
            &no_json,
        ));
        assert_eq!(draft.transport, Some("stdio"));
        assert_eq!(draft.args.len(), 2);

        // A legacy `/sse` address is refused with `/mcp` offered.
        assert_eq!(
            note_of(read_command_line(
                &words("codex mcp add docs --url https://example.com/sse"),
                &no_json
            )),
            McpImportNote::new("sse-transport")
                .with("server", "docs")
                .with("url", "https://example.com/sse")
                .with("suggestedUrl", "https://example.com/mcp")
        );
    }

    #[test]
    fn gemini_mcp_add_reads_its_tool_filters() {
        let draft = draft_of(read_command_line(
            &words("gemini mcp add --include-tools a,b docs npx -y server"),
            &no_json,
        ));
        assert_eq!(draft.source, McpImportFormat::GeminiMcpAdd);
        assert_eq!(draft.exposure, Some("hidden"));
        assert_eq!(
            draft.tool_exposure,
            Some(vec![
                ("a".to_string(), "codemode"),
                ("b".to_string(), "codemode"),
            ])
        );
        // A URL without a transport is HTTP for Gemini, and noted.
        let draft = draft_of(read_command_line(
            &words("gemini mcp add docs https://example.com/mcp"),
            &no_json,
        ));
        assert_eq!(draft.transport, Some("http"));
        assert!(draft
            .notes
            .iter()
            .any(|note| note.code == "transport-assumed-http"));
    }

    #[test]
    fn a_websocket_transport_is_refused() {
        assert_eq!(
            note_of(read_command_line(
                &words("gemini mcp add docs wss://example.com/mcp"),
                &no_json
            )),
            McpImportNote::new("websocket-transport")
                .with("server", "docs")
                .with("url", "wss://example.com/mcp")
        );
    }

    #[test]
    fn code_add_mcp_reads_a_vs_code_entry() {
        let json = ConfigValue::object(vec![
            ("name", ConfigValue::String("docs".to_string())),
            ("command", ConfigValue::String("npx".to_string())),
        ]);
        let parse = move |_text: &str| Ok(json.clone());
        let servers = read_command_line(
            &words("code --add-mcp '{\"name\":\"docs\",\"command\":\"npx\"}'"),
            &parse,
        );
        let draft = draft_of(servers);
        assert_eq!(draft.source, McpImportFormat::VsCodeAddMcp);
        assert_eq!(draft.name.as_deref(), Some("docs"));
        assert_eq!(
            read_command_line(&words("code --add-mcp"), &parse),
            CommandLineServers::Error(
                McpImportNote::new("cli-option-needs-value")
                    .with("cli", "code")
                    .with("option", "--add-mcp")
            )
        );
    }

    #[test]
    fn the_option_helpers_read_a_js_number() {
        assert_eq!(js_number("8080"), 8080.0);
        assert_eq!(js_number(" 12 "), 12.0);
        assert_eq!(js_number(""), 0.0);
        assert_eq!(js_number("0x10"), 16.0);
        assert!(js_number("abc").is_nan());
        assert_eq!(js_number("Infinity"), f64::INFINITY);
        assert_eq!(port_number(8080.0), Some(8080));
        assert_eq!(port_number(0.0), None);
        assert_eq!(port_number(70000.0), None);
        assert_eq!(port_number(1.5), None);
        assert_eq!(package_without_version("@scope/pkg@1.2.3"), "@scope/pkg");
        assert_eq!(package_without_version("@scope/pkg"), "@scope/pkg");
        assert_eq!(package_without_version("npx@1"), "npx");
        assert_eq!(package_without_version("npx"), "npx");
        assert_eq!(program_name(Some(&words(r"C:\node\NODE.EXE")[0])), "node");
        assert_eq!(program_name(None), "");
        assert!(is_env_pair(&words("A=1")[0]));
        assert!(!is_env_pair(&words("A:1")[0]));
        assert!(is_header_pair(&words("X-Key: v")[0]));
        assert!(!is_header_pair(&words("https://x.invalid")[0]));
        assert_eq!(
            scope_hint(Some(&OptionValue::Word(words("user")[0].clone()))),
            Some("global")
        );
        assert_eq!(scope_hint(Some(&OptionValue::Flag)), None);
        assert_eq!(
            trim_parts(&words("' a b '")[0].parts),
            vec![ShellWordPart::Text {
                value: "a b".to_string(),
                quote: ShellQuote::Single
            }]
        );
        let (key, rest) = split_word_parts(&words("A=1=2")[0].parts, '=').unwrap();
        assert_eq!(key, "A");
        assert_eq!(rest[0].text_value(), "1=2");
        assert_eq!(texts(&words("--x=y")).len(), 1);
        assert_eq!(inline_value(&words("--x=y")[0], 4).text, "y");
    }
}


#[cfg(test)]
mod mcp_import_cli_depth_tests {
    use super::*;

    fn words(input: &str) -> Vec<String> {
        split_shell_words(input)
            .unwrap()
            .into_iter()
            .map(|word| word.text)
            .collect()
    }

    #[test]
    fn shell_words_join_quotes_and_escapes() {
        assert_eq!(words("npx -y 'pack age' \"a b\""), vec!["npx", "-y", "pack age", "a b"]);
        assert_eq!(words("echo a\\ b"), vec!["echo", "a b"]);
        assert!(split_shell_words("echo a | b").is_err());
        assert!(split_shell_words("echo 'unterminated").is_err());
        assert!(split_shell_words("echo $(whoami)").is_err());
    }

    #[test]
    fn assignments_are_recognized_before_commands() {
        let words = split_shell_words("TOKEN=abc npx server").unwrap();
        let assignment = shell_assignment(&words[0]).unwrap();
        assert_eq!(assignment.name, "TOKEN");
        assert_eq!(literal_word(&words[0]), Some("TOKEN=abc".to_string()));
        assert!(shell_assignment(&words[1]).is_none());
        assert_eq!(command_start(&words).unwrap(), 1);
    }

    #[test]
    fn numbers_follow_javascript_number_conversion() {
        assert_eq!(js_number(""), 0.0);
        assert_eq!(js_number(" 0x10 "), 16.0);
        assert_eq!(js_number("Infinity"), f64::INFINITY);
        assert_eq!(js_number("-Infinity"), f64::NEG_INFINITY);
        assert!(js_number("bad").is_nan());
    }

    #[test]
    fn package_cli_names_are_recognized() {
        assert_eq!(cli_package("@earendil-works/pi-coding-agent"), Some("pi"));
        assert_eq!(cli_package("@anthropic-ai/claude-code"), Some("claude"));
        assert_eq!(cli_package("@openai/codex"), Some("codex"));
        assert_eq!(cli_package("@google/gemini-cli"), Some("gemini"));
        assert_eq!(cli_package("unknown"), None);
        assert_eq!(MANAGEMENT_CLIS, ["pi", "claude", "codex", "gemini"]);
    }

    #[test]
    fn pi_option_kinds_and_command_options_match_the_source() {
        assert_eq!(pi_option_kind("local"), Some(PiOptionKind::Flag));
        assert_eq!(pi_option_kind("url"), Some(PiOptionKind::Value));
        assert_eq!(pi_option_kind("env"), Some(PiOptionKind::List));
        assert_eq!(pi_option_kind("unknown"), None);
        assert!(is_mcp_remote("mcp-remote"));
        assert!(is_mcp_remote("mcp-remote@1.0.0"));
        assert!(!is_mcp_remote("other"));
        assert!(url_word("HTTPS://example.test"));
        assert!(!url_word("ftp://example.test"));
    }
}
