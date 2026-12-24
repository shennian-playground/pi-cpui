//! Translated from pi-web lib/session-tool-selection.ts, function by function.
//!
//! A session's own tool pin: a `custom` entry of type `pi-web:tool-selection`
//! carrying `{ version: 1, tools }`, or `{ version: 1, cleared: true }` when the
//! user returned the session to pi's configured defaults. The session log is
//! append-only, so an earlier pin can only be retracted by a later entry that says
//! so; without it the newest pin would win forever (#700).

use crate::lib::session_file_references_core::{EntryValue, SessionEntryRecord};

/// `TOOL_SELECTION_TYPE`.
pub const TOOL_SELECTION_TYPE: &str = "pi-web:tool-selection";

/// `PRESET_FULL` (lib/tool-presets.ts): the built-in tool names a pin may hold.
pub const PRESET_FULL: &[&str] = &["bash", "read", "edit", "write", "grep", "find", "ls"];

/// `BUILTIN_TOOL_NAMES` as this module sees it (`new Set(PRESET_FULL)`).
pub fn is_builtin_tool_name(name: &str) -> bool {
    PRESET_FULL.contains(&name)
}

/// `interface SessionToolSelectionData`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionToolSelectionData {
    pub version: u32,
    pub tools: Vec<String>,
}

/// `interface ClearedSessionToolSelectionData`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearedSessionToolSelectionData {
    pub version: u32,
    pub cleared: bool,
}

/// `parseToolSelectionData()`'s answer: a pin's tools, or `CLEARED`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParsedToolSelection {
    Tools(Vec<String>),
    Cleared,
}

/// `parseToolSelectionData()`: the entry's `data`, or `None` when it is no
/// selection this build understands.
pub fn parse_tool_selection_data(data: Option<&EntryValue>) -> Option<ParsedToolSelection> {
    let EntryValue::Object(entries) = data? else {
        return None;
    };
    let field = |key: &str| {
        entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    };
    // `candidate.version !== 1`
    match field("version") {
        Some(EntryValue::Number(version)) if *version == 1.0 => {}
        _ => return None,
    }
    if matches!(field("cleared"), Some(EntryValue::Bool(true))) {
        return Some(ParsedToolSelection::Cleared);
    }
    let Some(EntryValue::Array(tools)) = field("tools") else {
        return None;
    };
    let mut names: Vec<String> = Vec::with_capacity(tools.len());
    for tool in tools {
        match tool {
            EntryValue::Text(name) if is_builtin_tool_name(name) => {
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
            _ => return None,
        }
    }
    Some(ParsedToolSelection::Tools(names))
}

/// `readSessionToolSelection()`: the newest valid persisted selection. `None`
/// means the session carries no selection of its own — legacy sessions, sessions
/// created without an override, and sessions explicitly returned to the configured
/// defaults all resolve that way.
pub fn read_session_tool_selection(entries: &[SessionEntryRecord]) -> Option<Vec<String>> {
    for entry in entries.iter().rev() {
        if entry.entry_type != "custom" || entry.custom_type.as_deref() != Some(TOOL_SELECTION_TYPE) {
            continue;
        }
        match parse_tool_selection_data(entry.data.as_ref()) {
            None => continue,
            Some(ParsedToolSelection::Cleared) => return None,
            Some(ParsedToolSelection::Tools(tools)) => return Some(tools),
        }
    }
    None
}

/// `refusal(message, 400)` from lib/errors.ts: the message and its status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSelectionRefusal {
    pub message: String,
    pub status: u16,
}

/// `validateSessionToolSelection()`: the deduplicated names, or the refusal a
/// request is answered with.
pub fn validate_session_tool_selection(tools: &EntryValue) -> Result<Vec<String>, ToolSelectionRefusal> {
    let data = EntryValue::Object(vec![
        ("version".into(), EntryValue::Number(1.0)),
        ("tools".into(), tools.clone()),
    ]);
    match parse_tool_selection_data(Some(&data)) {
        Some(ParsedToolSelection::Tools(names)) => Ok(names),
        _ => Err(ToolSelectionRefusal {
            message: "toolNames must contain only built-in tool names".to_string(),
            status: 400,
        }),
    }
}

/// `appendSessionToolSelection()`'s payload: `{ version: 1, tools: [...tools] }`.
pub fn session_tool_selection_data(tools: &[String]) -> SessionToolSelectionData {
    SessionToolSelectionData {
        version: 1,
        tools: tools.to_vec(),
    }
}

/// `appendClearedSessionToolSelection()`'s payload: `{ version: 1, cleared: true }`.
pub fn cleared_session_tool_selection_data() -> ClearedSessionToolSelectionData {
    ClearedSessionToolSelectionData {
        version: 1,
        cleared: true,
    }
}

// TODO(untranslated): appendSessionToolSelection / appendClearedSessionToolSelection
// — `sessionManager.appendCustomEntry(type, data)` writes into the SDK's session
// file. The payloads above are what they append; the host appends them.

