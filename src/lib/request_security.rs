//! Translated from pi-web lib/request-security.ts, function by function with a
//! small `RequestView` (method, url, headers) standing in for `Request`:
//! `normalizeHostname` (strip `[...]` brackets, lowercase, drop one trailing
//! dot), `hostnameFromAuthority` / `normalizeAuthority` (reject empty, or
//! whitespace, `/`, `@`, `\`; parse `http://<value>`; reject a user, password,
//! path other than `/`, query or hash; hostname normalized, authority keeps
//! the port when present), `normalizeConfiguredHostname` (trim; an empty value
//! is null; an IP literal normalizes as a hostname, else as an authority),
//! `isLoopbackHostname` (`localhost` or `*.localhost`),
//! `configuredHostnamesFromEnvironment` (`PI_WEB_HOSTNAME` then
//! `PI_WEB_ALLOWED_HOSTS` split on `,`, dropping blank entries),
//! `canonicalOrigin(value)` (the URL's origin, or null),
//! `getRequestOrigin` (`<protocol>//<host>`'s origin when a Host header is
//! present), `isPdfFileReadUrl` (`/api/files/...` with `type=read` whose last
//! decoded segment ends `.pdf`), `isUserInitiatedDocumentNavigation` (GET,
//! `sec-fetch-mode: navigate`, `sec-fetch-dest: document`, `sec-fetch-user: ?1`,
//! and the path is `/api/sessions/<id>/export` or a PDF file read — the routes
//! that are side-effect free and cannot run script in the Pi Web origin),
//! `isApiRequestHostAllowed` (Host parses to a hostname, and it is loopback, an
//! IP literal — which cannot be DNS-rebound — or an operator-configured
//! hostname), `isProxyRewrittenSameOrigin` (`sec-fetch-site: same-origin`, an
//! `x-forwarded-proto`, a Host header, and the Origin's authority equals the
//! Host's after `normalizeAuthority`), `isApiRequestOriginAllowed`
//! (`cross-site` refuses; no Origin allows; the same origin allows; else the
//! proxy rewrite case), `shouldCheckApiRequestOrigin` (an `origin` or
//! `sec-fetch-site` header), `isHtmlPreviewRequest` (GET/HEAD on
//! `HTML_PREVIEW_PATH_PREFIX`), `isApiRequestAllowed` (host allowed, then a
//! user-initiated document navigation allows, else no origin check needed or
//! the origin is allowed) and `hasJsonContentType` (media type before the
//! first `;`, trimmed and lowercased, is `application/json` or
//! `application/*+json`).
//!
//! TODO(untranslated): `URL` parsing and `isIP` from `node:net` — the port
//! carries small literal parsers for the same shapes (absolute http(s) URLs
//! and IPv4/IPv6 literals); `Request` and its header bag are a `RequestView`.

pub const MODULE: &str = "lib/request-security.ts";

/// `HTML_PREVIEW_PATH_PREFIX` (lib/html-preview-sandbox.ts): the route the
/// sandboxed page runs under.
pub const HTML_PREVIEW_PATH_PREFIX: &str = "/api/html-preview/";
/// The environment variable naming the operator's chosen hostname.
pub const ENV_HOSTNAME: &str = "PI_WEB_HOSTNAME";
/// The environment variable listing extra allowed hostnames.
pub const ENV_ALLOWED_HOSTS: &str = "PI_WEB_ALLOWED_HOSTS";
/// The media type `hasJsonContentType` accepts exactly, and the suffix for
/// structured syntax suffixes.
pub const JSON_MEDIA_TYPE: &str = "application/json";
pub const JSON_SUFFIX: &str = "+json";
pub const APPLICATION_PREFIX: &str = "application/";

/// The parts of an HTTP request the guards read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestView {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
}

impl RequestView {
    pub fn new(method: &str, url: &str, headers: &[(&str, &str)]) -> Self {
        RequestView {
            method: method.to_string(),
            url: url.to_string(),
            headers: headers
                .iter()
                .map(|(name, value)| (name.to_ascii_lowercase(), (*value).to_string()))
                .collect(),
        }
    }

