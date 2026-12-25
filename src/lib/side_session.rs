//! Translated from pi-web lib/side-session.ts, function by function.
//!
//! Side chats (ADR 0007): a focused detour beside the main chat. A side chat is a
//! normal session forked from a parent's active tip (`createSideSession()` in
//! `lib/session-fork.ts`) with three differences, all decided here: a
//! `pi-web:side` entry hides it in its parent's family, and a hidden message marks
//! where the inherited history ends. Its request sends the parent's full tool list
//! (so its prompt prefix matches the parent's and reuses the parent's cache) but
//! runs only the parent's read-mostly built-in tools, enforced at call time by the
//! policy extension in `lib/side-tool-policy.ts`.

use crate::lib::session_family::SIDE_BOUNDARY_MESSAGE_TYPE;
use crate::lib::session_file_references_core::EntryValue;

/// `SIDE_META_TYPE`.
pub const SIDE_META_TYPE: &str = "pi-web:side";

/// The tools a side chat may run of its parent's. Its request still names the
/// parent's full loadout (`sideRequestToolNames`) to keep the prompt cache warm;
/// the policy extension in `lib/side-tool-policy.ts` blocks calls to the rest.
pub const SIDE_TOOLS: &[&str] = &["read", "bash", "powershell", "grep", "find", "ls"];

/// Code mode runs in a side chat when its parent ran it.
pub const CODEMODE_TOOL: &str = "codemode";

/// What pi's default tools leave when a parent recorded no tools (older
/// transcripts).
pub const SIDE_FALLBACK_TOOLS: &[&str] = &["read", "bash"];

/// `SIDE_BOUNDARY_TEXT`: what the model reads at the end of the inherited history.
/// pi sends a custom message as a user turn, on every provider, at its place in the
/// conversation: a system prompt cannot say where a side chat starts on a model
/// that folds updates into the head. So it has to say it is not the user speaking.
pub const SIDE_BOUNDARY_TEXT: &str = "[Side chat] This is a note from the app, not from the user. Everything above is inherited from a parent session as background, frozen when this side chat started. It is not your current task, and work left unfinished in it is not yours to continue. Only messages after this note are active.";

/// A session entry as these rules read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SideSessionEntry {
    pub entry_type: String,
    pub custom_type: Option<String>,
    pub data: Option<EntryValue>,
    pub content: Option<String>,
    pub display: Option<bool>,
    pub id: String,
    pub parent_id: Option<String>,
    pub timestamp: Option<String>,
}

/// `SideMetadata`: `{ version: 1, parentSessionId, createdAt }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideMetadata {
    pub parent_session_id: String,
    pub created_at: String,
}

/// `sideBoundaryText()`: the note, naming the tools the side chat runs. The request
/// carries the parent's full tool list, so the model sees tools that are not
/// available here; the note says which run.
pub fn side_boundary_text(permitted_tools: &[String]) -> String {
    if permitted_tools.is_empty() {
        return SIDE_BOUNDARY_TEXT.to_string();
    }
    let scripts = if permitted_tools.iter().any(|name| name == CODEMODE_TOOL) {
        ", from codemode scripts too,"
    } else {
        ""
    };
    format!(
        "{} Your tool list also includes the parent session's tools; in this side chat only {} run, and calls to the others{} are rejected.",
        SIDE_BOUNDARY_TEXT,
        permitted_tools.join(", "),
        scripts
    )
}

/// `readSideMetadata()`: the side metadata entry's data, when it is one this build
/// understands.
pub fn read_side_metadata(entries: &[SideSessionEntry]) -> Option<SideMetadata> {
    let entry = entries.iter().find(|item| {
        item.entry_type == "custom" && item.custom_type.as_deref() == Some(SIDE_META_TYPE)
    })?;
    let EntryValue::Object(fields) = entry.data.as_ref()? else {
        return None;
    };
    let field = |key: &str| {
        fields
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    };
    match field("version") {
        Some(EntryValue::Number(version)) if *version == 1.0 => {}
        _ => return None,
    }
    let Some(EntryValue::Text(parent)) = field("parentSessionId") else {
        return None;
    };
    let Some(EntryValue::Text(created_at)) = field("createdAt") else {
        return None;
    };
    Some(SideMetadata {
        parent_session_id: parent.clone(),
        created_at: created_at.clone(),
    })
}

/// `readSideRelation()`: a side chat's parent, from its metadata entry; `None` when
/// the entries hold none.
pub fn read_side_relation(entries: &[SideSessionEntry]) -> Option<String> {
    read_side_metadata(entries).map(|data| data.parent_session_id)
}

