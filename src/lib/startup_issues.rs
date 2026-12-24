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
        Some(path) if !path.is_empty() && !pi_web_error_key(path)=>{
            format!("Extension \"{path}\" error: {error}")
        }
        _=>error.to_string(),
    }
}

/// pi-web's own `extension_error`s (a custom panel's input, a widget factory)
/// carry a key, not a path: `/^(?:custom-ui|extension-widget):/`.
pub fn pi_web_error_key(key: &str) -> bool {
    key.starts_with("custom-ui:") || key.starts_with("extension-widget:")
}

/// `createShownNotices(limit)`: the notice ids a page has shown. A session's
/// wrapper tells its startup issues to every stream it opens, under the same
/// ids, so a reconnect or a return to the session would say them again.
/// Remembers the latest `limit` ids; true the first time an id is seen.
#[derive(Debug)]
pub struct ShownNotices {
    limit: usize,
    shown: Vec<String>,
}

impl ShownNotices {
    /// `createShownNotices(limit = 200)`.
    pub fn new(limit: usize) -> Self {
        Self { limit, shown: Vec::new() }
    }

    /// `shown(id)`: true the first time, false afterwards.
    pub fn first_time(&mut self, id: &str) -> bool {
        if self.shown.iter().any(|shown| shown == id) {
            return false;
        }
        self.shown.push(id.to_string());
        if self.shown.len() > self.limit {
            // `shown.delete(shown.values().next().value)`: the oldest insertion.
            self.shown.remove(0);
        }
        true
    }
}

impl Default for ShownNotices {
    fn default() -> Self {
        Self::new(200)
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
        assert_eq!(extension_error_message(Some("extension-widget:y"),"bad"),"bad");
        assert_eq!(extension_error_message(Some(""),"bad"),"bad");
    }

    #[test]
    fn limit_keeps_a_count_of_the_rest() {
        let issues: Vec<StartupIssue> = (0..10)
            .map(|index| StartupIssue { issue_type: "error".into(), message: format!("e{index}") })
            .collect();
        let shown = limit_startup_notices(&issues);
        assert_eq!(shown.len(), STARTUP_ISSUE_LIMIT);
        assert_eq!(shown.last().unwrap().issue_type, "warning");
        // `issues.length - shown.length` counts the summary itself.
        assert_eq!(shown.last().unwrap().message, "3 more startup issues: see the server log");
        assert_eq!(limit_startup_notices(&issues[..3]).len(), 3);
    }

    #[test]
    fn warnings_are_prefixed() {
        let issues = collect_startup_issues(&[], None, &[], &[("/w.ts".into(), "slow".into())]);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].issue_type, "warning");
        assert_eq!(issues[0].message, "Extension: /w.ts: slow");
    }

    #[test]
    fn shown_notices_remember_the_latest_ids() {
        let mut shown = ShownNotices::new(2);
        assert!(shown.first_time("a"));
        assert!(!shown.first_time("a"));
        assert!(shown.first_time("b"));
        assert!(shown.first_time("c"));
        // `a` has fallen out of the window.
        assert!(shown.first_time("a"));
        assert!(!shown.first_time("c"));
        assert_eq!(ShownNotices::default().limit, 200);
    }
}
