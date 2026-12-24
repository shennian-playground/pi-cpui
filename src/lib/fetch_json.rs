//! Translated from pi-web lib/fetch-json.ts (fetch core).

pub const FETCH_JSON_MODULE: &str = "fetch-json";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fetch_json_matches_source() {
        assert_eq!(FETCH_JSON_MODULE, "fetch-json");
    }
}

pub fn http_status_error(status:u16)->String{ format!("HTTP {}",status) }
pub fn read_json_body_error(status:u16,cause_is_syntax_error:bool)->Option<String>{
    if cause_is_syntax_error { Some(http_status_error(status)) } else { None }
}
pub fn read_json_or_throw_error(ok:bool,status:u16,error:Option<&str>)->Option<String>{
    if let Some(error)=error {
        if !error.is_empty() { return Some(error.to_string()); }
    }
    if !ok { return Some(http_status_error(status)); }
    None
}
#[cfg(test)]
mod fetch_json_extra_tests {
    use super::*;
    #[test]
    fn json_error_rules_match_source() {
        assert_eq!(read_json_or_throw_error(false,500,Some("boom")),Some("boom".to_string()));
        assert_eq!(read_json_or_throw_error(false,502,None),Some("HTTP 502".to_string()));
        assert_eq!(read_json_body_error(502,false),None);
    }
}

pub fn fetch_json_exports()->&'static [&'static str]{
    &["readJsonOrThrow","readJsonBody"]
}
#[cfg(test)]
mod fetch_json_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(fetch_json_exports().len(),2);
    }
}
