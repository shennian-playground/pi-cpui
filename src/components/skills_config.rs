//! Translated from pi-web components/SkillsConfig.tsx (skills core).
//!
//! Settings › Skills: the project's and the global skills, their group switches,
//! update checks, the instruction pane, and the links inside a skill's document.

use crate::lib::frontmatter::extract_frontmatter;

/// The component's name.
pub const SKILLS_CONFIG_COMPONENT: &str = "SkillsConfig";

/// A skill's scope, as its source names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillScope {
    Global,
    Project,
    Path,
}

impl SkillScope {
    pub fn as_str(self) -> &'static str {
        match self {
            SkillScope::Global => "global",
            SkillScope::Project => "project",
            SkillScope::Path => "path",
        }
    }

    /// The scope's label key.
    pub fn label_key(self) -> &'static str {
        match self {
            SkillScope::Project => "skills.scope.project",
            SkillScope::Global => "skills.scope.global",
            SkillScope::Path => "skills.scope.path",
        }
    }
}

/// `sourceLabel(skill)`: the scope the source info reports, `user` counting as
/// global.
pub fn source_label(source: Option<&str>, scope: Option<&str>) -> SkillScope {
    if scope == Some("user") || source == Some("user") {
        return SkillScope::Global;
    }
    if scope == Some("project") || source == Some("project") {
        return SkillScope::Project;
    }
    SkillScope::Path
}

/// `scopeLabel(scope, t)`.
pub fn scope_label(scope: SkillScope) -> &'static str {
    scope.label_key()
}

/// A skill, as far as the ordering and toggling rules look at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillLike {
    pub file_path: String,
    /// `disableModelInvocation` — a skill the model may not invoke on its own
    /// (it is dormant, and sorted last).
    pub disable_model_invocation: bool,
    pub has_install: bool,
    pub install_scope: Option<String>,
    pub install_package: Option<String>,
}

/// `orderSkillsByDormancy(skills)`: the invocable ones first, the dormant ones
/// after, each keeping its order.
pub fn order_skills_by_dormancy<T: Clone>(
    skills: &[T],
    disable_model_invocation: impl Fn(&T) -> bool,
) -> Vec<T> {
    let mut ordered: Vec<T> = skills
        .iter()
        .filter(|skill| !disable_model_invocation(skill))
        .cloned()
        .collect();
    ordered.extend(
        skills
            .iter()
            .filter(|skill| disable_model_invocation(skill))
            .cloned(),
    );
    ordered
}

/// The skills a group switch would change: those of the group not already in the
/// requested state.
pub fn skills_to_switch<T: Clone>(
    skills: &[T],
    enabled: bool,
    disable_model_invocation: impl Fn(&T) -> bool,
) -> Vec<T> {
    skills
        .iter()
        .filter(|skill| !disable_model_invocation(skill) != enabled)
        .cloned()
        .collect()
}

/// A bulk toggle's answer for one skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillToggleResult {
    pub file_path: String,
    pub error: Option<String>,
    pub code: Option<String>,
}

/// `applySkillToggleResults`: a skill whose file reported an error keeps its
/// state.
pub fn apply_skill_toggle_results<T: Clone>(
    skills: &[T],
    results: &[SkillToggleResult],
    disable_model_invocation: bool,
    file_path: impl Fn(&T) -> &str,
    set_flag: impl Fn(&T, bool) -> T,
) -> Vec<T> {
    let changed: Vec<&str> = results
        .iter()
        .filter(|result| result.error.is_none())
        .map(|result| result.file_path.as_str())
        .collect();
    skills
        .iter()
        .map(|skill| {
            if changed.contains(&file_path(skill)) {
                set_flag(skill, disable_model_invocation)
            } else {
                skill.clone()
            }
        })
        .collect()
}

/// The read-only refusal's code.
pub const SKILL_READ_ONLY_CODE: &str = "read_only";

