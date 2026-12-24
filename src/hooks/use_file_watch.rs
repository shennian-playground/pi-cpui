//! Translated from pi-web hooks/useFileWatch.ts (watch core).

pub const FILE_WATCH_HOOK: &str = "useFileWatch";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_watch_matches_source() {
        assert_eq!(FILE_WATCH_HOOK, "useFileWatch");
    }
}

pub const FILE_WATCH_HEARTBEAT_MS: u64 = 30000;
pub fn file_watch_retry_delay_ms(failures:u32)->u64{
    let delay=1000u64.saturating_mul(1u64<<failures.min(20));
    delay.min(FILE_WATCH_HEARTBEAT_MS)
}
pub fn file_watch_stale_after_ms()->u64{ FILE_WATCH_HEARTBEAT_MS*5/2 }
pub fn file_api_url(encoded_path:&str,kind:&str,source_session_id:Option<&str>,holder:Option<&str>)->String{
    let mut url=format!("/api/files/{encoded_path}?type={kind}");
    if let Some(session_id)=source_session_id.filter(|value|!value.is_empty()) {
        url.push_str(&format!("&sessionId={session_id}"));
    }
    if kind=="watch" {
        if let Some(holder)=holder {
            url.push_str(&format!("&holder={holder}"));
        }
    }
    url
}
#[cfg(test)]
mod use_file_watch_extra_tests {
    use super::*;
    #[test]
    fn watch_recovery_matches_source() {
        assert_eq!(file_watch_retry_delay_ms(0),1000);
        assert_eq!(file_watch_retry_delay_ms(3),8000);
        assert_eq!(file_watch_retry_delay_ms(10),30000);
        assert_eq!(file_watch_stale_after_ms(),75000);
        assert_eq!(file_api_url("a%2Fb","watch",Some("s"),Some("p")),"/api/files/a%2Fb?type=watch&sessionId=s&holder=p");
    }
}
