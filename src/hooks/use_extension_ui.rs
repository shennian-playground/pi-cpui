//! Translated from pi-web hooks/useExtensionUi.ts (naming core).

pub const EXTENSION_DIALOG_METHODS: [&str; 4] = ["select", "confirm", "input", "editor"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_matches_source() {
        assert_eq!(EXTENSION_DIALOG_METHODS.len(), 4);
    }
}

pub fn extension_ui_method_route(method:&str)->&'static str{
    match method {
        "select"|"confirm"|"input"|"editor"=>"dialog",
        "notify"=>"notice",
        "setStatus"=>"status",
        "setWidget"=>"widget",
        "set_editor_text"=>"editor-text",
        "custom"=>"custom",
        _=>"unknown",
    }
}
pub fn extension_status_update(statuses:&[(String,String)],key:&str,text:Option<&str>)->Vec<(String,String)>{
    let mut next:Vec<(String,String)>=statuses.iter().filter(|(item_key,_)|item_key!=key).cloned().collect();
    if let Some(text)=text {
        next.push((key.to_string(),text.to_string()));
    }
    next
}
#[cfg(test)]
mod use_extension_ui_extra_tests {
    use super::*;
    #[test]
    fn extension_ui_rules_match_source() {
        assert_eq!(extension_ui_method_route("confirm"),"dialog");
        assert_eq!(extension_ui_method_route("setStatus"),"status");
        let statuses=vec![("a".into(),"1".into()),("b".into(),"2".into())];
        assert_eq!(extension_status_update(&statuses,"a",Some("3")),vec![("b".into(),"2".into()),("a".into(),"3".into())]);
        assert_eq!(extension_status_update(&statuses,"a",None),vec![("b".into(),"2".into())]);
    }
}
