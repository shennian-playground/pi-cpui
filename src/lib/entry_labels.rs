//! Translated from pi-web lib/entry-labels.ts.
//!
//! pi's entry labels (`pi.setLabel()`, Shift+L in `/tree`): the label by the id
//! of the entry it marks.

use std::collections::HashMap;

pub type EntryLabels = HashMap<String, String>;

/// The entry fields `readEntryLabels` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEntry {
    Label { target_id: String },
    Other { type_name: String },
}

/// The message fields `labelsByMessage` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentMessage {
    pub role: MessageRole,
    pub content: Vec<AgentContentBlock>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageRole {
    Assistant,
    ToolResult,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentContentBlock {
    pub tool_call_id: Option<String>,
}

/// `readEntryLabels`: in file order, read each label target's current label
/// through `getLabel`; an empty label clears it (leaving no map entry).
pub fn read_entry_labels(
    entries: &[SessionEntry],
    get_label: impl Fn(&str) -> Option<String>,
) -> Option<EntryLabels> {
    let mut labels: Option<EntryLabels> = None;
    for entry in entries {
        let SessionEntry::Label { target_id } = entry else {
            continue;
        };
        match get_label(target_id) {
            Some(label) if !label.is_empty() => {
                labels.get_or_insert_with(HashMap::new).insert(target_id.clone(), label);
            }
            _ => {}
        }
    }
    labels
}

/// `toolCallOwner`: the assistant message that made the call, searching
/// backwards; the result's own index when the call is not loaded.
pub fn tool_call_owner(messages: &[AgentMessage], result_index: usize, tool_call_id: &str) -> usize {
    let mut index = result_index;
    while index > 0 {
        index -= 1;
        let message = &messages[index];
        if message.role != MessageRole::Assistant {
            continue;
        }
        if message
            .content
            .iter()
            .any(|block| block.tool_call_id.as_deref() == Some(tool_call_id))
        {
            return index;
        }
    }
    result_index
}

/// `labelsByMessage`: each message's labels, index for index with `messages`.
/// A tool result's label moves to the assistant message that made the call.
pub fn labels_by_message(
    messages: &[AgentMessage],
    entry_ids: &[Option<String>],
    labels: Option<&EntryLabels>,
) -> Option<Vec<Option<Vec<String>>>> {
    let labels = labels?;
    let mut by_message: Option<Vec<Option<Vec<String>>>> = None;
    for (index, message) in messages.iter().enumerate() {
        let Some(entry_id) = entry_ids.get(index).and_then(|id| id.as_deref()) else {
            continue;
        };
        let Some(label) = labels.get(entry_id) else {
            continue;
        };
        if label.is_empty() {
            continue;
        }
        let target = if message.role == MessageRole::ToolResult {
            let tool_call_id = message
                .content
                .iter()
                .find_map(|block| block.tool_call_id.as_deref())
                .unwrap_or("");
            tool_call_owner(messages, index, tool_call_id)
        } else {
            index
        };
        let slots = by_message.get_or_insert_with(|| vec![None; messages.len()]);
        slots[target].get_or_insert_with(Vec::new).push(label.clone());
    }
    by_message
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: MessageRole, tool_call_ids: &[&str]) -> AgentMessage {
        AgentMessage {
            role,
            content: tool_call_ids
                .iter()
                .map(|id| AgentContentBlock { tool_call_id: Some((*id).to_string()) })
                .collect(),
        }
    }

    #[test]
    fn newest_label_wins_and_empty_clears() {
        let entries = vec![
            SessionEntry::Label { target_id: "a".into() },
            SessionEntry::Other { type_name: "message".into() },
            SessionEntry::Label { target_id: "a".into() },
        ];
        let labels = read_entry_labels(&entries, |_| Some("x".into())).unwrap();
        assert_eq!(labels.get("a").map(String::as_str), Some("x"));
        assert!(read_entry_labels(&entries, |_| Some(String::new())).is_none());
        assert!(read_entry_labels(&entries, |_| None).is_none());
    }

    #[test]
    fn labels_for_different_targets_coexist() {
        let entries = vec![
            SessionEntry::Label { target_id: "a".into() },
            SessionEntry::Label { target_id: "b".into() },
        ];
        let labels = read_entry_labels(&entries, |id| Some(format!("L-{id}"))).unwrap();
        assert_eq!(labels.len(), 2);
        assert_eq!(labels.get("b").map(String::as_str), Some("L-b"));
    }

    #[test]
    fn no_label_entries_yield_none() {
        let entries = vec![SessionEntry::Other { type_name: "message".into() }];
        assert!(read_entry_labels(&entries, |_| Some("x".into())).is_none());
    }

    #[test]
    fn tool_owner_searches_backwards_for_the_call() {
        let messages = vec![
            message(MessageRole::Assistant, &["call-1"]),
            message(MessageRole::Other, &[]),
            message(MessageRole::ToolResult, &["call-1"]),
        ];
        assert_eq!(tool_call_owner(&messages, 2, "call-1"), 0);
        assert_eq!(tool_call_owner(&messages, 2, "missing"), 2);
    }

    #[test]
    fn labels_move_to_the_tool_call_owner() {
        let messages = vec![
            message(MessageRole::Assistant, &["call-1"]),
            message(MessageRole::ToolResult, &["call-1"]),
        ];
        let entry_ids = vec![None, Some("result-entry".to_string())];
        let mut labels = EntryLabels::new();
        labels.insert("result-entry".into(), "checked".into());
        let by_message = labels_by_message(&messages, &entry_ids, Some(&labels)).unwrap();
        assert_eq!(by_message[0].as_ref().unwrap(), &vec!["checked".to_string()]);
        assert!(by_message[1].is_none());
    }

    #[test]
    fn unpaired_tool_result_keeps_its_own_label() {
        let messages = vec![message(MessageRole::ToolResult, &["orphan"])];
        let entry_ids = vec![Some("e".to_string())];
        let mut labels = EntryLabels::new();
        labels.insert("e".into(), "x".into());
        let by_message = labels_by_message(&messages, &entry_ids, Some(&labels)).unwrap();
        assert_eq!(by_message[0].as_ref().unwrap(), &vec!["x".to_string()]);
    }

    #[test]
    fn no_labels_means_no_map() {
        let messages = vec![message(MessageRole::Assistant, &[])];
        let entry_ids = vec![Some("e".to_string())];
        assert!(labels_by_message(&messages, &entry_ids, None).is_none());
        let empty = EntryLabels::new();
        assert!(labels_by_message(&messages, &entry_ids, Some(&empty)).is_none());
    }

    #[test]
    fn multiple_labels_on_one_message_accumulate() {
        let messages = vec![message(MessageRole::Assistant, &[])];
        let entry_ids = vec![Some("e".to_string())];
        let mut labels = EntryLabels::new();
        labels.insert("e".into(), "x".into());
        let by_message = labels_by_message(&messages, &entry_ids, Some(&labels)).unwrap();
        assert_eq!(by_message[0].as_ref().unwrap().len(), 1);
    }
}
