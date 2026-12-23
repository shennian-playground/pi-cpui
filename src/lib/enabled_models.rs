//! Translated from pi-web lib/enabled-models.ts (core helpers).

#[derive(Clone, Debug, PartialEq)]
pub enum EnabledModelsEdit {
    Ok { patterns: Option<Vec<String>>, changed: bool },
    LastModel,
}

pub fn model_ref_provider(reference: &str) -> &str {
    match reference.find('/') {
        Some(at) => &reference[..at],
        None => reference,
    }
}

pub fn provider_order(available_refs: &[String]) -> Vec<String> {
    let mut providers: Vec<String> = Vec::new();
    for reference in available_refs {
        let provider = model_ref_provider(reference).to_string();
        if !providers.contains(&provider) {
            providers.push(provider);
        }
    }
    providers
}

pub fn refs_of_provider(available_refs: &[String], provider: &str) -> Vec<String> {
    available_refs
        .iter()
        .filter(|reference| model_ref_provider(reference) == provider)
        .cloned()
        .collect()
}

pub fn format_entry(reference: &str, pin: Option<&str>) -> String {
    match pin {
        Some(pin) => format!("{reference}:{pin}"),
        None => reference.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_match_source() {
        assert_eq!(model_ref_provider("openai/gpt-5"), "openai");
        assert_eq!(model_ref_provider("bare"), "bare");
        let refs = vec!["a/m1".to_string(), "b/m2".to_string(), "a/m3".to_string()];
        assert_eq!(provider_order(&refs), vec!["a", "b"]);
        assert_eq!(refs_of_provider(&refs, "a").len(), 2);
    }
}
