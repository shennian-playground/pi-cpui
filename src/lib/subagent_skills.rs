//! Translated from pi-web lib/subagent-skills.ts, function by function, as far as it is
//! not the SDK.
//!
//! One discovery binding and one prompt projection, shared by spawn and reopen: the
//! skills a child may read, either as pi's catalog or as the named skills' bodies.

use crate::lib::frontmatter::extract_frontmatter;

/// The inline extension's name.
pub const SUBAGENT_SKILLS_EXTENSION_NAME: &str = "pi-web-subagent-skills";

/// A skill the SDK discovered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredSkill {
    pub name: String,
    pub file_path: String,
    pub base_dir: String,
}

/// `subagentNameList()`: trimmed, non-empty, deduped names.
pub fn subagent_name_list(names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in names {
        let name = name.trim();
        if name.is_empty() || out.iter().any(|existing| existing == name) {
            continue;
        }
        out.push(name.to_string());
    }
    out
}

/// `createSubagentSkillsBinding()`'s names: `load_skills: false` wins over a list.
pub fn subagent_skill_names(load_skills: bool, skills: Option<&[String]>) -> Option<Vec<String>> {
    match skills {
        Some(skills) if load_skills => Some(subagent_name_list(skills)),
        _ => None,
    }
}

/// The options a child's skills binding is built from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentSkillsOptions {
    pub load_skills: bool,
    pub skills: Option<Vec<String>>,
    pub exact_system_prompt: Option<String>,
}

/// What `suffix()` needs to build a child's skills text: the SDK's discovery, the
/// tools the child may call, `formatSkillsForPrompt()` and the file read.
pub struct SkillsSuffixContext<'a> {
    pub discovered: &'a [DiscoveredSkill],
    pub active_tools: &'a [String],
    pub format_for_prompt: &'a dyn Fn(&[DiscoveredSkill], &str) -> String,
    pub read_skill_text: &'a dyn Fn(&str) -> Result<String, String>,
}

/// `suffix()`: the skills text a child's prompt gets — pi's catalog in replace mode, the
/// named skills' bodies otherwise.
pub fn skills_suffix(
    options: &SubagentSkillsOptions,
    names: Option<&[String]>,
    context: &SkillsSuffixContext<'_>,
) -> String {
    if !options.load_skills {
        return String::new();
    }
    let Some(names) = names else {
        // Replace mode keeps the catalog, as pi does under `--system-prompt`.
        let tools = context.active_tools;
        let reader = if tools.iter().any(|tool| tool == "read") {
            Some("read")
        } else if tools.iter().any(|tool| tool == "bash") {
            Some("bash")
        } else {
            None
        };
        return match reader {
            Some(reader) => (context.format_for_prompt)(context.discovered, reader),
            None => String::new(),
        };
    };
    // Names are only looked up among the skills the SDK discovered, never used as paths.
    names
        .iter()
        .map(|name| {
            let Some(skill) = context
                .discovered
                .iter()
                .find(|skill| skill.name == *name)
            else {
                return format!(
                    "Skill \"{}\" not found in SDK discovery.",
                    crate::lib::session_revision::json_escape(name)
                );
            };
            match (context.read_skill_text)(&skill.file_path) {
                Ok(text) => {
                    let rest = extract_frontmatter(&text)
                        .map(|block| block.rest)
                        .unwrap_or(text);
                    format!(
                        "## Skill: {}\nLocation: {}\nBase directory for relative references: {}\n\n{}",
                        name,
                        skill.file_path,
                        skill.base_dir,
                        rest.trim()
                    )
                }
                Err(error) => format!(
                    "Skill \"{}\" unreadable at {}: {}",
                    name, skill.file_path, error
                ),
            }
        })
        .collect::<Vec<String>>()
        .join("\n\n")
}

/// Whether the child needs the prompt projection: a name list, or an exact prompt.
pub fn subagent_skills_needs_projection(options: &SubagentSkillsOptions) -> bool {
    options.skills.is_some() || options.exact_system_prompt.is_some()
}

