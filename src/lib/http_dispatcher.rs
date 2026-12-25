//! Translated from pi-web lib/http-dispatcher.ts.
//!
//! The process-wide undici dispatcher settings: HTTP idle timeout, proxies and
//! the agent directory. The undici wiring is host code:
//!
//! TODO(untranslated): configureHttpDispatcher / setHttpProxy /
//! installHttpDispatcher — `undici` `EnvHttpProxyAgent`, `setGlobalDispatcher`
//! and `globalThis.fetch` are Node host APIs. The parsing and proxy resolution
//! are translated.

use std::collections::HashMap;

pub const DEFAULT_HTTP_IDLE_TIMEOUT_MS: u64 = 300_000;

/// `parseHttpIdleTimeoutMs`: "disabled" is 0, an empty string undefined, a
/// numeric string parses again, a finite non-negative number is floored.
pub fn parse_http_idle_timeout_ms(value: Option<&str>) -> Option<u64> {
    let value = value?;
    let trimmed = value.trim();
    if trimmed.to_lowercase() == "disabled" {
        return Some(0);
    }
    if trimmed.is_empty() {
        return None;
    }
    let number: f64 = trimmed.parse().ok()?;
    if !number.is_finite() || number < 0.0 {
        return None;
    }
    Some(number.floor() as u64)
}

fn percent_decodable(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() || u8::from_str_radix(&value[index + 1..index + 3], 16).is_err() {
                return false;
            }
            index += 3;
        } else {
            index += 1;
        }
    }
    true
}

/// `parseHttpProxy`: an http(s) origin without path/query/hash, or a socks5
/// URL with a host.
pub fn parse_http_proxy(value: Option<&str>) -> Option<String> {
    let value = value?;
    let scheme_end = value.find("://")?;
    let scheme = value[..scheme_end].to_lowercase();
    let rest = &value[scheme_end + 3..];
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    let (userinfo, hostport) = match authority.rfind('@') {
        Some(index) => (&authority[..index], &authority[index + 1..]),
        None => ("", authority),
    };
    let host = hostport.rsplit(':').next().unwrap_or("");
    if scheme == "http" || scheme == "https" {
        if (!path.is_empty() && path != "/") || rest.contains('?') || rest.contains('#') {
            return None;
        }
    } else if (scheme == "socks5" || scheme == "socks") && host.is_empty() {
        return None;
    } else if scheme != "socks5" && scheme != "socks" {
        return None;
    }
    if let Some((username, password)) = userinfo.split_once(':') {
        if !percent_decodable(username) || !percent_decodable(password) {
            return None;
        }
    } else if !percent_decodable(userinfo) {
        return None;
    }
    Some(value.trim().to_string())
}

/// `windowsShellPath`: `/c/x`, `/mnt/c/x`, `/cygdrive/c/x` -> `C:\x`.
pub fn windows_shell_path(path: &str) -> String {
    if !path.starts_with('/') || path.starts_with("//") || path.contains('\\') {
        return path.to_string();
    }
    let rest = path.strip_prefix("/mnt/")
        .or_else(|| path.strip_prefix("/cygdrive/"))
        .unwrap_or(&path[1..]);
    let mut parts = rest.splitn(2, '/');
    let Some(drive) = parts.next() else { return path.to_string() };
    if drive.len() != 1 || !drive.as_bytes()[0].is_ascii_alphabetic() {
        return path.to_string();
    }
    let tail = parts.next().unwrap_or("").replace('/', "\\");
    format!("{}:\\{tail}", drive.to_uppercase())
}

/// `defaultAgentDir`: the configured agent dir, or `<home>/.pi/agent`.
pub fn default_agent_dir(
    configured: Option<&str>,
    home: &str,
    windows: bool,
) -> String {
    let Some(configured) = configured else {
        return format!("{}/.pi/agent", home.trim_end_matches('/'));
    };
    let mut configured = configured.to_string();
    if windows {
        configured = windows_shell_path(&configured);
    }
    if configured == "~" {
        return home.to_string();
    }
    if configured.starts_with("~/") || (windows && configured.starts_with("~\\")) {
        return format!("{}/{}", home.trim_end_matches('/'), &configured[2..]);
    }
    if configured.to_lowercase().starts_with("file://") {
        let path = &configured[7..];
        return percent_decode_lenient(path);
    }
    configured
}

