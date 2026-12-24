//! Translated from pi-web
//! app/api/queue-modes/route.ts
//! (route core).
//!
//! Settings › General's choices
//! for pi's own `steeringMode`
//! (#1771) and `followUpMode`,
//! the TUI's /settings
//! "Steering mode" and
//! "Follow-up mode": how many
//! queued steers or follow-ups a
//! turn takes. Written to the
//! global settings.json under
//! the lock pi's SettingsManager
//! takes; "one-at-a-time" is pi's
//! default, so choosing it
//! removes the key. A project's
//! .pi/settings.json still
//! overrides them, as in pi.
//! pi reads an older file's
//! `queueMode` as `steeringMode`
//! (SettingsManager
//! .migrateSettings) and drops
//! it.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/queue-modes/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const QUEUE_MODES_DYNAMIC: &str = "force-dynamic";

/// `type QueueMode = "one-at-a-time"
/// | "all"` — `queueMode` maps
/// anything but "all" to
/// "one-at-a-time".
pub const QUEUE_MODE_ONE_AT_A_TIME: &str = "one-at-a-time";
pub const QUEUE_MODE_ALL: &str = "all";

/// `const KEYS`.
pub const QUEUE_MODE_KEYS: [&str; 2] = [
    "steeringMode",
    "followUpMode",
];

/// The legacy key read as
/// `steeringMode`.
pub const QUEUE_MODE_LEGACY_KEY: &str = "queueMode";

/// The error bodies, in source
/// order.
pub const QUEUE_MODES_UNTRUSTED: &str = "Untrusted API request";
pub const QUEUE_MODES_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const QUEUE_MODES_INVALID_JSON: &str = "Invalid JSON body";

/// `${key} must be
/// "one-at-a-time" or "all"`.
pub fn queue_mode_error(key: &str) -> String {
    format!("{} must be \"{}\" or \"{}\"", key, QUEUE_MODE_ONE_AT_A_TIME, QUEUE_MODE_ALL)
}

/// The nothing-to-change body.
pub const QUEUE_MODES_NOTHING: &str =
    "Nothing to change: give steeringMode or followUpMode";

/// `queueMode(value)`.
pub fn queue_mode(value: Option<&str>) -> String {
    match value {
        Some(QUEUE_MODE_ALL) => QUEUE_MODE_ALL.to_string(),
        _ => QUEUE_MODE_ONE_AT_A_TIME.to_string(),
    }
}

/// `readModes`'s answer:
/// `steeringMode` from
/// `steeringMode ?? queueMode`,
/// `followUpMode` from
/// `followUpMode`.
pub fn read_modes(
    steering_mode: Option<&str>,
    legacy_queue_mode: Option<&str>,
    follow_up_mode: Option<&str>,
) -> (String, String) {
    let steering = steering_mode
        .or(legacy_queue_mode)
        .map(|value| queue_mode(Some(value)))
        .unwrap_or_else(|| QUEUE_MODE_ONE_AT_A_TIME.to_string());
    let follow_up = queue_mode(follow_up_mode);
    (steering, follow_up)
}

/// The PUT body's per-key
/// validation: `undefined` is
/// skipped, anything but the
/// two modes is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueueModeUpdate {
    Skip,
    Set(String),
    Refused,
}

pub fn queue_mode_update(value: Option<&str>) -> QueueModeUpdate {
    match value {
        None => QueueModeUpdate::Skip,
        Some(QUEUE_MODE_ONE_AT_A_TIME) | Some(QUEUE_MODE_ALL) => {
            QueueModeUpdate::Set(value.unwrap().to_string())
        }
        Some(_) => QueueModeUpdate::Refused,
    }
}

/// `Object.keys(update).length
/// === 0` → the 400
/// nothing-to-change body.
pub fn update_empty(updates: &[QueueModeUpdate]) -> bool {
    updates
        .iter()
        .all(|update| matches!(update, QueueModeUpdate::Skip))
}

/// The write rule: a write
/// happens when the update
/// includes "all" or the
/// settings file already exists;
/// `mode === "all"` sets the
/// key, any other mode deletes
/// it, and a `steeringMode`
/// update drops the legacy
/// `queueMode`.
pub fn write_needed(updates: &[QueueModeUpdate], settings_exist: bool) -> bool {
    settings_exist
        || updates.iter().any(|update| match update {
            QueueModeUpdate::Set(value) => value == QUEUE_MODE_ALL,
            QueueModeUpdate::Skip => false,
            QueueModeUpdate::Refused => false,
        })
}

