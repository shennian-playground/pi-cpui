//! Translated from pi-web lib/session-fuzzy.ts.

#[derive(Clone, Debug)]
pub struct SessionEntry {
    pub name: Option<String>,
    pub first_message: String,
    pub cwd: String,
    pub project_root: Option<String>,
    pub modified: String,
}

pub struct HashQueryMatch {
    pub start: usize,
    pub query: String,
}

/// Detect a # session token immediately before the cursor.
pub fn extract_hash_query(text_before_cursor: &str) -> Option<HashQueryMatch> {
    let line_start = text_before_cursor.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line = &text_before_cursor[line_start..];
    // Last ` #` or leading `#` in the line starts the token.
    let mut hash_at: Option<usize> = None;
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'#' && (i == 0 || (bytes[i - 1] as char).is_whitespace()) {
            hash_at = Some(i);
        }
    }
    let at = hash_at?;
    let query = &line[at + 1..];
    // `# `, `## ` … is a Markdown heading.
    let hashes = query.chars().take_while(|c| *c == '#').count();
    if query[hashes..].starts_with(char::is_whitespace) {
        return None;
    }
    Some(HashQueryMatch {
        start: text_before_cursor.len() - (query.len() + 1),
        query: query.to_string(),
    })
}

pub const HASH_RESULT_LIMIT: usize = 20;

fn score_session(session: &SessionEntry, lower_query: &str) -> i32 {
    let name = session.name.clone().unwrap_or_default().to_lowercase();
    let first = session.first_message.to_lowercase();
    let cwd_base = session.cwd.rsplit(['\\', '/']).next().unwrap_or(&session.cwd).to_lowercase();
    if name == lower_query { return 100; }
    if name.starts_with(lower_query) { return 80; }
    if first.starts_with(lower_query) { return 70; }
    if name.contains(lower_query) { return 50; }
    if first.contains(lower_query) { return 40; }
    if cwd_base.starts_with(lower_query) { return 30; }
    if cwd_base.contains(lower_query) { return 20; }
    0
}

pub fn filter_session_entries(
    sessions: &[SessionEntry],
    query: &str,
    limit: usize,
    current_root: Option<&str>,
) -> Vec<SessionEntry> {
    let terms: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_string).collect();
    let in_project = |s: &SessionEntry| {
        current_root.is_some_and(|root| s.project_root.as_deref().unwrap_or(&s.cwd) == root)
    };
    if terms.is_empty() {
        let mut sorted: Vec<SessionEntry> = sessions.to_vec();
        sorted.sort_by(|a, b| {
            in_project(b).cmp(&in_project(a)).then_with(|| b.modified.cmp(&a.modified))
        });
        sorted.truncate(limit);
        return sorted;
    }
    let mut scored: Vec<(SessionEntry, i32)> = sessions
        .iter()
        .map(|session| {
            let mut score = 0;
            for term in &terms {
                let term_score = score_session(session, term);
                if term_score == 0 {
                    return (session.clone(), 0);
                }
                score += term_score;
            }
            (session.clone(), score)
        })
        .filter(|(_, score)| *score > 0)
        .collect();
    scored.sort_by(|a, b| {
        in_project(&b.0)
            .cmp(&in_project(&a.0))
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.0.modified.cmp(&a.0.modified))
    });
    scored.truncate(limit);
    scored.into_iter().map(|(s, _)| s).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_query_matches_source() {
        assert_eq!(extract_hash_query("see #agent").unwrap().query, "agent");
        assert!(extract_hash_query("# heading").is_none());
        assert_eq!(extract_hash_query("see #1801 and #agent").unwrap().query, "agent");
        assert_eq!(extract_hash_query("#agent harness").unwrap().query, "agent harness");
    }
    #[test]
    fn ranking_matches_source() {
        let mk = |name: &str, modified: &str| SessionEntry {
            name: Some(name.into()), first_message: "hi".into(),
            cwd: "/tmp".into(), project_root: None, modified: modified.into(),
        };
        let sessions = vec![mk("agentline", "2026-01-01"), mk("agent", "2025-01-01")];
        let ranked = filter_session_entries(&sessions, "agent", 20, None);
        assert_eq!(ranked[0].name.as_deref(), Some("agent"));
    }
}
