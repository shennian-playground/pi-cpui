//! Translated from pi-web components/OAuthPastePanel.tsx.
//!
//! The paste step of a sign-in started on the server: what to do, an optional
//! line with a link to the sign-in page for when no browser window opened, and
//! one box for the redirected address or code. The box is always shown, since a
//! remote or phone browser cannot reach the server's own callback listener.
//!
//! TODO(untranslated): OAuthPastePanel the React markup (`<input>`, `<button>`,
//! `inputRef`, `ReactNode` messages). The keydown decision, the link check and
//! the submit gate are translated.

/// The parts of a keydown the paste box decides on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OAuthPasteKey {
    pub key: &'static str,
    pub meta_key: bool,
    pub ctrl_key: bool,
    /// True while an input method composes text: its Enter commits the text,
    /// nothing more.
    pub is_composing: bool,
    /// 229 while an input method handles the key: Safari reports the Enter that
    /// commits a composition with `isComposing` false.
    pub key_code: u32,
}

pub const PANEL_CLASS: &str = "oauth-paste-panel";
pub const MESSAGE_CLASS: &str = "oauth-paste-message";
pub const HINT_CLASS: &str = "oauth-paste-hint";
pub const ROW_CLASS: &str = "oauth-paste-row";
pub const INPUT_CLASS: &str = "oauth-paste-input";
pub const SUBMIT_CLASS: &str = "oauth-paste-submit";
/// The input-method key code that marks a handled Enter (Safari).
pub const COMPOSITION_KEY_CODE: u32 = 229;

/// `oauthPasteKeySubmits`: Enter, never while an input method composes, and
/// only with Cmd or Ctrl unless `plainEnterSubmits`.
pub fn oauth_paste_key_submits(event: OAuthPasteKey, plain_enter_submits: bool) -> bool {
    if event.key != "Enter" || event.is_composing || event.key_code == COMPOSITION_KEY_CODE {
        return false;
    }
    plain_enter_submits || event.meta_key || event.ctrl_key
}

/// `new URL(url).href` for an http(s) address: scheme and host are
/// lowercased, an empty path becomes `/`, and a default port (`:80` for http,
/// `:443` for https) is dropped. Other schemes and addresses without a host
/// are refused.
fn oauth_url_href(url: &str) -> Option<String> {
    let parsed = crate::lib::mcp_import_core::parse_url(url)?;
    if parsed.scheme != "https" && parsed.scheme != "http" {
        return None;
    }
    if parsed.hostname.is_empty() || parsed.hostname.chars().any(char::is_whitespace) {
        return None;
    }
    let mut href = String::new();
    href.push_str(&parsed.scheme);
    href.push_str("://");
    if !parsed.username.is_empty() || !parsed.password.is_empty() {
        href.push_str(&parsed.username);
        if !parsed.password.is_empty() {
            href.push(':');
            href.push_str(&parsed.password);
        }
        href.push('@');
    }
    href.push_str(&parsed.hostname);
    let default_port = if parsed.scheme == "https" { "443" } else { "80" };
    if !parsed.port.is_empty() && parsed.port != default_port && parsed.port.parse::<u32>().is_ok() {
        href.push(':');
        href.push_str(&parsed.port);
    }
    href.push_str(&parsed.pathname);
    href.push_str(&parsed.search);
    href.push_str(&parsed.hash);
    Some(href)
}

/// `oauthInfoLink`: the href only when it is http(s).
pub fn oauth_info_link(url: &str) -> Option<String> {
    oauth_url_href(url)
}

/// `canSubmit = !disabled && value.trim().length > 0`.
pub fn oauth_paste_can_submit(disabled: bool, value: &str) -> bool {
    !disabled && !value.trim().is_empty()
}

/// What the input's `onKeyDown` does: submit only when the key submits and the
/// box can.
pub fn oauth_paste_key_action(event: OAuthPasteKey, plain_enter_submits: bool, disabled: bool, value: &str) -> OAuthPasteAction {
    let submits = oauth_paste_key_submits(event, plain_enter_submits);
    if submits && oauth_paste_can_submit(disabled, value) {
        OAuthPasteAction::Submit
    } else {
        OAuthPasteAction::None
    }
}

/// The result of a keydown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthPasteAction {
    None,
    Submit,
}

/// The resolved props of one render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthPastePanelSpec {
    pub has_hint: bool,
    pub value: String,
    pub placeholder: String,
    pub submit_label: String,
    /// `aria-label={inputLabel}`; absent when the caller passed none.
    pub input_label: Option<String>,
    /// `disabled={disabled || undefined}` on the input.
    pub input_disabled: bool,
    pub can_submit: bool,
    /// The submit button's `disabled={!canSubmit}`.
    pub button_disabled: bool,
    pub plain_enter_submits: bool,
}

