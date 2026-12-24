//! Translated from pi-web lib/message-signatures.ts.

use crate::lib::codemode_settings::SettingsValue;

pub const SIGNATURE_FIELDS: [&str; 3] = ["thinkingSignature", "textSignature", "thoughtSignature"];

/// `withoutContentSignatures`: drop provider signature fields from a block.
pub fn without_content_signatures(block: &SettingsValue) -> SettingsValue {
    let SettingsValue::Object(object) = block else {
        return block.clone();
    };
    let mut content = object.clone();
    for field in SIGNATURE_FIELDS {
        content.remove(field);
    }
    SettingsValue::Object(content)
}

/// `withoutMessageSignatures`: only assistant messages with an array content
/// have their blocks projected; unchanged messages are returned as-is.
pub fn without_message_signatures(message: &SettingsValue) -> SettingsValue {
    let SettingsValue::Object(object) = message else {
        return message.clone();
    };
    if object.get("role").and_then(SettingsValue::as_str) != Some("assistant") {
        return message.clone();
    }
    let Some(SettingsValue::Array(content)) = object.get("content") else {
        return message.clone();
    };
    let mut changed = false;
    let projected: Vec<SettingsValue> = content
        .iter()
        .map(|block| {
            let next = without_content_signatures(block);
            if &next != block {
                changed = true;
            }
            next
        })
        .collect();
    if !changed {
        return message.clone();
    }
    let mut next = object.clone();
    next.insert("content".to_string(), SettingsValue::Array(projected));
    SettingsValue::Object(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn object(entries: &[(&str, SettingsValue)]) -> SettingsValue {
        SettingsValue::Object(entries.iter().map(|(key, value)| (key.to_string(), value.clone())).collect::<BTreeMap<_, _>>())
    }

    #[test]
    fn content_signatures_are_removed() {
        let block = object(&[
            ("type", SettingsValue::String("thinking".into())),
            ("thinking", SettingsValue::String("x".into())),
            ("thinkingSignature", SettingsValue::String("sig".into())),
            ("textSignature", SettingsValue::String("sig2".into())),
        ]);
        let projected = without_content_signatures(&block);
        let object = projected.as_object().unwrap();
        assert!(!object.contains_key("thinkingSignature"));
        assert!(!object.contains_key("textSignature"));
        assert_eq!(object.get("thinking").and_then(SettingsValue::as_str), Some("x"));
    }

    #[test]
    fn non_objects_are_unchanged() {
        let block = SettingsValue::String("x".into());
        assert_eq!(without_content_signatures(&block), block);
    }

    #[test]
    fn only_assistant_content_arrays_are_projected() {
        let signed = object(&[("type", SettingsValue::String("text".into())), ("textSignature", SettingsValue::String("s".into()))]);
        let message = object(&[
            ("role", SettingsValue::String("assistant".into())),
            ("content", SettingsValue::Array(vec![signed])),
        ]);
        let projected = without_message_signatures(&message);
        let content = projected.as_object().unwrap().get("content").unwrap();
        assert!(!matches!(content, SettingsValue::Array(items) if items[0].as_object().unwrap().contains_key("textSignature")));

        let user = object(&[
            ("role", SettingsValue::String("user".into())),
            ("content", SettingsValue::Array(vec![])),
        ]);
        assert_eq!(without_message_signatures(&user), user);
        let string_content = object(&[("role", SettingsValue::String("assistant".into())), ("content", SettingsValue::String("x".into()))]);
        assert_eq!(without_message_signatures(&string_content), string_content);
    }

    #[test]
    fn unchanged_blocks_return_the_same_message() {
        let message = object(&[
            ("role", SettingsValue::String("assistant".into())),
            ("content", SettingsValue::Array(vec![object(&[("type", SettingsValue::String("text".into()))])])),
        ]);
        assert_eq!(without_message_signatures(&message), message);
    }
}
