//! Translated from pi-web lib/done-chime.ts (chime core).

pub const DONE_CHIME_STORAGE_KEY: &str = "pi-web:done-chimes";
pub const DONE_CHIME_SAME_EVENT_MS: u64 = 3_000;
pub const DONE_CHIME_RECORD_MS: u64 = 24 * 60 * 60 * 1000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn done_chime_matches_source() {
        assert_eq!(DONE_CHIME_SAME_EVENT_MS, 3_000);
    }
}



pub const DONE_CHIME_RECORD_MAX: usize = 200;
pub fn claim_done_chime(record:&mut Vec<(String,i64)>,session_ids:&[&str],since:i64,now:i64,has_storage:bool,storage_failed:bool)->bool{
    if session_ids.is_empty() { return false; }
    if !has_storage { return true; }
    if storage_failed { return true; }
    let unclaimed:Vec<&str>=session_ids.iter().copied().filter(|id|{
        !record.iter().any(|(key,at)|key==id && *at>=since)
    }).collect();
    if unclaimed.is_empty() { return false; }
    for id in unclaimed {
        if let Some(slot)=record.iter_mut().find(|(key,_)|key==id) { slot.1=now; }
        else { record.push((id.to_string(),now)); }
    }
    record.retain(|(_,at)|now-*at<=DONE_CHIME_RECORD_MS as i64);
    record.sort_by(|a,b|b.1.cmp(&a.1));
    record.truncate(DONE_CHIME_RECORD_MAX);
    true
}
#[cfg(test)]
mod done_chime_extra_tests {
    use super::*;
    #[test]
    fn claim_skips_already_chimed_completion() {
        let mut record=vec![("s1".to_string(),1000)];
        assert!(!claim_done_chime(&mut record,&["s1"],900,2000,true,false));
        assert!(claim_done_chime(&mut record,&["s1"],1500,2000,true,false));
        assert!(!claim_done_chime(&mut record,&[],0,2000,true,false));
        assert!(claim_done_chime(&mut record,&["s2"],0,2000,false,false));
    }
}
