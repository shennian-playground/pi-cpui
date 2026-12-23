//! Translated from pi-web lib/tool-result-display.ts.
use crate::lib::tool_fields::JsonValue;

const TRUNCATING_TOOLS: [&str; 6] = ["bash", "powershell", "read", "grep", "find", "ls"];

fn first_text(content: &JsonValue) -> Option<String> {
    let JsonValue::Array(blocks) = content else { return None };
    for block in blocks {
        if let JsonValue::Object(entries) = block {
            let is_text = entries.iter().any(|(k, v)| k == "type" && matches!(v, JsonValue::Text(t) if t == "text"));
            if is_text {
                if let Some((_, JsonValue::Text(text))) = entries.iter().find(|(k, _)| k == "text") {
                    return Some(text.clone());
                }
            }
        }
    }
    None
}

pub fn without_repeated_details(tool_name: &str, content: &JsonValue, details: JsonValue) -> JsonValue {
    let JsonValue::Object(entries) = &details else { return details };
    if tool_name == "edit" {
        let has_patch = entries.iter().any(|(k, v)| k == "patch" && matches!(v, JsonValue::Text(t) if !t.is_empty()));
        let has_diff = entries.iter().any(|(k, _)| k == "diff");
        if !has_patch || !has_diff {
            return details;
        }
        return JsonValue::Object(entries.iter().filter(|(k, _)| k != "diff").cloned().collect());
    }
    if !TRUNCATING_TOOLS.contains(&tool_name) {
        return details;
    }
    let Some((_, JsonValue::Object(truncation))) = entries.iter().find(|(k, _)| k == "truncation") else {
        return details;
    };
    let kept = truncation.iter().find(|(k, _)| k == "content").and_then(|(_, v)| {
        if let JsonValue::Text(t) = v { Some(t.clone()) } else { None }
    });
    let Some(kept) = kept.filter(|t| !t.is_empty()) else { return details };
    if !first_text(content).is_some_and(|text| text.starts_with(&kept)) {
        return details;
    }
    let new_truncation: Vec<(String, JsonValue)> =
        truncation.iter().filter(|(k, _)| k != "content").cloned().collect();
    JsonValue::Object(
        entries
            .iter()
            .map(|(k, v)| {
                if k == "truncation" {
                    (k.clone(), JsonValue::Object(new_truncation.clone()))
                } else {
                    (k.clone(), v.clone())
                }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn details_match_source() {
        let details = JsonValue::Object(vec![
            ("patch".into(), JsonValue::Text("p".into())),
            ("diff".into(), JsonValue::Text("d".into())),
        ]);
        let out = without_repeated_details("edit", &JsonValue::Null, details);
        let JsonValue::Object(entries) = out else { panic!() };
        assert_eq!(entries.len(), 1);
    }
}