    /// `request.headers.get(name)` (names are already lowercased here).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn has_header(&self, name: &str) -> bool {
        self.header(name).is_some()
    }
}

/// A parsed absolute http(s) URL, as much of it as `URL` exposes here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUrl {
    pub protocol: String,
    pub username: String,
    pub password: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
}

impl ParsedUrl {
    /// `parsed.host`: hostname plus `:port` when the port is present.
    pub fn host(&self) -> String {
        if self.port.is_empty() {
            self.hostname.clone()
        } else {
            format!("{}:{}", self.hostname, self.port)
        }
    }

    /// `parsed.origin`: `protocol//host` for http(s), `"null"` otherwise.
    pub fn origin(&self) -> String {
        if self.protocol == "http:" || self.protocol == "https:" {
            format!("{}//{}", self.protocol, self.host())
        } else {
            "null".to_string()
        }
    }
}

/// A small absolute-URL parser for the shapes the guards see. Returns `None`
/// where `new URL()` would throw.
pub fn parse_url(value: &str) -> Option<ParsedUrl> {
    let (scheme, rest) = value.split_once("://")?;
    let protocol = format!("{}:", scheme.to_ascii_lowercase());
    if protocol != "http:" && protocol != "https:" {
        // Other schemes have opaque origins; the guards only build http URLs.
        return None;
    }
    let (before_hash, hash) = match rest.find('#') {
        Some(index) => (&rest[..index], rest[index..].to_string()),
        None => (rest, String::new()),
    };
    let (authority_and_path, search) = match before_hash.find('?') {
        Some(index) => (&before_hash[..index], before_hash[index..].to_string()),
        None => (before_hash, String::new()),
    };
    parse_authority_and_path(protocol, authority_and_path, search, hash)
}

fn parse_authority_and_path(
    protocol: String,
    authority_and_path: &str,
    search: String,
    hash: String,
) -> Option<ParsedUrl> {
    let (authority, pathname) = match authority_and_path.find('/') {
        Some(index) => (
            &authority_and_path[..index],
            authority_and_path[index..].to_string(),
        ),
        None => (authority_and_path, "/".to_string()),
    };
    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((userinfo, hostport)) => (Some(userinfo), hostport),
        None => (None, authority),
    };
    let (username, password) = match userinfo {
        Some(userinfo) => match userinfo.split_once(':') {
            Some((user, password)) => (user.to_string(), password.to_string()),
            None => (userinfo.to_string(), String::new()),
        },
        None => (String::new(), String::new()),
    };
    let (hostname, port) = if hostport.starts_with('[') {
        let end = hostport.find(']')?;
        let host = hostport[1..end].to_string();
        let rest = &hostport[end + 1..];
        let port = rest.strip_prefix(':').unwrap_or("").to_string();
        (host, port)
    } else {
        match hostport.split_once(':') {
            Some((host, port)) => (host.to_string(), port.to_string()),
            None => (hostport.to_string(), String::new()),
        }
    };
    if hostname.is_empty() || hostname.chars().any(|ch| ch.is_whitespace()) {
        return None;
    }
    let hostname = hostname.to_ascii_lowercase();
    // WHATWG URL drops the scheme's default port from `parsed.port`.
    let port = if (protocol == "http:" && port == "80")
        || (protocol == "https:" && port == "443")
    {
        String::new()
    } else {
        port
    };
    Some(ParsedUrl {
        protocol,
        username,
        password,
        hostname,
        port,
        pathname,
        search,
        hash,
    })
}

/// `normalizeHostname(value)`: strip one `[...]` pair, lowercase, drop one
/// trailing dot.
pub fn normalize_hostname(value: &str) -> String {
    let unbracketed = if value.starts_with('[') && value.ends_with(']') && value.len() >= 2 {
        &value[1..value.len() - 1]
    } else {
        value
    };
    let lower = unbracketed.to_ascii_lowercase();
    lower.strip_suffix('.').unwrap_or(&lower).to_string()
}

