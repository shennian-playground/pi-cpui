//! Translated from pi-web lib/errors.ts.

use std::fmt;

/// The HTTP statuses a refusal answers with: 400 for a request that cannot be
/// carried out as asked, 404 for a missing session, and 409 for one the
/// session's state refuses now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalStatus {
    BadRequest = 400,
    NotFound = 404,
    Conflict = 409,
}

impl RefusalStatus {
    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn from_code(code: u16) -> Option<Self> {
        match code {
            400 => Some(Self::BadRequest),
            404 => Some(Self::NotFound),
            409 => Some(Self::Conflict),
            _ => None,
        }
    }
}

pub const REFUSAL_STATUSES: [u16; 3] = [400, 404, 409];

/// `refusal(message, status)`: a plain error with `status` and `refusal: true`,
/// read by `http_error_status`, never matched by class identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub message: String,
    pub status: RefusalStatus,
    pub refusal: bool,
}

impl Refusal {
    pub fn new(message: impl Into<String>, status: RefusalStatus) -> Self {
        Self { message: message.into(), status, refusal: true }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Refusal {}

/// `errorMessage(error)`: an Error's message, else its string form.
pub fn error_message(error: &dyn std::error::Error) -> String {
    error.to_string()
}

/// `errorCode(error)`: a Node system error's code such as `ENOENT`. Rust keeps
/// the platform errno, mapped to the same common codes.
pub fn error_code(error: &std::io::Error) -> Option<String> {
    let code = match error.raw_os_error() {
        Some(2) => "ENOENT",
        Some(13) => "EACCES",
        Some(17) => "EEXIST",
        Some(20) => "ENOTDIR",
        Some(21) => "EISDIR",
        Some(28) => "ENOSPC",
        Some(40) => "ELOOP",
        _ => match error.kind() {
            std::io::ErrorKind::NotFound => "ENOENT",
            std::io::ErrorKind::PermissionDenied => "EACCES",
            std::io::ErrorKind::AlreadyExists => "EEXIST",
            _ => return None,
        },
    };
    Some(code.to_string())
}

/// `httpErrorStatus`: a refusal's own status when it is one of 400/404/409,
/// else 500.
pub fn http_error_status(error: Option<&Refusal>) -> u16 {
    match error {
        Some(refusal) if refusal.refusal && REFUSAL_STATUSES.contains(&refusal.status.code()) => {
            refusal.status.code()
        }
        _ => 500,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_statuses_match_source() {
        assert_eq!(REFUSAL_STATUSES, [400, 404, 409]);
        assert_eq!(RefusalStatus::BadRequest.code(), 400);
        assert_eq!(RefusalStatus::from_code(409), Some(RefusalStatus::Conflict));
        assert_eq!(RefusalStatus::from_code(401), None);
    }

    #[test]
    fn refusal_carries_its_message_and_status() {
        let refusal = Refusal::new("session is running", RefusalStatus::Conflict);
        assert_eq!(refusal.to_string(), "session is running");
        assert_eq!(refusal.status.code(), 409);
        assert!(refusal.refusal);
    }

    #[test]
    fn http_status_uses_a_valid_refusal_else_500() {
        assert_eq!(http_error_status(Some(&Refusal::new("x", RefusalStatus::NotFound))), 404);
        assert_eq!(http_error_status(Some(&Refusal::new("x", RefusalStatus::BadRequest))), 400);
        assert_eq!(http_error_status(None), 500);
        let not_a_refusal = Refusal { refusal: false, ..Refusal::new("x", RefusalStatus::NotFound) };
        assert_eq!(http_error_status(Some(&not_a_refusal)), 500);
    }

    #[test]
    fn error_message_matches_display() {
        let error = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
        assert_eq!(error_message(&error), "missing");
    }

    #[test]
    fn error_code_maps_common_errnos() {
        let missing = std::io::Error::from_raw_os_error(2);
        assert_eq!(error_code(&missing).as_deref(), Some("ENOENT"));
        let denied = std::io::Error::from_raw_os_error(13);
        assert_eq!(error_code(&denied).as_deref(), Some("EACCES"));
        let other = std::io::Error::new(std::io::ErrorKind::Other, "x");
        assert_eq!(error_code(&other), None);
    }
}
