//! Translated from pi-web lib/session-fork-name.ts.

pub const FORK_NAME_BASE_MAX: usize = 40;

pub fn session_display_title(id: &str, name: Option<&str>, first_message: &str) -> String {
    if let Some(name) = name.filter(|n| !n.is_empty()) {
        return name.to_string();
    }
    if !first_message.is_empty() {
        return first_message.to_string();
    }
    id.chars().take(12).collect()
}

pub fn shorten_to_code_points(text: &str, max: usize) -> String {
    let points: Vec<char> = text.chars().collect();
    if points.len() <= max {
        text.to_string()
    } else {
        let kept: String = points[..max - 1].iter().collect();
        format!("{}…", kept.trim_end())
    }
}

fn fork_suffix_at(name: &str) -> Option<usize> {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() < 7 {
        return None;
    }
    let tail = &chars[chars.len() - 7..];
    if tail[0] == ' ' && tail[1] == '·' && tail[2] == ' '
        && tail[3..].iter().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        Some(name.char_indices().nth(chars.len() - 7).map(|(at, _)| at).unwrap_or(0))
    } else {
        None
    }
}

pub fn fork_session_name(source_title: &str, suffix: &str, source_is_fork: bool) -> String {
    let mut base = source_title.split_whitespace().collect::<Vec<_>>().join(" ");
    if source_is_fork {
        if let Some(at) = fork_suffix_at(&base) {
            base = base[..at].trim_end().to_string();
        }
    }
    let base = shorten_to_code_points(&base, FORK_NAME_BASE_MAX);
    if base.is_empty() { suffix.to_string() } else { format!("{base} · {suffix}") }
}

pub fn split_fork_suffix(name: &str) -> Option<(String, String)> {
    let at = fork_suffix_at(name)?;
    if at == 0 {
        return None;
    }
    Some((name[..at].to_string(), name[at..].to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fork_matches_source() {
        assert_eq!(fork_session_name("Weekly sync", "3f9a", false), "Weekly sync · 3f9a");
        assert_eq!(fork_session_name("Weekly sync · ab12", "3f9a", true), "Weekly sync · 3f9a");
        assert_eq!(split_fork_suffix("Weekly sync · 3f9a").unwrap().0, "Weekly sync");
    }
}
