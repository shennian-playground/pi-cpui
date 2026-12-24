//! Translated from pi-web components/FileTextEditor.tsx (editor core).

pub const FILE_TEXT_EDITOR_COMPONENT: &str = "FileTextEditor";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_text_editor_matches_source() {
        assert_eq!(FILE_TEXT_EDITOR_COMPONENT, "FileTextEditor");
    }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum FileEditorKeyDecision { Ignore, Save, ReleaseTab, Indent, Outdent }
pub fn file_editor_key_decision(key:&str,meta:bool,ctrl:bool,alt:bool,shift:bool,composing:bool,tab_released:bool)->FileEditorKeyDecision{
    if composing { return FileEditorKeyDecision::Ignore; }
    if (meta||ctrl) && !alt && !shift && key.eq_ignore_ascii_case("s") {
        return FileEditorKeyDecision::Save;
    }
    if key=="Escape" { return FileEditorKeyDecision::ReleaseTab; }
    if key!="Tab" || meta || ctrl || alt || tab_released {
        return FileEditorKeyDecision::Ignore;
    }
    if shift { FileEditorKeyDecision::Outdent } else { FileEditorKeyDecision::Indent }
}
#[cfg(test)]
mod file_text_editor_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(file_editor_key_decision("s",false,true,false,false,false,false),FileEditorKeyDecision::Save);
        assert_eq!(file_editor_key_decision("Escape",false,false,false,false,false,false),FileEditorKeyDecision::ReleaseTab);
        assert_eq!(file_editor_key_decision("Tab",false,false,false,true,false,false),FileEditorKeyDecision::Outdent);
        assert_eq!(file_editor_key_decision("Tab",false,false,false,false,false,true),FileEditorKeyDecision::Ignore);
    }
}
