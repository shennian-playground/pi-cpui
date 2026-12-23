//! Translated from pi-web lib/agent-event-wire.ts (wire core).

pub const AGENT_EVENT_HEARTBEAT_MS: u64 = 30_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_event_wire_matches_source() {
        assert_eq!(AGENT_EVENT_HEARTBEAT_MS, 30_000);
    }
}

pub const CODEMODE_SNAPSHOT_CALL_LIMIT: usize = 200;
pub fn is_nested_tool_execution_event(event_type:&str,parent_tool_call_id:Option<&str>)->bool{
    matches!(event_type,"tool_execution_start"|"tool_execution_update"|"tool_execution_end")
        && parent_tool_call_id.map(|id|!id.is_empty()).unwrap_or(false)
}
pub fn codemode_snapshot_kept_range(call_count:usize)->(usize,usize){
    if call_count<=CODEMODE_SNAPSHOT_CALL_LIMIT { (0,0) }
    else { (call_count-CODEMODE_SNAPSHOT_CALL_LIMIT,call_count-CODEMODE_SNAPSHOT_CALL_LIMIT) }
}
pub fn parallel_tool_call_ids(tool_execution:&str,calls:&[(&str,&str,Option<&str>)],stop_reason:Option<&str>)->Vec<String>{
    if tool_execution!="parallel" || matches!(stop_reason,Some("length"|"error"|"aborted")) { return Vec::new(); }
    if calls.iter().any(|(_,_,mode)|*mode==Some("sequential")) { return Vec::new(); }
    let mut ids:Vec<String>=Vec::new();
    for (id,_,_) in calls {
        if !ids.iter().any(|existing|existing==id) { ids.push(id.to_string()); }
    }
    ids
}
pub fn live_tool_execution_event_strips_result(event_type:&str,needs_early_result:bool,is_nested:bool,result_is_record:bool)->bool{
    event_type=="tool_execution_end" && !needs_early_result && !is_nested && result_is_record
}
pub fn is_system_message_event(event_type:&str,message_role:Option<&str>)->bool{
    matches!(event_type,"message_start"|"message_end") && message_role==Some("system")
}
pub fn is_event_included_in_snapshot(has_snapshot:bool,event_type:&str,same_message:bool)->bool{
    has_snapshot && matches!(event_type,"message_start"|"message_update") && same_message
}
#[cfg(test)]
mod agent_event_wire_extra_tests {
    use super::*;
    #[test]
    fn nested_and_parallel_rules_match_source() {
        assert!(is_nested_tool_execution_event("tool_execution_end",Some("p")));
        assert!(!is_nested_tool_execution_event("tool_execution_end",Some("")));
        assert_eq!(codemode_snapshot_kept_range(250),(50,50));
        assert!(parallel_tool_call_ids("parallel",&[("a","read",Some("sequential"))],None).is_empty());
        assert_eq!(parallel_tool_call_ids("parallel",&[("a","read",None)],None),vec!["a"]);
    }
}