/// Characters that make an authority unusable: whitespace, `/`, `@`, `\`.
fn has_forbidden_authority_chars(value: &str) -> bool {
    value.is_empty()
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || ch == '/' || ch == '@' || ch == '\\')
}

fn parse_authority(value: &str) -> Option<ParsedUrl> {
    if has_forbidden_authority_chars(value) {
        return None;
    }
    let parsed = parse_url(&format!("http://{value}"))?;
    if !parsed.username.is_empty()
        || !parsed.password.is_empty()
        || parsed.pathname != "/"
        || !parsed.search.is_empty()
        || !parsed.hash.is_empty()
    {
        return None;
    }
    Some(parsed)
}

/// `hostnameFromAuthority(value)`: the authority's normalized hostname, or
/// null.
pub fn hostname_from_authority(value: &str) -> Option<String> {
    Some(normalize_hostname(&parse_authority(value)?.hostname))
}

/// `normalizeAuthority(value)`: normalized hostname plus `:port` when present.
pub fn normalize_authority(value: &str) -> Option<String> {
    let parsed = parse_authority(value)?;
    let hostname = normalize_hostname(&parsed.hostname);
    if parsed.port.is_empty() {
        Some(hostname)
    } else {
        Some(format!("{hostname}:{}", parsed.port))
    }
}

/// `isIP(value)`: an IPv4 or IPv6 literal (no port, no brackets).
pub fn is_ip(value: &str) -> bool {
    is_ipv4(value) || is_ipv6(value)
}

fn is_ipv4(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 4
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= 3
                && part.chars().all(|ch| ch.is_ascii_digit())
                && (part.len() == 1 || !part.starts_with('0'))
                && part.parse::<u16>().map(|n| n <= 255).unwrap_or(false)
        })
}

fn is_ipv6(value: &str) -> bool {
    if !value.contains(':') {
        return false;
    }
    value
        .chars()
        .all(|ch| ch.is_ascii_hexdigit() || ch == ':' || ch == '.')
        && value.parse::<std::net::Ipv6Addr>().is_ok()
}

/// `normalizeConfiguredHostname(value)`: trimmed and non-empty, an IP literal
/// normalizes as a hostname and anything else as an authority.
pub fn normalize_configured_hostname(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_ip(trimmed) {
        Some(normalize_hostname(trimmed))
    } else {
        hostname_from_authority(trimmed)
    }
}

/// `isLoopbackHostname`: `localhost` or a `*.localhost` subdomain.
pub fn is_loopback_hostname(hostname: &str) -> bool {
    hostname == "localhost" || hostname.ends_with(".localhost")
}

/// `configuredHostnamesFromEnvironment`: `PI_WEB_HOSTNAME` then
/// `PI_WEB_ALLOWED_HOSTS` split on `,`, blank entries dropped.
pub fn configured_hostnames_from_environment(
    hostname: Option<&str>,
    allowed_hosts: Option<&str>,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    if let Some(hostname) = hostname {
        values.push(hostname.to_string());
    }
    if let Some(allowed) = allowed_hosts {
        for part in allowed.split(',') {
            values.push(part.to_string());
        }
    }
    values
        .into_iter()
        .filter(|value| !value.trim().is_empty())
        .collect()
}

/// `canonicalOrigin(value)`: the URL's origin, or null when it does not parse.
pub fn canonical_origin(value: &str) -> Option<String> {
    parse_url(value).map(|url| url.origin())
}

/// `getRequestOrigin`: `<protocol>//<host>`'s origin when a Host header is
/// present.
pub fn get_request_origin(request: &RequestView) -> Option<String> {
    let url = parse_url(&request.url)?;
    let host = request.header("host")?;
    canonical_origin(&format!("{}//{}", url.protocol, host))
}

