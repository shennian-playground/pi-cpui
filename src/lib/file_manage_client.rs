//! Translated from pi-web lib/file-manage-client.ts.
//!
//! Browser side of the explorer's `mkdir`, `move`, `delete` and the file
//! viewer's save.
//!
//! TODO(untranslated): createFolder / moveFileEntry / deleteFileEntry /
//! saveTextFile — `fetch`, `Response.json()` and the HTTP transport are host
//! APIs. The request paths, drag payload and result handling are translated.

use crate::lib::file_paths::encode_file_path_for_api;

pub const FILE_ENTRY_DRAG_MIME: &str = "application/x-pi-web-file";

/// The endpoint `post(target, type, body)` calls.
pub fn manage_endpoint(target: &str, type_name: &str) -> String {
    format!("/api/files/{}?type={type_name}", encode_file_path_for_api(target))
}

/// The endpoint `saveTextFile` calls.
pub fn write_endpoint(file_path: &str) -> String {
    format!("/api/files/{}?type=write", encode_file_path_for_api(file_path))
}

/// `fileEntryDragData`: `{ "path": ..., "mention": ... }`.
pub fn file_entry_drag_data(path: &str, mention: &str) -> String {
    format!("{{\"path\":{},\"mention\":{}}}", json_string(path), json_string(mention))
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragSource {
    pub types: Vec<String>,
    pub data: Vec<(String, String)>,
}

impl DragSource {
    pub fn get_data(&self, format: &str) -> &str {
        self.data
            .iter()
            .find(|(key, _)| key == format)
            .map(|(_, value)| value.as_str())
            .unwrap_or("")
    }
}

/// `readFileEntryMention`: the dragged row's mention, or None when this drag
/// is not an explorer row or the payload is malformed.
pub fn read_file_entry_mention(data_transfer: &DragSource) -> Option<String> {
    if !data_transfer.types.iter().any(|type_name| type_name == FILE_ENTRY_DRAG_MIME) {
        return None;
    }
    let raw = data_transfer.get_data(FILE_ENTRY_DRAG_MIME);
    let mention = parse_mention_field(raw)?;
    if mention.is_empty() { None } else { Some(mention) }
}

/// The `mention` field of the drag JSON, if it is a string.
fn parse_mention_field(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') { return None; }
    let inner = &trimmed[1..trimmed.len() - 1];
    let key_at = inner.find("\"mention\"")?;
    let after = &inner[key_at + "\"mention\"".len()..];
    let colon = after.find(':')?;
    let after = after[colon + 1..].trim_start();
    if !after.starts_with('"') { return None; }
    let mut out = String::new();
    let bytes = after.as_bytes();
    let mut index = 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some(out),
            b'\\' => {
                index += 1;
                match *bytes.get(index)? {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = after.get(index + 1..index + 5)?;
                        out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
                        index += 4;
                    }
                    _ => return None,
                }
            }
            _ => out.push(bytes[index] as char),
        }
        index += 1;
    }
    None
}

/// The JSON body `post` sends for mkdir/move.
pub fn create_folder_body(name: &str) -> String {
    format!("{{\"name\":{}}}", json_string(name))
}

pub fn move_entry_body(destination: &str, name: &str) -> String {
    format!("{{\"destination\":{},\"name\":{}}}", json_string(destination), json_string(name))
}

/// The JSON body `saveTextFile` sends.
pub fn save_text_file_body(text: &str, base: &str) -> String {
    format!("{{\"text\":{},\"base\":{}}}", json_string(text), json_string(base))
}

