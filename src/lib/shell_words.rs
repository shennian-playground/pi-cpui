//! Translated from pi-web lib/shell-words.ts, function by function: splits one
//! pasted shell command into words the way a POSIX shell would before running
//! it, without expanding anything (runs in the browser and on the server, so a
//! preview and the server's re-parse agree). pi starts MCP servers through
//! cross-spawn with no shell, so a line that needs one (a pipe, `&&`, a
//! redirect, `$(…)`) is refused with a typed error; a `$NAME` outside single
//! quotes is returned as its own part so the caller decides what it means.
//! The source's documented differences from a POSIX shell, all in favour of
//! what was pasted: a backslash before an ordinary character is kept and a word
//! that starts like a Windows path (`C:\…`, `\\host\…`) keeps every backslash;
//! a line ending in `\`, `^` or `` ` `` continues on the next line even with
//! spaces after it; a newline that does not continue the command and is
//! followed by another word is refused (`multiple-commands`), while blank lines
//! and `#` comments are not.
//! The tokenizer is the source's `Splitter` class: `startWord` refuses a word
//! after a line break, `endWord` drops empty text parts unless the word would
//! be empty, `appendText` merges adjacent text of the same quote, and the scan
//! handles whitespace, `\r\n`, newlines, continuations, comments, single/double
//! quotes, `$` (`dollar`/`braced`/`ansiQuoted`), backticks, operators and
//! backslashes. `literalWord(word)` is the text when no part is a variable,
//! `shellAssignment(word)` reads `NAME=value` with an unquoted name,
//! `quoteShellWord(word)` leaves safe words bare and single-quotes the rest
//! (escaping `'` as `'\''`), and `formatShellCommand(words)` joins them.
//!
//! The port scans Unicode scalar values with the same indices the source scans
//! UTF-16 units (they differ only after astral characters).

pub const MODULE: &str = "lib/shell-words.ts";

/// Characters an unquoted backslash escapes; before anything else it is kept.
pub const ESCAPABLE_CHARS: &str = " \t\n'\"\\$`|&;<>()#*?[]{}!~=";
/// Two-character operators `operatorAt` reports.
pub const TWO_CHAR_OPERATORS: [&str; 11] = [
    "||", "&&", ";;", ">>", "<<", ">&", "<&", ">|", "<(", ">(", "&>",
];
/// Characters that start an operator.
pub const OPERATOR_START_CHARS: &str = "|&;<>()";
/// Special parameters that are refused.
pub const SPECIAL_PARAMETER_CHARS: &str = "0123456789@*#?$!-";
/// The ANSI-C escapes `ansiQuoted` understands.
pub fn ansi_escape(ch: char) -> Option<char> {
    Some(match ch {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'a' => '\u{7}',
        'b' => '\u{8}',
        'e' | 'E' => '\u{1b}',
        'f' => '\u{c}',
        'v' => '\u{b}',
        '\\' => '\\',
        '\'' => '\'',
        '"' => '"',
        '?' => '?',
        _ => return None,
    })
}

/// The quote a text part came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellQuote {
    None,
    Single,
    Double,
    Ansi,
}

impl ShellQuote {
    pub fn as_str(self) -> &'static str {
        match self {
            ShellQuote::None => "none",
            ShellQuote::Single => "single",
            ShellQuote::Double => "double",
            ShellQuote::Ansi => "ansi",
        }
    }
}

/// One part of a word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellWordPart {
    /// Literal text, after the shell's quote removal.
    Text { value: String, quote: ShellQuote },
    /// A `$NAME`, `${NAME}` or `${NAME:-fallback}` the shell would have
    /// expanded.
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
    /// The text a part contributes to `word.text`: text as its value,
    /// variables as written.
    pub fn text_value(&self) -> String {
        match self {
            ShellWordPart::Text { value, .. } => value.clone(),
            ShellWordPart::Variable { raw, .. } => raw.clone(),
        }
    }

    pub fn is_text(&self) -> bool {
        matches!(self, ShellWordPart::Text { .. })
    }
}

/// A word: its parts and its display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellWord {
    pub parts: Vec<ShellWordPart>,
    /// Text parts as their values, variables as written.
    pub text: String,
}

/// The typed errors the splitter answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellWordsError {
    UnterminatedQuote { quote: char },
    ShellOperator { operator: String },
    CommandSubstitution { syntax: String },
    MultipleCommands,
    ShellParameter { parameter: String },
    UnsupportedExpansion { expansion: String },
}