/// `isPdfFileReadUrl`: the URL's path starts `/api/files/`, its `type` query
/// parameter is `read`, and the last path segment (percent-decoded,
/// lowercased) ends `.pdf`.
pub fn is_pdf_file_read_url(url: &ParsedUrl) -> bool {
    if !url.pathname.starts_with("/api/files/") {
        return false;
    }
    if !query_param(&url.search, "type")
        .map(|value| value == "read")
        .unwrap_or(false)
    {
        return false;
    }
    let last_segment = url
        .pathname
        .rsplit_once('/')
        .map(|(_, segment)| segment)
        .unwrap_or("");
    let Some(decoded) = percent_decode(last_segment) else {
        return false;
    };
    decoded.to_ascii_lowercase().ends_with(".pdf")
}

/// `url.searchParams.get(name)`: the first matching parameter's value, or
/// `None`. Query values are returned as written (the source's `searchParams`
/// decodes them; `decodeURIComponent` failure is not reachable here because
/// the guards compare literal `"read"`).
fn query_param(search: &str, name: &str) -> Option<String> {
    let query = search.strip_prefix('?')?;
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (decode_query_component(key) == name).then(|| decode_query_component(value))
    })
}

/// URLSearchParams component decoding: `+` is a space, `%XX` is decoded, and
/// malformed escapes are kept literally (URLSearchParams does not throw).
fn decode_query_component(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                match (hex_digit(bytes[index + 1]), hex_digit(bytes[index + 2])) {
                    (Some(high), Some(low)) => {
                        out.push((high << 4) | low);
                        index += 3;
                    }
                    _ => {
                        out.push(b'%');
                        index += 1;
                    }
                }
            }
            other => {
                out.push(other);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A strict percent-decoder: any malformed `%` sequence returns `None`.
fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let high = hex_digit(bytes[index + 1])?;
            let low = hex_digit(bytes[index + 2])?;
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// `isUserInitiatedDocumentNavigation`: a top-level GET the user clicked may
/// arrive cross-site with no Origin, so the export page and a PDF read are
/// allowed; the header quartet must match exactly.
pub fn is_user_initiated_document_navigation(request: &RequestView) -> bool {
    if request.method != "GET"
        || request.header("sec-fetch-mode") != Some("navigate")
        || request.header("sec-fetch-dest") != Some("document")
        || request.header("sec-fetch-user") != Some("?1")
    {
        return false;
    }
    let Some(url) = parse_url(&request.url) else {
        return false;
    };
    is_session_export_path(&url.pathname) || is_pdf_file_read_url(&url)
}

/// `/^\/api\/sessions\/[^/]+\/export$/`.
fn is_session_export_path(pathname: &str) -> bool {
    let Some(rest) = pathname.strip_prefix("/api/sessions/") else {
        return false;
    };
    let Some(id) = rest.strip_suffix("/export") else {
        return false;
    };
    !id.is_empty() && !id.contains('/')
}

/// `isApiRequestHostAllowed`: the Host header parses to a hostname that is
/// loopback, an IP literal, or one of the configured hostnames.
pub fn is_api_request_host_allowed(request: &RequestView, configured_hostnames: &[String]) -> bool {
    let Some(host) = request.header("host") else {
        return false;
    };
    let Some(hostname) = hostname_from_authority(host) else {
        return false;
    };
    if is_loopback_hostname(&hostname) || is_ip(&hostname) {
        return true;
    }
    configured_hostnames
        .iter()
        .any(|configured| normalize_configured_hostname(Some(configured)).as_deref() == Some(hostname.as_str()))
}

/// `isProxyRewrittenSameOrigin`: a relay that reports the external scheme in
/// `x-forwarded-proto` while rewriting `Origin` onto the backend authority;
/// accepted only when Fetch Metadata says same-origin and the Origin's
/// authority equals the Host header.
pub fn is_proxy_rewritten_same_origin(request: &RequestView, origin: &str) -> bool {
    if request.header("sec-fetch-site") != Some("same-origin")
        || request.header("x-forwarded-proto").is_none()
    {
        return false;
    }
    let Some(host) = request.header("host") else {
        return false;
    };
    let Some(origin_url) = parse_url(origin) else {
        return false;
    };
    let origin_authority = normalize_authority(&origin_url.host());
    match origin_authority {
        Some(authority) => Some(authority) == normalize_authority(host),
        None => false,
    }
}

/// `isApiRequestOriginAllowed`: reject browser cross-site API requests while
/// preserving non-browser clients.
pub fn is_api_request_origin_allowed(request: &RequestView) -> bool {
    let origin = request.header("origin");
    if request.header("sec-fetch-site") == Some("cross-site") {
        return false;
    }
    let Some(origin) = origin else {
        return true;
    };
    if origin.is_empty() {
        // `if (!origin) return true;` — an empty Origin header is falsy.
        return true;
    }
    let request_origin = get_request_origin(request);
    if let Some(request_origin) = request_origin {
        if canonical_origin(origin).as_deref() == Some(request_origin.as_str()) {
            return true;
        }
    }
    is_proxy_rewritten_same_origin(request, origin)
}

/// `shouldCheckApiRequestOrigin`: an `origin` or `sec-fetch-site` header is
/// present.
pub fn should_check_api_request_origin(request: &RequestView) -> bool {
    request.has_header("origin") || request.has_header("sec-fetch-site")
}

/// `isHtmlPreviewRequest`: GET or HEAD on the HTML preview prefix.
pub fn is_html_preview_request(request: &RequestView) -> bool {
    if request.method != "GET" && request.method != "HEAD" {
        return false;
    }
    match parse_url(&request.url) {
        Some(url) => url.pathname.starts_with(HTML_PREVIEW_PATH_PREFIX),
        None => false,
    }
}

/// `isApiRequestAllowed`: the host must be allowed, then a user-initiated
/// document navigation passes, else the origin check is either unnecessary or
/// passes.
pub fn is_api_request_allowed(request: &RequestView, configured_hostnames: &[String]) -> bool {
    if !is_api_request_host_allowed(request, configured_hostnames) {
        return false;
    }
    if is_user_initiated_document_navigation(request) {
        return true;
    }
    !should_check_api_request_origin(request) || is_api_request_origin_allowed(request)
}

/// `hasJsonContentType`: the media type before the first `;`, trimmed and
/// lowercased, is `application/json` or `application/<subtype>+json`.
pub fn has_json_content_type(request: &RequestView) -> bool {
    let Some(content_type) = request.header("content-type") else {
        return false;
    };
    let media_type = content_type
        .split(';')
        .next()
        .map(|part| part.trim().to_ascii_lowercase())
        .unwrap_or_default();
    media_type == JSON_MEDIA_TYPE
        || (media_type.starts_with(APPLICATION_PREFIX) && media_type.ends_with(JSON_SUFFIX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(HTML_PREVIEW_PATH_PREFIX, "/api/html-preview/");
        assert_eq!(ENV_HOSTNAME, "PI_WEB_HOSTNAME");
        assert_eq!(ENV_ALLOWED_HOSTS, "PI_WEB_ALLOWED_HOSTS");
        assert_eq!(JSON_MEDIA_TYPE, "application/json");
        assert_eq!(JSON_SUFFIX, "+json");
        assert_eq!(APPLICATION_PREFIX, "application/");
    }

    #[test]
    fn the_hostname_normalizer_matches_source() {
        assert_eq!(normalize_hostname("[::1]"), "::1");
        assert_eq!(normalize_hostname("LocalHost"), "localhost");
        assert_eq!(normalize_hostname("example.com."), "example.com");
        // Only one trailing dot goes.
        assert_eq!(normalize_hostname("example.com.."), "example.com.");
    }

    #[test]
    fn the_authority_parsers_match_source() {
        assert_eq!(hostname_from_authority("localhost:3000").as_deref(), Some("localhost"));
        assert_eq!(hostname_from_authority("[::1]:3000").as_deref(), Some("::1"));
        // Empty, a path, a user, a backslash or whitespace: none.
        assert_eq!(hostname_from_authority(""), None);
        assert_eq!(hostname_from_authority("localhost/path"), None);
        assert_eq!(hostname_from_authority("user@localhost"), None);
        assert_eq!(hostname_from_authority("local\\host"), None);
        assert_eq!(hostname_from_authority("local host"), None);

        assert_eq!(normalize_authority("Example.com:8080").as_deref(), Some("example.com:8080"));
        assert_eq!(normalize_authority("example.com").as_deref(), Some("example.com"));
    }

    #[test]
    fn the_configured_hostname_normalizer_matches_source() {
        assert_eq!(normalize_configured_hostname(None), None);
        assert_eq!(normalize_configured_hostname(Some("  ")), None);
        // An IP literal normalizes as a hostname.
        assert_eq!(
            normalize_configured_hostname(Some(" 127.0.0.1 ")).as_deref(),
            Some("127.0.0.1")
        );
        // Anything else as an authority, dropping the port.
        assert_eq!(
            normalize_configured_hostname(Some("Example.COM:8443")).as_deref(),
            Some("example.com")
        );
    }

    #[test]
    fn the_environment_list_matches_source() {
        assert_eq!(
            configured_hostnames_from_environment(Some("a.local"), Some("b.local, c.local,")),
            vec!["a.local", "b.local", " c.local"]
        );
        assert_eq!(configured_hostnames_from_environment(None, None), Vec::<String>::new());
        // Blank entries are dropped.
        assert_eq!(
            configured_hostnames_from_environment(Some(" "), Some(",")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn loopback_and_ip_rules_match_source() {
        assert!(is_loopback_hostname("localhost"));
        assert!(is_loopback_hostname("app.localhost"));
        assert!(!is_loopback_hostname("localhost.example.com"));
        assert!(is_ip("127.0.0.1"));
        assert!(is_ip("::1"));
        assert!(!is_ip("example.com"));
        assert!(!is_ip("999.0.0.1"));
    }

    #[test]
    fn the_host_guard_matches_source() {
        let configured = vec!["my.local".to_string()];
        // Loopback is allowed.
        let request = RequestView::new("GET", "http://localhost:3000/api/x", &[("host", "localhost:3000")]);
        assert!(is_api_request_host_allowed(&request, &configured));
        // An IP literal is allowed.
        let request = RequestView::new("GET", "http://127.0.0.1:3000/api/x", &[("host", "127.0.0.1:3000")]);
        assert!(is_api_request_host_allowed(&request, &configured));
        // An operator-configured name is allowed.
        let request = RequestView::new("GET", "http://my.local/api/x", &[("host", "my.local")]);
        assert!(is_api_request_host_allowed(&request, &configured));
        // Anything else is refused…
        let request = RequestView::new("GET", "http://evil.example/api/x", &[("host", "evil.example")]);
        assert!(!is_api_request_host_allowed(&request, &configured));
        // …and a missing or unusable Host is refused.
        let request = RequestView::new("GET", "http://x/api", &[]);
        assert!(!is_api_request_host_allowed(&request, &configured));
        let request = RequestView::new("GET", "http://x/api", &[("host", "user@evil")]);
        assert!(!is_api_request_host_allowed(&request, &configured));
    }

    #[test]
    fn the_origin_guard_matches_source() {
        // No Origin and no Fetch Metadata: allowed.
        let request = RequestView::new("GET", "http://localhost/api/x", &[("host", "localhost")]);
        assert!(!should_check_api_request_origin(&request));
        assert!(is_api_request_origin_allowed(&request));

        // Cross-site refuses even before the Origin is looked at.
        let request = RequestView::new(
            "GET",
            "http://localhost/api/x",
            &[("host", "localhost"), ("origin", "http://localhost"), ("sec-fetch-site", "cross-site")],
        );
        assert!(!is_api_request_origin_allowed(&request));

        // Same origin allows.
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/x",
            &[("host", "localhost:3000"), ("origin", "http://localhost:3000")],
        );
        assert!(is_api_request_origin_allowed(&request));

        // A different origin refuses.
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/x",
            &[("host", "localhost:3000"), ("origin", "http://evil.example")],
        );
        assert!(!is_api_request_origin_allowed(&request));
    }

    #[test]
    fn the_proxy_rewrite_rule_matches_source() {
        // The scheme differs but the authority matches, a proxy is present and
        // Fetch Metadata says same-origin.
        let request = RequestView::new(
            "GET",
            "http://internal:3000/api/x",
            &[
                ("host", "internal:3000"),
                ("origin", "https://internal:3000"),
                ("sec-fetch-site", "same-origin"),
                ("x-forwarded-proto", "https"),
            ],
        );
        assert!(is_proxy_rewritten_same_origin(&request, "https://internal:3000"));
        // Without x-forwarded-proto it is not a proxy rewrite.
        let request = RequestView::new(
            "GET",
            "http://internal:3000/api/x",
            &[
                ("host", "internal:3000"),
                ("origin", "https://internal:3000"),
                ("sec-fetch-site", "same-origin"),
            ],
        );
        assert!(!is_proxy_rewritten_same_origin(&request, "https://internal:3000"));
        // A different authority refuses.
        let request = RequestView::new(
            "GET",
            "http://internal:3000/api/x",
            &[
                ("host", "internal:3000"),
                ("origin", "https://other:3000"),
                ("sec-fetch-site", "same-origin"),
                ("x-forwarded-proto", "https"),
            ],
        );
        assert!(!is_proxy_rewritten_same_origin(&request, "https://other:3000"));
    }

    #[test]
    fn the_document_navigation_exceptions_match_source() {
        // The export page navigated to from a cross-site page.
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/sessions/abc/export",
            &[
                ("host", "localhost:3000"),
                ("sec-fetch-mode", "navigate"),
                ("sec-fetch-dest", "document"),
                ("sec-fetch-user", "?1"),
            ],
        );
        assert!(is_user_initiated_document_navigation(&request));
        assert!(is_api_request_allowed(&request, &[]));

        // A PDF read is also allowed.
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/files/a%20b/Report.PDF?type=read",
            &[
                ("host", "localhost:3000"),
                ("sec-fetch-mode", "navigate"),
                ("sec-fetch-dest", "document"),
                ("sec-fetch-user", "?1"),
            ],
        );
        assert!(is_user_initiated_document_navigation(&request));

        // A PDF read without `type=read` is not.
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/files/report.pdf",
            &[
                ("host", "localhost:3000"),
                ("sec-fetch-mode", "navigate"),
                ("sec-fetch-dest", "document"),
                ("sec-fetch-user", "?1"),
            ],
        );
        assert!(!is_user_initiated_document_navigation(&request));

        // A non-document navigation is not.
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/sessions/abc/export",
            &[
                ("host", "localhost:3000"),
                ("sec-fetch-mode", "cors"),
                ("sec-fetch-dest", "empty"),
                ("sec-fetch-user", "?1"),
            ],
        );
        assert!(!is_user_initiated_document_navigation(&request));

        // A session id with a slash does not match the export pattern.
        assert!(!is_session_export_path("/api/sessions/a/b/export"));
        assert!(is_session_export_path("/api/sessions/abc/export"));
    }

    #[test]
    fn the_html_preview_check_matches_source() {
        let request = RequestView::new("GET", "http://localhost:3000/api/html-preview/tok/index.html", &[]);
        assert!(is_html_preview_request(&request));
        let request = RequestView::new("HEAD", "http://localhost:3000/api/html-preview/tok/", &[]);
        assert!(is_html_preview_request(&request));
        let request = RequestView::new("POST", "http://localhost:3000/api/html-preview/tok/", &[]);
        assert!(!is_html_preview_request(&request));
        let request = RequestView::new("GET", "http://localhost:3000/api/files/x", &[]);
        assert!(!is_html_preview_request(&request));
    }

    #[test]
    fn the_json_content_type_check_matches_source() {
        let request = RequestView::new("POST", "http://localhost/api", &[("content-type", "application/json")]);
        assert!(has_json_content_type(&request));
        // Parameters after a semicolon are ignored.
        let request = RequestView::new(
            "POST",
            "http://localhost/api",
            &[("content-type", "Application/JSON; charset=utf-8")],
        );
        assert!(has_json_content_type(&request));
        // A +json suffix is JSON.
        let request = RequestView::new(
            "POST",
            "http://localhost/api",
            &[("content-type", "application/vnd.api+json")],
        );
        assert!(has_json_content_type(&request));
        // Other media types are not.
        let request = RequestView::new("POST", "http://localhost/api", &[("content-type", "text/plain")]);
        assert!(!has_json_content_type(&request));
        let request = RequestView::new("POST", "http://localhost/api", &[]);
        assert!(!has_json_content_type(&request));
    }
}

