//! Translated from pi-web lib/sidebar-open.ts.
//!
//! Whether the session sidebar is open, across the mobile breakpoint.
//! On mobile the sidebar is an overlay drawer, closed by default so
//! the chat is visible on load; the desktop sidebar keeps the user's
//! own choice, which mobile drawer actions never change.

/// The sidebar shown, and the desktop preference it returns to
/// after a phone width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidebarOpenState {
    pub open: bool,
    pub desktop_open: bool,
}

/// How long a closing sidebar keeps rendering: its width transition
/// is 200 ms on a desktop and 250 ms on a phone (app/globals.css), and
/// the content must stay drawn until the panel has slid away.
pub const SIDEBAR_SETTLE_MS: u64 = 280;

/// The breakpoint resolved or changed: a phone's drawer starts
/// closed, a desktop gets its preference back.
pub fn sidebar_open_at_breakpoint(is_mobile: bool, desktop_open: bool) -> bool {
    if is_mobile {
        false
    } else {
        desktop_open
    }
}

/// The sidebar button: a desktop toggle is remembered, a mobile
/// drawer's is not.
pub fn toggle_sidebar_open(state: SidebarOpenState, is_mobile: bool) -> SidebarOpenState {
    let next = !state.open;
    SidebarOpenState {
        open: next,
        desktop_open: if is_mobile {
            state.desktop_open
        } else {
            next
        },
    }
}

/// `sidebarSearchQuery(search, open)`: the query that says whether this
/// tab's sidebar is closed — `sidebar=collapsed` while it is, the
/// parameter gone while it is not. `None` when the query already says it,
/// so a caller replaces nothing.
///
/// `sidebar=open` and any other value read as open (`getInitialNavigation()`
/// tests for `"collapsed"`), so only that one value counts here too.
pub fn sidebar_search_query(search: &str, open: bool) -> Option<String> {
    let mut params = parse_params(search);
    let is_open = params
        .iter()
        .find(|(key, _)| key == "sidebar")
        .map(|(_, value)| value != "collapsed")
        .unwrap_or(true);
    if open == is_open {
        return None;
    }
    if open {
        params.retain(|(key, _)| key != "sidebar");
    } else if let Some(entry) = params.iter_mut().find(|(key, _)| key == "sidebar") {
        entry.1 = "collapsed".to_string();
    } else {
        params.push(("sidebar".to_string(), "collapsed".to_string()));
    }
    Some(serialize_params(&params))
}

/// `new URLSearchParams(search)`: pairs in order, duplicates kept.
fn parse_params(search: &str) -> Vec<(String, String)> {
    let body = search.strip_prefix('?').unwrap_or(search);
    let mut params = Vec::new();
    for pair in body.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = match pair.split_once('=') {
            Some((key, value)) => (key, value),
            None => (pair, ""),
        };
        params.push((form_decode(key), form_decode(value)));
    }
    params
}

/// `params.toString()`: `application/x-www-form-urlencoded`, space as `+`.
fn serialize_params(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{}={}", form_encode(key), form_encode(value)))
        .collect::<Vec<String>>()
        .join("&")
}

fn form_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte);
                        index += 3;
                    }
                    Err(_) => {
                        out.push(b'%');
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

fn form_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b' ' => encoded.push('+'),
            b'*' | b'-' | b'.' | b'_' => encoded.push(byte as char),
            byte if byte.is_ascii_alphanumeric() => encoded.push(byte as char),
            byte => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_defaults() {
        assert!(!sidebar_open_at_breakpoint(true, true));
        assert!(sidebar_open_at_breakpoint(false, true));
        assert!(!sidebar_open_at_breakpoint(false, false));
    }

    #[test]
    fn mobile_toggle_keeps_desktop_preference() {
        let state = SidebarOpenState {
            open: false,
            desktop_open: true,
        };
        let next = toggle_sidebar_open(state, true);
        assert!(next.open);
        assert!(next.desktop_open);
    }

    #[test]
    fn desktop_toggle_is_remembered() {
        let state = SidebarOpenState {
            open: true,
            desktop_open: true,
        };
        let next = toggle_sidebar_open(state, false);
        assert!(!next.open);
        assert!(!next.desktop_open);
    }

    #[test]
    fn settle_is_past_the_longest_transition() {
        assert_eq!(SIDEBAR_SETTLE_MS, 280);
    }

    #[test]
    fn query_follows_the_collapsed_value() {
        // Closed and the query already says so: nothing to replace.
        assert_eq!(sidebar_search_query("sidebar=collapsed", false), None);
        // Open with a bare query: already open.
        assert_eq!(sidebar_search_query("", true), None);
        // Any other value reads as open.
        assert_eq!(sidebar_search_query("?sidebar=open", true), None);
        assert_eq!(sidebar_search_query("?sidebar=open", false), Some("sidebar=collapsed".to_string()));
        // Closing keeps the other parameters.
        assert_eq!(
            sidebar_search_query("a=1&sidebar=open", false),
            Some("a=1&sidebar=collapsed".to_string())
        );
        // Opening drops the parameter.
        assert_eq!(sidebar_search_query("sidebar=collapsed", true), Some(String::new()));
        assert_eq!(
            sidebar_search_query("a=1&sidebar=collapsed&b=2", true),
            Some("a=1&b=2".to_string())
        );
        assert_eq!(sidebar_search_query("", false), Some("sidebar=collapsed".to_string()));
        // Values are form-encoded on the way out.
        assert_eq!(sidebar_search_query("q=a b", false), Some("q=a+b&sidebar=collapsed".to_string()));
        assert_eq!(sidebar_search_query("q=a%20b", false), Some("q=a+b&sidebar=collapsed".to_string()));
    }
}