/// `update.steeringMode` set
/// → `delete settings.queueMode`.
pub fn legacy_key_removed(steering_update: Option<&str>) -> bool {
    steering_update.is_some()
}

/// The PUT flow, in source
/// order: Untrusted (403),
/// ContentType (415),
/// InvalidJson (400),
/// BadMode (400), NothingToChange
/// (400), Answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueModesDecision {
    Untrusted,
    ContentType,
    InvalidJson,
    BadMode,
    NothingToChange,
    Answered,
}

pub fn queue_modes_decision(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
    mode_bad: bool,
    update_empty: bool,
) -> QueueModesDecision {
    if !allowed {
        return QueueModesDecision::Untrusted;
    }
    if !json_content_type {
        return QueueModesDecision::ContentType;
    }
    if !json_valid {
        return QueueModesDecision::InvalidJson;
    }
    if mode_bad {
        return QueueModesDecision::BadMode;
    }
    if update_empty {
        return QueueModesDecision::NothingToChange;
    }
    QueueModesDecision::Answered
}

// TODO(untranslated): readGlobalSettings/
// updateGlobalSettings
// (lib/global-settings-file.ts),
// applyQueueModesToLiveSessions
// (lib/rpc-manager.ts),
// hasJsonContentType/
// isApiRequestAllowed
// (lib/request-security.ts),
// existsSync, and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn queue_mode_mapping() {
        assert_eq!(queue_mode(Some("all")), "all");
        assert_eq!(queue_mode(Some("one-at-a-time")), "one-at-a-time");
        assert_eq!(queue_mode(Some("bogus")), "one-at-a-time");
        assert_eq!(queue_mode(None), "one-at-a-time");
    }
    #[test]
    fn read_modes_rules() {
        assert_eq!(
            read_modes(Some("all"), None, Some("one-at-a-time")),
            ("all".to_string(), "one-at-a-time".to_string())
        );
        assert_eq!(
            read_modes(None, Some("all"), None),
            ("all".to_string(), "one-at-a-time".to_string())
        );
        assert_eq!(
            read_modes(None, None, None),
            ("one-at-a-time".to_string(), "one-at-a-time".to_string())
        );
    }
    #[test]
    fn update_rules() {
        assert!(matches!(queue_mode_update(None), QueueModeUpdate::Skip));
        assert!(matches!(queue_mode_update(Some("all")), QueueModeUpdate::Set(ref value) if value == "all"));
        assert!(matches!(queue_mode_update(Some("x")), QueueModeUpdate::Refused));
        assert!(update_empty(&[QueueModeUpdate::Skip, QueueModeUpdate::Skip]));
        assert!(!update_empty(&[QueueModeUpdate::Skip, QueueModeUpdate::Set("all".into())]));
        assert!(write_needed(&[QueueModeUpdate::Set("all".into())], false));
        assert!(!write_needed(&[QueueModeUpdate::Set("one-at-a-time".into())], false));
        assert!(write_needed(&[QueueModeUpdate::Set("one-at-a-time".into())], true));
        assert!(legacy_key_removed(Some("all")));
        assert!(!legacy_key_removed(None));
    }
    #[test]
    fn decision_order() {
        assert_eq!(queue_modes_decision(false, true, true, false, false), QueueModesDecision::Untrusted);
        assert_eq!(queue_modes_decision(true, false, true, false, false), QueueModesDecision::ContentType);
        assert_eq!(queue_modes_decision(true, true, false, false, false), QueueModesDecision::InvalidJson);
        assert_eq!(queue_modes_decision(true, true, true, true, false), QueueModesDecision::BadMode);
        assert_eq!(queue_modes_decision(true, true, true, false, true), QueueModesDecision::NothingToChange);
        assert_eq!(queue_modes_decision(true, true, true, false, false), QueueModesDecision::Answered);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(QUEUE_MODE_KEYS, ["steeringMode", "followUpMode"]);
        assert_eq!(queue_mode_error("steeringMode"), "steeringMode must be \"one-at-a-time\" or \"all\"");
        assert_eq!(QUEUE_MODES_NOTHING, "Nothing to change: give steeringMode or followUpMode");
        assert_eq!(QUEUE_MODES_UNTRUSTED, "Untrusted API request");
        assert_eq!(QUEUE_MODES_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(QUEUE_MODES_INVALID_JSON, "Invalid JSON body");
        assert_eq!(QUEUE_MODE_LEGACY_KEY, "queueMode");
        assert_eq!(QUEUE_MODES_DYNAMIC, "force-dynamic");
    }
}
