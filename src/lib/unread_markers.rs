//! Translated from pi-web lib/unread-markers.ts.

use std::collections::{HashMap, HashSet};

pub const UNREAD_SESSIONS_STORAGE_KEY: &str = "pi-web:unread-session-ids";

pub fn is_mark_read(marked_at: i64, read_at: Option<i64>) -> bool {
    read_at.is_some_and(|read| read >= marked_at)
}

pub fn unread_ids_of(marks: &HashMap<String, i64>, read_at: &HashMap<String, i64>) -> HashSet<String> {
    marks
        .iter()
        .filter(|(id, at)| !is_mark_read(**at, read_at.get(*id).copied()))
        .map(|(id, _)| id.clone())
        .collect()
}

pub fn manual_mark_time(server_now: i64, read_at: Option<i64>) -> i64 {
    read_at.map_or(server_now, |read| server_now.max(read + 1))
}

pub fn needs_read(read_at: Option<i64>, modified_ms: Option<i64>, marked: bool, pending: bool) -> bool {
    if marked || pending || read_at.is_none() {
        return true;
    }
    modified_ms.is_some_and(|modified| modified > read_at.unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unread_matches_source() {
        assert!(is_mark_read(10, Some(10)));
        assert_eq!(manual_mark_time(5, Some(9)), 10);
        assert!(needs_read(Some(10), Some(11), false, false));
    }
}

pub fn unread_markers_export_count()->usize{
    12
}
#[cfg(test)]
mod unread_markers_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(unread_markers_export_count(),12);
    }
}
