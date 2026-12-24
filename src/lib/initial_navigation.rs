//! Translated from pi-web lib/initial-navigation.ts.

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitialNavigation {
    pub requested_cwd: Option<String>,
    pub session_id: Option<String>,
    /// `session_id` is this tab's memory, not the URL's `?session=`.
    pub session_from_tab: bool,
    pub sidebar_collapsed: bool,
}

/// The query parameters `getInitialNavigation` reads.
pub fn get_initial_navigation(params: &HashMap<String, String>) -> InitialNavigation {
    let requested_cwd = params
        .get("cwd")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    InitialNavigation {
        session_id: if requested_cwd.is_some() {
            None
        } else {
            params.get("session").cloned().filter(|value| !value.is_empty())
        },
        requested_cwd,
        session_from_tab: false,
        sidebar_collapsed: params.get("sidebar").map(String::as_str) == Some("collapsed"),
    }
}

fn form_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'*' | b'-' | b'.' | b'_') {
            out.push(byte as char);
        } else if byte == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn form_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                match u8::from_str_radix(&value[index + 1..index + 3], 16) {
                    Ok(byte) => {
                        out.push(byte);
                        index += 3;
                    }
                    Err(_) => {
                        out.push(bytes[index]);
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `withoutCwdParameter`: the query without `cwd`, reserialized, or the raw
/// search without a leading `?` when no cwd is present.
pub fn without_cwd_parameter(search: &str) -> String {
    let search = search.strip_prefix('?').unwrap_or(search);
    let pairs: Vec<(&str, &str)> = if search.is_empty() {
        Vec::new()
    } else {
        search
            .split('&')
            .filter(|part| !part.is_empty())
            .map(|part| part.split_once('=').unwrap_or((part, "")))
            .collect()
    };
    if !pairs.iter().any(|(key, _)| *key == "cwd") {
        return search.to_string();
    }
    pairs
        .into_iter()
        .filter(|(key, _)| *key != "cwd")
        .map(|(key, value)| {
            let key = form_decode(key);
            let value = form_decode(value);
            format!("{}={}", form_encode(&key), form_encode(&value))
        })
        .collect::<Vec<_>>()
        .join("&")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabOpen {
    Session { session_id: String },
    NewSession { cwd: String },
}

/// `withTabOpen`: fill a URL-less navigation from this tab's memory.
pub fn with_tab_open(navigation: InitialNavigation, tab_open: Option<&TabOpen>) -> InitialNavigation {
    if navigation.requested_cwd.is_some() || navigation.session_id.is_some() {
        return navigation;
    }
    let Some(tab_open) = tab_open else {
        return navigation;
    };
    match tab_open {
        TabOpen::Session { session_id } => InitialNavigation {
            session_id: Some(session_id.clone()),
            session_from_tab: true,
            ..navigation
        },
        TabOpen::NewSession { cwd } => InitialNavigation { requested_cwd: Some(cwd.clone()), ..navigation },
    }
}

/// `linkedSessionId`: null when the session came from this tab.
pub fn linked_session_id(navigation: &InitialNavigation) -> Option<String> {
    if navigation.session_from_tab {
        None
    } else {
        navigation.session_id.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    #[test]
    fn requested_cwd_wins_over_session() {
        let navigation = get_initial_navigation(&params(&[("cwd", " /repo "), ("session", "s"), ("sidebar", "collapsed")]));
        assert_eq!(navigation.requested_cwd.as_deref(), Some("/repo"));
        assert_eq!(navigation.session_id, None);
        assert!(navigation.sidebar_collapsed);
    }

    #[test]
    fn session_is_read_only_without_a_cwd() {
        let navigation = get_initial_navigation(&params(&[("session", "s")]));
        assert_eq!(navigation.session_id.as_deref(), Some("s"));
        assert!(!navigation.sidebar_collapsed);
        assert!(!navigation.session_from_tab);
        let empty = get_initial_navigation(&params(&[("cwd", "   "), ("session", "s")]));
        assert_eq!(empty.requested_cwd, None);
        assert_eq!(empty.session_id.as_deref(), Some("s"));
    }

    #[test]
    fn removing_cwd_keeps_other_parameters() {
        assert_eq!(without_cwd_parameter("?cwd=%2Frepo&tab=1"), "tab=1");
        assert_eq!(without_cwd_parameter("cwd=/repo"), "");
        assert_eq!(without_cwd_parameter("tab=1"), "tab=1");
        assert_eq!(without_cwd_parameter("?cwd=a&cwd=b&x=y"), "x=y");
        assert_eq!(without_cwd_parameter(""), "");
    }

    #[test]
    fn tab_memory_fills_only_an_empty_navigation() {
        let empty = get_initial_navigation(&HashMap::new());
        let session = with_tab_open(empty.clone(), Some(&TabOpen::Session { session_id: "s".into() }));
        assert_eq!(session.session_id.as_deref(), Some("s"));
        assert!(session.session_from_tab);
        let new_session = with_tab_open(empty.clone(), Some(&TabOpen::NewSession { cwd: "/repo".into() }));
        assert_eq!(new_session.requested_cwd.as_deref(), Some("/repo"));
        assert!(!new_session.session_from_tab);
        let unchanged = with_tab_open(empty, None);
        assert_eq!(unchanged.session_id, None);
        let chosen = get_initial_navigation(&params(&[("session", "url-session")]));
        assert_eq!(with_tab_open(chosen.clone(), Some(&TabOpen::NewSession { cwd: "/x".into() })), chosen);
    }

    #[test]
    fn linked_session_ignores_tab_memory() {
        let navigation = InitialNavigation {
            requested_cwd: None,
            session_id: Some("s".into()),
            session_from_tab: true,
            sidebar_collapsed: false,
        };
        assert_eq!(linked_session_id(&navigation), None);
        let from_url = InitialNavigation { session_from_tab: false, ..navigation };
        assert_eq!(linked_session_id(&from_url).as_deref(), Some("s"));
    }
}
