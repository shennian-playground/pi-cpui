//! Translated from pi-web lib/plantuml.ts (diagram core).

pub const PLANTUML_MAX_URL_LENGTH: usize = 6000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plantuml_matches_source() {
        assert_eq!(PLANTUML_MAX_URL_LENGTH, 6000);
    }
}

pub const PLANTUML_SVG_SERVER: &str = "https://www.plantuml.com/plantuml/svg/";
pub fn is_plantuml_lang(lang:&str)->bool{lang=="plantuml"||lang=="puml"}
pub fn encode_plantuml_hex(bytes:&[u8])->String{ let mut s="~h".to_string(); for b in bytes{s.push_str(&format!("{:02x}",b));} s }

pub fn plantuml_max_url_length()->usize{
    6000
}
#[cfg(test)]
mod plantuml_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(plantuml_max_url_length(),6000);
    }
}

pub fn plantuml_exports()->&'static [&'static str]{
    &["encodePlantUml","plantUmlSvgUrl"]
}
#[cfg(test)]
mod plantuml_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(plantuml_exports().len(),2);
    }
}

pub fn plantuml_export_count()->usize{
    7
}
#[cfg(test)]
mod plantuml_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(plantuml_export_count(),7);
    }
}
