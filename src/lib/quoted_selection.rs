//! Translated from pi-web lib/quoted-selection.ts.

pub fn build_quoted_selection(text: &str) -> String {
    let quote = text.trim().lines().map(|line| format!("> {line}")).collect::<Vec<_>>().join("\n");
    format!("{quote}\n\n")
}

pub fn quote_separator(before: &str) -> &'static str {
    if before.trim().is_empty() || before.ends_with("\n\n") {
        ""
    } else if before.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

pub fn is_quote_key(key: &str, ctrl: bool, meta: bool, alt: bool, repeat: bool, in_field: bool) -> bool {
    (key == "q" || key == "Q") && !ctrl && !meta && !alt && !repeat && !in_field
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quote_matches_source() {
        assert_eq!(build_quoted_selection("a\nb"), "> a\n> b\n\n");
        assert_eq!(quote_separator("x"), "\n\n");
        assert!(is_quote_key("q", false, false, false, false, false));
    }
}
