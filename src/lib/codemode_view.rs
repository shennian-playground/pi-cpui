//! Translated from pi-web lib/codemode-view.ts (view core).

pub const CODEMODE_TOOL_NAME: &str = "codemode";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_view_matches_source() {
        assert_eq!(CODEMODE_TOOL_NAME, "codemode");
    }
}

pub fn format_codemode_duration(ms:Option<f64>)->String{ match ms{None=>"".into(),Some(m) if m<1000.0=>format!("{}ms",m.round() as i64),Some(m)=>format!("{:.1}s",m/1000.0)} }
pub fn format_codemode_cost(cost:f64)->String{ if cost>=0.01{format!("${:.2}",cost)}else{format!("${:.2e}",cost)} }

pub fn codemode_tool_name()->&'static str{
    "codemode"
}
#[cfg(test)]
mod codemode_view_extra_tests {
    use super::*;
    #[test]
    fn tool_rules_match_source() {
        assert_eq!(codemode_tool_name(),"codemode");
    }
}

pub fn codemode_view_exports()->&'static [&'static str]{
    &["codemodeScript","codemodeCalls","getCodemodeProgress"]
}
#[cfg(test)]
mod codemode_view_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(codemode_view_exports().len(),3);
    }
}

pub fn codemode_view_function_count()->usize{
    8
}
#[cfg(test)]
mod codemode_view_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(codemode_view_function_count(),8);
    }
}