/// What the child's resource loader is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentSkillsLoaderOptions {
    /// Off means pi's `noSkills`, which still keeps the skills an extension provides.
    pub no_skills: bool,
    /// `skillsOverride`: keep SDK collision winners and diagnostics, but hide the
    /// catalog in named mode.
    pub skills_override: bool,
    /// `extensionFactories: [compose]`.
    pub extension_factories: bool,
}

/// `loaderOptions`.
pub fn subagent_skills_loader_options(options: &SubagentSkillsOptions) -> SubagentSkillsLoaderOptions {
    let needs_projection = subagent_skills_needs_projection(options);
    SubagentSkillsLoaderOptions {
        no_skills: !options.load_skills,
        skills_override: options.load_skills && needs_projection,
        extension_factories: needs_projection,
    }
}

/// `skillsOverride()`: `Some(Vec::new())` hides the catalog in named mode; `None` keeps
/// the SDK's list as it is.
pub fn skills_override(
    _base_skills: &[DiscoveredSkill],
    names: Option<&[String]>,
) -> Option<Vec<DiscoveredSkill>> {
    names.map(|_| Vec::new())
}

/// `before_agent_start`'s answer: the system prompt to send, or `None` to leave the
/// event's alone. `event_system_prompt` is `event.systemPrompt`.
pub fn skills_system_prompt(
    options: &SubagentSkillsOptions,
    skills_text: &str,
    event_system_prompt: &str,
) -> Option<String> {
    if skills_text.is_empty() && options.exact_system_prompt.is_none() {
        return None;
    }
    let base = options
        .exact_system_prompt
        .as_deref()
        .unwrap_or(event_system_prompt);
    Some(if skills_text.is_empty() {
        base.to_string()
    } else {
        format!("{}\n\n{}", base, skills_text)
    })
}

