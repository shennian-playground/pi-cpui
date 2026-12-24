//! Translated from pi-web lib/message-keys.ts.
//!
//! React keys of the chat's messages: a loaded message is keyed by its entry
//! id; a live one by its place after the last loaded entry; aliases carry the
//! live keys to the entry ids once the read lands.

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyMessage {
    pub role: String,
    pub timestamp: Option<String>,
    pub custom_type: Option<String>,
    /// `userMessageKey()` from lib/prompt-recovery.
    pub user_key: Option<String>,
}

fn live_key(anchor: Option<&str>, offset: i64) -> String {
    format!("live:{}:{offset}", anchor.unwrap_or(""))
}

/// `messageRenderKeys`: loaded ids (aliased), live places after the anchor.
pub fn message_render_keys(
    entry_ids: &[String],
    count: usize,
    aliases: &HashMap<String, String>,
) -> Vec<String> {
    let anchor = entry_ids.last().map(String::as_str);
    let mut keys = Vec::with_capacity(count);
    for index in 0..count {
        let id = entry_ids.get(index);
        match id {
            Some(id) => keys.push(aliases.get(id).cloned().unwrap_or_else(|| id.clone())),
            None => keys.push(live_key(anchor, index as i64 - entry_ids.len() as i64)),
        }
    }
    keys
}

/// `sameMessage`: role, then user key / custom type / timestamp.
pub fn same_message(live: &KeyMessage, loaded: &KeyMessage) -> bool {
    if live.role != loaded.role {
        return false;
    }
    match live.role.as_str() {
        "user" => live.user_key == loaded.user_key,
        "custom" => live.custom_type == loaded.custom_type,
        _ => live.timestamp == loaded.timestamp,
    }
}

/// `carryMessageKeys`: keep aliases whose ids remain loaded, then alias each
/// live message that lines up with the entries after its anchor.
pub fn carry_message_keys(
    previous_messages: &[KeyMessage],
    previous_entry_ids: &[String],
    previous_aliases: &HashMap<String, String>,
    next_messages: &[KeyMessage],
    next_entry_ids: &[String],
) -> HashMap<String, String> {
    let loaded: HashSet<&String> = next_entry_ids.iter().collect();
    let mut aliases: HashMap<String, String> = previous_aliases
        .iter()
        .filter(|(id, _)| loaded.contains(id))
        .map(|(id, key)| (id.clone(), key.clone()))
        .collect();
    let live_start = previous_entry_ids.len();
    let anchor = previous_entry_ids.last().map(String::as_str);
    let start = match anchor {
        None => 0,
        Some(anchor) => next_entry_ids.iter().position(|id| id == anchor).map(|index| index + 1).unwrap_or(0),
    };
    if start == 0 && anchor.is_some() {
        return aliases;
    }
    let mut offset = 0usize;
    while live_start + offset < previous_messages.len() {
        let Some(id) = next_entry_ids.get(start + offset) else {
            break;
        };
        let Some(loaded_message) = next_messages.get(start + offset) else {
            break;
        };
        if !same_message(&previous_messages[live_start + offset], loaded_message) {
            break;
        }
        aliases.insert(id.clone(), live_key(anchor, offset as i64));
        offset += 1;
    }
    aliases
}

/// A user message a run delivered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveredUserMessage {
    pub timestamp: Option<String>,
    pub message_indexes: Vec<usize>,
}

