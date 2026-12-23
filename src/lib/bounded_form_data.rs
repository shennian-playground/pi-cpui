//! Translated from pi-web lib/bounded-form-data.ts (form core).

pub const BOUNDED_FORM_DATA_MODULE: &str = "bounded-form-data";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_form_data_matches_source() {
        assert_eq!(BOUNDED_FORM_DATA_MODULE, "bounded-form-data");
    }
}

pub const REQUEST_BODY_TOO_LARGE_MESSAGE: &str = "Request body exceeds the allowed size";
pub const MAX_SAFE_INTEGER: u64 = 9007199254740991;
pub fn declared_content_length(value:Option<&str>)->Option<u64>{
    let value=value?;
    if value.is_empty() || !value.bytes().all(|b|b.is_ascii_digit()) { return None; }
    let length:u64=value.parse().ok()?;
    if length<=MAX_SAFE_INTEGER { Some(length) } else { None }
}
pub fn read_body_within_limit(declared:Option<u64>,chunks:&[&[u8]],max_bytes:u64)->Result<Vec<u8>,&'static str>{
    if let Some(declared)=declared {
        if declared>max_bytes { return Err(REQUEST_BODY_TOO_LARGE_MESSAGE); }
    }
    let mut body=Vec::new();
    for chunk in chunks {
        if body.len() as u64 + chunk.len() as u64 > max_bytes { return Err(REQUEST_BODY_TOO_LARGE_MESSAGE); }
        body.extend_from_slice(chunk);
    }
    Ok(body)
}
pub fn form_data_content_type_header(content_type:Option<&str>)->Option<(&'static str,&str)>{
    content_type.map(|value|("content-type",value))
}
#[cfg(test)]
mod bounded_form_data_extra_tests {
    use super::*;
    #[test]
    fn declared_length_and_limit_match_source() {
        assert_eq!(declared_content_length(Some("42")),Some(42));
        assert_eq!(declared_content_length(Some("4.2")),None);
        assert!(read_body_within_limit(Some(10),&[b"hi"],5).is_err());
        assert_eq!(read_body_within_limit(None,&[b"hi",b"!"],5).unwrap(),b"hi!");
    }
}