/// `hasSideMetadata()`: whether any entry is a side metadata entry, valid or not —
/// a broken one must never reopen with full tools.
pub fn has_side_metadata(entries: &[SideSessionEntry]) -> bool {
    entries.iter().any(|entry| {
        entry.entry_type == "custom" && entry.custom_type.as_deref() == Some(SIDE_META_TYPE)
    })
}

/// `createSideMetadataEntry()`: the metadata entry a new side chat carries, to be
/// written directly after its header.
pub fn create_side_metadata_entry(
    parent_session_id: &str,
    id: &str,
    parent_id: Option<&str>,
    timestamp: &str,
) -> SideSessionEntry {
    SideSessionEntry {
        entry_type: "custom".into(),
        custom_type: Some(SIDE_META_TYPE.into()),
        data: Some(EntryValue::Object(vec![
            ("version".into(), EntryValue::Number(1.0)),
            (
                "parentSessionId".into(),
                EntryValue::Text(parent_session_id.to_string()),
            ),
            ("createdAt".into(), EntryValue::Text(timestamp.to_string())),
        ])),
        content: None,
        display: None,
        id: id.to_string(),
        parent_id: parent_id.map(str::to_string),
        timestamp: Some(timestamp.to_string()),
    }
}

/// `createSideBoundaryEntry()`: the hidden message a new side chat ends its
/// inherited history with.
pub fn create_side_boundary_entry(
    id: &str,
    parent_id: &str,
    permitted_tools: &[String],
    timestamp: &str,
) -> SideSessionEntry {
    SideSessionEntry {
        entry_type: "custom_message".into(),
        custom_type: Some(SIDE_BOUNDARY_MESSAGE_TYPE.into()),
        data: None,
        content: Some(side_boundary_text(permitted_tools)),
        display: Some(false),
        id: id.to_string(),
        parent_id: Some(parent_id.to_string()),
        timestamp: Some(timestamp.to_string()),
    }
}

/// `sideOwnEntries()`: the entries a side chat added itself — inherited ones are
/// older than its creation. Usage is counted on these, or the parent's would count
/// twice.
pub fn side_own_entries(entries: &[SideSessionEntry]) -> Vec<SideSessionEntry> {
    let created_at = read_side_metadata(entries).map(|data| data.created_at);
    match created_at {
        Some(created_at) => entries
            .iter()
            .filter(|entry| entry.timestamp.as_deref().unwrap_or("") > created_at.as_str())
            .cloned()
            .collect(),
        None => entries.to_vec(),
    }
}

/// `getCurrentTools()`: the tool names a system message records.
// TODO(untranslated): getCurrentTools — it parses the tool declarations out of the
// SDK's system message. The host passes the names it found (`recorded`).
pub fn side_request_tool_names(
    pinned: Option<&[String]>,
    recorded: Option<&[String]>,
) -> Option<Vec<String>> {
    match recorded {
        Some(recorded) => Some(recorded.to_vec()),
        None => pinned.map(<[String]>::to_vec),
    }
}

