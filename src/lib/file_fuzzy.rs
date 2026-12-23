//! Translated from pi-web lib/file-fuzzy.ts (mention core).

pub const AT_RESULT_LIMIT: usize = 20;

fn path_text(path: &str, force_quotes: bool) -> String {
    let text = if path.starts_with('!') { format!("./{path}") } else { path.to_string() };
    let root_file = text.starts_with('/') && !text[1..].contains('/');
    if force_quotes || text.chars().any(|c| c.is_whitespace()) || root_file {
        format!("\"{text}\"")
    } else {
        text
    }
}

pub fn build_at_mention_text(entry_path: &str, is_dir: bool) -> String {
    let path = if is_dir { format!("{entry_path}/") } else { entry_path.to_string() };
    format!("{} ", path_text(&path, false))
}

pub fn build_file_line_mention_text(entry_path: &str, start_line: i64, end_line: i64) -> String {
    let first = start_line.min(end_line).max(1);
    let last = start_line.max(end_line).max(1);
    let suffix = if first == last { format!(":{first}") } else { format!(":{first}-{last}") };
    format!("{}{suffix} ", path_text(entry_path, false))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_fuzzy_matches_source() {
        assert_eq!(build_at_mention_text("a b", false), "\"a b\" ");
        assert_eq!(build_file_line_mention_text("a.rs", 3, 5), "a.rs:3-5 ");
    }
}
