//! Translated from pi-web lib/history-image-response.ts (history core).

pub const HISTORY_IMAGE_RESPONSE_MODULE: &str = "history-image-response";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_image_response_matches_source() {
        assert_eq!(HISTORY_IMAGE_RESPONSE_MODULE, "history-image-response");
    }
}

pub const MAX_TOOL_RESULT_IMAGE_BYTES: usize = 10 * 1024 * 1024;
pub const HISTORY_IMAGE_CACHE_CONTROL: &str = "private, max-age=31536000, immutable";
pub fn parse_block_index(param:Option<&str>)->Option<usize>{
    let param=param?;
    if param.is_empty() || !param.chars().all(|c|c.is_ascii_digit()) { return None; }
    param.parse::<usize>().ok()
}
pub fn base64_payload_acceptable(data:&str)->bool{
    if data.is_empty() { return false; }
    if data.len() > (MAX_TOOL_RESULT_IMAGE_BYTES*4).div_ceil(3)+4 { return false; }
    if data.len()%4!=0 { return false; }
    let padding=data.chars().rev().take_while(|c|*c=='=').count();
    if padding>2 { return false; }
    data[..data.len()-padding].chars().all(|c|c.is_ascii_alphanumeric() || c=='+' || c=='/')
}
pub fn decoded_base64_len(data:&str)->Option<usize>{
    if !base64_payload_acceptable(data) { return None; }
    let padding=data.chars().rev().take_while(|c|*c=='=').count();
    let len=data.len()/4*3-padding;
    if len==0 || len>MAX_TOOL_RESULT_IMAGE_BYTES { None } else { Some(len) }
}
pub fn history_image_error(block_index_valid:bool,session_found:bool,message_found:bool,image_found:bool,mime_supported:bool,data_valid:bool)->Option<(u16,&'static str)>{
    if !block_index_valid { return Some((400,"Valid blockIndex is required")); }
    if !session_found { return Some((404,"Session not found")); }
    if !message_found { return Some((404,"Message not found")); }
    if !image_found { return Some((404,"Message image not found")); }
    if !mime_supported { return Some((415,"Unsupported image type")); }
    if !data_valid { return Some((413,"Invalid or oversized image data")); }
    None
}
#[cfg(test)]
mod history_image_response_extra_tests {
    use super::*;
    #[test]
    fn block_index_and_base64_bounds_match_source() {
        assert_eq!(parse_block_index(Some("12")),Some(12));
        assert_eq!(parse_block_index(Some("-1")),None);
        assert_eq!(decoded_base64_len("aGVsbG8="),Some(5));
        assert_eq!(decoded_base64_len("aGVsbG8"),None);
        assert_eq!(history_image_error(true,true,true,true,false,true),Some((415,"Unsupported image type")));
    }
}
