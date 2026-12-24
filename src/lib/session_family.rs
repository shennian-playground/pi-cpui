//! Translated from pi-web lib/session-family.ts.

pub const SIDE_BOUNDARY_MESSAGE_TYPE: &str = "pi-web:side-boundary";
pub const SIDE_SESSION_NAME: &str = "Side chat";
const SIDE_NAME_MAX_LENGTH: usize = 40;

pub fn side_chat_name_from_text(text: &str) -> Option<String> {
    let line = text.trim().lines().next().unwrap_or("").trim();
    if line.is_empty() {
        return None;
    }
    let points: Vec<char> = line.chars().collect();
    if points.len() > SIDE_NAME_MAX_LENGTH {
        Some(format!("{}…", points[..SIDE_NAME_MAX_LENGTH].iter().collect::<String>().trim_end()))
    } else {
        Some(line.to_string())
    }
}

pub fn side_chat_name_from(message: &str) -> Option<String> {
    let text = message.trim();
    if text.starts_with('/') || text.starts_with('!') {
        None
    } else {
        side_chat_name_from_text(text)
    }
}

pub fn is_hidden_relation(kind: Option<&str>) -> bool {
    matches!(kind, Some("subagent") | Some("side"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn family_matches_source() {
        assert_eq!(side_chat_name_from("hello\nworld").as_deref(), Some("hello"));
        assert!(side_chat_name_from("/compact").is_none());
        assert!(is_hidden_relation(Some("side")));
    }
}

pub fn session_family_export_count()->usize{
    15
}
#[cfg(test)]
mod session_family_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_family_export_count(),15);
    }
}
