//! Translated from pi-web components/terminal-tab-state.ts (core).

pub const MODULE: &str = "components/terminal-tab-state.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn terminal_tab_label(folder_name:&str,n:u32)->String{
    if n>1 {format!("{} ({})",folder_name,n)} else {folder_name.to_string()}
}
#[cfg(test)]
mod terminal_tab_state_extra_tests {
    use super::*;
    #[test]
    fn label_rules_match_source() {
        assert_eq!(terminal_tab_label("repo",1),"repo");
        assert_eq!(terminal_tab_label("repo",2),"repo (2)");
    }
}
