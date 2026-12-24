//! Translated from pi-web lib/app-update.ts.

/// `Number.MAX_SAFE_INTEGER`; `parseStableVersion` rejects parts above it.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// TypeScript's `/^(\d+)\.(\d+)\.(\d+)$/`. `\d` is ASCII-only in JS.
fn parse_stable_version(version: &str) -> Option<[u64; 3]> {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut out = [0u64; 3];
    for (index, part) in parts.iter().enumerate() {
        // `(\d+)` requires at least one digit and no sign or whitespace.
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let value: u64 = part.parse().ok()?;
        // `parts.some((part) => !Number.isSafeInteger(part))`.
        if value > MAX_SAFE_INTEGER {
            return None;
        }
        out[index] = value;
    }
    Some(out)
}

/// `isNewerStableVersion(candidate, current)`: false for malformed versions,
/// otherwise lexicographic comparison of the three numeric parts.
pub fn is_newer_stable_version(candidate: &str, current: &str) -> bool {
    let (candidate_parts, current_parts) = match (parse_stable_version(candidate), parse_stable_version(current)) {
        (Some(candidate_parts), Some(current_parts)) => (candidate_parts, current_parts),
        _ => return false,
    };
    for index in 0..candidate_parts.len() {
        if candidate_parts[index] != current_parts[index] {
            return candidate_parts[index] > current_parts[index];
        }
    }
    false
}

/// `getPiWebReleaseUrl(version)`: null for malformed versions, otherwise the
/// GitHub release tag URL.
pub fn get_pi_web_release_url(version: &str) -> Option<String> {
    if parse_stable_version(version).is_none() {
        return None;
    }
    Some(format!(
        "https://github.com/agegr/pi-web/releases/tag/v{version}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_three_numeric_parts() {
        assert_eq!(parse_stable_version("1.2.3"), Some([1, 2, 3]));
        assert_eq!(parse_stable_version("001.002.000"), Some([1, 2, 0]));
        assert_eq!(parse_stable_version("0.0.0"), Some([0, 0, 0]));
    }

    #[test]
    fn rejects_versions_outside_the_pattern() {
        for value in ["1.2", "1.2.3.4", "v1.2.3", "1.2.3-beta", "1..3", "1.2.", ".1.2", "1.2.3 ", "+1.2.3"] {
            assert_eq!(parse_stable_version(value), None, "{value}");
        }
    }

    #[test]
    fn rejects_unsafe_integer_parts() {
        assert_eq!(parse_stable_version("9007199254740992.0.0"), None);
        // Exactly MAX_SAFE_INTEGER is accepted.
        assert_eq!(
            parse_stable_version("9007199254740991.0.0"),
            Some([MAX_SAFE_INTEGER, 0, 0])
        );
    }

    #[test]
    fn compares_parts_in_order() {
        assert!(is_newer_stable_version("1.2.4", "1.2.3"));
        assert!(is_newer_stable_version("1.3.0", "1.2.9"));
        assert!(is_newer_stable_version("2.0.0", "1.99.99"));
        assert!(!is_newer_stable_version("1.2.3", "1.2.3"));
        assert!(!is_newer_stable_version("1.2.3", "1.2.4"));
    }

    #[test]
    fn malformed_versions_never_compare_newer() {
        assert!(!is_newer_stable_version("2.0.0", "bad"));
        assert!(!is_newer_stable_version("bad", "1.0.0"));
        assert!(!is_newer_stable_version("bad", "also-bad"));
    }

    #[test]
    fn release_url_requires_a_stable_version() {
        assert_eq!(
            get_pi_web_release_url("0.4.2").as_deref(),
            Some("https://github.com/agegr/pi-web/releases/tag/v0.4.2")
        );
        assert_eq!(get_pi_web_release_url("0.4"), None);
        assert_eq!(get_pi_web_release_url("v0.4.2"), None);
    }
}
