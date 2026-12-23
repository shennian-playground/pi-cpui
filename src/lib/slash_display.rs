//! Translated from pi-web lib/slash-display.ts.

#[derive(Clone, Debug, PartialEq)]
pub struct SkillExpansion {
    pub name: String,
    pub content: String,
    pub args: String,
}

pub fn parse_skill_expansion(text: &str) -> Option<SkillExpansion> {
    let rest = text.strip_prefix("<skill name=\"")?;
    let name_end = rest.find('"')?;
    let name = &rest[..name_end];
    if name.contains('\n') {
        return None;
    }
    let rest = rest[name_end..].strip_prefix("\" location=\"")?;
    let location_end = rest.find('"')?;
    let rest = rest[location_end..].strip_prefix("\">\nReferences are relative to ")?;
    let ref_end = rest.find(".\n\n")?;
    let body_and_tail = &rest[ref_end + 3..];
    let close = body_and_tail.rfind("\n</skill>")?;
    let after = &body_and_tail[close + 9..];
    let args = if after.is_empty() {
        String::new()
    } else {
        after.strip_prefix("\n\n")?.to_string()
    };
    let content_start = text.find('\n')? + 1;
    let tail_len = if args.is_empty() { 9 } else { 11 + args.len() };
    Some(SkillExpansion {
        name: name.to_string(),
        content: text[content_start..text.len() - tail_len].to_string(),
        args,
    })
}

pub fn skill_expansion_to_command(text: &str) -> Option<String> {
    let expansion = parse_skill_expansion(text)?;
    if expansion.args.is_empty() {
        Some(format!("/skill:{}", expansion.name))
    } else {
        Some(format!("/skill:{} {}", expansion.name, expansion.args))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slash_matches_source() {
        let text = "<skill name=\"demo\" location=\"/tmp/demo\">\nReferences are relative to /tmp.\n\nbody\n</skill>\n\nargs here";
        assert_eq!(skill_expansion_to_command(text).unwrap(), "/skill:demo args here");
        assert!(skill_expansion_to_command("plain").is_none());
    }
}
