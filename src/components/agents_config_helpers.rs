//! Translated from pi-web components/agents-config-helpers.ts, function by
//! function: `withSortedTools`, `editableProfile`, `profileModelBase`,
//! `profileKey`, plus the `EditableProfile` shape they carry.
//!
//! The TS types (`SubagentProfile`, `EditableProfile`) are not translated:
//! pi-cpui's `lib/subagents.rs` only has constants so far, so the shapes live
//! here for this file's functions. Integration should move them into
//! `lib/subagents.rs` when that file grows the real interfaces.

use crate::lib::thinking_levels::is_thinking_level;

pub const MODULE: &str = "components/agents-config-helpers.ts";

/// A profile as the editor holds it: where it is stored (`scope`, `filePath`)
/// is not part of the draft, so `SubagentProfile` without those two.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditableProfile {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub system_prompt: String,
    pub tools: Vec<String>,
    pub load_skills: bool,
    /// Present only when the profile names its skills (`skills !== undefined`).
    pub skills: Option<Vec<String>>,
    pub load_extensions: bool,
    /// `profile.codemode ?? "off"`.
    pub codemode: String,
    /// `profile.mcp ?? "off"`.
    pub mcp: String,
    /// Present only when the profile names its extensions.
    pub extensions: Option<Vec<String>>,
    pub prompt_mode: String,
    /// `profile.model ? { model } : {}`: None when the key is absent.
    pub model: Option<String>,
    /// `profile.thinking ? { thinking } : {}`.
    pub thinking: Option<String>,
    /// `profile.maxTurns ? { maxTurns } : {}`.
    pub max_turns: Option<i64>,
    pub inherit_context: bool,
    pub run_in_background: bool,
    pub enabled: bool,
}

/// The draft as compared for unsaved changes: tool order is not part of it.
pub fn with_sorted_tools(profile: &EditableProfile) -> EditableProfile {
    let mut sorted = profile.clone();
    sorted.tools.sort();
    sorted
}

/// The `SubagentProfile` fields the editor copies, in the source's key order.
/// Only the keys the source spreads conditionally may be `None` here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentProfileSource {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub system_prompt: String,
    pub tools: Vec<String>,
    pub load_skills: bool,
    pub skills: Option<Vec<String>>,
    pub load_extensions: bool,
    pub codemode: Option<String>,
    pub mcp: Option<String>,
    pub extensions: Option<Vec<String>>,
    pub prompt_mode: String,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub max_turns: Option<i64>,
    pub inherit_context: bool,
    pub run_in_background: bool,
    pub enabled: bool,
}

pub fn editable_profile(profile: &SubagentProfileSource) -> EditableProfile {
    EditableProfile {
        name: profile.name.clone(),
        display_name: profile.display_name.clone(),
        description: profile.description.clone(),
        system_prompt: profile.system_prompt.clone(),
        // `[...profile.tools]`: a copy, never the array itself.
        tools: profile.tools.clone(),
        load_skills: profile.load_skills,
        skills: profile.skills.clone(),
        load_extensions: profile.load_extensions,
        codemode: profile
            .codemode
            .clone()
            .unwrap_or_else(|| "off".to_string()),
        mcp: profile.mcp.clone().unwrap_or_else(|| "off".to_string()),
        extensions: profile.extensions.clone(),
        prompt_mode: profile.prompt_mode.clone(),
        model: profile.model.clone(),
        thinking: profile.thinking.clone(),
        max_turns: profile.max_turns,
        inherit_context: profile.inherit_context,
        run_in_background: profile.run_in_background,
        enabled: profile.enabled,
    }
}

/// The model a profile reference names. It may end in pi's
/// `:<thinking level>` (`provider/model:high`), which the runtime reads as the
/// model plus its level; a listed id that contains a colon matches whole.
pub fn profile_model_base(reference: &str, is_listed: &dyn Fn(&str) -> bool) -> String {
    if is_listed(reference) {
        return reference.to_string();
    }
    // `lastIndexOf(":")`: -1 when there is none, so `colon > 0` is false.
    let colon = reference.rfind(':');
    let Some(colon) = colon else {
        return reference.to_string();
    };
    let level = &reference[colon + 1..];
    if colon > 0 && is_thinking_level(level) {
        reference[..colon].to_string()
    } else {
        reference.to_string()
    }
}