#[cfg(test)]
mod request_security_depth_tests {
    use super::*;

    #[test]
    fn parse_url_drops_default_ports_and_lowercases_host() {
        let parsed = parse_url("HTTP://Example.COM:80/a?b=c#d").unwrap();
        assert_eq!(parsed.protocol, "http:");
        assert_eq!(parsed.hostname, "example.com");
        assert_eq!(parsed.port, "");
        assert_eq!(parsed.host(), "example.com");
        assert_eq!(parsed.origin(), "http://example.com");
        let secure = parse_url("https://Example.com:443/").unwrap();
        assert_eq!(secure.port, "");
        assert_eq!(secure.origin(), "https://example.com");
        // Non-default ports stay.
        let custom = parse_url("https://example.com:8443/").unwrap();
        assert_eq!(custom.port, "8443");
        assert_eq!(custom.origin(), "https://example.com:8443");
        assert_eq!(parse_url("http://example.com:8080").unwrap().origin(), "http://example.com:8080");
        // Whitespace in the host is rejected like URL.
        assert!(parse_url("http://a b/x").is_none());
    }

    #[test]
    fn empty_origin_header_counts_as_no_origin() {
        let request = RequestView::new(
            "GET",
            "http://localhost:3000/api/x",
            &[("host", "localhost:3000"), ("origin", ""), ("sec-fetch-site", "same-origin")],
        );
        assert!(is_api_request_origin_allowed(&request));
        assert!(is_api_request_allowed(&request, &[]));
    }

