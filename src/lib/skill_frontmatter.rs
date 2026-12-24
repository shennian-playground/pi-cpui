//! Translated from pi-web lib/skill-frontmatter.ts (session core).

pub const SKILL_FRONTMATTER_MODULE: &str = "skill-frontmatter";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skill_frontmatter_matches_source() {
        assert_eq!(SKILL_FRONTMATTER_MODULE, "skill-frontmatter");
    }
}

pub fn set_disable_model_invocation(content:&str,disable:bool,has_key:bool)->Result<String,String>{
    const KEY:&str="disable-model-invocation";
    if !disable && !has_key { return Ok(content.to_string()); }
    let bom=content.starts_with('\u{feff}');
    let body=if bom {&content['\u{feff}'.len_utf8()..]} else {content};
    let prefix=if bom {"\u{feff}"} else {""};
    if !body.starts_with("---") {
        if disable {
            return Ok(format!("{prefix}---\n{KEY}: true\n---\n{body}"));
        }
        return Err(format!("Cannot edit {KEY}: unsupported frontmatter formatting"));
    }
    let Some(opening_end)=body.find('\n').map(|index|index+1) else {
        return Err(format!("Cannot edit {KEY}: unsupported frontmatter formatting"));
    };
    let rest=&body[opening_end..];
    let Some(closing_rel)=rest.find("\n---") else {
        return Err(format!("Cannot edit {KEY}: unsupported frontmatter formatting"));
    };
    let head=&rest[..closing_rel];
    let tail=&rest[closing_rel..];
    let mut lines:Vec<String>=head.lines().map(|line|line.to_string()).collect();
    let key_index=lines.iter().position(|line|{
        let trimmed=line.trim_start();
        trimmed.starts_with(&format!("{KEY}:")) || trimmed.starts_with(&format!("\"{KEY}\":")) || trimmed.starts_with(&format!("'{KEY}':"))
    });
    if disable {
        match key_index {
            Some(index)=>lines[index]=format!("{KEY}: true"),
            None=>lines.insert(0,format!("{KEY}: true")),
        }
    } else {
        match key_index {
            Some(index)=>{lines.remove(index);}
            None=>return Err(format!("Cannot edit {KEY}: unsupported frontmatter formatting")),
        }
    }
    Ok(format!("{prefix}{}{}{tail}",&body[..opening_end],lines.join("\n")))
}
#[cfg(test)]
mod skill_frontmatter_extra_tests {
    use super::*;
    #[test]
    fn toggle_rules_match_source() {
        assert_eq!(set_disable_model_invocation("hello",true,false).unwrap(),"---\ndisable-model-invocation: true\n---\nhello");
        assert_eq!(set_disable_model_invocation("hello",false,false).unwrap(),"hello");
        let updated=set_disable_model_invocation("---\nname: x\ndisable-model-invocation: false\n---\nbody",true,true).unwrap();
        assert!(updated.contains("disable-model-invocation: true"));
        let removed=set_disable_model_invocation(&updated,false,true).unwrap();
        assert!(!removed.contains("disable-model-invocation"));
    }
}
