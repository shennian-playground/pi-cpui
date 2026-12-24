//! Translated from pi-web hooks/useNoticeQueue.ts (queue core).

pub const NOTICE_QUEUE_HOOK: &str = "useNoticeQueue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notice_queue_hook_matches_source() {
        assert_eq!(NOTICE_QUEUE_HOOK, "useNoticeQueue");
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PreparedNotice { pub id: String, pub message: String, pub notice_type: String }
pub fn prepare_notice(id:Option<&str>,generated_id:&str,message:&str,notice_type:Option<&str>)->Option<PreparedNotice>{
    let message=message.trim();
    if message.is_empty() { return None; }
    Some(PreparedNotice{
        id:id.unwrap_or(generated_id).to_string(),
        message:message.to_string(),
        notice_type:notice_type.unwrap_or("info").to_string(),
    })
}
pub fn notice_remaining_after_pause(remaining_ms:i64,started_at:Option<i64>,now:i64)->i64{
    match started_at {
        Some(started)=>(remaining_ms-(now-started)).max(0),
        None=>remaining_ms,
    }
}
pub fn notice_paused(visible_ids:&[&str],paused_id:Option<&str>)->bool{
    paused_id.map(|paused|visible_ids.contains(&paused)).unwrap_or(false)
}
#[cfg(test)]
mod use_notice_queue_extra_tests {
    use super::*;
    #[test]
    fn add_trims_and_pause_resumes_remaining() {
        assert_eq!(prepare_notice(None,"n1","  hi  ",None).unwrap().message,"hi");
        assert_eq!(prepare_notice(None,"n1","   ",None),None);
        assert_eq!(notice_remaining_after_pause(5000,Some(1000),3000),3000);
        assert_eq!(notice_remaining_after_pause(1000,Some(0),5000),0);
    }
}