// TODO(untranslated): `createSubagentSkillsBinding()` — `InlineExtension`'s
// `pi.on("before_agent_start", …)`, `DefaultResourceLoader`'s constructor options and
// `readFileSync`. `formatSkillsForPrompt()` is the SDK's; the reader it is called with,
// the named skills' bodies, the override and the prompt are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str) -> DiscoveredSkill {
        DiscoveredSkill {
            name: name.to_string(),
            file_path: format!("/skills/{}/SKILL.md", name),
            base_dir: format!("/skills/{}", name),
        }
    }

    fn options(load_skills: bool, skills: Option<&[&str]>) -> SubagentSkillsOptions {
        SubagentSkillsOptions {
            load_skills,
            skills: skills.map(|names| names.iter().map(|name| name.to_string()).collect()),
            exact_system_prompt: None,
        }
    }

    fn context<'a>(
        discovered: &'a [DiscoveredSkill],
        tools: &'a [String],
        format_for_prompt: &'a dyn Fn(&[DiscoveredSkill], &str) -> String,
        read_skill_text: &'a dyn Fn(&str) -> Result<String, String>,
    ) -> SkillsSuffixContext<'a> {
        SkillsSuffixContext {
            discovered,
            active_tools: tools,
            format_for_prompt,
            read_skill_text,
        }
    }

    #[test]
    fn a_name_list_is_trimmed_and_deduped() {
        assert_eq!(
            subagent_name_list(&[" a ".to_string(), "a".to_string(), "".to_string(), "b".to_string()]),
            vec!["a".to_string(), "b".to_string()]
        );
        let skills = vec!["docs".to_string()];
        assert_eq!(subagent_skill_names(true, Some(&skills)), Some(skills.clone()));
        // `load_skills: false` wins over a list.
        assert_eq!(subagent_skill_names(false, Some(&skills)), None);
        assert_eq!(subagent_skill_names(true, None), None);
    }

    #[test]
    fn replace_mode_keeps_the_catalog_with_the_reader_the_child_has() {
        let discovered = vec![skill("docs")];
        let format = |_discovered: &[DiscoveredSkill], reader: &str| format!("catalog for {}", reader);
        let read = |_path: &str| Ok(String::new());
        let read_tools = vec!["read".to_string(), "bash".to_string()];
        let read_context = context(&discovered, &read_tools, &format, &read);
        assert_eq!(
            skills_suffix(&options(true, None), None, &read_context),
            "catalog for read"
        );
        // Only bash: bash is the reader.
        let bash_only = vec!["bash".to_string()];
        let bash_context = context(&discovered, &bash_only, &format, &read);
        assert_eq!(
            skills_suffix(&options(true, None), None, &bash_context),
            "catalog for bash"
        );
        // Neither: no catalog at all.
        let none = Vec::new();
        let empty_context = context(&discovered, &none, &format, &read);
        assert_eq!(
            skills_suffix(&options(true, None), None, &empty_context),
            ""
        );
        // `load_skills: false`: nothing.
        let names = vec!["docs".to_string()];
        assert_eq!(
            skills_suffix(&options(false, None), Some(&names), &empty_context),
            ""
        );
    }

    #[test]
    fn named_skills_are_read_by_their_discovered_file() {
        let discovered = vec![skill("docs"), skill("review")];
        let format = |_discovered: &[DiscoveredSkill], _reader: &str| String::new();
        let read = |path: &str| match path {
            "/skills/docs/SKILL.md" => Ok("---\nname: docs\n---\nRead the docs.".to_string()),
            "/skills/review/SKILL.md" => Err("permission denied".to_string()),
            _ => panic!("unexpected path {path}"),
        };
        let tools: Vec<String> = Vec::new();
        let named_context = context(&discovered, &tools, &format, &read);
        let names = vec!["docs".to_string(), "review".to_string(), "missing".to_string()];
        assert_eq!(
            skills_suffix(&options(true, None), Some(&names), &named_context),
            "## Skill: docs\nLocation: /skills/docs/SKILL.md\nBase directory for relative references: /skills/docs\n\nRead the docs.\n\nSkill \"review\" unreadable at /skills/review/SKILL.md: permission denied\n\nSkill \"missing\" not found in SDK discovery."
        );
    }

    #[test]
    fn the_loader_options_project_only_what_the_child_needs() {
        let plain = options(true, None);
        assert_eq!(
            subagent_skills_loader_options(&plain),
            SubagentSkillsLoaderOptions {
                no_skills: false,
                skills_override: false,
                extension_factories: false,
            }
        );
        let named = options(true, Some(&["docs"]));
        assert_eq!(
            subagent_skills_loader_options(&named),
            SubagentSkillsLoaderOptions {
                no_skills: false,
                skills_override: true,
                extension_factories: true,
            }
        );
        let off = options(false, Some(&["docs"]));
        let loader = subagent_skills_loader_options(&off);
        assert!(loader.no_skills);
        // `load_skills: false` loads no catalog, so there is nothing to override.
        assert!(!loader.skills_override);
        assert!(loader.extension_factories);
        assert!(!subagent_skills_needs_projection(&options(true, None)));
        assert!(subagent_skills_needs_projection(&named));
    }

    #[test]
    fn the_catalog_is_hidden_only_in_named_mode() {
        let discovered = vec![skill("docs")];
        assert_eq!(skills_override(&discovered, None), None);
        assert_eq!(
            skills_override(&discovered, Some(&["docs".to_string()])),
            Some(Vec::new())
        );
    }

    #[test]
    fn the_prompt_is_the_events_alone_unless_a_skill_or_an_exact_prompt_says_more() {
        let plain = options(true, None);
        assert_eq!(skills_system_prompt(&plain, "", "pi's prompt"), None);
        assert_eq!(
            skills_system_prompt(&plain, "skills", "pi's prompt"),
            Some("pi's prompt\n\nskills".to_string())
        );
        // An exact prompt is the base, and is sent even with no skills.
        let exact = SubagentSkillsOptions {
            exact_system_prompt: Some("profile body".to_string()),
            ..options(true, None)
        };
        assert_eq!(
            skills_system_prompt(&exact, "", "pi's prompt"),
            Some("profile body".to_string())
        );
        assert_eq!(
            skills_system_prompt(&exact, "skills", "pi's prompt"),
            Some("profile body\n\nskills".to_string())
        );
    }
}