/// `withLiveUserEntryId`: an event naming the delivered message gives its
/// entry id to every message the chat shows for it.
pub fn with_live_user_entry_id(
    ids: &HashMap<usize, String>,
    delivered: Option<&DeliveredUserMessage>,
    event_type: &str,
    entry_id: Option<&str>,
    timestamp: Option<&str>,
) -> HashMap<usize, String> {
    let Some(delivered) = delivered else {
        return ids.clone();
    };
    let Some(entry_id) = entry_id else {
        return ids.clone();
    };
    if timestamp != delivered.timestamp.as_deref() {
        return ids.clone();
    }
    let _ = event_type;
    let mut next = ids.clone();
    for index in &delivered.message_indexes {
        next.insert(*index, entry_id.to_string());
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: &str, timestamp: &str) -> KeyMessage {
        KeyMessage { role: role.into(), timestamp: Some(timestamp.into()), custom_type: None, user_key: None }
    }

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn render_keys_use_ids_and_live_places() {
        let keys = message_render_keys(&ids(&["e0", "e1"]), 4, &HashMap::new());
        assert_eq!(keys, vec!["e0", "e1", "live:e1:-2", "live:e1:-1"]);
        let mut aliases = HashMap::new();
        aliases.insert("e0".to_string(), "live:old:0".to_string());
        assert_eq!(message_render_keys(&ids(&["e0"]), 1, &aliases)[0], "live:old:0");
        assert_eq!(message_render_keys(&[], 1, &HashMap::new())[0], "live::-1");
    }

    #[test]
    fn messages_compare_by_role_and_identity_field() {
        assert!(same_message(&message("assistant", "t"), &message("assistant", "t")));
        assert!(!same_message(&message("assistant", "t"), &message("assistant", "u")));
        assert!(!same_message(&message("user", "t"), &message("assistant", "t")));
        let mut live_user = message("user", "t");
        live_user.user_key = Some("a".into());
        let mut loaded_user = message("user", "u");
        loaded_user.user_key = Some("a".into());
        assert!(same_message(&live_user, &loaded_user));
        let mut live_custom = message("custom", "t");
        live_custom.custom_type = Some("notice".into());
        let mut loaded_custom = message("custom", "u");
        loaded_custom.custom_type = Some("notice".into());
        assert!(same_message(&live_custom, &loaded_custom));
    }

    #[test]
    fn aliases_follow_live_messages_after_the_anchor() {
        let previous_ids = ids(&["e0"]);
        let previous_messages = vec![message("assistant", "t0"), message("assistant", "t1"), message("assistant", "t2")];
        let next_ids = ids(&["e0", "e1", "e2"]);
        let next_messages = vec![message("assistant", "t0"), message("assistant", "t1"), message("assistant", "t2")];
        let aliases = carry_message_keys(&previous_messages, &previous_ids, &HashMap::new(), &next_messages, &next_ids);
        assert_eq!(aliases.get("e1").map(String::as_str), Some("live:e0:0"));
        assert_eq!(aliases.get("e2").map(String::as_str), Some("live:e0:1"));
    }

    #[test]
    fn aliases_stop_at_the_first_mismatch() {
        let previous_messages = vec![message("assistant", "t0"), message("assistant", "x"), message("assistant", "y")];
        let next_messages = vec![message("assistant", "t0"), message("assistant", "nope"), message("assistant", "y")];
        let aliases = carry_message_keys(
            &previous_messages,
            &ids(&["e0"]),
            &HashMap::new(),
            &next_messages,
            &ids(&["e0", "e1", "e2"]),
        );
        assert!(aliases.is_empty());
    }

    #[test]
    fn aliases_are_dropped_when_their_entry_is_not_loaded() {
        let mut previous = HashMap::new();
        previous.insert("gone".to_string(), "live::0".to_string());
        let aliases = carry_message_keys(&[], &[], &previous, &[], &ids(&["e0"]));
        assert!(!aliases.contains_key("gone"));
    }

    #[test]
    fn delivered_events_name_the_messages() {
        let delivered = DeliveredUserMessage { timestamp: Some("t".into()), message_indexes: vec![1, 2] };
        let ids = HashMap::new();
        let next = with_live_user_entry_id(&ids, Some(&delivered), "user_message_entry", Some("e"), Some("t"));
        assert_eq!(next.get(&1).map(String::as_str), Some("e"));
        assert_eq!(next.get(&2).map(String::as_str), Some("e"));
        assert!(with_live_user_entry_id(&ids, Some(&delivered), "x", Some("e"), Some("other")).is_empty());
        assert!(with_live_user_entry_id(&ids, Some(&delivered), "x", None, Some("t")).is_empty());
        assert!(with_live_user_entry_id(&ids, None, "x", Some("e"), Some("t")).is_empty());
    }
}