impl ShellWordsError {
    pub fn code(&self) -> &'static str {
        match self {
            ShellWordsError::UnterminatedQuote { .. } => "unterminated-quote",
            ShellWordsError::ShellOperator { .. } => "shell-operator",
            ShellWordsError::CommandSubstitution { .. } => "command-substitution",
            ShellWordsError::MultipleCommands => "multiple-commands",
            ShellWordsError::ShellParameter { .. } => "shell-parameter",
            ShellWordsError::UnsupportedExpansion { .. } => "unsupported-expansion",
        }
    }
}

/// The result of `splitShellWords`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellWordsResult {
    Ok(Vec<ShellWord>),
    Error(ShellWordsError),
}

fn is_name_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_name_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn is_escapable(ch: char) -> bool {
    ESCAPABLE_CHARS.contains(ch)
}

fn is_operator_start(ch: char) -> bool {
    OPERATOR_START_CHARS.contains(ch)
}

fn is_special_parameter(ch: char) -> bool {
    SPECIAL_PARAMETER_CHARS.contains(ch)
}

/// `continuationLength(input, index)`: the continuation marker and any spaces
/// before the line end, plus the newline; 0 when none follows.
pub fn continuation_length(input: &[char], index: usize) -> usize {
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

/// `startsWindowsPath(input, index)`: the word starting here looks like a
/// Windows path, whose backslashes are not escapes.
pub fn starts_windows_path(input: &[char], index: usize) -> bool {
    let window: Vec<char> = input.iter().skip(index).take(4).copied().collect();
    if window.len() >= 3 && window[0].is_ascii_alphabetic() && window[1] == ':' && window[2] == '\\' {
        return true;
    }
    if window.len() >= 3 && window[0] == '\\' && window[1] == '\\' {
        return window[2].is_ascii_alphanumeric()
            || window[2] == '.'
            || window[2] == '$'
            || window[2] == '_'
            || window[2] == '-';
    }
    false
}

/// `operatorAt(input, index)`: the two-character operator when one starts
/// here, else the single character.
pub fn operator_at(input: &[char], index: usize) -> String {
    let two: String = input.iter().skip(index).take(2).collect();
    if TWO_CHAR_OPERATORS.contains(&two.as_str()) {
        return two;
    }
    input.get(index).map(|ch| ch.to_string()).unwrap_or_default()
}

/// The splitter's state, the source's `Splitter` class.
struct Splitter {
    input: Vec<char>,
    index: usize,
    words: Vec<ShellWord>,
    parts: Option<Vec<ShellWordPart>>,
    windows_word: bool,
    line_break: bool,
}

type SplitResult<T> = Result<T, ShellWordsError>;

impl Splitter {
    fn new(input: &str) -> Self {
        Splitter {
            input: input.chars().collect(),
            index: 0,
            words: Vec::new(),
            parts: None,
            windows_word: false,
            line_break: false,
        }
    }

    fn run(&mut self) -> ShellWordsResult {
        match self.scan() {
            Ok(()) => ShellWordsResult::Ok(self.words.clone()),
            Err(error) => ShellWordsResult::Error(error),
        }
    }

    fn start_word(&mut self) -> SplitResult<()> {
        if self.parts.is_some() {
            return Ok(());
        }
        if self.line_break {
            return Err(ShellWordsError::MultipleCommands);
        }
        self.parts = Some(Vec::new());
        self.windows_word = starts_windows_path(&self.input, self.index);
        Ok(())
    }

    fn end_word(&mut self) {
        let Some(parts) = self.parts.take() else {
            return;
        };
        // `""` and `''` leave empty text parts; drop them unless the word is
        // empty.
        let non_empty: Vec<ShellWordPart> = parts
            .iter()
            .filter(|part| match part {
                ShellWordPart::Text { value, .. } => !value.is_empty(),
                _ => true,
            })
            .cloned()
            .collect();
        let parts = if !non_empty.is_empty() {
            non_empty
        } else {
            parts.into_iter().take(1).collect()
        };
        let text: String = parts.iter().map(|part| part.text_value()).collect();
        self.words.push(ShellWord { parts, text });
        self.windows_word = false;
    }

    fn append_text(&mut self, value: &str, quote: ShellQuote) -> SplitResult<()> {
        self.start_word()?;
        let parts = self.parts.as_mut().expect("start_word sets parts");
        if let Some(ShellWordPart::Text {
            value: last_value,
            quote: last_quote,
        }) = parts.last_mut()
        {
            if *last_quote == quote {
                last_value.push_str(value);
                return Ok(());
            }
        }
        parts.push(ShellWordPart::Text {
            value: value.to_string(),
            quote,
        });
        Ok(())
    }

    fn push_variable(&mut self, part: ShellWordPart) -> SplitResult<()> {
        self.start_word()?;
        self.parts.as_mut().expect("start_word sets parts").push(part);
        Ok(())
    }

    fn char_at(&self, index: usize) -> Option<char> {
        self.input.get(index).copied()
    }

    fn scan(&mut self) -> SplitResult<()> {
        while self.index < self.input.len() {
            let char = self.input[self.index];
            if char == ' ' || char == '\t' {
                self.end_word();
                self.index += 1;
            } else if char == '\r' && self.char_at(self.index + 1) == Some('\n') {
                self.index += 1;
            } else if char == '\n' {
                self.end_word();
                if !self.words.is_empty() {
                    self.line_break = true;
                }
                self.index += 1;
            } else if (char == '\\' || char == '^' || char == '`')
                && continuation_length(&self.input, self.index) > 0
            {
                self.index += continuation_length(&self.input, self.index);
            } else if char == '#' && self.parts.is_none() {
                while self.index < self.input.len() && self.input[self.index] != '\n' {
                    self.index += 1;
                }
            } else if char == '\'' {
                self.start_word()?;
                self.single_quoted()?;
            } else if char == '"' {
                self.start_word()?;
                self.double_quoted()?;
            } else if char == '$' {
                self.dollar(ShellQuote::None)?;
            } else if char == '`' {
                return Err(ShellWordsError::CommandSubstitution {
                    syntax: "`".to_string(),
                });
            } else if is_operator_start(char) {
                return Err(ShellWordsError::ShellOperator {
                    operator: operator_at(&self.input, self.index),
                });
            } else if char == '\\' {
                self.backslash()?;
            } else {
                let mut buffer = [0u8; 4];
                let text = char.encode_utf8(&mut buffer).to_string();
                self.append_text(&text, ShellQuote::None)?;
                self.index += 1;
            }
        }
        self.end_word();
        Ok(())
    }

    fn backslash(&mut self) -> SplitResult<()> {
        let next = self.char_at(self.index + 1);
        self.start_word()?;
        match next {
            Some(next) if !self.windows_word && is_escapable(next) => {
                let mut buffer = [0u8; 4];
                let text = next.encode_utf8(&mut buffer).to_string();
                self.append_text(&text, ShellQuote::None)?;
                self.index += 2;
            }
            _ => {
                self.append_text("\\", ShellQuote::None)?;
                self.index += 1;
            }
        }
        Ok(())
    }

    fn single_quoted(&mut self) -> SplitResult<()> {
        let end = (self.index + 1..self.input.len())
            .find(|index| self.input[*index] == '\'');
        let Some(end) = end else {
            return Err(ShellWordsError::UnterminatedQuote { quote: '\'' });
        };
        let text: String = self.input[self.index + 1..end].iter().collect();
        self.append_text(&text, ShellQuote::Single)?;
        self.index = end + 1;
        Ok(())
    }

    fn double_quoted(&mut self) -> SplitResult<()> {
        let windows_path = starts_windows_path(&self.input, self.index + 1);
        self.index += 1;
        // An empty "" still makes a word.
        self.append_text("", ShellQuote::Double)?;
        while self.index < self.input.len() {
            let char = self.input[self.index];
            if char == '"' {
                self.index += 1;
                return Ok(());
            }
            if char == '\\' {
                let next = self.char_at(self.index + 1);
                if next == Some('\n') {
                    self.index += 2;
                } else if next == Some('\r') && self.char_at(self.index + 2) == Some('\n') {
                    self.index += 3;
                } else if next == Some('"')
                    || (!windows_path && matches!(next, Some('$') | Some('`') | Some('\\')))
                {
                    let next = next.unwrap();
                    let mut buffer = [0u8; 4];
                    let text = next.encode_utf8(&mut buffer).to_string();
                    self.append_text(&text, ShellQuote::Double)?;
                    self.index += 2;
                } else {
                    self.append_text("\\", ShellQuote::Double)?;
                    self.index += 1;
                }
            } else if char == '$' {
                self.dollar(ShellQuote::Double)?;
            } else if char == '`' {
                return Err(ShellWordsError::CommandSubstitution {
                    syntax: "`".to_string(),
                });
            } else {
                let mut buffer = [0u8; 4];
                let text = char.encode_utf8(&mut buffer).to_string();
                self.append_text(&text, ShellQuote::Double)?;
                self.index += 1;
            }
        }
        Err(ShellWordsError::UnterminatedQuote { quote: '"' })
    }

    fn ansi_quoted(&mut self) -> SplitResult<()> {
        self.index += 2;
        let mut value = String::new();
        while self.index < self.input.len() {
            let char = self.input[self.index];
            if char == '\'' {
                self.append_text(&value, ShellQuote::Ansi)?;
                self.index += 1;
                return Ok(());
            }
            if char != '\\' {
                value.push(char);
                self.index += 1;
                continue;
            }
            let next = self.char_at(self.index + 1);
            let hex_run = |start: usize, max: usize| -> String {
                let mut hex = String::new();
                for offset in 0..max {
                    match self.char_at(start + offset) {
                        Some(ch) if ch.is_ascii_hexdigit() => hex.push(ch),
                        _ => break,
                    }
                }
                hex
            };
            if next == Some('x') {
                let hex = hex_run(self.index + 2, 2);
                if !hex.is_empty() {
                    let code = u32::from_str_radix(&hex, 16).unwrap_or(0);
                    value.push(char::from_u32(code).unwrap_or('\u{0}'));
                    self.index += 2 + hex.chars().count();
                    continue;
                }
            }
            if matches!(next, Some('u') | Some('U')) {
                let max = if next == Some('u') { 4 } else { 8 };
                let hex = hex_run(self.index + 2, max);
                if !hex.is_empty() {
                    let code_point = u32::from_str_radix(&hex, 16).unwrap_or(0);
                    // Past U+10FFFF or a lone surrogate is no character; bash
                    // then prints the escape as text.
                    if code_point > 0x10ffff || (0xd800..=0xdfff).contains(&code_point) {
                        let literal: String = self
                            .input
                            .iter()
                            .skip(self.index)
                            .take(2 + hex.chars().count())
                            .collect();
                        value.push_str(&literal);
                    } else {
                        value.push(char::from_u32(code_point).unwrap_or('\u{fffd}'));
                    }
                    self.index += 2 + hex.chars().count();
                    continue;
                }
            }
            if let Some(next) = next {
                if let Some(escape) = ansi_escape(next) {
                    value.push(escape);
                    self.index += 2;
                    continue;
                }
            }
            value.push('\\');
            self.index += 1;
        }
        Err(ShellWordsError::UnterminatedQuote { quote: '\'' })
    }

    fn dollar(&mut self, quote: ShellQuote) -> SplitResult<()> {
        let next = self.char_at(self.index + 1);
        if next == Some('(') {
            let syntax = if self.char_at(self.index + 2) == Some('(') {
                "$(("
            } else {
                "$("
            };
            return Err(ShellWordsError::CommandSubstitution {
                syntax: syntax.to_string(),
            });
        }
        if quote == ShellQuote::None && next == Some('\'') {
            self.start_word()?;
            self.ansi_quoted()?;
            return Ok(());
        }
        if quote == ShellQuote::None && next == Some('"') {
            // `$"…"` is a locale-translated string; it reads like `"…"`.
            self.start_word()?;
            self.index += 1;
            self.double_quoted()?;
            return Ok(());
        }
        if next == Some('{') {
            self.braced(quote)?;
            return Ok(());
        }
        if let Some(next) = next {
            if is_name_start(next) {
                let mut end = self.index + 1;
                while end < self.input.len() && is_name_char(self.input[end]) {
                    end += 1;
                }
                let name: String = self.input[self.index + 1..end].iter().collect();
                let raw = format!("${name}");
                self.push_variable(ShellWordPart::Variable {
                    name,
                    raw,
                    quote,
                    fallback: None,
                })?;
                self.index = end;
                return Ok(());
            }
        }
        if let Some(next) = next {
            if is_special_parameter(next) {
                return Err(ShellWordsError::ShellParameter {
                    parameter: format!("${next}"),
                });
            }
        }
        // A `$` before a space, a quote or the end is a literal dollar sign.
        self.append_text("$", quote)?;
        self.index += 1;
        Ok(())
    }

    fn braced(&mut self, quote: ShellQuote) -> SplitResult<()> {
        let end = (self.index + 2..self.input.len()).find(|index| self.input[*index] == '}');
        let Some(end) = end else {
            let expansion: String = self.input[self.index..].iter().collect();
            return Err(ShellWordsError::UnsupportedExpansion { expansion });
        };
        let raw: String = self.input[self.index..=end].iter().collect();
        let body: String = self.input[self.index + 2..end].iter().collect();
        // `^[0-9@*#?$!-]$`
        let mut body_chars = body.chars();
        if let (Some(only), None) = (body_chars.next(), body_chars.next()) {
            if is_special_parameter(only) {
                return Err(ShellWordsError::ShellParameter { parameter: raw });
            }
        }
        // `^[A-Za-z_][A-Za-z0-9_]*$`
        let valid_name = {
            let mut chars = body.chars();
            match chars.next() {
                Some(first) if is_name_start(first) => chars.all(is_name_char),
                _ => false,
            }
        };
        if valid_name {
            let part = ShellWordPart::Variable {
                name: body,
                raw,
                quote,
                fallback: None,
            };
            self.push_variable(part)?;
            self.index = end + 1;
            return Ok(());
        }
        // `^([A-Za-z_][A-Za-z0-9_]*):?-([\s\S]*)$` with no `[$`{}\\'"]` in the
        // fallback.
        let fallback_parse = (|| -> Option<(String, String)> {
            let mut chars = body.char_indices();
            let (_, first) = chars.next()?;
            if !is_name_start(first) {
                return None;
            }
            let mut name_end = first.len_utf8();
            for (index, ch) in body.char_indices().skip(1) {
                if is_name_char(ch) {
                    name_end = index + ch.len_utf8();
                } else {
                    break;
                }
            }
            let name = body[..name_end].to_string();
            let rest = &body[name_end..];
            let rest = rest.strip_prefix(':').unwrap_or(rest);
            let fallback = rest.strip_prefix('-')?;
            if fallback
                .chars()
                .any(|ch| matches!(ch, '$' | '`' | '{' | '}' | '\\' | '\'' | '"'))
            {
                return None;
            }
            Some((name, fallback.to_string()))
        })();
        if let Some((name, fallback)) = fallback_parse {
            let part = ShellWordPart::Variable {
                name,
                raw,
                quote,
                fallback: Some(fallback),
            };
            self.push_variable(part)?;
            self.index = end + 1;
            return Ok(());
        }
        Err(ShellWordsError::UnsupportedExpansion { expansion: raw })
    }
}

/// Split `input` into shell words.
pub fn split_shell_words(input: &str) -> ShellWordsResult {
    Splitter::new(input).run()
}

/// The word's value when it holds no variable, else `None`.
pub fn literal_word(word: &ShellWord) -> Option<String> {
    if word.parts.iter().all(|part| part.is_text()) {
        Some(word.text.clone())
    } else {
        None
    }
}

/// `NAME=value` as the shell reads an assignment: the name and the `=` are
/// unquoted; returns the value's parts, or `None` for any other word.
pub fn shell_assignment(word: &ShellWord) -> Option<(String, Vec<ShellWordPart>)> {
    let first = word.parts.first()?;
    let ShellWordPart::Text {
        value: first_value,
        quote: ShellQuote::None,
    } = first
    else {
        return None;
    };
    // `^([A-Za-z_][A-Za-z0-9_]*)=`
    let chars: Vec<char> = first_value.chars().collect();
    let first_char = chars.first().copied()?;
    if !is_name_start(first_char) {
        return None;
    }
    let mut name_len = 1;
    while name_len < chars.len() && is_name_char(chars[name_len]) {
        name_len += 1;
    }
    if chars.get(name_len) != Some(&'=') {
        return None;
    }
    let name: String = chars[..name_len].iter().collect();
    let remainder: String = chars[name_len + 1..].iter().collect();
    let mut value: Vec<ShellWordPart> = Vec::new();
    if !remainder.is_empty() {
        value.push(ShellWordPart::Text {
            value: remainder,
            quote: ShellQuote::None,
        });
    }
    value.extend(word.parts.iter().skip(1).cloned());
    Some((name, value))
}

/// A word a POSIX shell reads back unchanged: as is when safe, else
/// single-quoted.
pub fn quote_shell_word(word: &str) -> String {
    let safe = !word.is_empty()
        && word.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(
                    ch,
                    '_' | '@' | '%' | '+' | '=' | ':' | ',' | '.' | '/' | '~' | '-'
                )
        });
    if safe {
        return word.to_string();
    }
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// Words joined into one display line that `splitShellWords` splits back into
/// the same words.
pub fn format_shell_command(words: &[String]) -> String {
    words
        .iter()
        .map(|word| quote_shell_word(word))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(input: &str) -> Vec<ShellWord> {
        match split_shell_words(input) {
            ShellWordsResult::Ok(words) => words,
            ShellWordsResult::Error(error) => panic!("unexpected error: {error:?}"),
        }
    }

    fn error(input: &str) -> ShellWordsError {
        match split_shell_words(input) {
            ShellWordsResult::Ok(words) => panic!("expected an error, got {words:?}"),
            ShellWordsResult::Error(error) => error,
        }
    }

    fn texts(input: &str) -> Vec<String> {
        words(input).into_iter().map(|word| word.text).collect()
    }

    #[test]
    fn the_character_sets_match_source() {
        assert_eq!(ESCAPABLE_CHARS, " \t\n'\"\\$`|&;<>()#*?[]{}!~=");
        assert_eq!(
            TWO_CHAR_OPERATORS,
            ["||", "&&", ";;", ">>", "<<", ">&", "<&", ">|", "<(", ">(", "&>"]
        );
        assert_eq!(OPERATOR_START_CHARS, "|&;<>()");
        assert_eq!(SPECIAL_PARAMETER_CHARS, "0123456789@*#?$!-");
        assert_eq!(ansi_escape('n'), Some('\n'));
        assert_eq!(ansi_escape('e'), Some('\u{1b}'));
        assert_eq!(ansi_escape('E'), Some('\u{1b}'));
        assert_eq!(ansi_escape('q'), None);
    }

    #[test]
    fn plain_words_split_on_whitespace() {
        assert_eq!(texts("git status"), vec!["git", "status"]);
        assert_eq!(texts("  a\t b  "), vec!["a", "b"]);
        assert_eq!(texts(""), Vec::<String>::new());
        // Each word is one text part with quote none.
        let parsed = words("abc");
        assert_eq!(parsed[0].parts.len(), 1);
        assert_eq!(
            parsed[0].parts[0],
            ShellWordPart::Text {
                value: "abc".into(),
                quote: ShellQuote::None
            }
        );
    }

    #[test]
    fn quotes_merge_and_strip() {
        // Single quotes keep everything literal.
        assert_eq!(texts("'a b'"), vec!["a b"]);
        // Double quotes too, apart from `$`.
        assert_eq!(texts("\"a b\""), vec!["a b"]);
        // Adjacent quoted text merges into one word.
        let parsed = words("a'b'\"c\"");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].text, "abc");
        // An empty quoted string still makes a word.
        let parsed = words("\"\"");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].text, "");
        // The quote tags survive per part.
        let parsed = words("a'b'");
        assert_eq!(
            parsed[0].parts,
            vec![
                ShellWordPart::Text {
                    value: "a".into(),
                    quote: ShellQuote::None
                },
                ShellWordPart::Text {
                    value: "b".into(),
                    quote: ShellQuote::Single
                }
            ]
        );
    }

    #[test]
    fn unterminated_quotes_match_source() {
        assert_eq!(
            error("'abc"),
            ShellWordsError::UnterminatedQuote { quote: '\'' }
        );
        assert_eq!(
            error("\"abc"),
            ShellWordsError::UnterminatedQuote { quote: '"' }
        );
        assert_eq!(error("'abc").code(), "unterminated-quote");
    }

    #[test]
    fn operators_and_substitutions_are_refused() {
        assert_eq!(
            error("a | b"),
            ShellWordsError::ShellOperator {
                operator: "|".into()
            }
        );
        // Two-character operators report both characters.
        assert_eq!(
            error("a && b"),
            ShellWordsError::ShellOperator {
                operator: "&&".into()
            }
        );
        assert_eq!(
            error("a > b"),
            ShellWordsError::ShellOperator {
                operator: ">".into()
            }
        );
        assert_eq!(
            error("$(ls)"),
            ShellWordsError::CommandSubstitution {
                syntax: "$(".into()
            }
        );
        assert_eq!(
            error("$((1+1))"),
            ShellWordsError::CommandSubstitution {
                syntax: "$((".into()
            }
        );
        assert_eq!(
            error("`ls`"),
            ShellWordsError::CommandSubstitution {
                syntax: "`".into()
            }
        );
    }

    #[test]
    fn variables_become_their_own_parts() {
        let parsed = words("$HOME/x");
        assert_eq!(parsed[0].parts.len(), 2);
        assert_eq!(
            parsed[0].parts[0],
            ShellWordPart::Variable {
                name: "HOME".into(),
                raw: "$HOME".into(),
                quote: ShellQuote::None,
                fallback: None
            }
        );
        assert_eq!(parsed[0].text, "$HOME/x");
        // Braced forms and fallbacks.
        let parsed = words("${HOME}");
        assert_eq!(
            parsed[0].parts[0],
            ShellWordPart::Variable {
                name: "HOME".into(),
                raw: "${HOME}".into(),
                quote: ShellQuote::None,
                fallback: None
            }
        );
        let parsed = words("${NAME:-fallback word}");
        assert_eq!(
            parsed[0].parts[0],
            ShellWordPart::Variable {
                name: "NAME".into(),
                raw: "${NAME:-fallback word}".into(),
                quote: ShellQuote::None,
                fallback: Some("fallback word".into())
            }
        );
        let parsed = words("${NAME-def}");
        assert_eq!(
            parsed[0].parts[0],
            ShellWordPart::Variable {
                name: "NAME".into(),
                raw: "${NAME-def}".into(),
                quote: ShellQuote::None,
                fallback: Some("def".into())
            }
        );
        // Inside double quotes the quote is double.
        let parsed = words("\"$HOME\"");
        assert!(matches!(
            &parsed[0].parts[0],
            ShellWordPart::Variable { quote: ShellQuote::Double, .. }
        ));
        // A bare `$` before a space is literal.
        let parsed = words("$ x");
        assert_eq!(parsed[0].text, "$");
    }

    #[test]
    fn special_parameters_and_unsupported_expansions_are_refused() {
        assert_eq!(
            error("$1"),
            ShellWordsError::ShellParameter {
                parameter: "$1".into()
            }
        );
        assert_eq!(
            error("${1}"),
            ShellWordsError::ShellParameter {
                parameter: "${1}".into()
            }
        );
        // A braced expansion with a complex body is unsupported.
        assert_eq!(
            error("${NAME:=x}"),
            ShellWordsError::UnsupportedExpansion {
                expansion: "${NAME:=x}".into()
            }
        );
        // A fallback containing a `$` is refused too.
        assert_eq!(
            error("${NAME:-$OTHER}"),
            ShellWordsError::UnsupportedExpansion {
                expansion: "${NAME:-$OTHER}".into()
            }
        );
        // A braced parameter with no closing brace.
        assert_eq!(
            error("${NAME"),
            ShellWordsError::UnsupportedExpansion {
                expansion: "${NAME".into()
            }
        );
    }

    #[test]
    fn backslashes_follow_the_sources_rules() {
        // Before an ordinary character a backslash is kept.
        assert_eq!(texts("a\\b"), vec!["a\\b"]);
        // Before an escapable character it escapes.
        assert_eq!(texts("a\\ b"), vec!["a b"]);
        assert_eq!(texts("a\\$b"), vec!["a$b"]);
        // A Windows path keeps every backslash.
        assert_eq!(texts("C:\\Users\\me"), vec!["C:\\Users\\me"]);
        // Inside double quotes only " $ ` \ are escapable.
        assert_eq!(texts("\"a\\qb\""), vec!["a\\qb"]);
        assert_eq!(texts("\"a\\\"b\""), vec!["a\"b"]);
        assert_eq!(texts("\"a\\$b\""), vec!["a$b"]);
        // A backslash-newline inside double quotes continues the line.
        assert_eq!(texts("\"a\\\nb\""), vec!["ab"]);
    }

    #[test]
    fn ansi_c_quotes_match_source() {
        assert_eq!(texts("$'a\\nb'"), vec!["a\nb"]);
        assert_eq!(texts("$'\\x41'"), vec!["A"]);
        assert_eq!(texts("$'\\u0041'"), vec!["A"]);
        assert_eq!(texts("$'\\U0001F600'"), vec!["😀"]);
        // Past U+10FFFF or a lone surrogate prints the escape as text.
        assert_eq!(texts("$'\\uD800'"), vec!["\\uD800"]);
        assert_eq!(texts("$'\\U00110000'"), vec!["\\U00110000"]);
        // Unknown escapes keep the backslash.
        assert_eq!(texts("$'\\q'"), vec!["\\q"]);
        // Unterminated ANSI-C quote.
        assert_eq!(
            error("$'abc"),
            ShellWordsError::UnterminatedQuote { quote: '\'' }
        );
    }

    #[test]
    fn line_continuations_and_comments_match_source() {
        // A line ending in a backslash continues.
        assert_eq!(texts("a \\\nb"), vec!["a", "b"]);
        assert_eq!(texts("a \\  \nb"), vec!["a", "b"]);
        // A backtick or caret continues a line too.
        assert_eq!(texts("a `\nb"), vec!["a", "b"]);
        assert_eq!(texts("a ^\nb"), vec!["a", "b"]);
        // Comments run to the end of the line.
        assert_eq!(texts("# just a comment"), Vec::<String>::new());
        assert_eq!(texts("a # comment"), vec!["a"]);
        // A `#` inside a word is literal.
        assert_eq!(texts("a#b"), vec!["a#b"]);
        // Blank lines are fine.
        assert_eq!(texts("a\n\n"), vec!["a"]);
    }

    #[test]
    fn a_second_command_on_another_line_is_refused() {
        assert_eq!(error("a\nb"), ShellWordsError::MultipleCommands);
        // A newline after a word with nothing after is fine.
        assert_eq!(texts("a\n"), vec!["a"]);
        // A leading newline is fine too.
        assert_eq!(texts("\na"), vec!["a"]);
    }

    #[test]
    fn the_literal_word_and_assignment_helpers_match_source() {
        // A plain word is literal.
        let parsed = words("abc");
        assert_eq!(literal_word(&parsed[0]).as_deref(), Some("abc"));
        // A word with a variable has no literal value.
        let parsed = words("a$B");
        assert_eq!(literal_word(&parsed[0]), None);

        // `NAME=value` reads as an assignment.
        let parsed = words("NAME=value");
        let (name, value) = shell_assignment(&parsed[0]).unwrap();
        assert_eq!(name, "NAME");
        assert_eq!(value.len(), 1);
        assert_eq!(
            value[0],
            ShellWordPart::Text {
                value: "value".into(),
                quote: ShellQuote::None
            }
        );
        // With a variable in the value.
        let parsed = words("NAME=$X/y");
        let (name, value) = shell_assignment(&parsed[0]).unwrap();
        assert_eq!(name, "NAME");
        assert_eq!(value.len(), 2);
        // A quoted name is not an assignment.
        let parsed = words("'NAME=value'");
        assert_eq!(shell_assignment(&parsed[0]), None);
        // No `=` at all.
        let parsed = words("NAME");
        assert_eq!(shell_assignment(&parsed[0]), None);
        // Empty value: no parts left.
        let parsed = words("NAME=");
        let (name, value) = shell_assignment(&parsed[0]).unwrap();
        assert_eq!(name, "NAME");
        assert!(value.is_empty());
    }

    #[test]
    fn the_quoting_helpers_match_source() {
        // Safe words stay bare.
        assert_eq!(quote_shell_word("abc"), "abc");
        assert_eq!(quote_shell_word("/a/b:c,d.e_f@g%h+i=j~k-l"), "/a/b:c,d.e_f@g%h+i=j~k-l");
        // A space or an empty word is single-quoted.
        assert_eq!(quote_shell_word("a b"), "'a b'");
        assert_eq!(quote_shell_word(""), "''");
        // A quote inside is escaped as '\''.
        assert_eq!(quote_shell_word("it's"), "'it'\\''s'");
        // Joining words.
        assert_eq!(
            format_shell_command(&["git".to_string(), "commit -m".to_string()]),
            "git 'commit -m'"
        );
    }

    #[test]
    fn the_formatted_command_splits_back() {
        let original = vec![
            "skills".to_string(),
            "add".to_string(),
            "agegr/pi-web".to_string(),
            "--skill".to_string(),
            "my skill".to_string(),
        ];
        let formatted = format_shell_command(&original);
        assert_eq!(
            texts(&formatted),
            vec!["skills", "add", "agegr/pi-web", "--skill", "my skill"]
        );
    }
}
