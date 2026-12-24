//! Translated from pi-web lib/fetch-json.ts.
//!
//! The JSON answer of a Pi Web route. Throws the route's `error`, or
//! `HTTP <status>` when the answer is not OK or not JSON, so a caller never
//! shows a JSON parser's message.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsonBodyError {
    /// A body that is not JSON (a proxy's HTML error page).
    Syntax,
    /// An abort or dropped connection keeps its own error.
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchJsonError {
    /// The route's own error field.
    Route(String),
    Http(u16),
    Other(String),
}

impl fmt::Display for FetchJsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Route(message) => formatter.write_str(message),
            Self::Http(status) => write!(formatter, "HTTP {status}"),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for FetchJsonError {}


/// `readJsonBody` failure message: a non-JSON body is `HTTP <status>`.
pub fn read_json_body_error(status: u16, cause_is_syntax_error: bool) -> Option<String> {
    if cause_is_syntax_error {
        Some(format!("HTTP {status}"))
    } else {
        None
    }
}

/// `readJsonOrThrow`: the route's error string first, then a non-OK status.
pub fn read_json_or_throw_error(ok: bool, status: u16, error: Option<&str>) -> Option<String> {
    if let Some(error) = error {
        if !error.is_empty() {
            return Some(error.to_string());
        }
    }
    if !ok {
        return Some(format!("HTTP {status}"));
    }
    None
}

/// `readJsonBody`: a SyntaxError (non-JSON body) becomes `HTTP <status>`; any
/// other error stays as itself.
pub fn read_json_body<T>(status: u16, body: Result<T, JsonBodyError>) -> Result<T, FetchJsonError> {
    match body {
        Ok(value) => Ok(value),
        Err(JsonBodyError::Syntax) => Err(FetchJsonError::Http(status)),
        Err(JsonBodyError::Other(message)) => Err(FetchJsonError::Other(message)),
    }
}

/// `readJsonOrThrow`: `error` string first, then `ok`, then the parsed body.
pub fn read_json_or_throw<T>(
    ok: bool,
    status: u16,
    body: Result<T, JsonBodyError>,
    error_field: impl FnOnce(&T) -> Option<String>,
) -> Result<T, FetchJsonError> {
    let data = read_json_body(status, body)?;
    if let Some(error) = error_field(&data).filter(|error| !error.is_empty()) {
        return Err(FetchJsonError::Route(error));
    }
    if !ok {
        return Err(FetchJsonError::Http(status));
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_json_body_becomes_the_status() {
        assert_eq!(read_json_body::<u8>(502, Err(JsonBodyError::Syntax)), Err(FetchJsonError::Http(502)));
        assert_eq!(read_json_body(200, Ok(7)), Ok(7));
    }

    #[test]
    fn abort_errors_keep_their_own_message() {
        assert_eq!(
            read_json_body::<u8>(0, Err(JsonBodyError::Other("aborted".into()))),
            Err(FetchJsonError::Other("aborted".into()))
        );
    }

    #[test]
    fn a_route_error_wins_over_the_http_status() {
        let body = Ok(serde_like());
        let result = read_json_or_throw(false, 400, body, |value| value.clone());
        assert_eq!(result, Err(FetchJsonError::Route("bad input".into())));
    }

    #[test]
    fn non_ok_without_an_error_reports_the_status() {
        let result = read_json_or_throw(false, 500, Ok(String::new()), |_| None);
        assert_eq!(result, Err(FetchJsonError::Http(500)));
        assert_eq!(result.unwrap_err().to_string(), "HTTP 500");
    }

    #[test]
    fn an_empty_error_field_is_ignored() {
        let result = read_json_or_throw(true, 200, Ok(String::new()), |_| Some(String::new()));
        assert_eq!(result, Ok(String::new()));
    }

    #[test]
    fn a_json_syntax_failure_is_the_status_even_when_ok() {
        let result = read_json_or_throw::<u8>(true, 200, Err(JsonBodyError::Syntax), |_| None);
        assert_eq!(result, Err(FetchJsonError::Http(200)));
    }

    fn serde_like() -> Option<String> {
        Some("bad input".to_string())
    }
}
