//! Translated from pi-web lib/forget-requested-cwd.ts.
//!
//! Forget a folder this tab was asked to open, so a reload does not ask again:
//! this tab's remembered composer for it and the address's own `cwd`.
//!
//! TODO(untranslated): forgetRequestedCwd's `router.replace` and
//! `clearTabOpenNewSession` are host calls; `forget_requested_cwd_url` and
//! `ForgetRequestedCwd` carry the same decisions to the caller.

use crate::lib::initial_navigation::without_cwd_parameter;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgetRequestedCwd {
    /// The `clearTabOpenNewSession(cwd)` call.
    pub clear_tab_cwd: String,
    /// The URL to replace, or None when the search did not change.
    pub next_href: Option<String>,
    /// `router.replace(..., { scroll: false })`.
    pub scroll: bool,
}

/// `forgetRequestedCwd(cwd, router, location)`'s pure part.
pub fn forget_requested_cwd_url(cwd: &str, pathname: &str, search: &str) -> ForgetRequestedCwd {
    let search = search.strip_prefix('?').unwrap_or(search);
    let next = without_cwd_parameter(search);
    let next_href = if next != search {
        Some(format!("{pathname}{}", if next.is_empty() { String::new() } else { format!("?{next}") }))
    } else {
        None
    };
    ForgetRequestedCwd {
        clear_tab_cwd: cwd.to_string(),
        next_href,
        scroll: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_the_cwd_parameter() {
        let result = forget_requested_cwd_url("/repo", "/", "?cwd=%2Frepo&tab=1");
        assert_eq!(result.next_href.as_deref(), Some("/?tab=1"));
        assert_eq!(result.clear_tab_cwd, "/repo");
        assert!(!result.scroll);
    }

    #[test]
    fn leaves_the_url_alone_without_cwd() {
        let result = forget_requested_cwd_url("/repo", "/chat", "?tab=1");
        assert_eq!(result.next_href, None);
    }

    #[test]
    fn an_empty_search_drops_the_question_mark() {
        assert_eq!(
            forget_requested_cwd_url("/repo", "/", "?cwd=/repo").next_href.as_deref(),
            Some("/")
        );
        assert_eq!(
            forget_requested_cwd_url("/repo", "/", "cwd=/repo").next_href.as_deref(),
            Some("/")
        );
    }
}

#[cfg(test)]
mod forget_requested_cwd_depth_tests {
    use super::*;

    #[test]
    fn only_the_cwd_parameter_is_dropped() {
        // `withoutCwdParameter` on the search, the
        // pathname kept, `scroll: false`.
        let result = forget_requested_cwd_url("/repo", "/chat", "?cwd=%2Frepo&tab=1");
        assert_eq!(result.clear_tab_cwd, "/repo");
        assert_eq!(result.next_href.as_deref(), Some("/chat?tab=1"));
        assert!(!result.scroll);
    }

    #[test]
    fn an_empty_search_after_the_drop_keeps_no_question_mark() {
        assert_eq!(
            forget_requested_cwd_url("/repo", "/", "?cwd=/repo").next_href.as_deref(),
            Some("/")
        );
        // A search that never had the parameter is
        // not replaced.
        assert_eq!(
            forget_requested_cwd_url("/repo", "/chat", "?tab=1").next_href,
            None
        );
        assert_eq!(
            forget_requested_cwd_url("/repo", "/chat", "").next_href,
            None
        );
    }

    #[test]
    fn the_url_is_replaced_not_rewritten() {
        // The href is `pathname + ?next`, never the
        // full old address.
        let result = forget_requested_cwd_url("/repo", "/deep/chat", "?cwd=/repo&cwd=/other");
        assert_eq!(result.next_href.as_deref(), Some("/deep/chat"));
    }
}
