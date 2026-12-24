//! Translated from pi-web components/AgentsConfig.tsx (numeric layout).

pub const AGENTS_FIELD_HEIGHT: f32 = 34.0;
pub const AGENTS_FIELD_RADIUS: f32 = 5.0;
pub const AGENTS_FIELD_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agents_config_matches_source() {
        assert_eq!(AGENTS_FIELD_HEIGHT, 34.0);
    }
}

pub fn duplicate_profile_name(name:&str,existing_names:&[&str])->String{
    let existing:Vec<String>=existing_names.iter().map(|value|value.to_ascii_lowercase()).collect();
    let base=format!("{}-copy",name);
    let mut candidate=base.clone();
    let mut suffix=2;
    while existing.contains(&candidate.to_ascii_lowercase()) {
        candidate=format!("{}-{}",base,suffix);
        suffix+=1;
    }
    candidate
}
#[cfg(test)]
mod agents_config_extra_tests {
    use super::*;
    #[test]
    fn duplicate_rules_match_source() {
        assert_eq!(duplicate_profile_name("agent",&["agent"]),"agent-copy");
        assert_eq!(duplicate_profile_name("agent",&["Agent-Copy"]),"agent-copy-2");
    }
}
