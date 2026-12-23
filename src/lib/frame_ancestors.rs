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
