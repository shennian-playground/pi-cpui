//! Translated from pi-web lib/tab-session.ts, function by function.
//!
//! Per-tab "open session" memory: a browser tab remembers the session it showed
//! last, so a reload restores *this* tab's session instead of
//! `pi-web:last-open-by-workspace` — the workspace-wide memory that every tab of the
//! browser profile shares and that any other tab overwrites when it switches
//! sessions.
//!
//! New session is a selection too: the tab stores the composer cwd so a reload
//! returns to the new-session UI instead of the previous chat. Deleting the current
//! session forgets that id so it cannot come back on refresh.
//!
//! Stored in sessionStorage; best-effort (silently ignored when unavailable). Legacy
//! values are a bare session id; current values are a small JSON object.

/// `STORAGE_KEY`.
pub const STORAGE_KEY: &str = "pi-web:tab-open-session";

/// `StorageLike`: `window.sessionStorage`, or nothing when the browser denies it.
pub trait StorageLike {
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str);
    fn remove_item(&mut self, key: &str);
}

/// `TabOpen`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabOpen {
    Session { session_id: String },
    New { cwd: String },
}

fn skip_whitespace(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
        chars.next();
    }
}

fn expect_char(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, expected: char) -> Option<()> {
    skip_whitespace(chars);
    if chars.next()? == expected {
        Some(())
    } else {
        None
    }
}

/// The two string fields of the stored object.
fn parse_object_fields(raw: &str) -> Option<Vec<(String, String)>> {
    let mut chars = raw.chars().peekable();
    expect_char(&mut chars, '{')?;
    let mut fields = Vec::new();
    loop {
        skip_whitespace(&mut chars);
        if chars.peek() == Some(&'}') {
            chars.next();
            break;
        }
        let mut key = String::new();
        expect_char(&mut chars, '"')?;
        loop {
            match chars.next()? {
                '"' => break,
                '\\' => key.push(chars.next()?),
                c => key.push(c),
            }
        }
        expect_char(&mut chars, ':')?;
        expect_char(&mut chars, '"')?;
        let mut value = String::new();
        loop {
            match chars.next()? {
                '"' => break,
                '\\' => {
                    let escaped = chars.next()?;
                    value.push(match escaped {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        other => other,
                    });
                }
                c => value.push(c),
            }
        }
        fields.push((key, value));
        skip_whitespace(&mut chars);
        match chars.peek() {
            Some(',') => {
                chars.next();
            }
            Some('}') => {
                chars.next();
                break;
            }
            _ => return None,
        }
    }
    if chars.next().is_some() {
        return None;
    }
    Some(fields)
}

/// `parseTabOpen()`: the stored value, `None` when it says nothing usable.
pub fn parse_tab_open(raw: Option<&str>) -> Option<TabOpen> {
    let raw = raw?;
    if raw.is_empty() {
        return None;
    }
    if !raw.starts_with('{') {
        // A legacy value: a bare session id.
        return Some(TabOpen::Session {
            session_id: raw.to_string(),
        });
    }
    let fields = parse_object_fields(raw)?;
    let get = |key: &str| {
        fields
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
    };
    match get("kind").as_deref() {
        Some("session") => match get("sessionId") {
            Some(session_id) if !session_id.is_empty() => Some(TabOpen::Session { session_id }),
            _ => None,
        },
        Some("new") => match get("cwd") {
            Some(cwd) if !cwd.trim().is_empty() => Some(TabOpen::New { cwd }),
            _ => None,
        },
        _ => None,
    }
}

/// `JSON.stringify()` of a `TabOpen`.
pub fn serialize_tab_open(value: &TabOpen) -> String {
    match value {
        TabOpen::Session { session_id } => format!(
            "{{\"kind\":\"session\",\"sessionId\":\"{}\"}}",
            crate::lib::session_revision::json_escape(session_id)
        ),
        TabOpen::New { cwd } => format!(
            "{{\"kind\":\"new\",\"cwd\":\"{}\"}}",
            crate::lib::session_revision::json_escape(cwd)
        ),
    }
}

fn write_tab_open(storage: &mut dyn StorageLike, value: &TabOpen) {
    storage.set_item(STORAGE_KEY, &serialize_tab_open(value));
}

/// `getTabOpen()`: what this tab showed last, or `None` when none is remembered.
pub fn get_tab_open(storage: Option<&dyn StorageLike>) -> Option<TabOpen> {
    let storage = storage?;
    parse_tab_open(storage.get_item(STORAGE_KEY).as_deref())
}

/// `setTabOpenSession()`.
pub fn set_tab_open_session(storage: Option<&mut dyn StorageLike>, session_id: &str) {
    let Some(storage) = storage else { return };
    if session_id.is_empty() {
        return;
    }
    write_tab_open(
        storage,
        &TabOpen::Session {
            session_id: session_id.to_string(),
        },
    );
}

/// `setTabOpenNewSession()`: the trimmed cwd is what is stored.
pub fn set_tab_open_new_session(storage: Option<&mut dyn StorageLike>, cwd: &str) {
    let trimmed = cwd.trim();
    let Some(storage) = storage else { return };
    if trimmed.is_empty() {
        return;
    }
    write_tab_open(
        storage,
        &TabOpen::New {
            cwd: trimmed.to_string(),
        },
    );
}

