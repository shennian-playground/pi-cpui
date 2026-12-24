//! Translated from pi-web app/api/sessions/[id]/entries/[entryId]/thinking/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/entries/[entryId]/thinking/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn thinking_block_index(param:Option<&str>)->Option<usize>{
    let value=param?.parse::<f64>().ok()?;
    if value.is_finite() && value.fract()==0.0 && value>=0.0 && value<=9007199254740991.0 {
        Some(value as usize)
    } else { None }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ThinkingRouteDecision { Ok, SessionNotFound, AssistantNotFound, ThinkingNotFound }
pub fn thinking_route_decision(session_found:bool,is_assistant_message:bool,is_thinking_block:bool)->ThinkingRouteDecision{
    if !session_found { ThinkingRouteDecision::SessionNotFound }
    else if !is_assistant_message { ThinkingRouteDecision::AssistantNotFound }
    else if !is_thinking_block { ThinkingRouteDecision::ThinkingNotFound }
    else { ThinkingRouteDecision::Ok }
}
#[cfg(test)]
mod api_thinking_extra_tests {
    use super::*;
    #[test]
    fn block_index_validation() {
        assert_eq!(thinking_block_index(Some("2")),Some(2));
        assert_eq!(thinking_block_index(Some("-1")),None);
        assert_eq!(thinking_block_index(None),None);
        assert_eq!(thinking_route_decision(true,true,false),ThinkingRouteDecision::ThinkingNotFound);
    }
}