/// The entry `createSessionToolSelectionEntry()` returns for a session file
/// written by hand (`createSideSession()`), without the JSON serialization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomEntryDraft {
    pub entry_type: &'static str,
    pub custom_type: &'static str,
    pub data: SessionToolSelectionData,
    pub id: String,
    pub parent_id: String,
    pub timestamp: String,
}

/// `createSessionToolSelectionEntry()`.
pub fn create_session_tool_selection_entry(
    tools: &[String],
    id: &str,
    parent_id: &str,
    timestamp: &str,
) -> CustomEntryDraft {
    CustomEntryDraft {
        entry_type: "custom",
        custom_type: TOOL_SELECTION_TYPE,
        data: session_tool_selection_data(tools),
        id: id.to_string(),
        parent_id: parent_id.to_string(),
        timestamp: timestamp.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(custom_type: &str, data: EntryValue) -> SessionEntryRecord {
        SessionEntryRecord {
            entry_type: "custom".into(),
            custom_type: Some(custom_type.into()),
            data: Some(data),
            message: None,
            strings: Vec::new(),
        }
    }

    fn selection(tools: &[&str]) -> EntryValue {
        EntryValue::Object(vec![
            ("version".into(), EntryValue::Number(1.0)),
            (
                "tools".into(),
                EntryValue::Array(
                    tools
                        .iter()
                        .map(|tool| EntryValue::Text(tool.to_string()))
                        .collect(),
                ),
            ),
        ])
    }

    fn cleared() -> EntryValue {
        EntryValue::Object(vec![
            ("version".into(), EntryValue::Number(1.0)),
            ("cleared".into(), EntryValue::Bool(true)),
        ])
    }

    #[test]
    fn the_newest_valid_selection_wins() {
        let entries = vec![
            entry(TOOL_SELECTION_TYPE, selection(&["read"])),
            entry(TOOL_SELECTION_TYPE, selection(&["read", "bash", "read"])),
        ];
        assert_eq!(
            read_session_tool_selection(&entries),
            Some(vec!["read".to_string(), "bash".to_string()])
        );
    }

    #[test]
    fn a_cleared_entry_retracts_an_earlier_pin() {
        let entries = vec![
            entry(TOOL_SELECTION_TYPE, selection(&["read"])),
            entry(TOOL_SELECTION_TYPE, cleared()),
        ];
        assert_eq!(read_session_tool_selection(&entries), None);
        // A later pin still wins over the clear.
        let entries = vec![
            entry(TOOL_SELECTION_TYPE, cleared()),
            entry(TOOL_SELECTION_TYPE, selection(&["bash"])),
        ];
        assert_eq!(read_session_tool_selection(&entries), Some(vec!["bash".to_string()]));
    }

    #[test]
    fn invalid_entries_are_skipped_not_trusted() {
        let entries = vec![
            entry(TOOL_SELECTION_TYPE, selection(&["read"])),
            // Unknown tool name: the whole entry is invalid, so the older pin stays.
            entry(TOOL_SELECTION_TYPE, selection(&["mcp_thing"])),
            // Wrong version.
            entry(
                TOOL_SELECTION_TYPE,
                EntryValue::Object(vec![
                    ("version".into(), EntryValue::Number(2.0)),
                    ("cleared".into(), EntryValue::Bool(true)),
                ]),
            ),
            // Another custom type entirely.
            entry("other:type", cleared()),
        ];
        assert_eq!(read_session_tool_selection(&entries), Some(vec!["read".to_string()]));
        assert_eq!(read_session_tool_selection(&[]), None);
    }

    #[test]
    fn validation_refuses_unknown_names_and_non_arrays() {
        let names = |tools: &[&str]| {
            EntryValue::Array(tools.iter().map(|tool| EntryValue::Text(tool.to_string())).collect())
        };
        assert_eq!(
            validate_session_tool_selection(&names(&["read", "read"])).unwrap(),
            vec!["read".to_string()]
        );
        let error = validate_session_tool_selection(&names(&["nope"])).unwrap_err();
        assert_eq!(error.status, 400);
        assert_eq!(error.message, "toolNames must contain only built-in tool names");
        assert!(validate_session_tool_selection(&EntryValue::Text("read".into())).is_err());
        assert!(validate_session_tool_selection(&EntryValue::Array(vec![])).is_ok());
    }

    #[test]
    fn the_appended_payloads_and_the_hand_written_entry_match_the_source() {
        let data = session_tool_selection_data(&["read".to_string(), "bash".to_string()]);
        assert_eq!(data.version, 1);
        assert_eq!(data.tools, vec!["read", "bash"]);
        let cleared = cleared_session_tool_selection_data();
        assert_eq!(cleared.version, 1);
        assert!(cleared.cleared);

        let draft = create_session_tool_selection_entry(
            &["read".to_string()],
            "e1",
            "e0",
            "2026-01-02T03:04:05.000Z",
        );
        assert_eq!(draft.entry_type, "custom");
        assert_eq!(draft.custom_type, "pi-web:tool-selection");
        assert_eq!(draft.id, "e1");
        assert_eq!(draft.parent_id, "e0");
        assert_eq!(draft.data.tools, vec!["read"]);
        assert_eq!(TOOL_SELECTION_TYPE, "pi-web:tool-selection");
        assert_eq!(
            PRESET_FULL,
            &["bash", "read", "edit", "write", "grep", "find", "ls"]
        );
    }
}

#[cfg(test)]
mod session_tool_selection_depth_tests {
    use super::*;

    fn data(entries: Vec<(&str, EntryValue)>) -> EntryValue {
        EntryValue::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn tools(values: &[&str]) -> EntryValue {
        EntryValue::Array(values.iter().map(|value| EntryValue::Text(value.to_string())).collect())
    }

    #[test]
    fn the_version_must_be_the_number_one() {
        assert!(matches!(
            parse_tool_selection_data(Some(&data(vec![
                ("version", EntryValue::Number(1.0)),
                ("tools", tools(&["read"]))
            ]))),
            Some(ParsedToolSelection::Tools(_))
        ));
        for bad in [
            EntryValue::Text("1".into()),
            EntryValue::Number(1.5),
            EntryValue::Number(0.0),
            EntryValue::Bool(true),
        ] {
            assert_eq!(
                parse_tool_selection_data(Some(&data(vec![
                    ("version", bad),
                    ("tools", tools(&["read"]))
                ]))),
                None
            );
        }
    }

    #[test]
    fn cleared_true_wins_before_the_tools_are_read() {
        let parsed = parse_tool_selection_data(Some(&data(vec![
            ("version", EntryValue::Number(1.0)),
            ("cleared", EntryValue::Bool(true)),
            ("tools", EntryValue::Text("not an array".into())),
        ])));
        assert_eq!(parsed, Some(ParsedToolSelection::Cleared));
        // `cleared: false` falls through to the tools.
        let parsed = parse_tool_selection_data(Some(&data(vec![
            ("version", EntryValue::Number(1.0)),
            ("cleared", EntryValue::Bool(false)),
            ("tools", tools(&["bash", "read", "bash"])),
        ])));
        assert_eq!(
            parsed,
            Some(ParsedToolSelection::Tools(vec!["bash".into(), "read".into()]))
        );
    }

    #[test]
    fn one_bad_tool_invalidates_the_whole_entry() {
        for bad_tool in [
            EntryValue::Text("nope".into()),
            EntryValue::Number(1.0),
            EntryValue::Null,
        ] {
            assert_eq!(
                parse_tool_selection_data(Some(&data(vec![
                    ("version", EntryValue::Number(1.0)),
                    ("tools", EntryValue::Array(vec![
                        EntryValue::Text("read".into()),
                        bad_tool
                    ]))
                ]))),
                None
            );
        }
        // A non-object data is no selection at all.
        assert_eq!(parse_tool_selection_data(None), None);
        assert_eq!(parse_tool_selection_data(Some(&EntryValue::Array(vec![]))), None);
    }

    #[test]
    fn validation_dedupes_in_first_seen_order_and_accepts_an_empty_list() {
        let names = tools(&["bash", "read", "bash", "ls"]);
        assert_eq!(
            validate_session_tool_selection(&names).unwrap(),
            vec!["bash".to_string(), "read".to_string(), "ls".to_string()]
        );
        assert!(validate_session_tool_selection(&tools(&[])).unwrap().is_empty());
        let error = validate_session_tool_selection(&tools(&["read", "Agent"])).unwrap_err();
        assert_eq!(error.status, 400);
        assert_eq!(error.message, "toolNames must contain only built-in tool names");
    }

    #[test]
    fn only_the_exact_custom_type_with_a_custom_entry_counts() {
        let selection = |entry_type: &str, custom_type: &str, tools: &[&str]| SessionEntryRecord {
            entry_type: entry_type.into(),
            custom_type: Some(custom_type.into()),
            data: Some(data(vec![
                ("version", EntryValue::Number(1.0)),
                ("tools", tools_value(tools)),
            ])),
            message: None,
            strings: Vec::new(),
        };
        let entries = vec![
            selection("message", TOOL_SELECTION_TYPE, &["read"]),
            selection("custom", "pi-web:tool-selection-old", &["bash"]),
        ];
        assert_eq!(read_session_tool_selection(&entries), None);
        let entries = vec![selection("custom", TOOL_SELECTION_TYPE, &["bash"])];
        assert_eq!(read_session_tool_selection(&entries), Some(vec!["bash".into()]));
    }

    fn tools_value(values: &[&str]) -> EntryValue {
        EntryValue::Array(values.iter().map(|value| EntryValue::Text(value.to_string())).collect())
    }
}
