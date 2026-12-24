//! Translated from pi-web app/api/notices/route.ts (route core).
//!
//! Settings › General's switches
//! for pi's own `notices.*` (#1265,
//! pi 1.6.1), in the global
//! settings.json under the lock
//! pi's SettingsManager takes. A
//! save writes one key, as pi's
//! `setNotice()` does, after pi's
//! migration of the legacy
//! `showCacheMissNotices`. A
//! project's .pi/settings.json
//! still overrides each key, as
//! in pi.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/notices/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const NOTICES_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const NOTICES_UNTRUSTED: &str = "Untrusted API request";
pub const NOTICES_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const NOTICES_INVALID_JSON: &str = "Invalid JSON body";
pub const NOTICES_KEY: &str = "key must be one of pi's notices settings";
pub const NOTICES_SHOWN: &str = "shown must be a boolean";

/// The answer body's key.
pub const NOTICES_RESPONSE_KEY: &str = "notices";

/// The 500 branch:
/// `{ error: errorMessage(error) }`.
pub const NOTICES_ERROR_STATUS: u16 = 500;

/// The PUT guard order: untrusted →
/// 403, non-JSON content type → 415,
/// unparsable body → 400, a bad key →
/// 400, a non-boolean shown → 400.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticesGuard {
    Untrusted,
    ContentType,
    InvalidJson,
    BadKey,
    BadShown,
    Ok,
}

pub fn notices_guard(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
    key_valid: bool,
    shown_is_bool: bool,
) -> NoticesGuard {
    if !allowed {
        return NoticesGuard::Untrusted;
    }
    if !json_content_type {
        return NoticesGuard::ContentType;
    }
    if !json_valid {
        return NoticesGuard::InvalidJson;
    }
    if !key_valid {
        return NoticesGuard::BadKey;
    }
    if !shown_is_bool {
        return NoticesGuard::BadShown;
    }
    NoticesGuard::Ok
}

/// `!shown && !existsSync(getGlobalSettingsPath())`
/// — off with no settings file is
/// already pi's default: nothing to
/// create.
pub fn notices_noop(shown: bool, settings_exist: bool) -> bool {
    !shown && !settings_exist
}

/// The migration + write:
/// `migrateNoticeSettings(settings)`
/// then
/// `settings.notices = {
/// ...(isRecord(settings.notices)
/// ? settings.notices : {}),
/// [key]: shown }`.
///
/// The merge of the existing
/// notices over the empty object.
pub fn notices_merge(existing: &[(String, bool)], key: &str, shown: bool) -> Vec<(String, bool)> {
    let mut merged: Vec<(String, bool)> = existing.to_vec();
    if let Some(slot) = merged.iter_mut().find(|(name, _)| name == key) {
        slot.1 = shown;
    } else {
        merged.push((key.to_string(), shown));
    }
    merged
}

/// `readNotices`:
/// `{ ...DEFAULT_NOTICE_SETTINGS,
/// ...noticeSettingsOf(settings) }` —
/// the defaults filled by the stored
/// values.
pub fn read_notices(defaults: &[(String, bool)], stored: &[(String, bool)]) -> Vec<(String, bool)> {
    let mut merged = defaults.to_vec();
    for (key, value) in stored {
        if let Some(slot) = merged.iter_mut().find(|(name, _)| name == key) {
            slot.1 = *value;
        } else {
            merged.push((key.clone(), *value));
        }
    }
    merged
}

// TODO(untranslated): readGlobalSettings/
// updateGlobalSettings (lib/global-settings-file.ts),
// DEFAULT_NOTICE_SETTINGS/isNoticeSettingKey
// (lib/transcript-notices.ts),
// migrateNoticeSettings/noticeSettingsOf
// (lib/transcript-notices-server.ts),
// hasJsonContentType/isApiRequestAllowed
// (lib/request-security.ts), existsSync,
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn guard_order() {
        assert_eq!(notices_guard(false, true, true, true, true), NoticesGuard::Untrusted);
        assert_eq!(notices_guard(true, false, true, true, true), NoticesGuard::ContentType);
        assert_eq!(notices_guard(true, true, false, true, true), NoticesGuard::InvalidJson);
        assert_eq!(notices_guard(true, true, true, false, true), NoticesGuard::BadKey);
        assert_eq!(notices_guard(true, true, true, true, false), NoticesGuard::BadShown);
        assert_eq!(notices_guard(true, true, true, true, true), NoticesGuard::Ok);
    }
    #[test]
    fn noop_rule() {
        assert!(notices_noop(false, false));
        assert!(!notices_noop(true, false));
        assert!(!notices_noop(false, true));
    }
    #[test]
    fn merge_and_read() {
        assert_eq!(
            notices_merge(&[("a".into(), true)], "a", false),
            vec![("a".to_string(), false)]
        );
        assert_eq!(
            notices_merge(&[("a".into(), true)], "b", true),
            vec![("a".to_string(), true), ("b".to_string(), true)]
        );
        assert_eq!(
            read_notices(&[("a".into(), true), ("b".into(), false)], &[("b".into(), true)]),
            vec![("a".to_string(), true), ("b".to_string(), true)]
        );
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(NOTICES_UNTRUSTED, "Untrusted API request");
        assert_eq!(NOTICES_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(NOTICES_INVALID_JSON, "Invalid JSON body");
        assert_eq!(NOTICES_KEY, "key must be one of pi's notices settings");
        assert_eq!(NOTICES_SHOWN, "shown must be a boolean");
        assert_eq!(NOTICES_RESPONSE_KEY, "notices");
        assert_eq!(NOTICES_ERROR_STATUS, 500);
        assert_eq!(NOTICES_DYNAMIC, "force-dynamic");
    }
}
