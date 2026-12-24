//! Translated from pi-web app/login/page.tsx (route core).
//!
//! The login page's state machine and its two pure decisions: which message a
//! failed sign-in shows, and where a successful one sends the browser.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/login/page.tsx";

/// The i18n keys the page renders.
pub const LOGIN_KEY_INVALID_PASSWORD: &str = "auth.invalidPassword";
pub const LOGIN_KEY_LOGIN_FAILED: &str = "auth.loginFailed";
pub const LOGIN_KEY_TOO_MANY: &str = "auth.tooManyAttempts";
pub const LOGIN_KEY_PROMPT: &str = "auth.prompt";
pub const LOGIN_KEY_PASSWORD: &str = "auth.password";
pub const LOGIN_KEY_LOG_IN: &str = "auth.logIn";
pub const LOGIN_KEY_LOGGING_IN: &str = "auth.loggingIn";
pub const LOGIN_KEY_SHOW_PASSWORD: &str = "auth.showPassword";
pub const LOGIN_KEY_HIDE_PASSWORD: &str = "auth.hidePassword";

/// The endpoint and body the form posts.
pub const LOGIN_ENDPOINT: &str = "/api/web-auth";
pub const LOGIN_METHOD: &str = "POST";
pub const LOGIN_CONTENT_TYPE: &str = "application/json";
pub const LOGIN_PASSWORD_KEY: &str = "password";

/// The destination fallback.
pub const LOGIN_DEFAULT_DESTINATION: &str = "/";

/// The DOM ids and classes the page renders.
pub const LOGIN_PAGE_CLASS: &str = "web-login-page";
pub const LOGIN_SHELL_CLASS: &str = "web-login-shell";
pub const LOGIN_BRAND_CLASS: &str = "web-login-brand";
pub const LOGIN_FORM_CLASS: &str = "web-login-form";
pub const LOGIN_COMPOSER_CLASS: &str = "web-login-composer";
pub const LOGIN_LABEL_CLASS: &str = "web-login-label";
pub const LOGIN_REVEAL_CLASS: &str = "web-login-reveal";
pub const LOGIN_ERROR_CLASS: &str = "web-login-error";
pub const LOGIN_INPUT_ID: &str = "web-login-password";
pub const LOGIN_AUTOCOMPLETE: &str = "current-password";

/// `failureMessage(response)`: 401 → invalid password, anything but 429 →
/// login failed, 429 → too many attempts with the retry-after seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginFailure {
    InvalidPassword,
    LoginFailed,
    TooManyAttempts(f64),
}

pub fn login_failure(status: u16, retry_after_seconds: Option<f64>) -> LoginFailure {
    if status == 401 {
        return LoginFailure::InvalidPassword;
    }
    if status != 429 {
        return LoginFailure::LoginFailed;
    }
    LoginFailure::TooManyAttempts(login_retry_seconds(retry_after_seconds))
}

/// `Number.isFinite(seconds) && seconds > 0 ? seconds : 1` — the `seconds`
/// the too-many-attempts message interpolates.
pub fn login_retry_seconds(value: Option<f64>) -> f64 {
    match value {
        Some(seconds) if seconds.is_finite() && seconds > 0.0 => seconds,
        _ => 1.0,
    }
}

/// The i18n key a failure shows.
pub fn login_failure_key(status: u16) -> &'static str {
    match login_failure(status, None) {
        LoginFailure::InvalidPassword => LOGIN_KEY_INVALID_PASSWORD,
        LoginFailure::LoginFailed => LOGIN_KEY_LOGIN_FAILED,
        LoginFailure::TooManyAttempts(_) => LOGIN_KEY_TOO_MANY,
    }
}

/// `safeLoginDestination(next, origin)`: a `next` that does not start with `/`
/// is refused; otherwise the URL is resolved against the origin and only a
/// same-origin result is kept — `/\evil.example` and `/<TAB>/evil.example`
/// parse as another host, so a leading slash alone proves nothing.
///
/// TODO(untranslated): the URL parser (lib/login-destination.ts, another
/// line's file); this keeps the rule, not the parse.
pub fn safe_login_destination(next: Option<&str>, origin: &str) -> String {
    let next = match next {
        Some(next) if next.starts_with('/') => next,
        _ => return LOGIN_DEFAULT_DESTINATION.to_string(),
    };
    let resolved = resolve_against_origin(next, origin);
    match resolved {
        Some((resolved_origin, href)) if resolved_origin == origin => href,
        _ => LOGIN_DEFAULT_DESTINATION.to_string(),
    }
}

/// A URL parser's answer for a path-absolute `next`: the origin it lands on and
/// the href it produces.
fn resolve_against_origin(next: &str, origin: &str) -> Option<(String, String)> {
    // `//host/...` and the parser's `/\host` / `/<TAB>/host` equivalents leave
    // the origin behind.
    let rest = next.strip_prefix('/')?;
    let hostile = rest.starts_with('/')
        || rest.starts_with('\\')
        || rest.starts_with('\t')
        || rest.starts_with('\n')
        || rest.starts_with('\r');
    if hostile {
        return Some(("".to_string(), next.to_string()));
    }
    Some((origin.to_string(), format!("{}{}", origin, next)))
}

