//! Translated from pi-web
//! app/api/open-in-explorer/route.ts
//! (route core).
//!
//! The sidebar's "open in file
//! manager" button: a GET that
//! reports availability, a POST
//! that opens or reveals.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/open-in-explorer/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const OPEN_DYNAMIC: &str = "force-dynamic";

/// `export const runtime = "nodejs"`.
pub const OPEN_RUNTIME: &str = "nodejs";

/// The `availabilityFor` reasons.
pub const AVAILABILITY_REMOTE: &str = "remote";
pub const AVAILABILITY_PLATFORM: &str = "unsupported-platform";

/// The answer keys.
pub const SUPPORTED_KEY: &str = "supported";
pub const REASON_KEY: &str = "reason";
pub const PLATFORM_KEY: &str = "platform";
pub const OPENED_KEY: &str = "opened";

/// The error bodies, in source
/// order.
pub const OPEN_CWD_REQUIRED: &str = "cwd-required";
pub const OPEN_ACCESS_DENIED: &str = "access-denied";
pub const OPEN_NOT_A_DIRECTORY: &str = "not-a-directory";

/// `availabilityFor`: loopback
/// first, then the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Availability {
    pub supported: bool,
    pub reason: Option<String>,
}

pub fn availability_for(loopback_host: bool, platform_supported: bool) -> Availability {
    if !loopback_host {
        return Availability { supported: false, reason: Some(AVAILABILITY_REMOTE.to_string()) };
    }
    if !platform_supported {
        return Availability { supported: false, reason: Some(AVAILABILITY_PLATFORM.to_string()) };
    }
    Availability { supported: true, reason: None }
}

/// The GET answer:
/// `{ supported, reason, platform }`.
pub fn availability_response(availability: &Availability, platform: &str) -> Vec<(String, String)> {
    vec![
        (SUPPORTED_KEY.to_string(), availability.supported.to_string()),
        (REASON_KEY.to_string(), availability.reason.clone().unwrap_or_default()),
        (PLATFORM_KEY.to_string(), platform.to_string()),
    ]
}

/// `typeof body.reveal === "string"
/// && body.reveal.trim() !== ""`.
pub fn reveal_requested(reveal: Option<&str>) -> bool {
    reveal.map(|value| !value.trim().is_empty()).unwrap_or(false)
}

/// `const requested = reveal
/// ? body.reveal : body.cwd` —
/// `reveal` when present, else the
/// cwd.
pub fn requested_target<'a>(reveal: Option<&'a str>, cwd: Option<&'a str>) -> Option<&'a str> {
    if reveal_requested(reveal) {
        reveal
    } else {
        cwd
    }
}

/// `typeof requested !== "string"
/// || !requested.trim()` → the
/// 400 `cwd-required`.
pub fn target_blank(target: Option<&str>) -> bool {
    target.map(|target| target.trim().is_empty()).unwrap_or(true)
}

/// The POST flow, in source
/// order: Unsupported (403, the
/// availability reason), TargetBlank
/// (400 `cwd-required`),
/// AccessDenied (403),
/// NotDirectory (400, only when
/// not revealing), Opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenDecision {
    Unsupported,
    TargetBlank,
    AccessDenied,
    NotDirectory,
    Opened,
}

pub fn open_decision(
    supported: bool,
    target_blank: bool,
    target_allowed: bool,
    is_directory: bool,
    reveal: bool,
) -> OpenDecision {
    if !supported {
        return OpenDecision::Unsupported;
    }
    if target_blank {
        return OpenDecision::TargetBlank;
    }
    if !target_allowed {
        return OpenDecision::AccessDenied;
    }
    if !reveal && !is_directory {
        return OpenDecision::NotDirectory;
    }
    OpenDecision::Opened
}

// TODO(untranslated): isLoopbackHost,
// isFileManagerSupported,
// fileManagerPlatform, launchFileManager
// (lib/open-in-file-manager.ts),
// stat/path.resolve, and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn availability_order() {
        assert_eq!(availability_for(false, true), Availability { supported: false, reason: Some(AVAILABILITY_REMOTE.into()) });
        assert_eq!(availability_for(true, false), Availability { supported: false, reason: Some(AVAILABILITY_PLATFORM.into()) });
        assert_eq!(availability_for(true, true), Availability { supported: true, reason: None });
        let response = availability_response(&availability_for(true, true), "win32");
        assert_eq!(response[0], (SUPPORTED_KEY.to_string(), "true".to_string()));
        assert_eq!(response[2], (PLATFORM_KEY.to_string(), "win32".to_string()));
    }
    #[test]
    fn reveal_and_target() {
        assert!(reveal_requested(Some("/f")));
        assert!(!reveal_requested(Some("  ")));
        assert!(!reveal_requested(None));
        assert_eq!(requested_target(Some("/f"), Some("/d")), Some("/f"));
        assert_eq!(requested_target(None, Some("/d")), Some("/d"));
        assert_eq!(requested_target(None, None), None);
        assert!(target_blank(None));
        assert!(target_blank(Some("  ")));
        assert!(!target_blank(Some("/x")));
    }
    #[test]
    fn post_decision_order() {
        assert_eq!(open_decision(false, false, true, true, false), OpenDecision::Unsupported);
        assert_eq!(open_decision(true, true, true, true, false), OpenDecision::TargetBlank);
        assert_eq!(open_decision(true, false, false, true, false), OpenDecision::AccessDenied);
        assert_eq!(open_decision(true, false, true, false, false), OpenDecision::NotDirectory);
        assert_eq!(open_decision(true, false, true, false, true), OpenDecision::Opened);
        assert_eq!(open_decision(true, false, true, true, false), OpenDecision::Opened);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(AVAILABILITY_REMOTE, "remote");
        assert_eq!(AVAILABILITY_PLATFORM, "unsupported-platform");
        assert_eq!(OPEN_CWD_REQUIRED, "cwd-required");
        assert_eq!(OPEN_ACCESS_DENIED, "access-denied");
        assert_eq!(OPEN_NOT_A_DIRECTORY, "not-a-directory");
        assert_eq!(OPEN_DYNAMIC, "force-dynamic");
        assert_eq!(OPEN_RUNTIME, "nodejs");
        assert_eq!(OPENED_KEY, "opened");
    }
}
