//! Translated from pi-web lib/mcp-config-key.ts (mcp core).

pub const MCP_CONFIG_KEY_MAX_DEPTH: usize = 64;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_key_matches_source() {
        assert_eq!(MCP_CONFIG_KEY_MAX_DEPTH, 64);
    }
}

#[derive(Debug,Clone,PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String,JsonValue)>),
}
fn json_escape(text:&str)->String{
    let mut out=String::from("\"");
    for c in text.chars() {
        match c {
            '"'=>out.push_str("\\\""),
            '\\'=>out.push_str("\\\\"),
            '\n'=>out.push_str("\\n"),
            '\r'=>out.push_str("\\r"),
            '\t'=>out.push_str("\\t"),
            c if (c as u32)<0x20=>out.push_str(&format!("\\u{:04x}",c as u32)),
            c=>out.push(c),
        }
    }
    out.push('"');
    out
}
pub fn canonical_json(value:&JsonValue,depth:usize)->String{
    match value {
        JsonValue::Array(items)=>{
            if depth>=MCP_CONFIG_KEY_MAX_DEPTH { return "<too deep>".to_string(); }
            format!("[{}]",items.iter().map(|item|canonical_json(item,depth+1)).collect::<Vec<_>>().join(","))
        }
        JsonValue::Object(entries)=>{
            if depth>=MCP_CONFIG_KEY_MAX_DEPTH { return "<too deep>".to_string(); }
            let mut sorted=entries.clone();
            sorted.sort_by(|a,b|a.0.cmp(&b.0));
            format!("{{{}}}",sorted.iter().map(|(key,item)|format!("{}:{}",json_escape(key),canonical_json(item,depth+1))).collect::<Vec<_>>().join(","))
        }
        JsonValue::Null=>"null".to_string(),
        JsonValue::Bool(value)=>value.to_string(),
        JsonValue::Number(value)=>value.clone(),
        JsonValue::String(value)=>json_escape(value),
    }
}
pub fn mcp_entry_uses_validated(validated_is_record:bool)->bool{ validated_is_record }
#[cfg(test)]
mod mcp_config_key_extra_tests {
    use super::*;
    #[test]
    fn canonical_json_sorts_keys() {
        let value=JsonValue::Object(vec![
            ("b".into(),JsonValue::Number("1".into())),
            ("a".into(),JsonValue::Array(vec![JsonValue::Bool(true),JsonValue::Null])),
        ]);
        assert_eq!(canonical_json(&value,0),"{\"a\":[true,null],\"b\":1}");
    }
}
