//! Translated from pi-web lib/missing-cwd.ts.
//!
//! A session's or fresh composer's folder that no longer exists; routes add
//! `reason: "cwd-missing"` and the folder to their error body.

use crate::lib::codemode_settings::SettingsValue;
use crate::lib::errors::{Refusal, RefusalStatus};

pub const CWD_MISSING_REASON: &str = "cwd-missing";

/// `cwdMissingMessage`: the English error text routes answer with.
pub fn cwd_missing_message(cwd: &str) -> String {
    format!("Directory does not exist: {cwd}")
}

/// `cwdMissingError`: a 409 refusal carrying the reason and folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CwdMissingError {
    pub refusal: Refusal,
    pub reason: &'static str,
    pub cwd: String,
}

impl CwdMissingError {
    pub fn new(cwd: &str) -> Self {
        Self {
            refusal: Refusal::new(cwd_missing_message(cwd), RefusalStatus::Conflict),
            reason: CWD_MISSING_REASON,
            cwd: cwd.to_string(),
        }
    }
}

impl std::fmt::Display for CwdMissingError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.refusal.message)
    }
}

impl std::error::Error for CwdMissingError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CwdMissingBody {
    pub error: String,
    pub reason: &'static str,
    pub cwd: String,
}

/// `cwdMissingBody`.
pub fn cwd_missing_body(cwd: &str) -> CwdMissingBody {
    CwdMissingBody { error: cwd_missing_message(cwd), reason: CWD_MISSING_REASON, cwd: cwd.to_string() }
}

/// `missingCwdFromBody`: the folder when the body names `cwd-missing`.
pub fn missing_cwd_from_body(body: Option<&SettingsValue>) -> Option<String> {
    let SettingsValue::Object(object) = body? else {
        return None;
    };
    if object.get("reason").and_then(SettingsValue::as_str) != Some(CWD_MISSING_REASON) {
        return None;
    }
    object
        .get("cwd")
        .and_then(SettingsValue::as_str)
        .filter(|cwd| !cwd.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn body_value(entries: &[(&str, SettingsValue)]) -> SettingsValue {
        SettingsValue::Object(entries.iter().map(|(key, value)| (key.to_string(), value.clone())).collect::<BTreeMap<_, _>>())
    }

    #[test]
    fn message_and_error_match_source() {
        assert_eq!(cwd_missing_message("/gone"), "Directory does not exist: /gone");
        let error = CwdMissingError::new("/gone");
        assert_eq!(error.refusal.status.code(), 409);
        assert_eq!(error.reason, "cwd-missing");
        assert_eq!(error.cwd, "/gone");
        assert_eq!(error.to_string(), "Directory does not exist: /gone");
    }

    #[test]
    fn body_has_the_three_fields() {
        let body = cwd_missing_body("/gone");
        assert_eq!(body.reason, "cwd-missing");
        assert_eq!(body.cwd, "/gone");
        assert_eq!(missing_cwd_from_body(Some(&body_value(
            &[
                ("reason", SettingsValue::String("cwd-missing".into())),
                ("cwd", SettingsValue::String("/gone".into())),
            ],
        )))
        .as_deref(), Some("/gone"));
    }

    #[test]
    fn other_bodies_fall_back_to_null() {
        assert_eq!(missing_cwd_from_body(None), None);
        assert_eq!(missing_cwd_from_body(Some(&SettingsValue::String("x".into()))), None);
        assert_eq!(missing_cwd_from_body(Some(&body_value(&[("reason", SettingsValue::String("other".into())), ("cwd", SettingsValue::String("/x".into()))]))), None);
        assert_eq!(missing_cwd_from_body(Some(&body_value(&[("reason", SettingsValue::String("cwd-missing".into())), ("cwd", SettingsValue::String(String::new()))]))), None);
        assert_eq!(missing_cwd_from_body(Some(&body_value(&[("reason", SettingsValue::String("cwd-missing".into()))]))), None);
    }
}