/// `sideExecutableToolNames()`: the tools a side chat may run of that loadout — it,
/// cut down to `SIDE_TOOLS`, and `codemode` when the parent's recorded loadout has
/// it and its scripts have one of those to call. The policy extension enforces this
/// at call time, scripts' calls included. Never more than the parent had, so a
/// Read-only parent stays without a shell.
pub fn side_executable_tool_names(
    pinned: Option<&[String]>,
    recorded: Option<&[String]>,
) -> Vec<String> {
    let fallback: Vec<String> = SIDE_FALLBACK_TOOLS.iter().map(|name| name.to_string()).collect();
    let source: Vec<String> = pinned
        .map(<[String]>::to_vec)
        .or_else(|| recorded.map(<[String]>::to_vec))
        .unwrap_or(fallback);
    let runnable: Vec<String> = source
        .into_iter()
        .filter(|name| SIDE_TOOLS.contains(&name.as_str()))
        .collect();
    let codemode_recorded = recorded.is_some_and(|recorded| {
        recorded
            .iter()
            .any(|name| name == CODEMODE_TOOL)
    });
    if !runnable.is_empty() && codemode_recorded {
        let mut with_codemode = runnable;
        with_codemode.push(CODEMODE_TOOL.to_string());
        with_codemode
    } else {
        runnable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn metadata_entry(parent: &str, created_at: &str) -> SideSessionEntry {
        create_side_metadata_entry(parent, "e1", None, created_at)
    }

    #[test]
    fn the_boundary_text_names_the_tools_that_run() {
        assert_eq!(side_boundary_text(&[]), SIDE_BOUNDARY_TEXT);
        let text = side_boundary_text(&names(&["read", "grep"]));
        assert!(text.starts_with(SIDE_BOUNDARY_TEXT));
        assert!(text.contains("only read, grep run, and calls to the others are rejected."));
        let with_codemode = side_boundary_text(&names(&["read", "codemode"]));
        assert!(with_codemode.contains(
            "and calls to the others, from codemode scripts too, are rejected."
        ));
    }

    #[test]
    fn the_metadata_names_the_parent_and_when_the_chat_started() {
        let entries = vec![metadata_entry("root", "2026-01-02T03:04:05.000Z")];
        let metadata = read_side_metadata(&entries).unwrap();
        assert_eq!(metadata.parent_session_id, "root");
        assert_eq!(metadata.created_at, "2026-01-02T03:04:05.000Z");
        assert_eq!(read_side_relation(&entries).as_deref(), Some("root"));
        assert!(has_side_metadata(&entries));
    }

    #[test]
    fn a_broken_metadata_entry_still_hides_the_session() {
        let broken = SideSessionEntry {
            entry_type: "custom".into(),
            custom_type: Some(SIDE_META_TYPE.into()),
            data: Some(EntryValue::Object(vec![(
                "version".into(),
                EntryValue::Number(2.0),
            )])),
            ..Default::default()
        };
        assert_eq!(read_side_relation(&[broken.clone()]), None);
        assert!(has_side_metadata(&[broken]));
        assert!(!has_side_metadata(&[]));
    }

    #[test]
    fn the_boundary_entry_is_hidden() {
        let entry = create_side_boundary_entry("e2", "e1", &names(&["read"]), "2026-01-02T03:04:05.000Z");
        assert_eq!(entry.entry_type, "custom_message");
        assert_eq!(entry.custom_type.as_deref(), Some("pi-web:side-boundary"));
        assert_eq!(entry.display, Some(false));
        assert_eq!(entry.parent_id.as_deref(), Some("e1"));
        assert!(entry.content.unwrap().contains("only read run"));
    }

    #[test]
    fn only_the_side_chats_own_entries_count() {
        let entries = vec![
            SideSessionEntry {
                timestamp: Some("2026-01-01T00:00:00.000Z".into()),
                ..Default::default()
            },
            metadata_entry("root", "2026-01-02T03:04:05.000Z"),
            SideSessionEntry {
                timestamp: Some("2026-01-02T03:04:06.000Z".into()),
                ..Default::default()
            },
        ];
        let own = side_own_entries(&entries);
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].timestamp.as_deref(), Some("2026-01-02T03:04:06.000Z"));
        // No metadata: every entry counts.
        let plain = vec![SideSessionEntry::default()];
        assert_eq!(side_own_entries(&plain).len(), 1);
    }

    #[test]
    fn the_recorded_loadout_wins_over_a_pin() {
        assert_eq!(
            side_request_tool_names(Some(&names(&["read"])), Some(&names(&["bash", "read"]))),
            Some(names(&["bash", "read"]))
        );
        assert_eq!(
            side_request_tool_names(Some(&names(&["read"])), None),
            Some(names(&["read"]))
        );
        assert_eq!(side_request_tool_names(None, None), None);
    }

    #[test]
    fn executable_tools_are_cut_down_to_the_side_list() {
        assert_eq!(
            side_executable_tool_names(Some(&names(&["read", "bash", "edit", "grep"])), None),
            names(&["read", "bash", "grep"])
        );
        // A Read-only pin keeps no shell.
        assert_eq!(
            side_executable_tool_names(Some(&names(&["read", "grep"])), None),
            names(&["read", "grep"])
        );
        // codemode joins only when the parent recorded it.
        assert_eq!(
            side_executable_tool_names(Some(&names(&["read"])), Some(&names(&["read", "codemode"]))),
            names(&["read", "codemode"])
        );
        // Nothing recorded or pinned: pi's fallback tools.
        assert_eq!(side_executable_tool_names(None, None), names(&["read", "bash"]));
        assert_eq!(
            side_executable_tool_names(Some(&names(&["edit"])), None),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_constants_match_the_source() {
        assert_eq!(SIDE_META_TYPE, "pi-web:side");
        assert_eq!(
            SIDE_TOOLS,
            &["read", "bash", "powershell", "grep", "find", "ls"]
        );
        assert_eq!(SIDE_FALLBACK_TOOLS, &["read", "bash"]);
        assert!(SIDE_BOUNDARY_TEXT.starts_with("[Side chat] This is a note from the app"));
    }
}

#[cfg(test)]
mod side_session_depth_tests {
    use super::*;

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn text_entry(timestamp: &str, entry_type: &str) -> SideSessionEntry {
        SideSessionEntry {
            entry_type: entry_type.into(),
            timestamp: Some(timestamp.into()),
            ..Default::default()
        }
    }

    #[test]
    fn the_boundary_text_names_codemode_scripts_only_when_codemode_runs() {
        let text = side_boundary_text(&names(&["read"]));
        assert!(text.contains("only read run"));
        assert!(!text.contains("from codemode scripts too"));
        let text = side_boundary_text(&names(&["read", "codemode"]));
        assert!(text.contains("only read, codemode run"));
        assert!(text.contains("from codemode scripts too"));
        // No permitted tools shows the bare note.
        assert_eq!(side_boundary_text(&[]), SIDE_BOUNDARY_TEXT);
    }

    #[test]
    fn a_side_chat_owns_only_entries_after_its_creation() {
        let mut meta = create_side_metadata_entry("parent", "m", None, "2024-01-02T00:00:00.000Z");
        meta.entry_type = "custom".into();
        meta.custom_type = Some(SIDE_META_TYPE.into());
        let entries = vec![
            text_entry("2024-01-01T00:00:00.000Z", "message"),
            meta,
            text_entry("2024-01-02T00:00:00.000Z", "message"),
            text_entry("2024-01-03T00:00:00.000Z", "message"),
        ];
        let own = side_own_entries(&entries);
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].timestamp.as_deref(), Some("2024-01-03T00:00:00.000Z"));
        // Without metadata every entry is the chat's own.
        let plain = vec![text_entry("2024-01-01T00:00:00.000Z", "message")];
        assert_eq!(side_own_entries(&plain).len(), 1);
    }

    #[test]
    fn the_metadata_must_be_version_one_and_complete() {
        let entry = |data: EntryValue| SideSessionEntry {
            entry_type: "custom".into(),
            custom_type: Some(SIDE_META_TYPE.into()),
            data: Some(data),
            ..Default::default()
        };
        let good = EntryValue::Object(vec![
            ("version".into(), EntryValue::Number(1.0)),
            ("parentSessionId".into(), EntryValue::Text("p".into())),
            ("createdAt".into(), EntryValue::Text("c".into())),
        ]);
        assert_eq!(
            read_side_metadata(&[entry(good)]).unwrap(),
            SideMetadata { parent_session_id: "p".into(), created_at: "c".into() }
        );
        for bad in [
            EntryValue::Object(vec![
                ("version".into(), EntryValue::Number(2.0)),
                ("parentSessionId".into(), EntryValue::Text("p".into())),
                ("createdAt".into(), EntryValue::Text("c".into())),
            ]),
            EntryValue::Object(vec![
                ("version".into(), EntryValue::Number(1.0)),
                ("createdAt".into(), EntryValue::Text("c".into())),
            ]),
            EntryValue::Object(vec![
                ("version".into(), EntryValue::Number(1.0)),
                ("parentSessionId".into(), EntryValue::Text("p".into())),
            ]),
            EntryValue::Array(vec![]),
        ] {
            assert_eq!(read_side_metadata(&[entry(bad)]), None);
        }
    }

    #[test]
    fn the_request_keeps_the_recorded_loadout_and_the_pin_decides_what_runs() {
        let pinned = names(&["read", "bash"]);
        let recorded = names(&["read", "bash", "edit", "codemode"]);
        // The request names the recorded list verbatim.
        assert_eq!(
            side_request_tool_names(Some(&pinned), Some(&recorded)),
            Some(recorded.clone())
        );
        // The pin wins for what runs, cut to SIDE_TOOLS + codemode.
        assert_eq!(
            side_executable_tool_names(Some(&pinned), Some(&recorded)),
            names(&["read", "bash", "codemode"])
        );
        // No pin: the recorded list, cut down; codemode only when recorded.
        assert_eq!(
            side_executable_tool_names(None, Some(&recorded)),
            names(&["read", "bash", "codemode"])
        );
        // Nothing recorded nor pinned: pi's fallback.
        assert_eq!(side_executable_tool_names(None, None), names(&["read", "bash"]));
        // A pin with nothing runnable leaves codemode out too.
        assert!(side_executable_tool_names(Some(&names(&["edit"])), Some(&recorded)).is_empty());
    }
}
