//! Translated from pi-web lib/stream-client.ts, function by function.
//!
//! Who opened an event stream, for the Debug panel's badge titles: the request's
//! reported address and a short browser and system label. A label, never an
//! identity: `x-forwarded-for` is what the client or a proxy says, and a user
//! agent can claim anything. Nothing here decides access. The raw user agent is
//! never kept, only the label read from it.
//!
//! The source's `Headers` becomes [`HeaderMap`]; the source's five RegExps become
//! the hand-written matchers below (no `regex` dependency is available).

use std::collections::BTreeMap;

/// `Headers` from a request, key → value. Lookup is case-insensitive.
pub type HeaderMap = BTreeMap<String, String>;

/// `interface StreamClient`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamClient {
    /// The first `x-forwarded-for` entry, IPv4-mapped IPv6 shortened
    /// ("::ffff:10.0.0.2" → "10.0.0.2").
    pub address: Option<String>,
    /// "Chrome · macOS", "Safari · iOS"; `None` when the user agent names neither.
    pub client: Option<String>,
}

/// Longer than any IPv6 text with a zone; a longer entry is not an address.
pub const MAX_ADDRESS_LENGTH: usize = 64;

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

/// `describeStreamClient()`.
pub fn describe_stream_client(headers: &HeaderMap) -> StreamClient {
    StreamClient {
        address: stream_address(header(headers, "x-forwarded-for")),
        client: stream_client_label(header(headers, "user-agent")),
    }
}

/// `streamAddress()`: the first forwarded entry, validated; `None` for junk.
pub fn stream_address(forwarded_for: Option<&str>) -> Option<String> {
    let first = forwarded_for
        .and_then(|value| value.split(',').next())
        .map(|value| value.trim())
        .unwrap_or("");
    if first.is_empty() {
        return None;
    }
    if first.len() > MAX_ADDRESS_LENGTH {
        return None;
    }
    let allowed = |ch: char| {
        ch.is_ascii_alphanumeric() || matches!(ch, '.' | ':' | '%' | '[' | ']' | '_' | '-')
    };
    if !first.chars().all(allowed) {
        return None;
    }
    // `/^::ffff:(\d{1,3}(?:\.\d{1,3}){3})$/i`
    if first.len() > "::ffff:".len() && first[..7].eq_ignore_ascii_case("::ffff:") {
        let rest = &first[7..];
        if is_dotted_ipv4(rest) {
            return Some(rest.to_string());
        }
    }
    Some(first.to_string())
}

fn is_dotted_ipv4(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|part| {
        !part.is_empty()
            && part.len() <= 3
            && part.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// `\b` before `index`: the previous character is not a word character.
fn at_word_start(text: &str, index: usize) -> bool {
    match index {
        0 => true,
        _ => {
            let previous = text.as_bytes()[index - 1];
            !(previous.is_ascii_alphanumeric() || previous == b'_')
        }
    }
}

/// `\b` after the end of `end`: the next character is not a word character.
fn at_word_end(text: &str, end: usize) -> bool {
    match text.as_bytes().get(end) {
        None => true,
        Some(next) => !(next.is_ascii_alphanumeric() || *next == b'_'),
    }
}

/// Every index where `needle` starts at a `\b` position.
fn word_start_matches<'a>(text: &'a str, needle: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(offset) = text[from..].find(needle) {
        let index = from + offset;
        if at_word_start(text, index) {
            found.push(index);
        }
        from = index + 1;
        if from >= text.len() {
            break;
        }
    }
    found
}

/// `\bword\b` somewhere in `text`.
fn has_word(text: &str, word: &str) -> bool {
    word_start_matches(text, word)
        .into_iter()
        .any(|index| at_word_end(text, index + word.len()))
}

/// `\bword\/` somewhere in `text`.
fn has_word_slash(text: &str, word: &str) -> bool {
    let needle = format!("{}/", word);
    !word_start_matches(text, &needle).is_empty()
}

/// `\bEdg(?:e|A|iOS)?\/`.
fn matches_edge(user_agent: &str) -> bool {
    word_start_matches(user_agent, "Edg").into_iter().any(|index| {
        let rest = &user_agent[index + 3..];
        ["e/", "A/", "iOS/", "/"].iter().any(|tail| rest.starts_with(tail))
    })
}

/// `\bOPR\/|\bOpera\b`.
fn matches_opera(user_agent: &str) -> bool {
    has_word_slash(user_agent, "OPR") || has_word(user_agent, "Opera")
}

/// `\bFirefox\/|\bFxiOS\//`.
fn matches_firefox(user_agent: &str) -> bool {
    has_word_slash(user_agent, "Firefox") || has_word_slash(user_agent, "FxiOS")
}

/// `\bChrome\/|\bCriOS\//`.
fn matches_chrome(user_agent: &str) -> bool {
    has_word_slash(user_agent, "Chrome") || has_word_slash(user_agent, "CriOS")
}

/// `\bVersion\/[\d.]+.*\bSafari\//`.
fn matches_safari(user_agent: &str) -> bool {
    word_start_matches(user_agent, "Version/")
        .into_iter()
        .any(|index| {
            let after = &user_agent[index + "Version/".len()..];
            let digits = after
                .chars()
                .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
                .count();
            if digits == 0 {
                return false;
            }
            let rest = &after[digits..];
            word_start_matches(rest, "Safari/").iter().any(|at| {
                // `.` does not match a newline in the source RegExp.
                !rest[..*at].contains('\n')
            })
        })
}

/// `BROWSERS`, in order: Edge and Opera also say Chrome, Chrome also says Safari,
/// iOS browsers say Safari.
const BROWSERS: &[(&str, fn(&str) -> bool)] = &[
    ("Edge", matches_edge),
    ("Opera", matches_opera),
    ("Firefox", matches_firefox),
    ("Chrome", matches_chrome),
    ("Safari", matches_safari),
];

/// `SYSTEMS`, in order: iPhones and iPads before the system says Mac (an iPad
/// asking for desktop sites says Macintosh), Android before Linux.
fn system_label(user_agent: &str) -> Option<&'static str> {
    if has_word(user_agent, "iPhone") || has_word(user_agent, "iPad") || has_word(user_agent, "iPod") {
        return Some("iOS");
    }
    if has_word(user_agent, "Android") {
        return Some("Android");
    }
    if has_word(user_agent, "CrOS") {
        return Some("ChromeOS");
    }
    if has_word(user_agent, "Windows") {
        return Some("Windows");
    }
    if has_word(user_agent, "Macintosh") || user_agent.contains("Mac OS X") {
        return Some("macOS");
    }
    if has_word(user_agent, "Linux") {
        return Some("Linux");
    }
    None
}