/// `${profile.scope}:${profile.name}`
pub fn profile_key(scope: &str, name: &str) -> String {
    format!("{scope}:{name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_matches_source() {
        assert!(MODULE.contains('/'));
    }

    fn draft(tools: &[&str]) -> EditableProfile {
        EditableProfile {
            name: "custom-agent".into(),
            display_name: "Custom agent".into(),
            tools: tools.iter().map(|tool| tool.to_string()).collect(),
            codemode: "off".into(),
            mcp: "off".into(),
            prompt_mode: "append".into(),
            enabled: true,
            ..Default::default()
        }
    }

    #[test]
    fn sorted_tools_ignore_order() {
        let a = draft(&["read", "bash", "edit"]);
        let b = draft(&["edit", "read", "bash"]);
        assert_eq!(with_sorted_tools(&a), with_sorted_tools(&b));
        assert_eq!(with_sorted_tools(&a).tools, vec!["bash", "edit", "read"]);
        // The source copies: the draft's own order is untouched.
        assert_eq!(a.tools, vec!["read", "bash", "edit"]);
    }

    #[test]
    fn editable_profile_defaults_and_optionals() {
        let source = SubagentProfileSource {
            name: "agent".into(),
            display_name: "Agent".into(),
            tools: vec!["read".into()],
            load_skills: true,
            skills: Some(vec!["skill-a".into()]),
            prompt_mode: "append".into(),
            enabled: true,
            ..Default::default()
        };
        let editable = editable_profile(&source);
        // `codemode: profile.codemode ?? "off"`, same for mcp.
        assert_eq!(editable.codemode, "off");
        assert_eq!(editable.mcp, "off");
        assert_eq!(
            editable.skills.as_deref(),
            Some(&["skill-a".to_string()][..])
        );
        // Absent keys stay absent, not empty strings.
        assert_eq!(editable.extensions, None);
        assert_eq!(editable.model, None);
        assert_eq!(editable.thinking, None);
        assert_eq!(editable.max_turns, None);
        // The tools are a copy.
        assert_eq!(editable.tools, source.tools);
    }

    #[test]
    fn editable_profile_keeps_named_values() {
        let source = SubagentProfileSource {
            codemode: Some("on".into()),
            mcp: Some("on".into()),
            model: Some("openai/gpt-5".into()),
            thinking: Some("high".into()),
            max_turns: Some(12),
            ..Default::default()
        };
        let editable = editable_profile(&source);
        assert_eq!(editable.codemode, "on");
        assert_eq!(editable.mcp, "on");
        assert_eq!(editable.model.as_deref(), Some("openai/gpt-5"));
        assert_eq!(editable.thinking.as_deref(), Some("high"));
        assert_eq!(editable.max_turns, Some(12));
    }

    #[test]
    fn model_base_rules_match_source() {
        let listed = |reference: &str| reference == "vendor/model:high";
        // A listed id that contains a colon matches whole.
        assert_eq!(
            profile_model_base("vendor/model:high", &listed),
            "vendor/model:high"
        );
        // A trailing thinking level is cut off.
        assert_eq!(
            profile_model_base("openai/gpt-5:high", &listed),
            "openai/gpt-5"
        );
        assert_eq!(
            profile_model_base("openai/gpt-5:max", &listed),
            "openai/gpt-5"
        );
        // A suffix that is not a thinking level stays.
        assert_eq!(
            profile_model_base("openai/gpt-5:ultra", &listed),
            "openai/gpt-5:ultra"
        );
        // No colon at all.
        assert_eq!(profile_model_base("openai/gpt-5", &listed), "openai/gpt-5");
        // A colon at index 0 never cuts (`colon > 0`).
        assert_eq!(profile_model_base(":high", &listed), ":high");
    }

    #[test]
    fn profile_key_joins_scope_and_name() {
        assert_eq!(profile_key("global", "agent"), "global:agent");
        assert_eq!(
            profile_key("project", "custom-agent"),
            "project:custom-agent"
        );
    }
}