fn percent_decode_lenient(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpProxies {
    pub http_proxy: Option<String>,
    pub https_proxy: Option<String>,
    pub sources_http: String,
    pub sources_https: String,
}

fn proxy_for_protocol(
    variable: &str,
    proxy_url: Option<&str>,
    env: &HashMap<String, String>,
    windows: bool,
) -> (Option<String>, String) {
    let upper = variable.to_uppercase();
    if let Some(lower_value) = env.get(variable) {
        let source = if windows { upper.clone() } else { variable.to_string() };
        return (Some(lower_value.clone()), source);
    }
    if let Some(upper_value) = env.get(&upper) {
        return (Some(upper_value.clone()), upper);
    }
    (proxy_url.map(str::to_string), "settings".to_string())
}

/// `resolveHttpProxies`: settings proxy fallback plus env overrides.
pub fn resolve_http_proxies(
    proxy_url: Option<&str>,
    env: &HashMap<String, String>,
    windows: bool,
) -> HttpProxies {
    let (http_proxy, http_source) = proxy_for_protocol("http_proxy", proxy_url, env, windows);
    let (https_proxy, https_source) = proxy_for_protocol("https_proxy", proxy_url, env, windows);
    let http_source = if http_proxy.is_some() { http_source } else { "direct".to_string() };
    let https_source = if https_proxy.is_some() { https_source } else { http_source.clone() };
    HttpProxies { http_proxy, https_proxy, sources_http: http_source, sources_https: https_source }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    #[test]
    fn idle_timeout_parses_source_forms() {
        assert_eq!(parse_http_idle_timeout_ms(Some("disabled")), Some(0));
        assert_eq!(parse_http_idle_timeout_ms(Some(" DISABLED ")), Some(0));
        assert_eq!(parse_http_idle_timeout_ms(Some("")), None);
        assert_eq!(parse_http_idle_timeout_ms(Some("1500.9")), Some(1500));
        assert_eq!(parse_http_idle_timeout_ms(Some("-1")), None);
        assert_eq!(parse_http_idle_timeout_ms(Some("NaN")), None);
        assert_eq!(parse_http_idle_timeout_ms(None), None);
        assert_eq!(DEFAULT_HTTP_IDLE_TIMEOUT_MS, 300_000);
    }

    #[test]
    fn proxy_parsing_accepts_origins_and_socks() {
        assert_eq!(parse_http_proxy(Some("http://proxy.example:8080")).as_deref(), Some("http://proxy.example:8080"));
        assert_eq!(parse_http_proxy(Some("http://proxy.example:8080/")).as_deref(), Some("http://proxy.example:8080/"));
        assert_eq!(parse_http_proxy(Some("socks5://host")), Some("socks5://host".to_string()));
        assert_eq!(parse_http_proxy(Some("http://u:p@host:1")), Some("http://u:p@host:1".to_string()));
        for value in ["http://host/path", "http://host?q", "socks5://", "ftp://host", "not a url", "http://u:%zz@host"] {
            assert_eq!(parse_http_proxy(Some(value)), None, "{value}");
        }
        assert_eq!(parse_http_proxy(None), None);
    }

    #[test]
    fn windows_shell_paths_map_drives() {
        assert_eq!(windows_shell_path("/c/x/y"), "C:\\x\\y");
        assert_eq!(windows_shell_path("/mnt/c/x"), "C:\\x");
        assert_eq!(windows_shell_path("/cygdrive/d/"), "D:\\");
        assert_eq!(windows_shell_path("/data/x"), "/data/x");
        assert_eq!(windows_shell_path("//host/x"), "//host/x");
    }

    #[test]
    fn agent_dir_resolution_matches_source() {
        assert_eq!(default_agent_dir(None, "/home/me", false), "/home/me/.pi/agent");
        assert_eq!(default_agent_dir(Some("~"), "/home/me", false), "/home/me");
        assert_eq!(default_agent_dir(Some("~/x"), "/home/me", false), "/home/me/x");
        assert_eq!(default_agent_dir(Some("/abs"), "/home/me", false), "/abs");
        assert_eq!(default_agent_dir(Some("/c/x"), "/home/me", true), "C:\\x");
        assert_eq!(default_agent_dir(Some("file:///a%20b"), "/h", false), "/a b");
    }

    #[test]
    fn proxies_prefer_env_and_fall_back_to_settings() {
        let resolved = resolve_http_proxies(Some("http://settings"), &env(&[("http_proxy", "http://env")]), true);
        assert_eq!(resolved.http_proxy.as_deref(), Some("http://env"));
        assert_eq!(resolved.sources_http, "HTTP_PROXY");
        assert_eq!(resolved.https_proxy.as_deref(), Some("http://settings"));
        assert_eq!(resolved.sources_https, "settings");

        let direct = resolve_http_proxies(None, &HashMap::new(), false);
        assert_eq!(direct.http_proxy, None);
        assert_eq!(direct.sources_http, "direct");
        assert_eq!(direct.sources_https, "direct");
    }
}

#[cfg(test)]
mod http_dispatcher_depth_tests {
    use super::*;

    fn env(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn the_idle_timeout_parses_the_source_forms() {
        assert_eq!(parse_http_idle_timeout_ms(Some("disabled")), Some(0));
        assert_eq!(parse_http_idle_timeout_ms(Some(" DISABLED ")), Some(0));
        assert_eq!(parse_http_idle_timeout_ms(Some("")), None);
        assert_eq!(parse_http_idle_timeout_ms(Some("1500.9")), Some(1500));
        assert_eq!(parse_http_idle_timeout_ms(Some("-1")), None);
        assert_eq!(parse_http_idle_timeout_ms(Some("NaN")), None);
        assert_eq!(parse_http_idle_timeout_ms(None), None);
        assert_eq!(DEFAULT_HTTP_IDLE_TIMEOUT_MS, 300_000);
    }

    #[test]
    fn the_proxy_parsing_refuses_paths_and_queries() {
        assert_eq!(
            parse_http_proxy(Some("http://proxy.example:8080")).as_deref(),
            Some("http://proxy.example:8080")
        );
        assert_eq!(
            parse_http_proxy(Some("http://proxy.example:8080/")).as_deref(),
            Some("http://proxy.example:8080/")
        );
        assert_eq!(parse_http_proxy(Some("socks5://host")), Some("socks5://host".into()));
        assert_eq!(parse_http_proxy(Some("http://u:p@host:1")), Some("http://u:p@host:1".into()));
        for value in [
            "http://host/path",
            "http://host?q",
            "socks5://",
            "ftp://host",
            "not a url",
            "http://u:%zz@host",
        ] {
            assert_eq!(parse_http_proxy(Some(value)), None, "{value}");
        }
        assert_eq!(parse_http_proxy(None), None);
    }

    #[test]
    fn the_windows_shell_paths_map_drives() {
        assert_eq!(windows_shell_path("/c/x/y"), "C:\\x\\y");
        assert_eq!(windows_shell_path("/mnt/c/x"), "C:\\x");
        assert_eq!(windows_shell_path("/cygdrive/d/"), "D:\\");
        assert_eq!(windows_shell_path("/data/x"), "/data/x");
        assert_eq!(windows_shell_path("//host/x"), "//host/x");
    }

    #[test]
    fn the_agent_dir_resolves_like_the_source() {
        assert_eq!(default_agent_dir(None, "/home/me", false), "/home/me/.pi/agent");
        assert_eq!(default_agent_dir(Some("~"), "/home/me", false), "/home/me");
        assert_eq!(default_agent_dir(Some("~/x"), "/home/me", false), "/home/me/x");
        assert_eq!(default_agent_dir(Some("/abs"), "/home/me", false), "/abs");
        assert_eq!(default_agent_dir(Some("/c/x"), "/home/me", true), "C:\\x");
        assert_eq!(default_agent_dir(Some("file:///a%20b"), "/h", false), "/a b");
    }

    #[test]
    fn the_proxies_prefer_the_environment() {
        let resolved = resolve_http_proxies(
            Some("http://settings"),
            &env(&[("http_proxy", "http://env")]),
            true,
        );
        assert_eq!(resolved.http_proxy.as_deref(), Some("http://env"));
        assert_eq!(resolved.sources_http, "HTTP_PROXY");
        assert_eq!(resolved.https_proxy.as_deref(), Some("http://settings"));
        assert_eq!(resolved.sources_https, "settings");

        let direct = resolve_http_proxies(None, &HashMap::new(), false);
        assert_eq!(direct.http_proxy, None);
        assert_eq!(direct.sources_http, "direct");
        assert_eq!(direct.sources_https, "direct");
    }
}

/// The settings values `configureHttpDispatcherFromSettings` reads, parsed:
/// the idle timeout and the proxy, each absent when unset or invalid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HttpDispatcherSettings {
    pub idle_timeout_ms: Option<u64>,
    pub proxy: Option<String>,
}

/// `readHttpIdleTimeoutMs` over the settings file's raw value.
pub fn read_http_idle_timeout_ms(raw: Option<&str>) -> Option<u64> {
    parse_http_idle_timeout_ms(raw)
}

/// `configureHttpDispatcherFromSettings`'s decision: parse both settings;
/// installing the dispatcher is the host's.
pub fn configure_http_dispatcher_from_settings(
    idle_timeout_raw: Option<&str>,
    proxy_raw: Option<&str>,
) -> HttpDispatcherSettings {
    HttpDispatcherSettings {
        idle_timeout_ms: parse_http_idle_timeout_ms(idle_timeout_raw),
        proxy: parse_http_proxy(proxy_raw),
    }
}

#[cfg(test)]
mod http_dispatcher_depth2_tests {
    use super::*;

    #[test]
    fn settings_parse_together() {
        assert_eq!(read_http_idle_timeout_ms(Some("disabled")), Some(0));
        let settings = configure_http_dispatcher_from_settings(Some("5000"), Some("http://127.0.0.1:8080"));
        assert_eq!(settings.idle_timeout_ms, Some(5000));
        assert_eq!(settings.proxy.as_deref(), Some("http://127.0.0.1:8080"));
        assert_eq!(configure_http_dispatcher_from_settings(None, Some("ftp://x")), HttpDispatcherSettings::default());
    }
}

