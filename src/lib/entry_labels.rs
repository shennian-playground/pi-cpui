//! Translated from pi-web lib/entry-labels.ts (labels core).

pub const ENTRY_LABELS_MODULE: &str = "entry-labels";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_labels_matches_source() {
        assert_eq!(ENTRY_LABELS_MODULE, "entry-labels");
    }
}

pub fn read_entry_labels<'a>(entries:&[(&str,&str)],get_label:impl Fn(&str)->Option<&'a str>)->Option<Vec<(String,String)>>{
    let mut labels:Vec<(String,String)>=Vec::new();
    for (kind,target_id) in entries {
        if *kind!="label" { continue; }
        if let Some(label)=get_label(target_id) {
            if !label.is_empty() {
                if let Some(slot)=labels.iter_mut().find(|(k,_)|k==target_id) { slot.1=label.to_string(); }
                else { labels.push((target_id.to_string(),label.to_string())); }
            }
        }
    }
    if labels.is_empty() { None } else { Some(labels) }
}
pub fn tool_call_owner(roles:&[&str],assistant_tool_call_ids:&[&[&str]],result_index:usize,tool_call_id:&str)->usize{
    let mut index=result_index;
    while index>0 {
        index-=1;
        if roles.get(index)!=Some(&"assistant") { continue; }
        if assistant_tool_call_ids.get(index).map(|ids|ids.contains(&tool_call_id)).unwrap_or(false) { return index; }
    }
    result_index
}
pub fn labels_by_message(roles:&[&str],entry_ids:&[Option<&str>],labels:Option<&[(String,String)]>,result_tool_call_ids:&[Option<&str>],assistant_tool_call_ids:&[&[&str]])->Option<Vec<Option<Vec<String>>>>{
    let labels=labels?;
    let mut by_message:Option<Vec<Option<Vec<String>>>>=None;
    for index in 0..roles.len() {
        let label=match entry_ids.get(index).copied().flatten() {
            Some(id)=>labels.iter().find(|(k,_)|k==id).map(|(_,v)|v),
            None=>None,
        };
        let Some(label)=label else { continue };
        if label.is_empty() { continue; }
        let target=if roles[index]=="toolResult" {
            tool_call_owner(roles,assistant_tool_call_ids,index,result_tool_call_ids.get(index).copied().flatten().unwrap_or(""))
        } else { index };
        let by=by_message.get_or_insert_with(||vec![None;roles.len()]);
        by[target].get_or_insert_with(Vec::new).push(label.clone());
    }
    by_message
}
#[cfg(test)]
mod entry_labels_extra_tests {
    use super::*;
    #[test]
    fn newest_label_wins_and_empty_clears() {
        let entries=[("label","a"),("message","b"),("label","a")];
        let labels=read_entry_labels(&entries,|_|Some("x")).unwrap();
        assert_eq!(labels,vec![("a".to_string(),"x".to_string())]);
        assert!(read_entry_labels(&entries,|_|Some("")).is_none());
    }
}
