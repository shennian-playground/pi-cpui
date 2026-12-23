//! Translated from pi-web lib/session-reference-target.ts.

#[derive(Clone, Debug, PartialEq)]
pub struct SessionReferenceTarget {
    pub id: String,
    pub title: String,
    pub cwd: Option<String>,
    pub modified: Option<String>,
}

pub const MAX_SESSION_REFERENCES: usize = 8;

pub fn reference_title(target: &SessionReferenceTarget) -> String {
    let collapsed = target.title.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        target.id.chars().take(8).collect()
    } else {
        collapsed
    }
}

pub fn session_reference_token(target: &SessionReferenceTarget) -> String {
    let title: String = reference_title(target)
        .chars()
        .map(|c| if matches!(c, '[' | ']' | '`') { ' ' } else { c })
        .collect();
    format!("[{title}](#session:{})", target.id)
}

pub fn session_reference_tokens(targets: &[SessionReferenceTarget]) -> String {
    targets.iter().map(session_reference_token).collect::<Vec<_>>().join("\n")
}

pub fn with_session_references(text: &str, targets: &[SessionReferenceTarget]) -> String {
    let tokens = session_reference_tokens(targets);
    if tokens.is_empty() {
        return text.to_string();
    }
    let body = text.trim_end();
    if body.is_empty() {
        return tokens;
    }
    let bare_slash = body.starts_with('/') && !body.chars().any(char::is_whitespace);
    if bare_slash {
        format!("{body} {tokens}")
    } else {
        format!("{body}\n\n{tokens}")
    }
}

pub fn can_add_session_reference(targets: &[SessionReferenceTarget], id: &str) -> bool {
    targets.len() < MAX_SESSION_REFERENCES && !targets.iter().any(|target| target.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference_matches_source() {
        let target = SessionReferenceTarget {
            id: "12345678-ab".into(),
            title: "a [b]".into(),
            cwd: None,
            modified: None,
        };
        assert_eq!(session_reference_token(&target), "[a  b ](#session:12345678-ab)");
        assert!(with_session_references("/skill:x", &[target.clone()]).starts_with("/skill:x ["));
        assert!(!can_add_session_reference(&[target], "12345678-ab"));
    }
}
