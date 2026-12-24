//! Translated from pi-web components/TranscriptNotices.tsx (notices core).

pub const TRANSCRIPT_NOTICES_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transcript_notices_matches_source() {
        assert_eq!(TRANSCRIPT_NOTICES_FONT_SIZE, 12.0);
    }
}

pub const TRANSCRIPT_NOTICE_WARNING_COLOR: &str = "var(--warning)";
pub fn transcript_notice_key(kind:&str,model_changed:bool,idle_minutes:Option<u64>,source:Option<&str>,provider:Option<&str>,count:u64)->&'static str{
    match kind {
        "cache_miss"=>{
            if model_changed {"transcriptNotice.cacheMissModelSwitch"}
            else if idle_minutes.is_some() {"transcriptNotice.cacheMissIdle"}
            else {"transcriptNotice.cacheMiss"}
        }
        "cache_warm"=>"transcriptNotice.cacheWarmed",
        "summary_cost"=>if source==Some("compaction") {"transcriptNotice.compactionCost"} else {"transcriptNotice.branchSummaryCost"},
        "reasoning_dropped"=>{
            match (provider==Some("openai"),count==1) {
                (true,true)=>"transcriptNotice.reasoningItemsDroppedOne",
                (true,false)=>"transcriptNotice.reasoningItemsDropped",
                (false,true)=>"transcriptNotice.thinkingDroppedOne",
                (false,false)=>"transcriptNotice.thinkingDropped",
            }
        }
        _=>"",
    }
}
pub fn transcript_notice_shown(kind:&str,source:Option<&str>)->bool{
    !(kind=="summary_cost" && source==Some("compaction"))
}
pub fn transcript_notice_warning(kind:&str)->bool{ kind!="cache_warm" }
#[cfg(test)]
mod transcript_notices_comp_extra_tests {
    use super::*;
    #[test]
    fn notice_keys_match_source() {
        assert_eq!(transcript_notice_key("cache_miss",true,Some(5),None,None,0),"transcriptNotice.cacheMissModelSwitch");
        assert_eq!(transcript_notice_key("reasoning_dropped",false,None,None,Some("openai"),1),"transcriptNotice.reasoningItemsDroppedOne");
        assert!(!transcript_notice_shown("summary_cost",Some("compaction")));
        assert!(!transcript_notice_warning("cache_warm"));
    }
}