/// `clearTabOpenNewSession()`: a folder that no longer validates must not come back
/// on the next reload. Only a matching composer is cleared, so a stale store cannot
/// make this call forget a live one.
pub fn clear_tab_open_new_session(storage: Option<&mut dyn StorageLike>, cwd: &str) {
    let trimmed = cwd.trim();
    let Some(storage) = storage else { return };
    if trimmed.is_empty() {
        return;
    }
    let current = parse_tab_open(storage.get_item(STORAGE_KEY).as_deref());
    if current != Some(TabOpen::New { cwd: trimmed.to_string() }) {
        return;
    }
    storage.remove_item(STORAGE_KEY);
}

/// `clearTabOpenSession()`: forget this tab's session when it matches `sessionId`.
pub fn clear_tab_open_session(storage: Option<&mut dyn StorageLike>, session_id: &str) {
    let Some(storage) = storage else { return };
    if session_id.is_empty() {
        return;
    }
    let current = parse_tab_open(storage.get_item(STORAGE_KEY).as_deref());
    if current
        != Some(TabOpen::Session {
            session_id: session_id.to_string(),
        })
    {
        return;
    }
    storage.remove_item(STORAGE_KEY);
}

// TODO(untranslated): `getBrowserStorage()` — `window.sessionStorage` and its
// `typeof window === "undefined"` guard are the browser's; the page passes its
// storage in.

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        values: HashMap<String, String>,
    }

    impl StorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            self.values.insert(key.to_string(), value.to_string());
        }
        fn remove_item(&mut self, key: &str) {
            self.values.remove(key);
        }
    }

    #[test]
    fn a_bare_id_is_a_legacy_session_value() {
        assert_eq!(
            parse_tab_open(Some("abc-123")),
            Some(TabOpen::Session {
                session_id: "abc-123".into()
            })
        );
        assert_eq!(parse_tab_open(None), None);
        assert_eq!(parse_tab_open(Some("")), None);
    }

    #[test]
    fn the_json_shapes_round_trip() {
        let session = TabOpen::Session {
            session_id: "abc".into(),
        };
        assert_eq!(serialize_tab_open(&session), "{\"kind\":\"session\",\"sessionId\":\"abc\"}");
        assert_eq!(parse_tab_open(Some(&serialize_tab_open(&session))), Some(session));

        let new = TabOpen::New {
            cwd: "/work".into(),
        };
        assert_eq!(serialize_tab_open(&new), "{\"kind\":\"new\",\"cwd\":\"/work\"}");
        assert_eq!(parse_tab_open(Some(&serialize_tab_open(&new))), Some(new));
    }

    #[test]
    fn unusable_values_parse_to_nothing() {
        assert_eq!(parse_tab_open(Some("{}")), None);
        assert_eq!(parse_tab_open(Some("{\"kind\":\"session\"}")), None);
        assert_eq!(parse_tab_open(Some("{\"kind\":\"session\",\"sessionId\":\"\"}")), None);
        assert_eq!(parse_tab_open(Some("{\"kind\":\"new\",\"cwd\":\"  \"}")), None);
        assert_eq!(parse_tab_open(Some("{\"kind\":\"other\"}")), None);
        assert_eq!(parse_tab_open(Some("{not json")), None);
        // Only a value that starts with "{" is JSON: anything else is a legacy id.
        assert_eq!(
            parse_tab_open(Some("[]")),
            Some(TabOpen::Session {
                session_id: "[]".into()
            })
        );
        assert_eq!(parse_tab_open(Some("{\"a\":1}")), None);
    }

    #[test]
    fn a_tab_remembers_its_session_and_its_composer() {
        let mut storage = MemoryStorage::default();
        assert_eq!(get_tab_open(Some(&storage)), None);
        set_tab_open_session(Some(&mut storage), "abc");
        assert_eq!(
            get_tab_open(Some(&storage)),
            Some(TabOpen::Session {
                session_id: "abc".into()
            })
        );
        set_tab_open_new_session(Some(&mut storage), "  /work  ");
        assert_eq!(
            get_tab_open(Some(&storage)),
            Some(TabOpen::New {
                cwd: "/work".into()
            })
        );
        // An empty id or cwd is not remembered.
        set_tab_open_session(Some(&mut storage), "");
        set_tab_open_new_session(Some(&mut storage), "   ");
        assert_eq!(
            get_tab_open(Some(&storage)),
            Some(TabOpen::New {
                cwd: "/work".into()
            })
        );
        assert_eq!(get_tab_open(None), None);
    }

    #[test]
    fn clearing_only_matches_what_is_stored() {
        let mut storage = MemoryStorage::default();
        set_tab_open_new_session(Some(&mut storage), "/work");
        clear_tab_open_new_session(Some(&mut storage), "/other");
        assert!(get_tab_open(Some(&storage)).is_some());
        clear_tab_open_new_session(Some(&mut storage), "/work");
        assert_eq!(get_tab_open(Some(&storage)), None);

        set_tab_open_session(Some(&mut storage), "abc");
        clear_tab_open_session(Some(&mut storage), "def");
        assert!(get_tab_open(Some(&storage)).is_some());
        clear_tab_open_session(Some(&mut storage), "abc");
        assert_eq!(get_tab_open(Some(&storage)), None);
        // A new-session value is not forgotten by a session clear.
        set_tab_open_new_session(Some(&mut storage), "/work");
        clear_tab_open_session(Some(&mut storage), "/work");
        assert!(get_tab_open(Some(&storage)).is_some());
    }
}
