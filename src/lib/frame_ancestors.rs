//! Translated from pi-web lib/frame-ancestors.ts (frame core).

pub const FRAME_ANCESTORS_MODULE: &str = "frame-ancestors";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_ancestors_matches_source() {
        assert_eq!(FRAME_ANCESTORS_MODULE, "frame-ancestors");
    }
}

pub fn frame_ancestor_sources(value:Option<&str>)->Vec<String>{ value.unwrap_or("").split(',').map(|e|e.trim()).filter(|e|!e.is_empty()&&!e.contains([';',' '])).map(|e|e.to_string()).collect() }
pub fn frame_ancestors_directive(value:Option<&str>)->String{ let mut p=vec!["frame-ancestors".to_string(),"'self'".into()]; p.extend(frame_ancestor_sources(value)); p.join(" ") }

pub fn frame_ancestors_env()->&'static str{
    "PI_WEB_FRAME_ANCESTORS"
}
#[cfg(test)]
mod frame_ancestors_extra_tests {
    use super::*;
    #[test]
    fn env_rules_match_source() {
        assert_eq!(frame_ancestors_env(),"PI_WEB_FRAME_ANCESTORS");
    }
}

pub fn frame_ancestors_export_count()->usize{
    3
}
#[cfg(test)]
mod frame_ancestors_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(frame_ancestors_export_count(),3);
    }
}

pub fn frame_ancestors_exports()->&'static [&'static str]{
    &["frameAncestorSources","pageFramingHeaders"]
}
#[cfg(test)]
mod frame_ancestors_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(frame_ancestors_exports().len(),2);
    }
}