/// The form's state: `password`, `showPassword`, `busy`, `error`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoginState {
    pub password: String,
    pub show_password: bool,
    pub busy: bool,
    pub error: String,
}

/// `onChange`: the password, and the reveal switch goes back to hidden once
/// the field is empty.
pub fn login_password_changed(state: &LoginState, value: &str) -> LoginState {
    let mut next = state.clone();
    next.password = value.to_string();
    if value.is_empty() {
        next.show_password = false;
    }
    next
}

/// The input's `type`: `showPassword ? "text" : "password"`.
pub fn login_input_type(show_password: bool) -> &'static str {
    if show_password {
        "text"
    } else {
        "password"
    }
}

/// The reveal button's label: `showPassword ? hide : show`.
pub fn login_visibility_label(show_password: bool) -> &'static str {
    if show_password {
        LOGIN_KEY_HIDE_PASSWORD
    } else {
        LOGIN_KEY_SHOW_PASSWORD
    }
}

/// The submit button's label: `busy ? loggingIn : logIn`.
pub fn login_submit_label(busy: bool) -> &'static str {
    if busy {
        LOGIN_KEY_LOGGING_IN
    } else {
        LOGIN_KEY_LOG_IN
    }
}

/// `disabled={busy || !password}` — the submit button.
pub fn login_submit_disabled(busy: bool, password: &str) -> bool {
    busy || password.is_empty()
}

/// `disabled={busy}` — the password field.
pub fn login_input_disabled(busy: bool) -> bool {
    busy
}

/// `onClick: () => setShowPassword(visible => !visible)`.
pub fn login_toggle_visibility(show_password: bool) -> bool {
    !show_password
}

// TODO(untranslated): the JSX tree, `useI18n`, `fetch`, `window.location`,
// and the React state itself — DOM rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn failure_messages() {
        assert_eq!(login_failure(401, None), LoginFailure::InvalidPassword);
        assert_eq!(login_failure(500, None), LoginFailure::LoginFailed);
        assert_eq!(login_failure(429, Some(30.0)), LoginFailure::TooManyAttempts(30.0));
        assert_eq!(login_failure(429, Some(0.0)), LoginFailure::TooManyAttempts(1.0));
        assert_eq!(login_failure(429, None), LoginFailure::TooManyAttempts(1.0));
        assert_eq!(login_failure_key(401), "auth.invalidPassword");
        assert_eq!(login_failure_key(500), "auth.loginFailed");
        assert_eq!(login_failure_key(429), "auth.tooManyAttempts");
    }
    #[test]
    fn retry_seconds() {
        assert_eq!(login_retry_seconds(Some(0.0)), 1.0);
        assert_eq!(login_retry_seconds(Some(30.0)), 30.0);
        assert_eq!(login_retry_seconds(Some(f64::NAN)), 1.0);
        assert_eq!(login_retry_seconds(None), 1.0);
    }
    #[test]
    fn destination_rules() {
        assert_eq!(safe_login_destination(None, "http://pi"), "/");
        assert_eq!(safe_login_destination(Some("relative"), "http://pi"), "/");
        assert_eq!(safe_login_destination(Some("/chat"), "http://pi"), "http://pi/chat");
        assert_eq!(safe_login_destination(Some("/\\evil.example"), "http://pi"), "/");
        assert_eq!(safe_login_destination(Some("/\t/evil.example"), "http://pi"), "/");
        assert_eq!(safe_login_destination(Some("//evil.example"), "http://pi"), "/");
    }
    #[test]
    fn state_machine() {
        let state = LoginState::default();
        let typed = login_password_changed(&state, "pw");
        assert_eq!(typed.password, "pw");
        let shown = LoginState { show_password: true, ..typed.clone() };
        let cleared = login_password_changed(&shown, "");
        assert_eq!(cleared.password, "");
        assert!(!cleared.show_password);
        let still = login_password_changed(&shown, "pw2");
        assert!(still.show_password);
        assert_eq!(login_input_type(true), "text");
        assert_eq!(login_input_type(false), "password");
        assert_eq!(login_visibility_label(true), "auth.hidePassword");
        assert_eq!(login_visibility_label(false), "auth.showPassword");
        assert_eq!(login_submit_label(true), "auth.loggingIn");
        assert_eq!(login_submit_label(false), "auth.logIn");
        assert!(login_submit_disabled(false, ""));
        assert!(login_submit_disabled(true, "pw"));
        assert!(!login_submit_disabled(false, "pw"));
        assert!(login_input_disabled(true));
        assert!(!login_input_disabled(false));
        assert!(login_toggle_visibility(false));
        assert!(!login_toggle_visibility(true));
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(LOGIN_ENDPOINT, "/api/web-auth");
        assert_eq!(LOGIN_METHOD, "POST");
        assert_eq!(LOGIN_CONTENT_TYPE, "application/json");
        assert_eq!(LOGIN_PASSWORD_KEY, "password");
        assert_eq!(LOGIN_INPUT_ID, "web-login-password");
        assert_eq!(LOGIN_AUTOCOMPLETE, "current-password");
        assert_eq!(LOGIN_PAGE_CLASS, "web-login-page");
        assert_eq!(LOGIN_ERROR_CLASS, "web-login-error");
        assert_eq!(LOGIN_KEY_PROMPT, "auth.prompt");
    }
}
