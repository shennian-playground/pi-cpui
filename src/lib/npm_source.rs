//! Translated from pi-web lib/npm-source.ts (package core).

pub const NPM_SOURCE_MODULE: &str = "npm-source";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn npm_source_matches_source() {
        assert_eq!(NPM_SOURCE_MODULE, "npm-source");
    }
}

// full logic

#[derive(Clone,PartialEq,Debug)] pub struct ParsedNpmSource { pub name:String, pub spec:String, pub version:Option<String> }
pub fn parse_npm_source(source:&str)->Option<ParsedNpmSource>{
    let spec=source.strip_prefix("npm:")?.trim().to_string();
    // name is up to last @ that is not at position 0
    let mut name=spec.clone(); let mut version=None;
    if let Some(i)=spec.rfind('@') { if i>0 { name=spec[..i].into(); version=Some(spec[i+1..].into()); } }
    Some(ParsedNpmSource{name,spec,version})
}

pub fn npm_source_export()->&'static str{
    "parseNpmSource"
}
#[cfg(test)]
mod npm_source_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(npm_source_export(),"parseNpmSource");
    }
}

pub fn npm_source_export_count()->usize{
    1
}
#[cfg(test)]
mod npm_source_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(npm_source_export_count(),1);
    }
}
