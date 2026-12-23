//! Translated from pi-web lib/initial-navigation.ts.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InitialNavigation {
    pub requested_cwd: Option<String>,
    pub session_id: Option<String>,
    pub session_from_tab: bool,
    pub sidebar_collapsed: bool,
}

pub fn get_initial_navigation(cwd: Option<&str>, session: Option<&str>, sidebar: Option<&str>) -> InitialNavigation {
    let requested_cwd = cwd.map(str::trim).filter(|value| !value.is_empty()).map(str::to_string);
    InitialNavigation {
        session_id: if requested_cwd.is_some() {
            None
        } else {
            session.filter(|value| !value.is_empty()).map(str::to_string)
        },
        requested_cwd,
        session_from_tab: false,
        sidebar_collapsed: sidebar == Some("collapsed"),
    }
}

pub fn linked_session_id(navigation: &InitialNavigation) -> Option<&str> {
    if navigation.session_from_tab {
        None
    } else {
        navigation.session_id.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_matches_source() {
        let nav = get_initial_navigation(Some(" /tmp "), Some("s"), Some("collapsed"));
        assert_eq!(nav.requested_cwd.as_deref(), Some("/tmp"));
        assert!(nav.session_id.is_none());
        assert!(nav.sidebar_collapsed);
    }
}

pub fn without_cwd_parameter(search:&str)->String{ let s=search.trim_start_matches('?'); s.split('&').filter(|p|!p.is_empty()&&!p.starts_with("cwd=")&&*p!="cwd").collect::<Vec<_>>().join("&") }
