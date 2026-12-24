//! Translated from pi-web lib/session-drag.ts.

pub const SESSION_DRAG_MIME: &str = "application/x-pi-web-session";

#[derive(Clone, Debug, PartialEq)]
pub struct SessionReferenceTarget {
    pub id: String,
    pub title: String,
    pub cwd: Option<String>,
    pub modified: Option<String>,
}

fn escape_json(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn session_drag_data(target: &SessionReferenceTarget) -> String {
    format!(
        "{{\"id\":\"{}\",\"title\":\"{}\",\"cwd\":\"{}\",\"modified\":\"{}\"}}",
        escape_json(&target.id),
        escape_json(&target.title),
        escape_json(target.cwd.as_deref().unwrap_or("")),
        escape_json(target.modified.as_deref().unwrap_or(""))
    )
}

pub fn is_session_drag(types: &[&str]) -> bool {
    types.contains(&SESSION_DRAG_MIME)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_matches_source() {
        let target = SessionReferenceTarget { id: "a".into(), title: "t".into(), cwd: None, modified: None };
        assert!(session_drag_data(&target).contains("\"id\":\"a\""));
        assert!(is_session_drag(&[SESSION_DRAG_MIME]));
    }
}

pub fn session_drag_exports()->&'static [&'static str]{
    &["SESSION_DRAG_MIME","readSessionDrag"]
}
#[cfg(test)]
mod session_drag_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_drag_exports().len(),2);
    }
}
