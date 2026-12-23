//! Translated from pi-web lib/markdown.ts (naming core).

pub const MATH_CLASSES: [&str; 3] = ["language-math", "math-display", "math-inline"];
pub const BARE_FILE_LINE_PROTECTED: &str = "file:bare-file-line:";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_matches_source() {
        assert_eq!(MATH_CLASSES.len(), 3);
    }
}
