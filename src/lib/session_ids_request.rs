//! Translated from pi-web lib/session-ids-request.ts, function by function.
//!
//! The `ids` of a `POST { ids: string[] }` that acts on sessions (delete,
//! stats): a request of Pi Web's own, a JSON body, and 1 to `max` session ids.
//! Anything else is answered with the refusal to send.
//!
//! The request object is split: the host evaluates `isApiRequestAllowed(req)`
//! (origin/host checks, lib/request-security.ts) and parses the JSON, this module
//! decides over the results.

/// `NO_STORE`: `{ "Cache-Control": "no-store" }`.
pub const NO_STORE_CACHE_CONTROL: &str = "no-store";

/// `/^[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?$/`, as
/// `SESSION_ID_PATTERN` in lib/session-ui-state-shared.ts.
pub fn is_session_id(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    let rest: Vec<char> = chars.collect();
    match rest.split_last() {
        None => true,
        Some((last, middle)) => {
            last.is_ascii_alphanumeric()
                && middle
                    .iter()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        }
    }
}

/// `{ error }` with `status`, never cached (`Response.json(..., { headers: NO_STORE })`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoStoreRefusal {
    pub status: u16,
    pub error: String,
}

impl NoStoreRefusal {
    pub fn new(status: u16, error: impl Into<String>) -> Self {
        Self {
            status,
            error: error.into(),
        }
    }

    /// The `Cache-Control` header the response carries.
    pub fn cache_control(&self) -> &'static str {
        NO_STORE_CACHE_CONTROL
    }
}

/// `noStoreRefusal(status, error)`.
pub fn no_store_refusal(status: u16, error: impl Into<String>) -> NoStoreRefusal {
    NoStoreRefusal::new(status, error)
}

/// `hasJsonContentType()`: `application/json`, or any `application/*+json`.
pub fn is_json_content_type(content_type: Option<&str>) -> bool {
    let Some(content_type) = content_type else {
        return false;
    };
    let media_type = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    media_type == "application/json"
        || (media_type.starts_with("application/") && media_type.ends_with("+json"))
}

/// One element of the body's `ids` array: a string, or anything else (which the
/// source rejects through `typeof id === "string"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdEntry {
    Text(String),
    Other,
}

/// The parsed body: `req.json()` threw, a non-object, or the object's `ids`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionIdsBody {
    /// `await req.json()` threw.
    InvalidJson,
    /// Not an object (or `null`, or an array).
    NotAnObject,
    /// An object's `ids` field; `None` when absent.
    Ids(Option<Vec<IdEntry>>),
}

