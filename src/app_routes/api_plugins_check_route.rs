//! Translated from pi-web
//! app/api/plugins/check/route.ts
//! (route core).
//!
//! POST /api/plugins/check —
//! the plugin updates available.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/plugins/check/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const PLUGINS_CHECK_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source
/// order.
pub const PLUGINS_CHECK_PAIR: &str =
    "source and scope must be provided together";
pub const PLUGINS_CHECK_NOT_FOUND: &str = "Configured package not found";

/// The answer's `updates` key.
pub const PLUGINS_CHECK_UPDATES_KEY: &str = "updates";

/// The 500 catch branch.
pub const PLUGINS_CHECK_ERROR_STATUS: u16 = 500;

/// The valid `scope` values.
pub const PLUGIN_SCOPES: [&str; 2] = ["global", "project"];

/// `typeof body.cwd === "string"
/// ? body.cwd : ""`.
pub fn check_cwd(raw: Option<&str>) -> String {
    raw.unwrap_or("").to_string()
}

/// `typeof body.source === "string"
/// ? body.source : undefined`.
pub fn check_source(raw: Option<&str>) -> Option<&str> {
    raw
}

/// `body.scope === "global" ||
/// body.scope === "project"`.
pub fn check_scope(raw: Option<&str>) -> Option<&str> {
    raw.filter(|scope| PLUGIN_SCOPES.contains(scope))
}

/// `(source && !scope) ||
/// (!source && scope)` → the
/// 400 pair check. JavaScript
/// treats an empty string as
/// falsy.
pub fn check_pair_invalid(source: Option<&str>, scope: Option<&str>) -> bool {
    js_truthy(source) != js_truthy(scope)
}

fn js_truthy(value: Option<&str>) -> bool {
    value.map(|value| !value.is_empty()).unwrap_or(false)
}

/// `source && scope ? { source,
/// scope } : undefined` — the
/// narrow filter.
pub fn check_filter<'a>(
    source: Option<&'a str>,
    scope: Option<&'a str>,
) -> Option<(&'a str, &'a str)> {
    match (source, scope) {
        (Some(source), Some(scope)) if js_truthy(Some(source)) && js_truthy(Some(scope)) => {
            Some((source, scope))
        }
        _ => None,
    }
}

/// `source && scope &&
/// updates.length === 0` → 404.
pub fn check_not_found(source: Option<&str>, scope: Option<&str>, updates_empty: bool) -> bool {
    js_truthy(source) && js_truthy(scope) && updates_empty
}

/// The POST flow, in source
/// order: CwdRefused, PairInvalid,
/// NotFound, Answered, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginsCheckDecision {
    CwdRefused,
    PairInvalid,
    NotFound,
    Answered,
    Failed,
}

pub fn plugins_check_decision(
    cwd_refused: bool,
    pair_invalid: bool,
    not_found: bool,
    ok: bool,
) -> PluginsCheckDecision {
    if cwd_refused {
        return PluginsCheckDecision::CwdRefused;
    }
    if pair_invalid {
        return PluginsCheckDecision::PairInvalid;
    }
    if not_found {
        return PluginsCheckDecision::NotFound;
    }
    if ok {
        PluginsCheckDecision::Answered
    } else {
        PluginsCheckDecision::Failed
    }
}

// TODO(untranslated): cwdAccessRefusal
// (lib/file-access.ts) and
// checkPluginUpdates
// (lib/plugin-updates.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn scope_and_pair() {
        assert_eq!(check_scope(Some("global")), Some("global"));
        assert_eq!(check_scope(Some("project")), Some("project"));
        assert_eq!(check_scope(Some("bogus")), None);
        assert_eq!(check_scope(None), None);
        assert_eq!(check_source(Some("x")), Some("x"));
        assert_eq!(check_source(None), None);
        assert!(check_pair_invalid(Some("x"), None));
        assert!(check_pair_invalid(None, Some("global")));
        assert!(!check_pair_invalid(Some("x"), Some("global")));
        assert!(!check_pair_invalid(None, None));
        assert!(!check_pair_invalid(Some(""), None));
        assert!(check_pair_invalid(Some(""), Some("global")));
    }
    #[test]
    fn filter_and_not_found() {
        assert_eq!(check_filter(Some("x"), Some("global")), Some(("x", "global")));
        assert_eq!(check_filter(Some("x"), None), None);
        assert_eq!(check_filter(None, Some("global")), None);
        assert!(!check_not_found(Some("x"), Some("global"), false));
        assert!(check_not_found(Some("x"), Some("global"), true));
        assert!(!check_not_found(Some("x"), None, true));
    }
    #[test]
    fn decision_and_constants() {
        assert_eq!(plugins_check_decision(true, false, false, true), PluginsCheckDecision::CwdRefused);
        assert_eq!(plugins_check_decision(false, true, false, true), PluginsCheckDecision::PairInvalid);
        assert_eq!(plugins_check_decision(false, false, true, true), PluginsCheckDecision::NotFound);
        assert_eq!(plugins_check_decision(false, false, false, true), PluginsCheckDecision::Answered);
        assert_eq!(plugins_check_decision(false, false, false, false), PluginsCheckDecision::Failed);
        assert_eq!(PLUGIN_SCOPES, ["global", "project"]);
        assert_eq!(PLUGINS_CHECK_PAIR, "source and scope must be provided together");
        assert_eq!(PLUGINS_CHECK_NOT_FOUND, "Configured package not found");
        assert_eq!(PLUGINS_CHECK_ERROR_STATUS, 500);
        assert_eq!(PLUGINS_CHECK_DYNAMIC, "force-dynamic");
        assert_eq!(check_cwd(None), "");
        assert_eq!(PLUGINS_CHECK_UPDATES_KEY, "updates");
    }
}
