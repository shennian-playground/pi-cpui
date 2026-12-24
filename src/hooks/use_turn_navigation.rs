//! Translated from pi-web hooks/useTurnNavigation.ts (timing core).

pub const NAVIGATION_ACTIVE_LOCK_MS: u64 = 1600;
pub const MEASURE_THROTTLE_MS: u64 = 150;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_nav_matches_source() {
        assert_eq!(NAVIGATION_ACTIVE_LOCK_MS, 1600);
    }
}

pub fn user_preview_from_blocks(blocks:&[(&str,&str)])->String{
    blocks.iter().filter(|(kind,_)|*kind=="text").map(|(_,text)|*text).collect::<Vec<_>>().join("\n").trim().to_string()
}
pub fn count_tool_calls(role:&str,block_types:&[&str])->usize{
    if role!="assistant" { return 0; }
    block_types.iter().filter(|kind|**kind=="toolCall").count()
}
#[cfg(test)]
mod use_turn_navigation_extra_tests {
    use super::*;
    #[test]
    fn turn_rules_match_source() {
        assert_eq!(user_preview_from_blocks(&[("text"," hello "),("image","x"),("text","world")]),"hello \nworld");
        assert_eq!(count_tool_calls("assistant",&["text","toolCall","toolCall"]),2);
        assert_eq!(count_tool_calls("user",&["toolCall"]),0);
    }
}