pub fn oauth_paste_panel_spec(
    value: &str,
    placeholder: &str,
    submit_label: &str,
    hint: Option<&str>,
    input_label: Option<&str>,
    disabled: bool,
    plain_enter_submits: bool,
) -> OAuthPastePanelSpec {
    let can_submit = oauth_paste_can_submit(disabled, value);
    OAuthPastePanelSpec {
        has_hint: hint.is_some(),
        value: value.to_string(),
        placeholder: placeholder.to_string(),
        submit_label: submit_label.to_string(),
        input_label: input_label.map(str::to_string),
        input_disabled: disabled,
        can_submit,
        button_disabled: !can_submit,
        plain_enter_submits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: &'static str, meta: bool, ctrl: bool) -> OAuthPasteKey {
        OAuthPasteKey { key, meta_key: meta, ctrl_key: ctrl, is_composing: false, key_code: 13 }
    }

    #[test]
    fn oauth_paste_panel_matches_source() {
        assert_eq!(PANEL_CLASS, "oauth-paste-panel");
        assert_eq!(COMPOSITION_KEY_CODE, 229);
    }

    #[test]
    fn enter_submits_only_with_a_modifier_unless_plain() {
        assert!(oauth_paste_key_submits(key("Enter", false, false), true));
        assert!(!oauth_paste_key_submits(key("Enter", false, false), false));
        assert!(oauth_paste_key_submits(key("Enter", true, false), false));
        assert!(oauth_paste_key_submits(key("Enter", false, true), false));
        assert!(!oauth_paste_key_submits(key("a", true, true), true));
    }

    #[test]
    fn composing_enter_never_submits() {
        let mut composing = key("Enter", false, false);
        composing.is_composing = true;
        assert!(!oauth_paste_key_submits(composing, true));
        let mut ime = key("Enter", false, false);
        ime.key_code = COMPOSITION_KEY_CODE;
        assert!(!oauth_paste_key_submits(ime, true));
    }

    #[test]
    fn only_http_links_become_hrefs() {
        assert_eq!(oauth_info_link("https://example.com/a"), Some("https://example.com/a".into()));
        assert_eq!(oauth_info_link("http://example.com"), Some("http://example.com/".into()));
        assert_eq!(oauth_info_link("javascript:alert(1)"), None);
        assert_eq!(oauth_info_link("not a url"), None);
        assert_eq!(oauth_info_link("https://"), None);
        assert_eq!(oauth_info_link(""), None);
    }

    #[test]
    fn submit_gate_and_spec() {
        assert!(!oauth_paste_can_submit(false, "   "));
        assert!(oauth_paste_can_submit(false, "code"));
        assert!(!oauth_paste_can_submit(true, "code"));
        assert_eq!(
            oauth_paste_key_action_submit(" code ", false, true, false),
            OAuthPasteAction::Submit
        );
        assert_eq!(
            oauth_paste_key_action_submit("   ", false, true, false),
            OAuthPasteAction::None
        );
        let spec = oauth_paste_panel_spec("abc", "Paste the code", "Continue", Some("hint"), None, false, true);
        assert!(spec.has_hint);
        assert!(spec.can_submit);
        assert!(!spec.button_disabled);
        assert!(!spec.input_disabled);
        assert_eq!(spec.input_label, None);
        let disabled = oauth_paste_panel_spec("abc", "", "Continue", None, Some("Code"), true, true);
        assert!(!disabled.can_submit);
        assert!(disabled.button_disabled);
        assert!(disabled.input_disabled);
        assert_eq!(disabled.input_label.as_deref(), Some("Code"));
    }

    fn oauth_paste_key_action_submit(value: &str, disabled: bool, plain: bool, meta: bool) -> OAuthPasteAction {
        oauth_paste_key_action(key("Enter", meta, false), plain, disabled, value)
    }
}

#[cfg(test)]
mod oauth_paste_panel_depth_tests {
    use super::*;

    #[test]
    fn href_normalises_scheme_host_path_and_default_ports() {
        assert_eq!(
            oauth_info_link("HTTPS://Example.COM/oauth/authorize"),
            Some("https://example.com/oauth/authorize".to_string())
        );
        assert_eq!(
            oauth_info_link("https://example.com"),
            Some("https://example.com/".to_string())
        );
        assert_eq!(
            oauth_info_link("https://example.com:443/callback?x=1#frag"),
            Some("https://example.com/callback?x=1#frag".to_string())
        );
        assert_eq!(
            oauth_info_link("http://example.com:80"),
            Some("http://example.com/".to_string())
        );
        assert_eq!(
            oauth_info_link("http://example.com:8080/a"),
            Some("http://example.com:8080/a".to_string())
        );
        assert_eq!(
            oauth_info_link("https://example.com:8443"),
            Some("https://example.com:8443/".to_string())
        );
    }

    #[test]
    fn non_http_or_hostless_addresses_are_not_links() {
        assert_eq!(oauth_info_link("ftp://example.com"), None);
        assert_eq!(oauth_info_link("mailto:user@example.com"), None);
        assert_eq!(oauth_info_link("https://"), None);
        assert_eq!(oauth_info_link("http://"), None);
        assert_eq!(oauth_info_link("https://exa mple.com"), None);
        assert_eq!(oauth_info_link("relative/path"), None);
    }

    #[test]
    fn credentials_stay_in_the_href() {
        assert_eq!(
            oauth_info_link("https://user:pass@Example.com/cb"),
            Some("https://user:pass@example.com/cb".to_string())
        );
    }

    #[test]
    fn key_submit_rules_cover_ime_and_modifiers() {
        let plain = OAuthPasteKey { key: "Enter", meta_key: false, ctrl_key: false, is_composing: false, key_code: 13 };
        assert_eq!(oauth_paste_key_submits(plain, true), true);
        assert_eq!(oauth_paste_key_submits(plain, false), false);
        assert_eq!(oauth_paste_key_submits(OAuthPasteKey { is_composing: true, ..plain }, true), false);
        assert_eq!(oauth_paste_key_submits(OAuthPasteKey { key_code: 229, ..plain }, true), false);
        assert_eq!(oauth_paste_key_submits(OAuthPasteKey { key: "Escape", ..plain }, true), false);
    }
}