/// `post`'s `data.path ?? ""`.
pub fn response_path(path: Option<String>) -> String {
    path.unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveTextFileResult {
    Ok { sha256: String },
    Conflict,
    Error { error: String },
}

/// `saveTextFile`'s response handling: 409 is a conflict; a missing sha256 or
/// non-OK status is an error, naming the route's error or `HTTP <status>`.
pub fn save_text_file_result(status: u16, sha256: Option<String>, error: Option<String>) -> SaveTextFileResult {
    if status == 409 {
        return SaveTextFileResult::Conflict;
    }
    let ok = (200..300).contains(&status);
    if !ok || sha256.is_none() {
        return SaveTextFileResult::Error {
            error: error.unwrap_or_else(|| format!("Request failed (HTTP {status})")),
        };
    }
    SaveTextFileResult::Ok { sha256: sha256.unwrap() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_encode_the_target() {
        assert_eq!(manage_endpoint("/a b/x", "mkdir"), "/api/files/a%20b/x?type=mkdir");
        assert_eq!(write_endpoint("C:\\a\\b.ts"), "/api/files/C:/a/b.ts?type=write");
    }

    #[test]
    fn drag_payload_round_trips() {
        let payload = file_entry_drag_data("/a/b.ts", "b.ts ");
        let source = DragSource {
            types: vec![FILE_ENTRY_DRAG_MIME.into()],
            data: vec![(FILE_ENTRY_DRAG_MIME.into(), payload)],
        };
        assert_eq!(read_file_entry_mention(&source).as_deref(), Some("b.ts "));
    }

    #[test]
    fn non_file_drags_are_ignored() {
        let source = DragSource {
            types: vec!["text/plain".into()],
            data: vec![(FILE_ENTRY_DRAG_MIME.into(), "{\"mention\":\"x\"}".into())],
        };
        assert_eq!(read_file_entry_mention(&source), None);
    }

    #[test]
    fn malformed_or_empty_mentions_are_ignored() {
        for payload in ["not json", "{}", "{\"mention\":1}", "{\"mention\":\"\"}"] {
            let source = DragSource {
                types: vec![FILE_ENTRY_DRAG_MIME.into()],
                data: vec![(FILE_ENTRY_DRAG_MIME.into(), payload.into())],
            };
            assert_eq!(read_file_entry_mention(&source), None, "{payload}");
        }
    }

    #[test]
    fn bodies_are_json() {
        assert_eq!(create_folder_body("a\"b"), "{\"name\":\"a\\\"b\"}");
        assert_eq!(move_entry_body("/d", "n"), "{\"destination\":\"/d\",\"name\":\"n\"}");
        assert_eq!(save_text_file_body("t", "b"), "{\"text\":\"t\",\"base\":\"b\"}");
        assert_eq!(response_path(None), "");
        assert_eq!(response_path(Some("/x".into())), "/x");
    }

    #[test]
    fn save_results_match_source() {
        assert_eq!(
            save_text_file_result(200, Some("sha".into()), None),
            SaveTextFileResult::Ok { sha256: "sha".into() }
        );
        assert_eq!(save_text_file_result(409, None, None), SaveTextFileResult::Conflict);
        assert_eq!(
            save_text_file_result(500, None, Some("nope".into())),
            SaveTextFileResult::Error { error: "nope".into() }
        );
        assert_eq!(
            save_text_file_result(500, None, None),
            SaveTextFileResult::Error { error: "Request failed (HTTP 500)".into() }
        );
        assert_eq!(
            save_text_file_result(200, None, None),
            SaveTextFileResult::Error { error: "Request failed (HTTP 200)".into() }
        );
    }
}

#[cfg(test)]
mod file_manage_client_depth_tests {
    use super::*;

    #[test]
    fn the_endpoints_carry_the_type_query() {
        assert_eq!(
            manage_endpoint("/a b/c.txt", "mkdir"),
            "/api/files/a%20b/c.txt?type=mkdir"
        );
        assert_eq!(
            manage_endpoint("/a b/c.txt", "move"),
            "/api/files/a%20b/c.txt?type=move"
        );
        assert_eq!(
            manage_endpoint("/a b/c.txt", "delete"),
            "/api/files/a%20b/c.txt?type=delete"
        );
        assert_eq!(
            write_endpoint("C:\\a\\b.ts"),
            "/api/files/C:/a/b.ts?type=write"
        );
    }

    #[test]
    fn the_drag_payload_is_the_path_and_mention_json() {
        // `{"path":…,"mention":…}` with the strings
        // escaped as JSON writes them.
        assert_eq!(
            file_entry_drag_data("/a/b.ts", "b.ts"),
            "{\"path\":\"/a/b.ts\",\"mention\":\"b.ts\"}"
        );
        assert_eq!(
            file_entry_drag_data("a\"b", "x\ty"),
            "{\"path\":\"a\\\"b\",\"mention\":\"x\\ty\"}"
        );
    }

    #[test]
    fn the_mention_is_read_back_from_the_payload() {
        let payload = file_entry_drag_data("/repo/a.ts", "a.ts");
        let source = DragSource {
            types: vec![FILE_ENTRY_DRAG_MIME.into()],
            data: vec![(FILE_ENTRY_DRAG_MIME.into(), payload.clone())],
        };
        assert_eq!(
            read_file_entry_mention(&source).as_deref(),
            Some("a.ts")
        );
        // A drag that is not an explorer row is
        // ignored.
        let other = DragSource {
            types: vec!["text/plain".into()],
            data: vec![(FILE_ENTRY_DRAG_MIME.into(), payload)],
        };
        assert_eq!(read_file_entry_mention(&other), None);
    }

    #[test]
    fn the_bodies_are_the_routes_json() {
        assert_eq!(create_folder_body("new"), "{\"name\":\"new\"}");
        assert_eq!(
            move_entry_body("/dst", "name"),
            "{\"destination\":\"/dst\",\"name\":\"name\"}"
        );
        assert_eq!(
            save_text_file_body("text", "base"),
            "{\"text\":\"text\",\"base\":\"base\"}"
        );
    }

    #[test]
    fn the_save_result_shapes_match_the_route() {
        assert_eq!(
            save_text_file_result(200, Some("sha".into()), None),
            SaveTextFileResult::Ok { sha256: "sha".into() }
        );
        assert_eq!(
            save_text_file_result(204, Some("sha".into()), None),
            SaveTextFileResult::Ok { sha256: "sha".into() }
        );
        assert_eq!(
            save_text_file_result(409, None, None),
            SaveTextFileResult::Conflict
        );
        assert_eq!(
            save_text_file_result(400, None, Some("bad".into())),
            SaveTextFileResult::Error { error: "bad".into() }
        );
        assert_eq!(
            save_text_file_result(400, None, None),
            SaveTextFileResult::Error {
                error: "Request failed (HTTP 400)".into()
            }
        );
        // A 2xx without a sha256 is still an error.
        assert_eq!(
            save_text_file_result(200, None, None),
            SaveTextFileResult::Error {
                error: "Request failed (HTTP 200)".into()
            }
        );
    }

    #[test]
    fn the_response_path_defaults_to_empty() {
        assert_eq!(response_path(None), "");
        assert_eq!(response_path(Some("/x".into())), "/x");
    }
}
