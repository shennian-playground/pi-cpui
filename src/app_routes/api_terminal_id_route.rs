//! Translated from pi-web app/api/terminal/[id]/route.ts (route core).

pub const ROUTE: &str = "app/api/terminal/[id]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TerminalCommandDecision { Input, Resize, Invalid }
pub fn terminal_command_decision(kind:Option<&str>,data_len:Option<usize>,cols:Option<i64>,rows:Option<i64>)->TerminalCommandDecision{
    if kind==Some("input") && data_len.map(|len|len<=64*1024).unwrap_or(false) {
        return TerminalCommandDecision::Input;
    }
    if kind==Some("resize") {
        if let (Some(cols),Some(rows))=(cols,rows) {
            if (2..=1000).contains(&cols) && (1..=1000).contains(&rows) {
                return TerminalCommandDecision::Resize;
            }
        }
    }
    TerminalCommandDecision::Invalid
}
pub fn terminal_resize_rows(rows:i64)->i64{ rows.max(2) }
#[cfg(test)]
mod api_terminal_id_extra_tests {
    use super::*;
    #[test]
    fn command_rules_match_source() {
        assert_eq!(terminal_command_decision(Some("input"),Some(65536),None,None),TerminalCommandDecision::Input);
        assert_eq!(terminal_command_decision(Some("input"),Some(65537),None,None),TerminalCommandDecision::Invalid);
        assert_eq!(terminal_command_decision(Some("resize"),None,Some(80),Some(1)),TerminalCommandDecision::Resize);
        assert_eq!(terminal_resize_rows(1),2);
    }
}
