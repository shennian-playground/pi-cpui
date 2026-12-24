//! Translated from pi-web components/settings-ui-helpers.ts (core).

/// `MODULE` mirrors the file's source path.
pub const MODULE: &str = "components/settings-ui-helpers.ts";

/// The scope labels Settings shows.
pub const SCOPE_LABEL_PROJECT: &str = "skills.scope.project";
pub const SCOPE_LABEL_GLOBAL: &str = "skills.scope.global";

/// `scopeLabel(scope, t)`.
pub fn scope_label_key(scope: &str) -> &'static str {
    if scope == "project" {
        SCOPE_LABEL_PROJECT
    } else {
        SCOPE_LABEL_GLOBAL
    }
}

/// `itemsToSwitch(items, enabled, isEnabled, keepOn)`: the rows a group switch
/// would change — those not already in the requested state. Switching a group
/// off also leaves out the rows `keepOn` names, which the caller reports
/// instead; a filtered plugin package, for one, loses its resource filters when
/// disabled, so that stays a decision for its own switch.
pub fn items_to_switch<T: Clone>(
    items: &[T],
    enabled: bool,
    is_enabled: impl Fn(&T) -> bool,
    keep_on: Option<impl Fn(&T) -> bool>,
) -> Vec<T> {
    items
        .iter()
        .filter(|item| {
            is_enabled(item) != enabled && (enabled || !keep_on.as_ref().is_some_and(|keep| keep(item)))
        })
        .cloned()
        .collect()
}

/// The page's trust status for a settings panel's folder, as far as the reload
/// key looks at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTrustStatusLike {
    pub requires_trust: bool,
    pub trusted: Option<bool>,
    pub decision: Option<String>,
    pub decision_path: Option<String>,
    pub inherited: bool,
}

/// `JSON.stringify([requiresTrust, trusted, decision, decisionPath ?? null,
/// inherited])` — one string that changes whenever the decision does. Settings
/// keeps every section it has shown mounted, so trusting from Settings › MCP
/// leaves Skills, Agents and Plugins describing the folder as it was; each panel
/// whose answer depends on trust loads again, in place, when this changes.
/// Empty without a status.
pub fn project_trust_reload_key_for(trust: Option<&ProjectTrustStatusLike>) -> String {
    let trust = match trust {
        Some(trust) => trust,
        None => return String::new(),
    };
    format!(
        "[{},{},{},{},{}]",
        trust.requires_trust,
        trust
            .trusted
            .map(|trusted| trusted.to_string())
            .unwrap_or_else(|| "null".to_string()),
        trust
            .decision
            .as_deref()
            .map(json_string)
            .unwrap_or_else(|| "null".to_string()),
        trust
            .decision_path
            .as_deref()
            .map(json_string)
            .unwrap_or_else(|| "null".to_string()),
        trust.inherited
    )
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The field form the panels already hold: `project_trust_reload_key(
/// requires_trust, trusted, decision, decision_path, inherited)`.
pub fn project_trust_reload_key(
    requires_trust: bool,
    trusted: Option<bool>,
    decision: Option<&str>,
    decision_path: Option<&str>,
    inherited: bool,
) -> String {
    project_trust_reload_key_for(Some(&ProjectTrustStatusLike {
        requires_trust,
        trusted,
        decision: decision.map(|value| value.to_string()),
        decision_path: decision_path.map(|value| value.to_string()),
        inherited,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
    #[test]
    fn scope_labels() {
        assert_eq!(scope_label_key("project"), "skills.scope.project");
        assert_eq!(scope_label_key("global"), "skills.scope.global");
        assert_eq!(SCOPE_LABEL_PROJECT, "skills.scope.project");
        assert_eq!(SCOPE_LABEL_GLOBAL, "skills.scope.global");
    }
    #[test]
    fn switching_on_takes_the_disabled_rows() {
        let items = [("a", true), ("b", false), ("c", false)];
        let switched = items_to_switch(&items, true, |item| item.1, None::<fn(&(&str, bool)) -> bool>);
        assert_eq!(switched, vec![("b", false), ("c", false)]);
        // Nothing to switch when every row is already on.
        let all_on = [("a", true), ("b", true)];
        assert!(items_to_switch(&all_on, true, |item| item.1, None::<fn(&(&str, bool)) -> bool>).is_empty());
    }
    #[test]
    fn switching_off_keeps_keep_on_rows() {
        let items = [("a", true), ("b", false), ("c", false)];
        let kept = items_to_switch(&items, false, |item| item.1, Some(|item: &(&str, bool)| item.0 == "a"));
        assert_eq!(kept, Vec::<(&str, bool)>::new());
        let all = items_to_switch(&items, false, |item| item.1, None::<fn(&(&str, bool)) -> bool>);
        assert_eq!(all, vec![("a", true)]);
        // `keepOn` only applies when switching off.
        let kept = items_to_switch(&items, true, |item| item.1, Some(|item: &(&str, bool)| item.0 == "b"));
        assert_eq!(kept, vec![("b", false), ("c", false)]);
    }
    #[test]
    fn reload_key_shape() {
        assert_eq!(project_trust_reload_key_for(None), "");
        assert_eq!(
            project_trust_reload_key(true, Some(false), None, Some("/p"), false),
            "[true,false,null,\"/p\",false]"
        );
        assert_eq!(
            project_trust_reload_key(false, None, None, None, false),
            "[false,null,null,null,false]"
        );
        assert_eq!(
            project_trust_reload_key(true, Some(true), Some("exact"), Some("/p/.pi/trust.json"), true),
            "[true,true,\"exact\",\"/p/.pi/trust.json\",true]"
        );
        // A path with a quote is escaped, as JSON.stringify does.
        assert_eq!(
            project_trust_reload_key(true, None, None, Some("/a\"b"), false),
            "[true,null,null,\"/a\\\"b\",false]"
        );
    }
}