/// What a refused toggle shows: a read-only file in the page's language, any
/// other refusal as the route words it.
pub fn skill_toggle_error(code: Option<&str>, error: Option<&str>) -> SkillToggleError {
    if code == Some(SKILL_READ_ONLY_CODE) {
        SkillToggleError::Key("skills.readOnly")
    } else {
        SkillToggleError::Text(error.map(|error| error.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillToggleError {
    Key(&'static str),
    Text(Option<String>),
}

/// One line of the footer's diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDiagnostic {
    pub kind: String,
    pub message: String,
    pub path: Option<String>,
    /// A name collision's details: the file pi kept and the one it skipped.
    pub collision: Option<NameCollision>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameCollision {
    pub name: String,
    pub winner_path: String,
    pub loser_path: String,
}

/// `skillDiagnosticText(...)`: worded as the Plugins panel words its own. A name
/// collision's `path` is the file pi skipped, with nothing wrong in it, so that
/// line names both copies: the one kept and the one skipped.
pub fn skill_diagnostic_text(diagnostic: &SkillDiagnostic, cwd: &str) -> SkillDiagnosticText {
    if let Some(collision) = &diagnostic.collision {
        return SkillDiagnosticText::NameCollision {
            name: collision.name.clone(),
            kept: display_path_within(&collision.winner_path, cwd),
            skipped: display_path_within(&collision.loser_path, cwd),
        };
    }
    let path = diagnostic
        .path
        .as_ref()
        .map(|path| format!("{}: ", display_path_within(path, cwd)))
        .unwrap_or_default();
    SkillDiagnosticText::Line(format!("{}: {}{}", diagnostic.kind, path, diagnostic.message))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillDiagnosticText {
    NameCollision {
        name: String,
        kept: String,
        skipped: String,
    },
    Line(String),
}

/// `displayPathWithin(path, cwd)` (lib/display-path.ts), translated separately.
fn display_path_within(path: &str, cwd: &str) -> String {
    crate::lib::display_path::display_path_within(path, cwd)
}

/// The key an install is tracked by: `${scope}\0${package}`, or none for a
/// skill that was not installed from a package.
pub fn update_key(has_install: bool, scope: Option<&str>, package: Option<&str>) -> Option<String> {
    if !has_install {
        return None;
    }
    Some(format!(
        "{}\u{0}{}",
        scope.unwrap_or(""),
        package.unwrap_or("")
    ))
}

/// `shortVersion(version, unknown)`: the first 8 code points, or the unknown
/// label.
pub fn short_version(version: Option<&str>, unknown: &str) -> String {
    match version {
        Some(version) if !version.is_empty() => version.chars().take(8).collect(),
        _ => unknown.to_string(),
    }
}

/// `parseFrontmatter(content).rest` — the document's body.
fn frontmatter_rest(content: &str) -> String {
    extract_frontmatter(content)
        .map(|block| block.rest)
        .unwrap_or_else(|| content.to_string())
}

/// The Markdown under a skill's frontmatter. Given the skill's name, a first
/// heading that only repeats it is dropped: the pane already shows the name.
pub fn skill_instructions_body(content: &str, name: Option<&str>) -> String {
    let body = frontmatter_rest(content).trim().to_string();
    let Some(name) = name else {
        return body;
    };
    let Some((heading_text, consumed)) = first_heading(&body) else {
        return body;
    };
    if heading_text.trim().to_lowercase() != name.trim().to_lowercase() {
        return body;
    }
    body[consumed..].trim().to_string()
}

/// The first line's heading: `^#{1,6}[ \t]+(.*?)[ \t]*#*[ \t]*(?:\r?\n|$)`.
/// Returns the heading's text and how many bytes it consumed (the line, with its
/// newline).
fn first_heading(body: &str) -> Option<(String, usize)> {
    let line_end = body.find('\n').map(|index| index + 1).unwrap_or(body.len());
    let line = body[..line_end].trim_end_matches(['\r', '\n']);
    let hashes = line.chars().take_while(|ch| *ch == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let after_hashes = &line[hashes..];
    if !after_hashes.starts_with([' ', '\t']) {
        return None;
    }
    let text = after_hashes.trim_start_matches([' ', '\t']);
    // `(.*?)[ \t]*#*[ \t]*` — trailing spaces, then a run of hashes, then spaces.
    let trimmed = text.trim_end_matches([' ', '\t']);
    let without_hashes = trimmed.trim_end_matches('#');
    let text = if without_hashes.len() == trimmed.len() {
        trimmed
    } else {
        without_hashes.trim_end_matches([' ', '\t'])
    };
    Some((text.to_string(), line_end))
}

/// A link in a skill document: a path in the skill folder, from the linking
/// document's folder as pi resolves a skill's relative paths, and a heading. An
/// absolute path or a `..` past the folder stays, for the route to refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillLink {
    pub document: String,
    pub anchor: String,
}

pub fn resolve_skill_link(href: &str, from_document: &str) -> SkillLink {
    let hash = href.find('#');
    let (link_path, anchor) = match hash {
        Some(index) => (&href[..index], &href[index + 1..]),
        None => (href, ""),
    };
    let link_path = decode_uri_component(link_path);
    let anchor = decode_uri_component(anchor);
    if link_path.is_empty() {
        return SkillLink {
            document: from_document.to_string(),
            anchor,
        };
    }
    if link_path.starts_with('/') {
        return SkillLink {
            document: link_path,
            anchor,
        };
    }
    let mut parts: Vec<&str> = from_document.split('/').collect();
    parts.pop();
    for part in link_path.split('/') {
        if part == ".." && !parts.is_empty() && parts.last() != Some(&"..") {
            parts.pop();
        } else if part == ".." && parts.is_empty() {
            parts.push("..");
            parts.push("..");
        } else if !part.is_empty() && part != "." {
            parts.push(part);
        }
    }
    SkillLink {
        document: parts.join("/"),
        anchor,
    }
}

/// `decodeURIComponent`: percent escapes decode to UTF-8; anything malformed is
/// left as it was.
fn decode_uri_component(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = &value[index + 1..index + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| value.to_string())
}

/// `loadSkills`' selection: the current file while it is still listed, else the
/// first invocable skill, else the first skill, else none.
pub fn skill_selection(list: &[SkillLike], current: Option<&str>) -> Option<String> {
    if let Some(current) = current {
        if list.iter().any(|skill| skill.file_path == current) {
            return Some(current.to_string());
        }
    }
    list.iter()
        .find(|skill| !skill.disable_model_invocation)
        .or_else(|| list.first())
        .map(|skill| skill.file_path.clone())
}

/// `loadSkills`: `d.skills ?? []`, `d.diagnostics ?? []`,
/// `d.projectResourcesLoaded ?? true`.
pub fn skills_response_defaults(
    skills: Option<Vec<String>>,
    diagnostics: Option<usize>,
    project_resources_loaded: Option<bool>,
) -> (Vec<String>, usize, bool) {
    (
        skills.unwrap_or_default(),
        diagnostics.unwrap_or(0),
        project_resources_loaded.unwrap_or(true),
    )
}

/// `checkForUpdates(skill?)`: one skill's key, or every installed skill's.
pub fn update_check_targets(skill: Option<&SkillLike>, skills: &[SkillLike]) -> Vec<String> {
    let targets: Vec<&SkillLike> = match skill {
        Some(skill) => vec![skill],
        None => skills.iter().filter(|skill| skill.has_install).collect(),
    };
    targets
        .iter()
        .filter_map(|skill| {
            update_key(
                skill.has_install,
                skill.install_scope.as_deref(),
                skill.install_package.as_deref(),
            )
        })
        .collect()
}

/// `checkForUpdates` returns early with no keys.
pub fn update_check_allowed(keys: &[String]) -> bool {
    !keys.is_empty()
}

/// The update status map's key: `${update.scope}\0${update.package}`.
pub fn update_status_key(scope: &str, package: &str) -> String {
    format!("{}\u{0}{}", scope, package)
}

/// The i18n keys the panel renders.
pub const SKILLS_KEY_READ_ONLY: &str = "skills.readOnly";
pub const SKILLS_KEY_NAME_COLLISION: &str = "skills.nameCollision";

/// The endpoints the panel asks.
pub const SKILLS_ENDPOINT: &str = "/api/skills";
pub const SKILLS_CHECK_ENDPOINT: &str = "/api/skills/check";
pub const SKILLS_JSON_CONTENT_TYPE: &str = "application/json";

/// `fetch(`/api/skills?cwd=${encodeURIComponent(cwd)}`)`.
pub fn skills_list_url(cwd: &str) -> String {
    format!("{}?cwd={}", SKILLS_ENDPOINT, encode_uri_component(cwd))
}

/// `JSON.stringify({ cwd, package, scope })` — a check of one skill names its
/// package and scope; a check of all of them names neither.
pub fn skills_check_body(cwd: &str, skill: Option<&SkillLike>) -> String {
    format!(
        "{{\"cwd\":{},\"package\":{},\"scope\":{}}}",
        json_string(cwd),
        json_string_or_null(skill.and_then(|skill| skill.install_package.as_deref())),
        json_string_or_null(skill.and_then(|skill| skill.install_scope.as_deref()))
    )
}

fn json_string_or_null(value: Option<&str>) -> String {
    match value {
        Some(value) => json_string(value),
        None => "null".to_string(),
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

// TODO(untranslated): the JSX trees (`SkillsConfig`, `SkillDetail`,
// `AddSkillPanel`), `useState`/`useEffect`/`useCallback`, `MarkdownBody`, the
// `SettingsUi` split view, `readJsonOrThrow` (lib/fetch-json),
// `errorMessage` (lib/errors), `getLastSettingsSelection`/
// `setLastSettingsSelection` (lib/settings-navigation),
// `projectTrustReloadKey` (components/settings-ui-helpers) and the install and
// update flows' effects — React rendering and those lookups are not translated
// here.

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(path: &str, dormant: bool) -> SkillLike {
        SkillLike {
            file_path: path.to_string(),
            disable_model_invocation: dormant,
            has_install: false,
            install_scope: None,
            install_package: None,
        }
    }

    #[test]
    fn skills_config_matches_source() {
        assert_eq!(SKILLS_CONFIG_COMPONENT, "SkillsConfig");
        assert_eq!(SKILLS_ENDPOINT, "/api/skills");
        assert_eq!(SKILLS_CHECK_ENDPOINT, "/api/skills/check");
    }
    #[test]
    fn scopes() {
        assert_eq!(source_label(Some("user"), None), SkillScope::Global);
        assert_eq!(source_label(None, Some("user")), SkillScope::Global);
        assert_eq!(source_label(Some("project"), None), SkillScope::Project);
        assert_eq!(source_label(None, Some("project")), SkillScope::Project);
        assert_eq!(source_label(Some("path"), None), SkillScope::Path);
        assert_eq!(source_label(None, None), SkillScope::Path);
        assert_eq!(scope_label(SkillScope::Project), "skills.scope.project");
        assert_eq!(scope_label(SkillScope::Global), "skills.scope.global");
        assert_eq!(scope_label(SkillScope::Path), "skills.scope.path");
    }
    #[test]
    fn ordering_and_group_switches() {
        let skills = vec![skill("a", false), skill("b", true), skill("c", false)];
        let ordered = order_skills_by_dormancy(&skills, |skill| skill.disable_model_invocation);
        assert_eq!(
            ordered.iter().map(|skill| skill.file_path.as_str()).collect::<Vec<_>>(),
            vec!["a", "c", "b"]
        );
        let to_enable = skills_to_switch(&skills, true, |skill| skill.disable_model_invocation);
        assert_eq!(
            to_enable.iter().map(|skill| skill.file_path.as_str()).collect::<Vec<_>>(),
            vec!["b"]
        );
        let to_disable = skills_to_switch(&skills, false, |skill| skill.disable_model_invocation);
        assert_eq!(
            to_disable.iter().map(|skill| skill.file_path.as_str()).collect::<Vec<_>>(),
            vec!["a", "c"]
        );
    }
    #[test]
    fn bulk_results() {
        let skills = vec![skill("a", false), skill("b", false)];
        let results = vec![
            SkillToggleResult {
                file_path: "a".to_string(),
                error: None,
                code: None,
            },
            SkillToggleResult {
                file_path: "b".to_string(),
                error: Some("read only".to_string()),
                code: Some("read_only".to_string()),
            },
        ];
        let applied = apply_skill_toggle_results(
            &skills,
            &results,
            true,
            |skill| skill.file_path.as_str(),
            |skill, flag| SkillLike {
                disable_model_invocation: flag,
                ..skill.clone()
            },
        );
        assert!(applied[0].disable_model_invocation);
        assert!(!applied[1].disable_model_invocation);
        assert_eq!(
            skill_toggle_error(Some("read_only"), Some("ignored")),
            SkillToggleError::Key("skills.readOnly")
        );
        assert_eq!(
            skill_toggle_error(None, Some("boom")),
            SkillToggleError::Text(Some("boom".to_string()))
        );
    }
    #[test]
    fn diagnostics() {
        let line = skill_diagnostic_text(
            &SkillDiagnostic {
                kind: "warning".to_string(),
                message: "bad".to_string(),
                path: Some("/p/skills/a/SKILL.md".to_string()),
                collision: None,
            },
            "/p",
        );
        assert_eq!(line, SkillDiagnosticText::Line("warning: ./skills/a/SKILL.md: bad".to_string()));
        let no_path = skill_diagnostic_text(
            &SkillDiagnostic {
                kind: "warning".to_string(),
                message: "bad".to_string(),
                path: None,
                collision: None,
            },
            "/p",
        );
        assert_eq!(no_path, SkillDiagnosticText::Line("warning: bad".to_string()));
        let collision = skill_diagnostic_text(
            &SkillDiagnostic {
                kind: "warning".to_string(),
                message: String::new(),
                path: Some("ignored".to_string()),
                collision: Some(NameCollision {
                    name: "a".to_string(),
                    winner_path: "/p/skills/a/SKILL.md".to_string(),
                    loser_path: "/p/other/a/SKILL.md".to_string(),
                }),
            },
            "/p",
        );
        assert_eq!(
            collision,
            SkillDiagnosticText::NameCollision {
                name: "a".to_string(),
                kept: "./skills/a/SKILL.md".to_string(),
                skipped: "./other/a/SKILL.md".to_string()
            }
        );
    }
    #[test]
    fn install_keys_and_versions() {
        assert_eq!(update_key(false, Some("global"), Some("pkg")), None);
        assert_eq!(
            update_key(true, Some("global"), Some("pkg")),
            Some("global\u{0}pkg".to_string())
        );
        assert_eq!(update_key(true, None, None), Some("\u{0}".to_string()));
        assert_eq!(short_version(Some("1.2.3"), "?"), "1.2.3");
        assert_eq!(short_version(Some("1234567890"), "?"), "12345678");
        assert_eq!(short_version(None, "?"), "?");
        assert_eq!(short_version(Some(""), "?"), "?");
        assert_eq!(update_status_key("global", "pkg"), "global\u{0}pkg");
    }
    #[test]
    fn instruction_bodies() {
        assert_eq!(
            skill_instructions_body("---\nname: a\n---\n\n# A\n\nBody\n", None),
            "# A\n\nBody"
        );
        // A first heading that only repeats the name is dropped.
        assert_eq!(
            skill_instructions_body("---\nname: a\n---\n# A\n\nBody\n", Some("a")),
            "Body"
        );
        // A different heading stays.
        assert_eq!(
            skill_instructions_body("# Other\n\nBody\n", Some("a")),
            "# Other\n\nBody"
        );
        // A closing hash run is part of the heading, not of its text.
        assert_eq!(
            skill_instructions_body("## A ##\n\nBody\n", Some(" a ")),
            "Body"
        );
        assert_eq!(skill_instructions_body("Body", None), "Body");
        assert_eq!(skill_instructions_body("", Some("a")), "");
    }
    #[test]
    fn links() {
        assert_eq!(
            resolve_skill_link("other.md#top", "skills/a/SKILL.md"),
            SkillLink {
                document: "skills/a/other.md".to_string(),
                anchor: "top".to_string()
            }
        );
        assert_eq!(
            resolve_skill_link("#top", "skills/a/SKILL.md"),
            SkillLink {
                document: "skills/a/SKILL.md".to_string(),
                anchor: "top".to_string()
            }
        );
        assert_eq!(
            resolve_skill_link("/abs/path.md", "skills/a/SKILL.md"),
            SkillLink {
                document: "/abs/path.md".to_string(),
                anchor: String::new()
            }
        );
        assert_eq!(
            resolve_skill_link("../b/SKILL.md", "skills/a/SKILL.md"),
            SkillLink {
                document: "skills/b/SKILL.md".to_string(),
                anchor: String::new()
            }
        );
        // A `..` past the folder stays, for the route to refuse.
        assert_eq!(
            resolve_skill_link("../../../x.md", "skills/a/SKILL.md").document,
            "../../x.md"
        );
        assert_eq!(
            resolve_skill_link("./x.md", "skills/a/SKILL.md").document,
            "skills/a/x.md"
        );
        assert_eq!(
            resolve_skill_link("a%20b.md", "skills/a/SKILL.md").document,
            "skills/a/a b.md"
        );
        // A malformed escape stays as it was.
        assert_eq!(
            resolve_skill_link("%E0%A4%A", "skills/a/SKILL.md").document,
            "skills/a/%E0%A4%A"
        );
    }
    #[test]
    fn selection_and_requests() {
        let list = vec![skill("a", true), skill("b", false)];
        assert_eq!(skill_selection(&list, Some("a")).as_deref(), Some("a"));
        assert_eq!(skill_selection(&list, Some("gone")).as_deref(), Some("b"));
        assert_eq!(skill_selection(&list, None).as_deref(), Some("b"));
        assert_eq!(skill_selection(&[], None), None);
        let dormant_only = vec![skill("a", true)];
        assert_eq!(skill_selection(&dormant_only, None).as_deref(), Some("a"));
        assert_eq!(
            skills_response_defaults(None, None, None),
            (Vec::new(), 0, true)
        );
        let installed = SkillLike {
            has_install: true,
            install_scope: Some("global".to_string()),
            install_package: Some("pkg".to_string()),
            ..skill("a", false)
        };
        let skills = vec![installed.clone(), skill("b", false)];
        assert_eq!(update_check_targets(Some(&installed), &skills), vec!["global\u{0}pkg".to_string()]);
        assert_eq!(update_check_targets(None, &skills), vec!["global\u{0}pkg".to_string()]);
        assert!(update_check_allowed(&["k".to_string()]));
        assert!(!update_check_allowed(&[]));
        assert_eq!(skills_list_url("/p a"), "/api/skills?cwd=%2Fp%20a");
        assert_eq!(
            skills_check_body("/p", None),
            "{\"cwd\":\"/p\",\"package\":null,\"scope\":null}"
        );
        assert_eq!(
            skills_check_body("/p", Some(&installed)),
            "{\"cwd\":\"/p\",\"package\":\"pkg\",\"scope\":\"global\"}"
        );
    }
}
