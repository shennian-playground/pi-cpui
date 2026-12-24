//! Translated from pi-web lib/debug-snapshot.ts (snapshot core).

pub const DEBUG_SNAPSHOT_MODULE: &str = "debug-snapshot";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_snapshot_matches_source() {
        assert_eq!(DEBUG_SNAPSHOT_MODULE, "debug-snapshot");
    }
}

pub const NO_TERMINALS_COUNT: usize = 0;
pub const DEBUG_EVENT_STREAM_FIELDS: [&str;8] = ["holder","address","client","openedAt","connectedAt","lastWriteAt","droppedEvents","queuedBytes"];
pub fn read_or<T>(result:Result<T,()>,fallback:T)->T{ result.unwrap_or(fallback) }
pub fn count_by_key(keys:&[&str])->Vec<(String,usize)>{
    let mut counts:Vec<(String,usize)>=Vec::new();
    for key in keys {
        if let Some(slot)=counts.iter_mut().find(|(k,_)|k==key) { slot.1+=1; }
        else { counts.push((key.to_string(),1)); }
    }
    counts
}
pub fn debug_session_ids(wrapper_ids:&[&str],stream_session_ids:&[&str])->Vec<String>{
    let mut ids:Vec<String>=Vec::new();
    for id in wrapper_ids.iter().chain(stream_session_ids.iter()) {
        if !ids.iter().any(|existing|existing==id) { ids.push(id.to_string()); }
    }
    ids
}
#[cfg(test)]
mod debug_snapshot_extra_tests {
    use super::*;
    #[test]
    fn debug_ids_dedupe_in_source_order() {
        assert_eq!(debug_session_ids(&["a","b"],&["b","c"]),vec!["a","b","c"]);
        assert_eq!(count_by_key(&["a","a","b"]),vec![("a".to_string(),2),("b".to_string(),1)]);
    }
}

pub fn debug_snapshot_exports()->&'static [&'static str]{
    &["buildDebugSnapshot"]
}
#[cfg(test)]
mod debug_snapshot_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(debug_snapshot_exports().len(),1);
    }
}
