//! Translated from pi-web lib/startup-issues.ts (session core).

pub const STARTUP_ISSUE_LIMIT: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_issues_matches_source() {
        assert_eq!(STARTUP_ISSUE_LIMIT, 8);
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct StartupIssue {
    pub issue_type: String,
    pub message: String,
}
pub fn startup_issue_with_path(message:&str,path:Option<&str>)->String{
    match path {
        Some(path) if !message.replace('\\',"/").contains(&path.replace('\\',"/"))=>format!("{path}: {message}"),
        _=>message.to_string(),
    }
}
pub fn collect_startup_issues(
    diagnostics:&[(String,String,Option<String>)],
    models_json_error:Option<&str>,
    extension_errors:&[(String,String)],
    extension_warnings:&[(String,String)],
)->Vec<StartupIssue>{
    let models_diagnostic=models_json_error.map(|error|format!("models.json error: {error}"));
    let mut issues=Vec::new();
    for (kind,message,path) in diagnostics {
        if Some(message)==models_diagnostic.as_ref() { continue; }
        if kind=="error" || kind=="warning" {
            issues.push(StartupIssue{issue_type:kind.clone(),message:startup_issue_with_path(message,path.as_deref())});
        }
    }
    for (path,error) in extension_errors {
        issues.push(StartupIssue{issue_type:"error".into(),message:startup_issue_with_path(error,Some(path))});
    }
    for (path,warning) in extension_warnings {
        issues.push(StartupIssue{issue_type:"warning".into(),message:format!("Extension: {}",startup_issue_with_path(warning,Some(path)))});
    }
    issues
}
pub fn limit_startup_notices(issues:&[StartupIssue])->Vec<StartupIssue>{
    if issues.len()<=STARTUP_ISSUE_LIMIT { return issues.to_vec(); }
    let mut shown=issues[..STARTUP_ISSUE_LIMIT-1].to_vec();
    shown.push(StartupIssue{issue_type:"warning".into(),message:format!("{} more startup issues: see the server log",issues.len()-shown.len())});
    shown
}
pub fn extension_error_message(extension_path:Option<&str>,error:&str)->String{
    match extension_path {
        Some(path) if !path.is_empty() && !path.starts_with("custom-ui:") && !path.starts_with("extension-widget:")=>{
            format!("Extension \"{path}\" error: {error}")
        }
        _=>error.to_string(),
    }
}
#[cfg(test)]
mod startup_issues_extra_tests {
    use super::*;
    #[test]
    fn collect_and_limit_match_source() {
        let diagnostics=vec![
            ("error".into(),"models.json error: bad".into(),None),
            ("warning".into(),"careful".into(),Some("/x.ts".into())),
            ("info".into(),"skip".into(),None),
        ];
        let issues=collect_startup_issues(&diagnostics,Some("bad"),&[("/y.ts".into(),"boom".into())],&[]);
        assert_eq!(issues.len(),2);
        assert_eq!(issues[0].message,"/x.ts: careful");
        assert_eq!(extension_error_message(Some("custom-ui:x"),"bad"),"bad");
        assert_eq!(extension_error_message(Some("/x.ts"),"bad"),"Extension \"/x.ts\" error: bad");
    }
}
