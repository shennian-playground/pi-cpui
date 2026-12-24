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

pub fn shell_operator_at(input:&str)->String{
    let two=&input[..input.char_indices().nth(2).map(|(index,_)|index).unwrap_or(input.len())];
    if ["||","&&",";;",">>","<<",">&","<&",">|","<(",">(","&>"].contains(&two) {
        return two.to_string();
    }
    input.chars().next().map(|c|c.to_string()).unwrap_or_default()
}
#[cfg(test)]
mod shell_words_extra_tests {
    use super::*;
    #[test]
    fn operator_rules_match_source() {
        assert_eq!(shell_operator_at("&& rest"),"&&");
        assert_eq!(shell_operator_at("| rest"),"|");
        assert_eq!(shell_operator_at(">>file"),">>");
    }
}