    #[test]
    fn pdf_type_query_is_decoded_like_url_search_params() {
        let url = parse_url("http://localhost/api/files/report.PDF?type=%72ead").unwrap();
        assert!(is_pdf_file_read_url(&url));
        let url = parse_url("http://localhost/api/files/report.pdf?type=+read+").unwrap();
        assert!(!is_pdf_file_read_url(&url));
        let url = parse_url("http://localhost/api/files/a%2Fb.PDF?type=read").unwrap();
        assert!(is_pdf_file_read_url(&url));
        // Malformed percent in the last path segment fails the decode.
        let url = parse_url("http://localhost/api/files/a%ZZ.pdf?type=read").unwrap();
        assert!(!is_pdf_file_read_url(&url));
    }

    #[test]
    fn hostname_and_origin_helpers_match_source_edges() {
        assert_eq!(normalize_hostname("[::1]"), "::1");
        assert_eq!(normalize_hostname("Example.COM."), "example.com");
        assert_eq!(normalize_hostname("example.com.."), "example.com.");
        assert!(is_ip("::ffff:192.0.2.1"));
        assert!(!is_ip("01.2.3.4"));
        assert!(!is_ip("[::1]"));
        let request = RequestView::new(
            "GET",
            "https://internal:8443/api/x",
            &[("host", "internal:8443")],
        );
        assert_eq!(
            get_request_origin(&request),
            Some("https://internal:8443".to_string())
        );
        // No Host header: null.
        let no_host = RequestView::new("GET", "https://internal/api/x", &[]);
        assert_eq!(get_request_origin(&no_host), None);
    }

    #[test]
    fn json_content_type_needs_application_prefix_and_json_suffix() {
        let json = |value: &str| {
            let request = RequestView::new("POST", "http://localhost/api", &[("content-type", value)]);
            has_json_content_type(&request)
        };
        assert!(json("application/json;charset=utf-8"));
        assert!(json(" application/vnd.test+json "));
        assert!(!json("text/json"));
        assert!(!json("application/jsonx"));
        // `application/` + `+json` satisfies startsWith and endsWith in the source.
        assert!(json("application/+json"));
    }
}