/// `readSessionIdsRequest()`: the ids, or the refusal to send.
pub fn read_session_ids_request(
    api_allowed: bool,
    content_type: Option<&str>,
    body: SessionIdsBody,
    max: usize,
) -> Result<Vec<String>, NoStoreRefusal> {
    if !api_allowed {
        return Err(no_store_refusal(403, "Untrusted API request"));
    }
    if !is_json_content_type(content_type) {
        return Err(no_store_refusal(
            415,
            "Content-Type must be application/json",
        ));
    }
    let ids = match body {
        SessionIdsBody::InvalidJson => return Err(no_store_refusal(400, "Invalid JSON body")),
        SessionIdsBody::NotAnObject => None,
        SessionIdsBody::Ids(ids) => ids,
    };
    let Some(ids) = ids.filter(|ids| !ids.is_empty()) else {
        return Err(no_store_refusal(400, "ids must be a non-empty array"));
    };
    if ids.len() > max {
        return Err(no_store_refusal(
            400,
            format!("ids may hold at most {} session ids", max),
        ));
    }
    let mut validated: Vec<String> = Vec::with_capacity(ids.len());
    for id in &ids {
        match id {
            IdEntry::Text(value) if is_session_id(value) => validated.push(value.clone()),
            _ => return Err(no_store_refusal(400, "ids must be session ids")),
        }
    }
    Ok(validated)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(ids: &[&str]) -> SessionIdsBody {
        SessionIdsBody::Ids(Some(
            ids.iter().map(|id| IdEntry::Text(id.to_string())).collect(),
        ))
    }

    const JSON: Option<&str> = Some("application/json");

    #[test]
    fn the_request_needs_a_trusted_origin_and_a_json_body() {
        assert_eq!(
            read_session_ids_request(false, JSON, body(&["a"]), 500).unwrap_err(),
            NoStoreRefusal::new(403, "Untrusted API request")
        );
        assert_eq!(
            read_session_ids_request(true, Some("text/plain"), body(&["a"]), 500).unwrap_err(),
            NoStoreRefusal::new(415, "Content-Type must be application/json")
        );
        assert_eq!(
            read_session_ids_request(true, None, body(&["a"]), 500).unwrap_err().status,
            415
        );
        assert_eq!(
            read_session_ids_request(true, JSON, SessionIdsBody::InvalidJson, 500).unwrap_err(),
            NoStoreRefusal::new(400, "Invalid JSON body")
        );
    }

    #[test]
    fn json_content_types_match_the_source_rule() {
        assert!(is_json_content_type(Some("application/json")));
        assert!(is_json_content_type(Some("application/json; charset=utf-8")));
        assert!(is_json_content_type(Some("application/vnd.api+json")));
        assert!(is_json_content_type(Some(" Application/JSON ")));
        assert!(!is_json_content_type(Some("text/application/json")));
        assert!(!is_json_content_type(Some("application/jsonx")));
        assert!(!is_json_content_type(None));
    }

    #[test]
    fn the_ids_must_be_one_to_max_session_ids() {
        assert_eq!(
            read_session_ids_request(true, JSON, SessionIdsBody::NotAnObject, 500).unwrap_err(),
            NoStoreRefusal::new(400, "ids must be a non-empty array")
        );
        assert_eq!(
            read_session_ids_request(true, JSON, SessionIdsBody::Ids(None), 500).unwrap_err(),
            NoStoreRefusal::new(400, "ids must be a non-empty array")
        );
        assert_eq!(
            read_session_ids_request(true, JSON, SessionIdsBody::Ids(Some(Vec::new())), 500)
                .unwrap_err(),
            NoStoreRefusal::new(400, "ids must be a non-empty array")
        );
        assert_eq!(
            read_session_ids_request(true, JSON, body(&["a", "b", "c"]), 2).unwrap_err(),
            NoStoreRefusal::new(400, "ids may hold at most 2 session ids")
        );
        assert_eq!(
            read_session_ids_request(
                true,
                JSON,
                SessionIdsBody::Ids(Some(vec![IdEntry::Text("ok".into()), IdEntry::Other])),
                500
            )
            .unwrap_err(),
            NoStoreRefusal::new(400, "ids must be session ids")
        );
        assert_eq!(
            read_session_ids_request(true, JSON, body(&["-bad"]), 500).unwrap_err(),
            NoStoreRefusal::new(400, "ids must be session ids")
        );
    }

    #[test]
    fn a_valid_request_returns_its_ids() {
        let ids = read_session_ids_request(
            true,
            JSON,
            body(&[
                "550e8400-e29b-41d4-a716-446655440000",
                "plain_id-1",
                "7",
            ]),
            500,
        )
        .unwrap();
        assert_eq!(ids.len(), 3);
        assert_eq!(ids[1], "plain_id-1");
        assert_eq!(no_store_refusal(400, "x").cache_control(), "no-store");
        assert_eq!(NO_STORE_CACHE_CONTROL, "no-store");
    }

    #[test]
    fn the_session_id_pattern_matches_the_shared_one() {
        assert!(is_session_id("a"));
        assert!(is_session_id("a.b_c-d"));
        assert!(!is_session_id(""));
        assert!(!is_session_id("a."));
        assert!(!is_session_id(".a"));
        assert!(!is_session_id("a/b"));
    }
}
