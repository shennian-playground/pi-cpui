//! Translated from pi-web lib/text-edit.ts (session core).

pub const MAX_TEXT_EDIT_REQUEST_BYTES: usize = 4 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_edit_matches_source() {
        assert_eq!(MAX_TEXT_EDIT_REQUEST_BYTES, 4194304);
    }
}

pub fn text_edit_block(bytes:&[u8])->Option<&'static str>{
    if bytes.len()>=2 && ((bytes[0]==0xff && bytes[1]==0xfe) || (bytes[0]==0xfe && bytes[1]==0xff)) {
        return Some("encoding");
    }
    let body=if bytes.starts_with(&[0xef,0xbb,0xbf]) {&bytes[3..]} else {bytes};
    if std::str::from_utf8(body).is_err() { return Some("encoding"); }
    let mut crlf=0usize; let mut lf=0usize; let mut cr=0usize; let mut index=0usize;
    while index<body.len() {
        match body[index] {
            b'\r' if body.get(index+1)==Some(&b'\n')=>{crlf+=1;index+=2;}
            b'\r'=>{cr+=1;index+=1;}
            b'\n'=>{lf+=1;index+=1;}
            _=>index+=1,
        }
    }
    if cr>0 || (crlf>0 && lf>0) { Some("lineEndings") } else { None }
}
pub fn encode_edited_text(text:&str,current:&[u8])->Result<Vec<u8>,(u16,&'static str)>{
    if text.contains('\r') { return Err((400,"Text must use LF line breaks")); }
    if text_edit_block(current).is_some() { return Err((409,"The file can no longer be edited here")); }
    let has_bom=current.starts_with(&[0xef,0xbb,0xbf]);
    let body=if has_bom {&current[3..]} else {current};
    let crlf=body.windows(2).any(|pair|pair==b"\r\n");
    let encoded=if crlf {text.replace('\n',"\r\n")} else {text.to_string()};
    let mut output=Vec::new();
    if has_bom { output.extend_from_slice(&[0xef,0xbb,0xbf]); }
    output.extend_from_slice(encoded.as_bytes());
    Ok(output)
}
#[cfg(test)]
mod text_edit_extra_tests {
    use super::*;
    #[test]
    fn edit_rules_match_source() {
        assert_eq!(text_edit_block(b"a\r\nb\n"),Some("lineEndings"));
        assert_eq!(text_edit_block(&[0xff,0xfe,0x61]),Some("encoding"));
        assert_eq!(text_edit_block(b"a\nb"),None);
        assert_eq!(encode_edited_text("x\ny",b"a\r\nb").unwrap(),b"x\r\ny");
        assert!(encode_edited_text("x\ry",b"a").is_err());
    }
}
