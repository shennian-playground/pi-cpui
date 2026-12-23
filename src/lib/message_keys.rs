//! Translated from pi-web lib/message-keys.ts.
use std::collections::{HashMap, HashSet};

fn live_key(anchor: Option<&str>, offset: usize) -> String {
    format!("live:{}:{offset}", anchor.unwrap_or(""))
}

pub fn message_render_keys(
    entry_ids: &[String],
    count: usize,
    aliases: &HashMap<String, String>,
) -> Vec<String> {
    let anchor = entry_ids.last().map(String::as_str);
    (0..count)
        .map(|i| match entry_ids.get(i) {
            None => live_key(anchor, i - entry_ids.len()),
            Some(id) => aliases.get(id).cloned().unwrap_or_else(|| id.clone()),
        })
        .collect()
}

/// Message identity for carry matching: role plus the field the
/// source compares (user key / custom type / timestamp).
#[derive(Clone, Debug, PartialEq)]
pub struct MessageIdentity {
    pub role: String,
    pub key: String,
}

pub fn carry_message_keys(
    prev_messages: &[MessageIdentity],
    prev_entry_ids: &[String],
    prev_aliases: &HashMap<String, String>,
    next_messages: &[MessageIdentity],
    next_entry_ids: &[String],
) -> HashMap<String, String> {
    let loaded: HashSet<&String> = next_entry_ids.iter().collect();
    let mut aliases: HashMap<String, String> = prev_aliases
        .iter()
        .filter(|(id, _)| loaded.contains(id))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let live_start = prev_entry_ids.len();
    let anchor = prev_entry_ids.last().map(String::as_str);
    let start = match anchor {
        None => 0,
        Some(a) => match next_entry_ids.iter().position(|id| id == a) {
            Some(at) => at + 1,
            None => return aliases,
        },
    };
    let mut offset = 0;
    while live_start + offset < prev_messages.len() {
        let Some(id) = next_entry_ids.get(start + offset) else { break };
        if prev_messages[live_start + offset] != next_messages[start + offset] {
            break;
        }
        aliases.insert(id.clone(), live_key(anchor, offset));
        offset += 1;
    }
    aliases
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_match_source() {
        let ids = vec!["a".to_string(), "b".to_string()];
        let keys = message_render_keys(&ids, 4, &HashMap::new());
        assert_eq!(keys, vec!["a", "b", "live:b:0", "live:b:1"]);
        let id = |role: &str, key: &str| MessageIdentity { role: role.into(), key: key.into() };
        let prev = vec![id("user", "1"), id("assistant", "2")];
        let next = prev.clone();
        let aliases = carry_message_keys(&prev, &["a".into()], &HashMap::new(), &next, &["a".into(), "b".into()]);
        assert_eq!(aliases.get("b").map(String::as_str), Some("live:a:0"));
    }
}