/// `streamClientLabel()`: "Browser · System", or whichever half the user agent
/// names; `None` when it names neither.
pub fn stream_client_label(user_agent: Option<&str>) -> Option<String> {
    let user_agent = user_agent?;
    let browser = BROWSERS
        .iter()
        .find(|(_, matches)| matches(user_agent))
        .map(|(label, _)| *label);
    let system = system_label(user_agent);
    let parts: Vec<&str> = browser.into_iter().chain(system).collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC_CHROME: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
    const MAC_SAFARI: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.6 Safari/605.1.15";
    const IPHONE_SAFARI: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.6 Mobile/15E148 Safari/604.1";
    const IPHONE_CHROME: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/141.0.0.0 Mobile/15E148 Safari/604.1";
    const WINDOWS_EDGE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36 Edg/141.0.0.0";
    const ANDROID_CHROME: &str = "Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Mobile Safari/537.36";
    const LINUX_FIREFOX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:143.0) Gecko/20100101 Firefox/143.0";

    fn label(user_agent: &str) -> Option<String> {
        stream_client_label(Some(user_agent))
    }

    #[test]
    fn a_user_agent_becomes_a_browser_and_a_system_never_itself() {
        assert_eq!(label(MAC_CHROME).as_deref(), Some("Chrome · macOS"));
        assert_eq!(label(MAC_SAFARI).as_deref(), Some("Safari · macOS"));
        assert_eq!(label(IPHONE_SAFARI).as_deref(), Some("Safari · iOS"));
        assert_eq!(label(IPHONE_CHROME).as_deref(), Some("Chrome · iOS"));
        assert_eq!(label(WINDOWS_EDGE).as_deref(), Some("Edge · Windows"));
        assert_eq!(label(ANDROID_CHROME).as_deref(), Some("Chrome · Android"));
        assert_eq!(label(LINUX_FIREFOX).as_deref(), Some("Firefox · Linux"));
        assert_eq!(stream_client_label(Some("curl/8.7.1")), None);
        assert_eq!(stream_client_label(None), None);
    }

    #[test]
    fn the_address_is_the_first_entry_mapped_ipv6_shortened_junk_dropped() {
        assert_eq!(stream_address(Some("203.0.113.7, 10.0.0.1")).as_deref(), Some("203.0.113.7"));
        assert_eq!(stream_address(Some("::ffff:192.168.1.20")).as_deref(), Some("192.168.1.20"));
        assert_eq!(stream_address(Some("::1")).as_deref(), Some("::1"));
        assert_eq!(stream_address(Some("fe80::1%en0")).as_deref(), Some("fe80::1%en0"));
        assert_eq!(stream_address(Some(" ")), None);
        assert_eq!(stream_address(None), None);
        assert_eq!(stream_address(Some("<script>")), None);
        assert_eq!(stream_address(Some(&"a".repeat(65))), None);
        let longest = "a".repeat(64);
        assert_eq!(stream_address(Some(&longest)).as_deref(), Some(longest.as_str()));
    }

    #[test]
    fn both_from_a_requests_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for".into(), "::ffff:127.0.0.1".into());
        headers.insert("user-agent".into(), MAC_CHROME.into());
        assert_eq!(
            describe_stream_client(&headers),
            StreamClient {
                address: Some("127.0.0.1".into()),
                client: Some("Chrome · macOS".into()),
            }
        );
        assert_eq!(
            describe_stream_client(&HeaderMap::new()),
            StreamClient { address: None, client: None }
        );
    }

    #[test]
    fn only_one_half_still_labels() {
        assert_eq!(label("Mozilla/5.0 (X11; CrOS x86_64 14541.0.0)"), Some("ChromeOS".into()));
        assert_eq!(label("Opera/9.80 (Windows NT 6.1)"), Some("Opera · Windows".into()));
        assert_eq!(label("Firefox/143.0 (X11; Linux x86_64)"), Some("Firefox · Linux".into()));
        assert_eq!(label("EdgiOS/141.0 Mobile"), Some("Edge".into()));
    }
}
