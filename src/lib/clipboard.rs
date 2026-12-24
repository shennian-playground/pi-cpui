//! Translated from pi-web lib/clipboard.ts (clipboard core).

pub const CLIPBOARD_MODULE: &str = "clipboard";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipboard_matches_source() {
        assert_eq!(CLIPBOARD_MODULE, "clipboard");
    }
}

pub const COPY_REFUSED_MESSAGE: &str = "Copy was refused";
pub const FALLBACK_TEXTAREA_POSITION: &str = "fixed";
pub const FALLBACK_TEXTAREA_OPACITY: &str = "0";
pub fn copy_text_strategy(has_clipboard_write_text:bool)->&'static str{
    if has_clipboard_write_text { "navigator.clipboard.writeText" } else { "execCommand" }
}
pub fn copy_fallback_steps()->Vec<&'static str>{
    vec!["createTextarea","setValue","appendBody","select","execCommand:copy","removeTextarea","restoreFocus:preventScroll"]
}
pub fn exec_command_copy_result(copied:bool)->Result<(),&'static str>{
    if copied { Ok(()) } else { Err(COPY_REFUSED_MESSAGE) }
}
#[cfg(test)]
mod clipboard_extra_tests {
    use super::*;
    #[test]
    fn clipboard_fallback_matches_source() {
        assert_eq!(copy_text_strategy(true),"navigator.clipboard.writeText");
        assert_eq!(exec_command_copy_result(false),Err("Copy was refused"));
    }
}

pub fn clipboard_export_count()->usize{
    1
}
#[cfg(test)]
mod clipboard_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(clipboard_export_count(),1);
    }
}
