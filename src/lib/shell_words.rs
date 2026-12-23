//! Translated from pi-web lib/shell-words.ts (quote core).

pub fn quote_shell_word(word: &str) -> String {
    let safe = !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./~-".contains(c));
    if safe {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

pub fn format_shell_command(words: &[&str]) -> String {
    words.iter().map(|w| quote_shell_word(w)).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_words_matches_source() {
        assert_eq!(quote_shell_word("abc-1"), "abc-1");
        assert_eq!(quote_shell_word("a b"), "'a b'");
    }
}
