//! Translated from pi-web lib/session-list-scanner.ts, function by function, as far as it is
//! not the file system.
//!
//! The session list's scan: every `.jsonl` file under `sessions/` becomes a row (id, cwd,
//! name, count, first message, times) by folding its header and messages, and a file that
//! only grew since the last pass is folded from where that pass stopped (a resume point
//! hashed from the header line and the bytes before its offset). The index is kept per
//! process and persisted between them.
//!
//! The bytes, the `stat` calls and the persisted file are the host's; the rules that read
//! them are here.

use crate::lib::session_timing::parse_timestamp;
use crate::lib::tool_fields::JsonValue;

pub const SUMMARY_HEADER_MAX_BYTES: usize = 64 * 1024;
/// The header is the first line, so a summary reads this much before the rest of the window.
pub const SUMMARY_HEADER_READ_BYTES: usize = 4 * 1024;
// Bump on any change to what fold_entry() counts: a resumed scan adds to totals counted
// under the rules its prefix was scanned with.
pub const INDEX_FORMAT_VERSION: u32 = 1;
/// A trailing throttle: a run's rescans rewrite the index once per window.
pub const INDEX_PERSIST_DELAY_MS: u64 = 5_000;
pub const RESUME_SAMPLE_BYTES: usize = 512;
pub const NEWLINE: u8 = b'\n';
pub const MAX_CONCURRENT_SCANS: usize = 10;
pub const SESSION_MEMBERSHIP_CHECK_MS: u64 = 1_000;

/// `Fingerprint`: what `stat()` says about a session file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fingerprint {
    pub size: u64,
    pub mtime_ms: f64,
}

/// `ScannedSessionInfo`: one row of the list. The source's `Date`s are milliseconds here;
/// `session-reader.ts` turns them back into the catalogue's ISO strings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScannedSessionInfo {
    pub path: String,
    pub id: String,
    pub cwd: String,
    pub name: Option<String>,
    pub created_ms: f64,
    pub modified_ms: f64,
    pub message_count: u64,
    pub first_message: String,
    pub parent_session_path: Option<String>,
    /// Only header/stat metadata was available for this listing.
    pub details_pending: bool,
}

/// Where the next scan of a file that only grew picks up. `offset` is just past the last
/// newline-terminated line parsed; the row's own name, count and first message are the
/// running totals (a scan that counted an unterminated last line keeps no resume point).
/// `check` hashes the header line, `[0, header_end)`, with the `RESUME_SAMPLE_BYTES` before
/// `offset`: a rewrite in place fails it. `ino` catches a file replaced by a rename
/// (`sed -i`, editors, `git checkout`, a backup restored), whatever its bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct ResumePoint {
    pub ino: u64,
    pub offset: u64,
    pub header_end: u64,
    pub check: String,
    /// False while no user message had text: the row shows "(no messages)".
    pub has_first_message: bool,
    pub last_activity_time: Option<f64>,
}

/// `IndexEntry`: a scanned row and what it was read from.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexEntry {
    pub fp: Fingerprint,
    pub info: ScannedSessionInfo,
    pub resume: Option<ResumePoint>,
}

fn json_field<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    match value {
        JsonValue::Object(entries) => entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value),
        _ => None,
    }
}

fn json_text<'a>(value: &'a JsonValue, key: &str) -> Option<&'a str> {
    match json_field(value, key) {
        Some(JsonValue::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

fn json_number(value: &JsonValue, key: &str) -> Option<f64> {
    match json_field(value, key) {
        Some(JsonValue::Number(number)) => Some(*number),
        _ => None,
    }
}

fn json_bool(value: &JsonValue, key: &str) -> Option<bool> {
    match json_field(value, key) {
        Some(JsonValue::Bool(flag)) => Some(*flag),
        _ => None,
    }
}

/// `isRecord()`: a JSON object.
fn is_record(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Object(_))
}

/// `Number.isSafeInteger()`.
fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0
}

/// `parseLine()`: `None` for a blank or unparsable line and for anything that is not an
/// object. `parse` is the host's `JSON.parse`.
pub fn parse_line(line: &str, parse: &dyn Fn(&str) -> Option<JsonValue>) -> Option<JsonValue> {
    if line.trim().is_empty() {
        return None;
    }
    parse(line).filter(is_record)
}

/// `firstSummaryEntry()`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum FirstSummary {
    /// No line decided it, and the last one may be cut off.
    Undecided,
    /// The first parseable line is no header.
    NotHeader,
    Entry(JsonValue),
}

/// `firstSummaryEntry()`: the first parseable line of `chunk` — the header (`NotHeader` when
/// that line is no header), or `Undecided` when no line decided it and the last one may be
/// cut off. Decoded a line at a time, so a cut never splits a multibyte character.
pub fn first_summary_entry(
    chunk: &[u8],
    complete: bool,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> FirstSummary {
    let mut start = 0usize;
    loop {
        let newline = chunk[start..]
            .iter()
            .position(|byte| *byte == NEWLINE)
            .map(|offset| start + offset);
        if newline.is_none() && !complete {
            return FirstSummary::Undecided;
        }
        let end = newline.unwrap_or(chunk.len());
        let line = String::from_utf8_lossy(&chunk[start..end]);
        let line = line.strip_suffix('\r').unwrap_or(&line);
        if let Some(entry) = parse_line(line, parse) {
            return if json_text(&entry, "type") == Some("session") {
                FirstSummary::Entry(entry)
            } else {
                FirstSummary::NotHeader
            };
        }
        if newline.is_none() {
            break;
        }
        start = end + 1;
    }
    if complete {
        FirstSummary::NotHeader
    } else {
        FirstSummary::Undecided
    }
}

/// `hasMatchingFingerprint()`: the cached row was read from exactly these bytes.
pub fn has_matching_fingerprint(cached: Option<&IndexEntry>, fingerprint: Fingerprint) -> bool {
    match cached {
        Some(cached) => cached.fp.size == fingerprint.size && cached.fp.mtime_ms == fingerprint.mtime_ms,
        None => false,
    }
}

/// `hasGrown()`: only a file larger than at its last scan may resume where that scan
/// stopped.
pub fn has_grown(cached: Option<&IndexEntry>, fingerprint: Fingerprint) -> bool {
    match cached {
        Some(cached) => match &cached.resume {
            Some(resume) => {
                fingerprint.size > cached.fp.size && fingerprint.size >= resume.offset
            }
            None => false,
        },
        None => false,
    }
}

/// `extractTextContent()`: a message's text — its content string, or its text blocks joined
/// with a space.
pub fn extract_text_content(message: &JsonValue) -> String {
    match json_field(message, "content") {
        Some(JsonValue::Text(text)) => text.clone(),
        Some(JsonValue::Array(blocks)) => blocks
            .iter()
            .filter(|block| {
                json_text(block, "type") == Some("text") && json_text(block, "text").is_some()
            })
            .filter_map(|block| json_text(block, "text"))
            .collect::<Vec<&str>>()
            .join(" "),
        _ => String::new(),
    }
}

/// `activityTimeOf()`: when a user or assistant message was written — its own timestamp
/// when it is a number, else the entry's.
pub fn activity_time_of(entry: &JsonValue) -> Option<f64> {
    let message = json_field(entry, "message")?;
    let role = json_text(message, "role")?;
    if json_field(message, "content").is_none() {
        return None;
    }
    if role != "user" && role != "assistant" {
        return None;
    }
    if let Some(JsonValue::Number(timestamp)) = json_field(message, "timestamp") {
        return Some(*timestamp);
    }
    parse_timestamp(json_text(entry, "timestamp")?)
}

/// `SessionHeader`: what the first line says about the session.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionHeader {
    /// The header's id, kept only while it is a string.
    pub id: Option<String>,
    pub cwd: String,
    pub created_ms: Option<f64>,
    pub parent_session_path: Option<String>,
    /// `None` unless the header's timestamp is a string.
    pub time: Option<f64>,
    /// The header line and its newline, kept when a later scan may resume.
    pub head: Option<Vec<u8>>,
}

/// `readHeader()`: the header line as the row needs it.
pub fn read_header(entry: &JsonValue, head: Option<Vec<u8>>) -> SessionHeader {
    let id = json_text(entry, "id").map(|id| id.to_string());
    let timestamp = json_text(entry, "timestamp");
    SessionHeader {
        cwd: json_text(entry, "cwd").unwrap_or_default().to_string(),
        created_ms: timestamp.and_then(parse_timestamp),
        parent_session_path: json_text(entry, "parentSession").map(|path| path.to_string()),
        time: timestamp.and_then(parse_timestamp),
        // A resumed scan rebuilds the header from the row, which holds it faithfully only
        // for a string id and timestamp.
        head: if id.is_some() && timestamp.is_some() {
            head
        } else {
            None
        },
        id,
    }
}

/// `ScanTotals`: the running totals a fold keeps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScanTotals {
    pub name: Option<String>,
    pub message_count: u64,
    pub first_message: String,
    pub last_activity_time: Option<f64>,
}

/// `foldEntry()`: one entry into the totals, with the SDK's `buildSessionInfo()` semantics
/// for displayed metadata. A change to these rules must bump `INDEX_FORMAT_VERSION`
/// (resumed totals keep the old ones).
pub fn fold_entry(totals: &mut ScanTotals, entry: &JsonValue) {
    if json_text(entry, "type") == Some("session_info") {
        totals.name = match json_text(entry, "name").map(|name| name.trim()) {
            Some(name) if !name.is_empty() => Some(name.to_string()),
            _ => None,
        };
    }
    if json_text(entry, "type") != Some("message") {
        return;
    }
    totals.message_count += 1;

    if let Some(activity_time) = activity_time_of(entry) {
        let previous = totals.last_activity_time.unwrap_or(0.0);
        totals.last_activity_time = Some(previous.max(activity_time));
    }

    if !totals.first_message.is_empty() {
        return;
    }
    let Some(message) = json_field(entry, "message") else {
        return;
    };
    if json_text(message, "role").is_none() || json_field(message, "content").is_none() {
        return;
    }
    if json_text(message, "role") != Some("user") {
        return;
    }
    totals.first_message = extract_text_content(message);
}

/// `keepLastBytes()`: drop leading parts not needed for the last `RESUME_SAMPLE_BYTES` of
/// `parts`.
pub fn keep_last_bytes(parts: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut total: usize = parts.iter().map(|part| part.len()).sum();
    let mut first = 0usize;
    while first + 1 < parts.len() && total.saturating_sub(parts[first].len()) >= RESUME_SAMPLE_BYTES {
        total -= parts[first].len();
        first += 1;
    }
    if first > 0 {
        parts[first..].to_vec()
    } else {
        parts
    }
}

/// `linesOf()`: one newline-free run of bytes split into lines as the scan's readline read
/// did on Node 22: `\r\n` and a lone `\r` end a line. U+2028 and U+2029, which
/// `JSON.stringify` leaves raw and Node 24's readline splits on, stay inside the line, as
/// pi's own loader keeps them.
pub fn lines_of(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    if text.contains('\r') {
        text.split('\r').map(|line| line.to_string()).collect()
    } else {
        vec![text.to_string()]
    }
}

/// `LineScan`: what a run of lines leaves behind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineScan {
    /// Just past the last newline read.
    pub offset: u64,
    /// The `RESUME_SAMPLE_BYTES` before `offset` (fewer near the start).
    pub sample: Vec<u8>,
    /// The bytes after the last newline: a line its writer may still be appending.
    pub rest: Vec<u8>,
}

/// The tail of `readLines()` once the bytes are in hand: `chunks` are the file's reads from
/// `start` on, and `sample` the bytes before it. Hands each newline-terminated line to
/// `on_line` with the offset just past its newline; `None` when `on_line` says to stop.
// chunks it read, in order.
pub fn read_lines<'a, I>(
    start: u64,
    sample: Vec<u8>,
    chunks: I,
    on_line: &mut dyn FnMut(&[u8], u64) -> bool,
) -> Option<LineScan>
where
    I: IntoIterator<Item = &'a [u8]>,
{
    let mut offset = start;
    let mut pending: Vec<Vec<u8>> = Vec::new();
    // The bytes read up to `offset`, as views, trimmed to what the sample needs once per
    // chunk (not per line: a full scan of short lines stays as fast).
    let mut read: Vec<Vec<u8>> = vec![sample];
    for chunk in chunks {
        let mut newline = chunk.iter().position(|byte| *byte == NEWLINE);
        if newline.is_none() {
            pending.push(chunk.to_vec());
            continue;
        }
        let carried = std::mem::take(&mut pending);
        let mut line_start = 0usize;
        while let Some(at) = newline {
            let piece = &chunk[line_start..at];
            let bytes = if carried.is_empty() {
                piece.to_vec()
            } else {
                let mut bytes: Vec<u8> = carried.concat();
                bytes.extend_from_slice(piece);
                bytes
            };
            pending = Vec::new();
            offset += bytes.len() as u64 + 1;
            if !on_line(&bytes, offset) {
                return None;
            }
            line_start = at + 1;
            newline = chunk[line_start..]
                .iter()
                .position(|byte| *byte == NEWLINE)
                .map(|offset| line_start + offset);
        }
        read.extend(carried);
        read.push(chunk[..line_start].to_vec());
        read = keep_last_bytes(read);
        if line_start < chunk.len() {
            pending.push(chunk[line_start..].to_vec());
        }
    }
    let joined: Vec<u8> = read.concat();
    let from = joined.len().saturating_sub(RESUME_SAMPLE_BYTES);
    Some(LineScan {
        offset,
        sample: joined[from..].to_vec(),
        rest: pending.concat(),
    })
}

/// `readResumePoint()`: a persisted resume point, or `None` when it is missing or malformed
/// (the entry stays).
pub fn read_resume_point(value: Option<&JsonValue>) -> Option<ResumePoint> {
    let value = value?;
    if !is_record(value) {
        return None;
    }
    let ino = json_number(value, "ino")?;
    let header_end = json_number(value, "headerEnd")?;
    let offset = json_number(value, "offset")?;
    let check = json_text(value, "check")?;
    let has_first_message = json_bool(value, "hasFirstMessage")?;
    if !ino.is_finite() || ino <= 0.0 {
        return None;
    }
    if !is_safe_integer(header_end) || header_end <= 0.0 {
        return None;
    }
    if !is_safe_integer(offset) || offset < header_end {
        return None;
    }
    let last_activity_time = match json_field(value, "lastActivityTime") {
        // Only an absent key is "undefined"; a present `null` fails the
        // source's `typeof lastActivityTime !== "number"` check.
        None => None,
        Some(JsonValue::Number(number)) if number.is_finite() => Some(*number),
        Some(_) => return None,
    };
    Some(ResumePoint {
        ino: ino as u64,
        offset: offset as u64,
        header_end: header_end as u64,
        check: check.to_string(),
        has_first_message,
        last_activity_time,
    })
}

/// `loadPersistedIndex()`'s per-entry rule: one persisted entry, or `None` when any field
/// is missing or of the wrong type (the entry is then simply not loaded).
pub fn read_index_entry(path_key: &str, entry: Option<&JsonValue>) -> Option<IndexEntry> {
    let entry = entry?;
    if !is_record(entry) {
        return None;
    }
    let fp = json_field(entry, "fp").filter(|fp| is_record(fp))?;
    let info = json_field(entry, "info").filter(|info| is_record(info))?;
    let size = json_number(fp, "size")?;
    let mtime_ms = json_number(fp, "mtimeMs")?;
    if !is_safe_integer(size) || size < 0.0 || !mtime_ms.is_finite() {
        return None;
    }
    if json_text(info, "path") != Some(path_key) {
        return None;
    }
    let id = json_text(info, "id")?;
    let cwd = json_text(info, "cwd")?;
    let first_message = json_text(info, "firstMessage")?;
    let name = match json_field(info, "name") {
        None | Some(JsonValue::Null) => None,
        Some(JsonValue::Text(name)) => Some(name.clone()),
        Some(_) => return None,
    };
    let parent_session_path = match json_field(info, "parentSessionPath") {
        None | Some(JsonValue::Null) => None,
        Some(JsonValue::Text(path)) => Some(path.clone()),
        Some(_) => return None,
    };
    let message_count = json_number(info, "messageCount")?;
    if !is_safe_integer(message_count) || message_count < 0.0 {
        return None;
    }
    let created_ms = parse_timestamp(json_text(info, "created")?)?;
    let modified_ms = parse_timestamp(json_text(info, "modified")?)?;
    Some(IndexEntry {
        fp: Fingerprint { size: size as u64, mtime_ms },
        info: ScannedSessionInfo {
            path: path_key.to_string(),
            id: id.to_string(),
            cwd: cwd.to_string(),
            name,
            parent_session_path,
            first_message: first_message.to_string(),
            message_count: message_count as u64,
            created_ms,
            modified_ms,
            details_pending: false,
        },
        // Entries from before resume points get one full scan when they change.
        resume: read_resume_point(json_field(entry, "resume")),
    })
}

/// `scanSessionFile()`'s modified time: the last activity while there is one, else the
/// header's time, else the file's own mtime.
pub fn modified_time(totals: &ScanTotals, header_time: Option<f64>, mtime_ms: f64) -> f64 {
    match totals.last_activity_time {
        Some(time) if time > 0.0 => time,
        _ => header_time.unwrap_or(mtime_ms),
    }
}

/// `scanSessionFile()`'s resume decision: a header line was sampled, the scan counted no
/// unterminated line, and the filesystem gave a stable inode (an inode of 0 never resumes).
pub fn resume_point(
    header: &SessionHeader,
    header_end: u64,
    rest_counted: bool,
    offset: u64,
    ino: u64,
    check: String,
    totals: &ScanTotals,
) -> Option<ResumePoint> {
    if header.head.is_none() || header_end == 0 || rest_counted || ino == 0 {
        return None;
    }
    Some(ResumePoint {
        ino,
        offset,
        header_end,
        check,
        has_first_message: !totals.first_message.is_empty(),
        last_activity_time: totals.last_activity_time,
    })
}

/// `deferredSessionInfo()`: a row from the header alone, without parsing the transcript.
/// `header` is the header line's entry; `None` when the row it would give is unusable.
pub fn deferred_session_info(
    file_path: &str,
    fingerprint: Fingerprint,
    header: Option<&JsonValue>,
) -> Option<ScannedSessionInfo> {
    let header = header?;
    let id = json_text(header, "id")?;
    let cwd = json_text(header, "cwd")?;
    let timestamp = json_text(header, "timestamp")?;
    let created_ms = parse_timestamp(timestamp)?;
    Some(ScannedSessionInfo {
        path: file_path.to_string(),
        id: id.to_string(),
        cwd: cwd.to_string(),
        name: None,
        created_ms,
        modified_ms: fingerprint.mtime_ms,
        message_count: 0,
        first_message: String::new(),
        parent_session_path: json_text(header, "parentSession").map(|path| path.to_string()),
        details_pending: true,
    })
}

/// `listSessionsIncremental()`'s stale step: index keys whose file is gone.
pub fn stale_paths(index_keys: &[String], present: &[String]) -> Vec<String> {
    index_keys
        .iter()
        .filter(|key| !present.iter().any(|file| file == *key))
        .cloned()
        .collect()
}

/// One row of `listSessionsIncremental()`'s result, with the mtime it was scanned at.
#[derive(Clone, Debug, PartialEq)]
pub struct ScannedEntry {
    pub info: ScannedSessionInfo,
    pub mtime_ms: f64,
}

fn basename(path: &str) -> &str {
    match path.rfind('/') {
        Some(index) => &path[index + 1..],
        None => path,
    }
}

/// The catalogue order: modified descending, then the file's mtime, then the filename
/// descending (the source's `localeCompare` on names; byte order here).
pub fn compare_scanned(a: &ScannedEntry, b: &ScannedEntry) -> std::cmp::Ordering {
    b.info
        .modified_ms
        .partial_cmp(&a.info.modified_ms)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| {
            b.mtime_ms
                .partial_cmp(&a.mtime_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .then_with(|| basename(&b.info.path).cmp(basename(&a.info.path)))
}

/// `checkSessionMembership()`'s throttle state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MembershipCheckState {
    pub at: f64,
    pub busy: bool,
}

impl Default for MembershipCheckState {
    fn default() -> Self {
        Self {
            at: f64::NEG_INFINITY,
            busy: false,
        }
    }
}

/// `checkSessionMembership()`'s first gate: at most one check per
/// `SESSION_MEMBERSHIP_CHECK_MS`, never two at once, and none before the first scan.
pub fn should_check_membership(known: bool, state: MembershipCheckState, now: f64) -> bool {
    known && !state.busy && !(now - state.at < SESSION_MEMBERSHIP_CHECK_MS as f64)
}

/// Whether the files on disk differ from the last scan's: a count or a name.
pub fn membership_changed(known: &[String], files: &[String]) -> bool {
    if known.len() != files.len() {
        return true;
    }
    files.iter().any(|file| !known.iter().any(|known| known == file))
}

// `readSessionHeaderSummary()` 4 KB-then-64 KB window, `readResumeSample()`,
// `sampleCheck()`'s SHA-1 digest (no std hash in scope; the host computes it and passes the
// string), `enumerateSessionFiles()`, `runPool()`, `loadPersistedIndex()`/`persistIndex()`
// and the timers that throttle them, and `checkSessionMembership()`'s promise. The bytes
// they read are handled above.

#[cfg(test)]
mod tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    fn number(value: f64) -> JsonValue {
        JsonValue::Number(value)
    }

    /// A `JSON.parse` for the shapes these tests write: `{"a":1,"b":"x"}` and friends.
    fn parse(raw: &str) -> Option<JsonValue> {
        let raw = raw.trim();
        let inner = raw.strip_prefix('{')?.strip_suffix('}')?;
        if inner.trim().is_empty() {
            return Some(JsonValue::Object(Vec::new()));
        }
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        for pair in split_top_level(inner, ',') {
            let parts = split_top_level(&pair, ':');
            if parts.len() != 2 {
                return None;
            }
            let key = parts[0].clone();
            let value = parts[1].clone();
            let key = key.trim().trim_matches('"').to_string();
            let value = value.trim();
            let value = match value {
                "true" => JsonValue::Bool(true),
                "false" => JsonValue::Bool(false),
                "null" => JsonValue::Null,
                other if other.starts_with('{') => parse(other)?,
                other => {
                    let other = other.trim_matches('"');
                    match other.parse::<f64>() {
                        Ok(number) => JsonValue::Number(number),
                        Err(_) => JsonValue::Text(other.to_string()),
                    }
                }
            };
            entries.push((key, value));
        }
        Some(JsonValue::Object(entries))
    }

    fn split_top_level(raw: &str, separator: char) -> Vec<String> {
        let mut parts: Vec<String> = Vec::new();
        let mut depth = 0i32;
        let mut in_string = false;
        let mut current = String::new();
        for ch in raw.chars() {
            match ch {
                '"' => {
                    in_string = !in_string;
                    current.push(ch);
                }
                '{' | '[' if !in_string => {
                    depth += 1;
                    current.push(ch);
                }
                '}' | ']' if !in_string => {
                    depth -= 1;
                    current.push(ch);
                }
                ch if ch == separator && depth == 0 && !in_string => {
                    parts.push(current.clone());
                    current.clear();
                }
                ch => current.push(ch),
            }
        }
        parts.push(current);
        parts
    }

    fn message_entry(role: &str, content: JsonValue, timestamp: Option<&str>) -> JsonValue {
        let mut message = vec![
            ("role".to_string(), text(role)),
            ("content".to_string(), content),
        ];
        if let Some(timestamp) = timestamp {
            message.push(("timestamp".to_string(), text(timestamp)));
        }
        object(vec![
            ("type", text("message")),
            ("id", text("e1")),
            ("timestamp", text("2026-01-01T00:00:00.000Z")),
            ("message", JsonValue::Object(message)),
        ])
    }

    #[test]
    fn a_blank_or_unparsable_line_is_no_entry() {
        assert_eq!(parse_line("   ", &parse), None);
        assert_eq!(parse_line("nonsense", &parse), None);
        assert_eq!(parse_line("[]", &parse), None);
        assert!(parse_line("{\"type\":\"session\"}", &parse).is_some());
        // A line that parses but is not an object is no entry.
        let array = |_raw: &str| Some(JsonValue::Array(Vec::new()));
        assert_eq!(parse_line("[]", &array), None);
    }

    #[test]
    fn the_first_summary_line_decides_the_header() {
        let header = b"{\"type\":\"session\",\"id\":\"a\"}\n{\"type\":\"message\"}\n";
        match first_summary_entry(header, true, &parse) {
            FirstSummary::Entry(entry) => assert_eq!(json_text(&entry, "id"), Some("a")),
            other => panic!("expected the header, got {:?}", other),
        }
        // A first line that parses but is no header: no header at all.
        let message = b"{\"type\":\"message\"}\n{\"type\":\"session\"}\n";
        assert_eq!(
            first_summary_entry(message, true, &parse),
            FirstSummary::NotHeader
        );
        // A blank first line is skipped, and a cut last line leaves it undecided.
        let blank = b"\n{\"type\":\"sess";
        assert_eq!(
            first_summary_entry(blank, false, &parse),
            FirstSummary::Undecided
        );
        let cut = b"{\"type\":\"session\"";
        assert_eq!(
            first_summary_entry(cut, false, &parse),
            FirstSummary::Undecided
        );
        assert_eq!(
            first_summary_entry(cut, true, &parse),
            FirstSummary::NotHeader
        );
        // A carriage return before the newline is no part of the line.
        let crlf = b"{\"type\":\"session\"}\r\n";
        assert!(matches!(
            first_summary_entry(crlf, true, &parse),
            FirstSummary::Entry(_)
        ));
    }

    #[test]
    fn a_cached_row_resumes_only_a_file_that_grew() {
        let info = ScannedSessionInfo::default();
        let cached = IndexEntry {
            fp: Fingerprint {
                size: 100,
                mtime_ms: 1_000.0,
            },
            info,
            resume: Some(ResumePoint {
                ino: 7,
                offset: 80,
                header_end: 40,
                check: "abc".to_string(),
                has_first_message: true,
                last_activity_time: None,
            }),
        };
        assert!(has_matching_fingerprint(
            Some(&cached),
            Fingerprint {
                size: 100,
                mtime_ms: 1_000.0
            }
        ));
        assert!(!has_matching_fingerprint(
            Some(&cached),
            Fingerprint {
                size: 101,
                mtime_ms: 1_000.0
            }
        ));
        assert!(!has_matching_fingerprint(
            None,
            Fingerprint {
                size: 100,
                mtime_ms: 1_000.0
            }
        ));
        // Bigger and still past the resume offset: resumable.
        assert!(has_grown(
            Some(&cached),
            Fingerprint {
                size: 120,
                mtime_ms: 2_000.0
            }
        ));
        // Same size, or smaller than the offset: not.
        assert!(!has_grown(
            Some(&cached),
            Fingerprint {
                size: 100,
                mtime_ms: 2_000.0
            }
        ));
        assert!(!has_grown(
            Some(&cached),
            Fingerprint {
                size: 70,
                mtime_ms: 2_000.0
            }
        ));
        // No resume point at all.
        let without = IndexEntry {
            resume: None,
            ..cached.clone()
        };
        assert!(!has_grown(
            Some(&without),
            Fingerprint {
                size: 200,
                mtime_ms: 2_000.0
            }
        ));
        assert!(!has_grown(
            None,
            Fingerprint {
                size: 200,
                mtime_ms: 2_000.0
            }
        ));
    }

    #[test]
    fn a_first_message_is_the_users_text() {
        // A content string is taken as it is.
        let string = object(vec![("content", text("hello"))]);
        assert_eq!(extract_text_content(&string), "hello");
        // Text blocks are joined with a space; other blocks are skipped.
        let blocks = object(vec![(
            "content",
            JsonValue::Array(vec![
                object(vec![("type", text("text")), ("text", text("one"))]),
                object(vec![("type", text("image")), ("text", text("skip"))]),
                object(vec![("type", text("text")), ("text", text("two"))]),
            ]),
        )]);
        assert_eq!(extract_text_content(&blocks), "one two");
        // Anything else has no text.
        assert_eq!(extract_text_content(&object(Vec::new())), "");
        assert_eq!(
            extract_text_content(&object(vec![("content", number(1.0))])),
            ""
        );
    }

    #[test]
    fn activity_times_come_from_the_message_then_the_entry() {
        let with_number = message_entry("user", text("hi"), None);
        let mut message = match &with_number {
            JsonValue::Object(entries) => entries.clone(),
            _ => unreachable!(),
        };
        for (key, value) in message.iter_mut() {
            if key == "message" {
                if let JsonValue::Object(fields) = value {
                    fields.push(("timestamp".to_string(), number(1_700_000_000_000.0)));
                }
            }
        }
        let with_number = JsonValue::Object(message);
        assert_eq!(activity_time_of(&with_number), Some(1_700_000_000_000.0));
        // No message timestamp: the entry's own.
        let entry = message_entry("assistant", text("hi"), None);
        assert_eq!(activity_time_of(&entry), Some(1_767_225_600_000.0));
        // Only user and assistant messages count.
        let system = message_entry("system", text("hi"), None);
        assert_eq!(activity_time_of(&system), None);
        // No message at all.
        assert_eq!(activity_time_of(&object(vec![("type", text("message"))])), None);
        // A message without content does not count.
        let bare = object(vec![(
            "message",
            object(vec![("role", text("user")), ("timestamp", number(5.0))]),
        )]);
        assert_eq!(activity_time_of(&bare), None);
    }

    #[test]
    fn folding_counts_messages_and_keeps_the_first_text() {
        let mut totals = ScanTotals::default();
        fold_entry(
            &mut totals,
            &object(vec![("type", text("session_info")), ("name", text("  Work  "))]),
        );
        assert_eq!(totals.name.as_deref(), Some("Work"));
        // A blank name clears it.
        fold_entry(
            &mut totals,
            &object(vec![("type", text("session_info")), ("name", text("   "))]),
        );
        assert_eq!(totals.name, None);
        // Messages count, and the first user text wins.
        fold_entry(&mut totals, &message_entry("user", text("first"), None));
        fold_entry(&mut totals, &message_entry("assistant", text("answer"), None));
        fold_entry(&mut totals, &message_entry("user", text("second"), None));
        assert_eq!(totals.message_count, 3);
        assert_eq!(totals.first_message, "first");
        assert_eq!(totals.last_activity_time, Some(1_767_225_600_000.0));
        // An assistant message before any user one gives no first message.
        let mut only_assistant = ScanTotals::default();
        fold_entry(
            &mut only_assistant,
            &message_entry("assistant", text("answer"), None),
        );
        assert_eq!(only_assistant.message_count, 1);
        assert_eq!(only_assistant.first_message, "");
        // Other entries are ignored.
        let mut other = ScanTotals::default();
        fold_entry(&mut other, &object(vec![("type", text("model_change"))]));
        assert_eq!(other, ScanTotals::default());
    }

    #[test]
    fn only_the_last_sample_bytes_of_a_read_are_kept() {
        let parts = vec![vec![0u8; 400], vec![0u8; 400], vec![0u8; 400]];
        let kept = keep_last_bytes(parts.clone());
        assert_eq!(kept.len(), 2);
        assert_eq!(kept.iter().map(|part| part.len()).sum::<usize>(), 800);
        // One part is always kept.
        let single = vec![vec![0u8; 10]];
        assert_eq!(keep_last_bytes(single.clone()), single);
    }

    #[test]
    fn lines_split_on_a_carriage_return() {
        assert_eq!(lines_of(b"one\ntwo"), vec!["one\ntwo".to_string()]);
        assert_eq!(
            lines_of(b"one\r\ntwo"),
            vec!["one".to_string(), "\ntwo".to_string()]
        );
        assert_eq!(lines_of(b""), vec![String::new()]);
    }

    #[test]
    fn a_run_of_lines_leaves_its_offset_sample_and_rest() {
        let mut lines: Vec<(String, u64)> = Vec::new();
        let scan = read_lines(
            0,
            Vec::new(),
            [&b"{\"a\":1}\n{\"b\":2}\n{\"c\"".to_vec()[..]].into_iter().map(|chunk| chunk),
            &mut |bytes: &[u8], end: u64| {
                lines.push((String::from_utf8_lossy(bytes).to_string(), end));
                true
            },
        )
        .unwrap();
        assert_eq!(
            lines,
            vec![
                ("{\"a\":1}".to_string(), 8),
                ("{\"b\":2}".to_string(), 16)
            ]
        );
        assert_eq!(scan.offset, 16);
        assert_eq!(scan.rest, b"{\"c\"".to_vec());
        assert_eq!(scan.sample, b"{\"a\":1}\n{\"b\":2}\n".to_vec());
        // A line split over two reads is joined.
        let mut joined: Vec<String> = Vec::new();
        let scan = read_lines(
            0,
            Vec::new(),
            [&b"{\"a\":".to_vec()[..], &b"1}\n".to_vec()[..]]
                .into_iter()
                .map(|chunk| chunk),
            &mut |bytes: &[u8], _end: u64| {
                joined.push(String::from_utf8_lossy(bytes).to_string());
                true
            },
        )
        .unwrap();
        assert_eq!(joined, vec!["{\"a\":1}".to_string()]);
        assert_eq!(scan.rest, Vec::<u8>::new());
        // The consumer can stop the scan.
        assert_eq!(
            read_lines(
                0,
                Vec::new(),
                [&b"a\nb\n".to_vec()[..]].into_iter().map(|chunk| chunk),
                &mut |_bytes: &[u8], _end: u64| false,
            ),
            None
        );
    }

    #[test]
    fn the_header_keeps_its_line_only_with_a_string_id_and_time() {
        let entry = object(vec![
            ("type", text("session")),
            ("id", text("a")),
            ("cwd", text("/repo")),
            ("timestamp", text("2026-01-01T00:00:00.000Z")),
            ("parentSession", text("/s/p.jsonl")),
        ]);
        let header = read_header(&entry, Some(b"line\n".to_vec()));
        assert_eq!(header.id.as_deref(), Some("a"));
        assert_eq!(header.cwd, "/repo");
        assert_eq!(header.created_ms, Some(1_767_225_600_000.0));
        assert_eq!(header.time, Some(1_767_225_600_000.0));
        assert_eq!(header.parent_session_path.as_deref(), Some("/s/p.jsonl"));
        assert_eq!(header.head, Some(b"line\n".to_vec()));
        // Without a string timestamp, the line is not kept and the time is NaN.
        let no_time = object(vec![("type", text("session")), ("id", text("a"))]);
        let header = read_header(&no_time, Some(b"line\n".to_vec()));
        assert_eq!(header.time, None);
        assert_eq!(header.head, None);
        assert_eq!(header.cwd, "");
    }

    #[test]
    fn a_summary_row_comes_from_the_header_alone() {
        let header = object(vec![
            ("type", text("session")),
            ("id", text("a")),
            ("cwd", text("/repo")),
            ("timestamp", text("2026-01-01T00:00:00.000Z")),
        ]);
        let info = deferred_session_info(
            "/s/a.jsonl",
            Fingerprint {
                size: 10,
                mtime_ms: 1_000.0,
            },
            Some(&header),
        )
        .unwrap();
        assert_eq!(info.id, "a");
        assert_eq!(info.cwd, "/repo");
        assert_eq!(info.created_ms, 1_767_225_600_000.0);
        assert_eq!(info.modified_ms, 1_000.0);
        assert_eq!(info.message_count, 0);
        assert!(info.details_pending);
        // A header missing a field, or a bad timestamp: no row.
        let broken = object(vec![("type", text("session")), ("id", text("a"))]);
        assert_eq!(
            deferred_session_info("/s/a.jsonl", Fingerprint { size: 0, mtime_ms: 0.0 }, Some(&broken)),
            None
        );
        assert_eq!(
            deferred_session_info("/s/a.jsonl", Fingerprint { size: 0, mtime_ms: 0.0 }, None),
            None
        );
    }

    #[test]
    fn the_modified_time_prefers_the_last_activity() {
        let mut totals = ScanTotals {
            last_activity_time: Some(5_000.0),
            ..ScanTotals::default()
        };
        assert_eq!(modified_time(&totals, Some(1_000.0), 2_000.0), 5_000.0);
        totals.last_activity_time = Some(0.0);
        assert_eq!(modified_time(&totals, Some(1_000.0), 2_000.0), 1_000.0);
        totals.last_activity_time = None;
        assert_eq!(modified_time(&totals, None, 2_000.0), 2_000.0);
    }

    #[test]
    fn a_resume_point_needs_a_sampled_header_and_a_stable_inode() {
        let totals = ScanTotals {
            first_message: "hi".to_string(),
            last_activity_time: Some(1_000.0),
            ..ScanTotals::default()
        };
        let header = SessionHeader {
            head: Some(b"line\n".to_vec()),
            ..SessionHeader::default()
        };
        let resume = resume_point(&header, 5, false, 40, 7, "abc".to_string(), &totals).unwrap();
        assert_eq!(resume.offset, 40);
        assert_eq!(resume.header_end, 5);
        assert_eq!(resume.ino, 7);
        assert!(resume.has_first_message);
        assert_eq!(resume.last_activity_time, Some(1_000.0));
        // No sampled header line.
        let without = SessionHeader::default();
        assert_eq!(
            resume_point(&without, 5, false, 40, 7, "abc".to_string(), &totals),
            None
        );
        // An unterminated line was counted, or the inode is unknown.
        assert_eq!(
            resume_point(&header, 5, true, 40, 7, "abc".to_string(), &totals),
            None
        );
        assert_eq!(
            resume_point(&header, 5, false, 40, 0, "abc".to_string(), &totals),
            None
        );
        // No header end.
        assert_eq!(
            resume_point(&header, 0, false, 40, 7, "abc".to_string(), &totals),
            None
        );
    }

    #[test]
    fn a_persisted_resume_point_is_validated_field_by_field() {
        let good = object(vec![
            ("ino", number(7.0)),
            ("offset", number(40.0)),
            ("headerEnd", number(5.0)),
            ("check", text("abc")),
            ("hasFirstMessage", JsonValue::Bool(true)),
            ("lastActivityTime", number(1_000.0)),
        ]);
        let resume = read_resume_point(Some(&good)).unwrap();
        assert_eq!(resume.ino, 7);
        assert_eq!(resume.offset, 40);
        assert_eq!(resume.last_activity_time, Some(1_000.0));
        // A missing optional time is fine.
        let mut without_time = match &good {
            JsonValue::Object(entries) => entries.clone(),
            _ => unreachable!(),
        };
        without_time.retain(|(key, _)| key != "lastActivityTime");
        assert_eq!(
            read_resume_point(Some(&JsonValue::Object(without_time)))
                .unwrap()
                .last_activity_time,
            None
        );
        // Bad values drop the whole point.
        for (key, value) in [
            ("ino", number(0.0)),
            ("ino", number(-1.0)),
            ("headerEnd", number(0.0)),
            ("offset", number(4.0)),
            ("check", number(1.0)),
            ("hasFirstMessage", text("yes")),
            ("lastActivityTime", text("soon")),
        ] {
            let mut broken = match &good {
                JsonValue::Object(entries) => entries.clone(),
                _ => unreachable!(),
            };
            for (name, existing) in broken.iter_mut() {
                if name == key {
                    *existing = value.clone();
                }
            }
            assert_eq!(
                read_resume_point(Some(&JsonValue::Object(broken))),
                None,
                "{} = {:?} should be refused",
                key,
                value
            );
        }
        assert_eq!(read_resume_point(None), None);
    }

    #[test]
    fn a_persisted_index_entry_is_validated() {
        let entry = object(vec![
            (
                "fp",
                object(vec![("size", number(100.0)), ("mtimeMs", number(1_000.0))]),
            ),
            (
                "info",
                object(vec![
                    ("path", text("/s/a.jsonl")),
                    ("id", text("a")),
                    ("cwd", text("/repo")),
                    ("name", text("Work")),
                    ("firstMessage", text("hi")),
                    ("messageCount", number(3.0)),
                    ("created", text("2026-01-01T00:00:00.000Z")),
                    ("modified", text("2026-01-02T00:00:00.000Z")),
                ]),
            ),
        ]);
        let read = read_index_entry("/s/a.jsonl", Some(&entry)).unwrap();
        assert_eq!(read.fp.size, 100);
        assert_eq!(read.info.id, "a");
        assert_eq!(read.info.name.as_deref(), Some("Work"));
        assert_eq!(read.info.message_count, 3);
        assert_eq!(read.info.created_ms, 1_767_225_600_000.0);
        assert!(!read.info.details_pending);
        assert_eq!(read.resume, None);
        // A key that does not match the entry's path is dropped.
        assert_eq!(read_index_entry("/s/b.jsonl", Some(&entry)), None);
        // A bad count, size or time drops it.
        let broken_count = object(vec![
            (
                "fp",
                object(vec![("size", number(100.0)), ("mtimeMs", number(1_000.0))]),
            ),
            (
                "info",
                object(vec![
                    ("path", text("/s/a.jsonl")),
                    ("id", text("a")),
                    ("cwd", text("/repo")),
                    ("firstMessage", text("hi")),
                    ("messageCount", number(1.5)),
                    ("created", text("2026-01-01T00:00:00.000Z")),
                    ("modified", text("2026-01-02T00:00:00.000Z")),
                ]),
            ),
        ]);
        assert_eq!(read_index_entry("/s/a.jsonl", Some(&broken_count)), None);
        assert_eq!(read_index_entry("/s/a.jsonl", None), None);
    }

    #[test]
    fn the_catalogue_is_ordered_by_modified_then_mtime_then_name() {
        let entry = |path: &str, modified: f64, mtime: f64| ScannedEntry {
            info: ScannedSessionInfo {
                path: path.to_string(),
                modified_ms: modified,
                ..Default::default()
            },
            mtime_ms: mtime,
        };
        let mut entries = vec![
            entry("/s/a.jsonl", 100.0, 1_000.0),
            entry("/s/b.jsonl", 100.0, 2_000.0),
            entry("/s/c.jsonl", 300.0, 1.0),
        ];
        entries.sort_by(compare_scanned);
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.info.path.clone())
                .collect::<Vec<_>>(),
            vec!["/s/c.jsonl", "/s/b.jsonl", "/s/a.jsonl"]
        );
        // Equal times: the filename descending.
        let mut tied = vec![entry("/s/a.jsonl", 100.0, 1_000.0), entry("/s/b.jsonl", 100.0, 1_000.0)];
        tied.sort_by(compare_scanned);
        assert_eq!(tied[0].info.path, "/s/b.jsonl");
    }

    #[test]
    fn a_membership_check_is_throttled_and_compares_names() {
        let fresh = MembershipCheckState::default();
        assert!(should_check_membership(true, fresh, 10_000.0));
        // No scan yet, or one is running.
        assert!(!should_check_membership(false, fresh, 10_000.0));
        assert!(!should_check_membership(
            true,
            MembershipCheckState {
                at: 9_500.0,
                busy: true
            },
            10_000.0
        ));
        // Within the window: no.
        assert!(!should_check_membership(
            true,
            MembershipCheckState {
                at: 9_500.0,
                busy: false
            },
            10_000.0
        ));
        assert!(should_check_membership(
            true,
            MembershipCheckState {
                at: 9_000.0,
                busy: false
            },
            10_000.0
        ));
        // A file added, removed or swapped is a change.
        assert!(!membership_changed(&["a".to_string()], &["a".to_string()]));
        assert!(membership_changed(&["a".to_string()], &["a".to_string(), "b".to_string()]));
        assert!(membership_changed(&["a".to_string()], &["b".to_string()]));
        assert!(!membership_changed(&[], &[]));
        // Files whose entry is gone are stale.
        assert_eq!(
            stale_paths(&["/a".to_string(), "/b".to_string()], &["/a".to_string()]),
            vec!["/b".to_string()]
        );
    }

    #[test]
    fn the_limits_match_the_source() {
        assert_eq!(SUMMARY_HEADER_MAX_BYTES, 64 * 1024);
        assert_eq!(SUMMARY_HEADER_READ_BYTES, 4 * 1024);
        assert_eq!(INDEX_FORMAT_VERSION, 1);
        assert_eq!(INDEX_PERSIST_DELAY_MS, 5_000);
        assert_eq!(RESUME_SAMPLE_BYTES, 512);
        assert_eq!(MAX_CONCURRENT_SCANS, 10);
        assert_eq!(SESSION_MEMBERSHIP_CHECK_MS, 1_000);
        assert_eq!(NEWLINE, b'\n');
    }
}

#[cfg(test)]
mod session_list_scanner_depth_tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    fn parse(line: &str) -> Option<JsonValue> {
        match line {
            "bad" => None,
            "message" => Some(object(vec![("type", text("message"))])),
            "session" => Some(object(vec![("type", text("session")), ("id", text("s"))])),
            "{\"type\":" => None,
            _ => None,
        }
    }

    #[test]
    fn the_first_summary_skips_bad_lines_until_the_header_or_a_non_session() {
        let chunk = b"bad\r\nsession\nmessage\n";
        match first_summary_entry(chunk, true, &parse) {
            FirstSummary::Entry(entry) => assert_eq!(json_text(&entry, "id"), Some("s")),
            other => panic!("unexpected {other:?}"),
        }
        let chunk = b"bad\nmessage\nsession\n";
        assert_eq!(
            first_summary_entry(chunk, true, &parse),
            FirstSummary::NotHeader
        );
        // A partial window that has not reached a newline is undecided.
        assert_eq!(
            first_summary_entry(b"{\"type\":", false, &parse),
            FirstSummary::Undecided
        );
        assert_eq!(
            first_summary_entry(b"{\"type\":", true, &parse),
            FirstSummary::NotHeader
        );
    }

    #[test]
    fn a_present_null_activity_time_invalidates_a_resume_point() {
        let point = |extra: Option<(&str, JsonValue)>| {
            let mut pairs = vec![
                ("ino", JsonValue::Number(5.0)),
                ("headerEnd", JsonValue::Number(10.0)),
                ("offset", JsonValue::Number(20.0)),
                ("check", text("abc")),
                ("hasFirstMessage", JsonValue::Bool(true)),
            ];
            if let Some((key, value)) = extra {
                pairs.push((key, value));
            }
            object(pairs)
        };
        let parsed = read_resume_point(Some(&point(None))).unwrap();
        assert_eq!(parsed.ino, 5);
        assert_eq!(parsed.last_activity_time, None);
        assert_eq!(
            read_resume_point(Some(&point(Some(("lastActivityTime", JsonValue::Number(3.0))))))
                .unwrap()
                .last_activity_time,
            Some(3.0)
        );
        assert_eq!(
            read_resume_point(Some(&point(Some(("lastActivityTime", JsonValue::Null))))),
            None
        );
        // headerEnd must be positive and safe, offset >= headerEnd.
        let mut bad = point(None);
        if let JsonValue::Object(entries) = &mut bad {
            entries.retain(|(key, _)| key != "offset");
            entries.push(("offset".into(), JsonValue::Number(9.0)));
        }
        assert_eq!(read_resume_point(Some(&bad)), None);
    }

    #[test]
    fn growth_needs_a_resume_point_and_a_larger_file() {
        let cached = IndexEntry {
            fp: Fingerprint { size: 100, mtime_ms: 1.0 },
            info: ScannedSessionInfo::default(),
            resume: Some(ResumePoint {
                ino: 1,
                offset: 80,
                header_end: 10,
                check: "c".into(),
                has_first_message: false,
                last_activity_time: None,
            }),
        };
        let fp = |size: u64| Fingerprint { size, mtime_ms: 2.0 };
        assert!(!has_grown(Some(&cached), fp(100)));
        assert!(!has_grown(Some(&cached), fp(99)));
        assert!(!has_grown(Some(&cached), fp(79)));
        assert!(!has_grown(Some(&cached), fp(80)));
        assert!(has_grown(Some(&cached), fp(101)));
        let mut no_resume = cached.clone();
        no_resume.resume = None;
        assert!(!has_grown(Some(&no_resume), fp(200)));
        assert!(!has_grown(None, fp(200)));
        let mut same = cached;
        same.fp = Fingerprint { size: 100, mtime_ms: 1.0 };
        assert!(has_matching_fingerprint(Some(&same), Fingerprint { size: 100, mtime_ms: 1.0 }));
        assert!(!has_matching_fingerprint(Some(&same), fp(100)));
        assert!(!has_matching_fingerprint(None, fp(100)));
    }

    #[test]
    fn message_text_and_activity_follow_the_sources_checks() {
        let message = object(vec![
            ("role", text("assistant")),
            ("content", JsonValue::Array(vec![
                object(vec![("type", text("text")), ("text", text("a"))]),
                object(vec![("type", text("tool")), ("text", text("b"))]),
                object(vec![("type", text("text")), ("text", text("c"))]),
            ])),
        ]);
        assert_eq!(extract_text_content(&message), "a c");
        let entry = object(vec![
            ("timestamp", text("2024-01-02T03:04:05.000Z")),
            ("message", message.clone()),
        ]);
        assert_eq!(activity_time_of(&entry), Some(1_704_164_645_000.0));
        // A number on the message wins over the entry's string.
        let message = object(vec![
            ("role", text("user")),
            ("content", text("hi")),
            ("timestamp", JsonValue::Number(5.0)),
        ]);
        let entry = object(vec![
            ("timestamp", text("2024-01-02T03:04:05.000Z")),
            ("message", message),
        ]);
        assert_eq!(activity_time_of(&entry), Some(5.0));
        // A tool result, or a message without content, has no activity time.
        assert_eq!(
            activity_time_of(&object(vec![(
                "message",
                object(vec![("role", text("toolResult")), ("content", text("x"))])
            )])),
            None
        );
        assert_eq!(
            activity_time_of(&object(vec![(
                "message",
                object(vec![("role", text("user"))])
            )])),
            None
        );
    }

    #[test]
    fn the_fold_takes_the_last_name_the_first_user_text_and_the_max_time() {
        let mut totals = ScanTotals::default();
        fold_entry(
            &mut totals,
            &object(vec![("type", text("session_info")), ("name", text("  A  "))]),
        );
        assert_eq!(totals.name.as_deref(), Some("A"));
        fold_entry(
            &mut totals,
            &object(vec![("type", text("session_info")), ("name", text("   "))]),
        );
        assert_eq!(totals.name, None);
        let user = |at: f64| {
            object(vec![
                (
                    "type",
                    text("message"),
                ),
                (
                    "message",
                    object(vec![
                        ("role", text("user")),
                        ("content", text("first")),
                        ("timestamp", JsonValue::Number(at)),
                    ]),
                ),
            ])
        };
        fold_entry(&mut totals, &user(50.0));
        fold_entry(&mut totals, &user(30.0));
        assert_eq!(totals.message_count, 2);
        assert_eq!(totals.first_message, "first");
        assert_eq!(totals.last_activity_time, Some(50.0));
        // The newest name wins; a blank one clears it.
        assert_eq!(
            modified_time(&totals, Some(2.0), 1.0),
            50.0
        );
        let empty = ScanTotals::default();
        assert_eq!(modified_time(&empty, None, 7.0), 7.0);
        assert_eq!(modified_time(&empty, Some(3.0), 7.0), 3.0);
        assert_eq!(modified_time(&empty, Some(0.0), 7.0), 0.0);
    }

    #[test]
    fn stale_paths_keep_the_index_order() {
        let index = vec!["/a".to_string(), "/b".to_string(), "/c".to_string()];
        let present = vec!["/c".to_string(), "/a".to_string()];
        assert_eq!(stale_paths(&index, &present), vec!["/b".to_string()]);
        assert!(stale_paths(&[], &present).is_empty());
        assert_eq!(stale_paths(&index, &[]), index);
    }
}

/// `scanSessionFileInfo`: one file's row, without the scan's bookkeeping.
pub fn scan_session_file_info(scanned: Option<ScannedEntry>) -> Option<ScannedSessionInfo> {
    scanned.map(|entry| entry.info)
}

/// The scan index's in-memory state: the index, whether it loaded, a
/// pending save, and the membership the last scan listed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionScanIndexState {
    pub index: Vec<(String, IndexEntry)>,
    pub loaded: bool,
    pub save_pending: bool,
    pub membership: Option<Vec<String>>,
    pub membership_check: MembershipCheckState,
}

impl SessionScanIndexState {
    /// `flushSessionScanIndexForTests`: persist now; the pending save is
    /// spent. Returns whether there was anything to persist.
    pub fn flush_session_scan_index_for_tests(&mut self) -> bool {
        let pending = self.save_pending;
        self.save_pending = false;
        pending
    }

    /// `resetSessionScanIndexForTests`: drop all in-memory index state and
    /// any pending index save.
    pub fn reset_session_scan_index_for_tests(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod session_list_scanner_depth2_tests {
    use super::*;

    #[test]
    fn index_state_flush_and_reset() {
        let mut state = SessionScanIndexState {
            loaded: true,
            save_pending: true,
            membership: Some(vec!["/s/a.jsonl".to_string()]),
            ..Default::default()
        };
        assert!(state.flush_session_scan_index_for_tests());
        assert!(!state.flush_session_scan_index_for_tests());
        state.reset_session_scan_index_for_tests();
        assert!(!state.loaded);
        assert_eq!(state.membership, None);
        assert_eq!(scan_session_file_info(None), None);
    }
}

/// The host file-system layer: enumerate session files one level down
/// (`*.jsonl` in each project directory; symlinks kept, unreadable
/// entries skipped), as the source's enumerate does.
pub fn enumerate_session_files_std(sessions_dir: &str) -> Vec<String> {
    let mut files = Vec::new();
    let Ok(projects) = std::fs::read_dir(sessions_dir) else {
        return files;
    };
    for project in projects.flatten() {
        let Ok(entries) = std::fs::read_dir(project.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "jsonl") {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }
    files.sort();
    files
}

/// `fileFingerprint`: size and mtime from `stat`.
pub fn file_fingerprint_std(path: &str) -> Option<Fingerprint> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime_ms = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as f64;
    Some(Fingerprint {
        size: meta.len(),
        mtime_ms,
    })
}

/// Read a whole session file's lines (the host streaming `createReadStream`
/// feeds `read_lines`; here the file is read in chunks through it).
pub fn read_session_lines_std(path: &str) -> std::io::Result<Vec<String>> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut chunks = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        chunks.push(buffer[..read].to_vec());
    }
    Ok(lines_of(&chunks.concat()))
}

#[cfg(test)]
mod session_list_scanner_host_tests {
    use super::*;

    #[test]
    fn enumerate_and_fingerprint_std() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-scan-{}", std::process::id()));
        let project = dir.join("proj");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("a.jsonl"), "{\"type\":\"session\"}\n").unwrap();
        std::fs::write(project.join("b.txt"), "x").unwrap();
        let files = enumerate_session_files_std(&dir.to_string_lossy());
        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("a.jsonl"));
        let fingerprint = file_fingerprint_std(&files[0]).unwrap();
        assert!(fingerprint.size > 0);
        assert_eq!(read_session_lines_std(&files[0]).unwrap().len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// One session row for the sidebar, scanned from disk.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionListRow {
    pub path: String,
    pub id: String,
    pub cwd: String,
    pub title: String,
    pub modified_ms: f64,
    pub hidden: bool,
}

fn list_json_field<'a>(
    value: &'a crate::lib::codemode_settings::SettingsValue,
    key: &str,
) -> Option<&'a crate::lib::codemode_settings::SettingsValue> {
    match value {
        crate::lib::codemode_settings::SettingsValue::Object(map) => map.get(key),
        _ => None,
    }
}

fn list_json_text(value: Option<&crate::lib::codemode_settings::SettingsValue>) -> String {
    match value {
        Some(crate::lib::codemode_settings::SettingsValue::String(text)) => text.clone(),
        _ => String::new(),
    }
}

/// Scan the sessions directory into sidebar rows: header (id/cwd) plus the
/// first user message as title, newest first. Only bounded head reads —
/// a session file is never loaded whole for the list.
pub fn scan_session_list_std(sessions_dir: &str) -> Vec<SessionListRow> {
    let mut rows = Vec::new();
    for path in enumerate_session_files_std(sessions_dir) {
        let fp = file_fingerprint_std(&path);
        let Some((id, cwd, title, hidden)) = session_head_std(&path, fp) else {
            continue;
        };
        let modified_ms = fp.map(|f| f.mtime_ms).unwrap_or(0.0);
        // pi-web sessionRowTitle: the session's name (latest session_info
        // entry) wins over the first-message title, which is cut to
        // ROW_TITLE_MAX (50) code points.
        let title = session_name_std(&path, fp).unwrap_or_else(|| {
            if title.is_empty() {
                "(无标题)".to_string()
            } else {
                title.chars().take(50).collect()
            }
        });
        rows.push(SessionListRow {
            path,
            id,
            cwd,
            title,
            modified_ms,
            hidden,
        });
    }
    rows.sort_by(|a, b| b.modified_ms.partial_cmp(&a.modified_ms).unwrap_or(std::cmp::Ordering::Equal));
    rows
}

/// Session head (id/cwd/first-message title/hidden): append-only
/// files never change their head, so a persisted cache keyed by path
/// (invalidated only when the file shrinks) skips the bounded head
/// read + JSON parse on cold start (53 files measured ~90ms).
fn session_head_std(path: &str, fp: Option<Fingerprint>) -> Option<(String, String, String, bool)> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Head = (u64, String, String, String, bool);
    fn cache_path() -> String {
        format!("{}/pi-cpui-session-heads.txt", crate::agent_dir())
    }
    fn esc(s: &str) -> String {
        s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
    }
    fn unesc(s: &str) -> String {
        s.replace("\\t", "\t").replace("\\n", "\n").replace("\\\\", "\\")
    }
    static CACHE: OnceLock<Mutex<HashMap<String, Head>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        let mut map = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(cache_path()) {
            for line in text.lines() {
                let f: Vec<&str> = line.split('\t').collect();
                if f.len() == 6 {
                    if let Ok(size) = f[1].parse::<u64>() {
                        map.insert(f[0].to_string(), (size, unesc(f[2]), unesc(f[3]), unesc(f[4]), f[5] == "1"));
                    }
                }
            }
        }
        Mutex::new(map)
    });
    if let (Some(fp), Ok(map)) = (fp, cache.lock()) {
        if let Some((size, id, cwd, title, hidden)) = map.get(path) {
            if fp.size >= *size && !id.is_empty() {
                return Some((id.clone(), cwd.clone(), title.clone(), *hidden));
            }
        }
    }
    let lines = crate::lib::session_reader::read_bounded_lines_std(path, 256 * 1024, 40).ok()?;
    let mut id = String::new();
    let mut cwd = String::new();
    let mut title = String::new();
    let mut hidden = false;
    for line in &lines {
        let Ok(entry) = crate::lib::global_settings_file::parse_json_value(line) else {
            continue;
        };
        match list_json_text(list_json_field(&entry, "type")).as_str() {
            "session" => {
                id = list_json_text(list_json_field(&entry, "id"));
                cwd = list_json_text(list_json_field(&entry, "cwd"));
            }
            "message" if title.is_empty() => {
                if let Some(message) = list_json_field(&entry, "message") {
                    if list_json_text(list_json_field(message, "role")) == "user" {
                        title = match list_json_field(message, "content") {
                            Some(crate::lib::codemode_settings::SettingsValue::String(text)) => text.clone(),
                            Some(crate::lib::codemode_settings::SettingsValue::Array(blocks)) => blocks
                                .iter()
                                .filter(|block| list_json_text(list_json_field(block, "type")) == "text")
                                .map(|block| list_json_text(list_json_field(block, "text")))
                                .collect::<Vec<_>>()
                                .join(""),
                            _ => String::new(),
                        };
                    }
                }
            }
            "custom" => {
                let custom = list_json_text(list_json_field(&entry, "customType"));
                if custom == "pi-web:subagent" || custom.starts_with("pi-web:side") {
                    hidden = true;
                }
            }
            _ => {}
        }
        if !id.is_empty() && !title.is_empty() {
            break;
        }
    }
    if id.is_empty() {
        return None;
    }
    if let (Some(fp), Ok(mut map)) = (fp, cache.lock()) {
        map.insert(path.to_string(), (fp.size, id.clone(), cwd.clone(), title.clone(), hidden));
        let mut out = String::new();
        for (p, (size, i, c, t, h)) in map.iter() {
            out.push_str(&format!("{p}\t{size}\t{}\t{}\t{}\t{}\n", esc(i), esc(c), esc(t), u8::from(*h)));
        }
        let _ = std::fs::write(cache_path(), out);
    }
    Some((id, cwd, title, hidden))
}

/// Latest `session_info` name in a session file. The entry can sit
/// megabytes deep (a rename) and session files are append-only, so
/// the cache records how many bytes were already scanned: growth
/// rescans only the appended tail (1MiB overlap for a partial last
/// line), shrinkage rescans whole. The cache persists next to the
/// agent dir so a cold start does not re-read every session file
/// (414MB across 53 files measured 770ms before this).
fn session_name_std(path: &str, fp: Option<Fingerprint>) -> Option<String> {
    use std::collections::HashMap;
    use std::io::{Read, Seek, SeekFrom};
    use std::sync::{Mutex, OnceLock};
    type NameCache = HashMap<String, (u64, f64, Option<String>)>;
    fn cache_path() -> String {
        format!("{}/pi-cpui-session-names.txt", crate::agent_dir())
    }
    fn load_cache() -> NameCache {
        let mut map = NameCache::new();
        if let Ok(text) = std::fs::read_to_string(cache_path()) {
            for line in text.lines() {
                let mut it = line.split('\t');
                let (Some(p), Some(size), Some(mtime), Some(name)) =
                    (it.next(), it.next(), it.next(), it.next())
                else { continue };
                let (Ok(size), Ok(mtime)) = (size.parse::<u64>(), mtime.parse::<f64>())
                else { continue };
                let name = name.replace("\\t", "\t").replace("\\n", "\n").replace("\\\\", "\\");
                map.insert(p.to_string(), (size, mtime, if name.is_empty() { None } else { Some(name) }));
            }
        }
        map
    }
    fn save_cache(map: &NameCache) {
        let mut out = String::new();
        for (p, (size, mtime, name)) in map {
            let name = name.as_deref().unwrap_or("")
                .replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n");
            out.push_str(&format!("{p}\t{size}\t{mtime}\t{name}\n"));
        }
        let _ = std::fs::write(cache_path(), out);
    }
    static CACHE: OnceLock<Mutex<NameCache>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(load_cache()));
    let fp = fp?;
    let (scanned, mut name) = {
        let map = cache.lock().ok()?;
        match map.get(path) {
            Some((size, mtime, name)) if *size == fp.size && *mtime == fp.mtime_ms => {
                return name.clone();
            }
            Some((size, _, name)) if *size < fp.size => (*size, name.clone()),
            _ => (0, None),
        }
    };
    let start = scanned.saturating_sub(1 << 20);
    let mut file = std::fs::File::open(path).ok()?;
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut data = Vec::new();
    file.read_to_end(&mut data).ok()?;
    // Only a line-start entry counts; the marker inside message text
    // (quoted code) must not rename the session. A nonzero start lands
    // mid-line, so the first fragment is skipped.
    let body: &[u8] = if start > 0 {
        match data.iter().position(|b| *b == b'\n') {
            Some(i) => &data[i + 1..],
            None => &[],
        }
    } else {
        &data
    };
    let marker: &[u8] = b"{\"type\":\"session_info\"";
    for line in body.split(|b| *b == b'\n') {
        if line.starts_with(marker) {
            if let Ok(line) = std::str::from_utf8(line) {
                if let Ok(entry) = crate::lib::global_settings_file::parse_json_value(line) {
                    let n = list_json_text(list_json_field(&entry, "name"));
                    if !n.is_empty() {
                        name = Some(n);
                    }
                }
            }
        }
    }
    if let Ok(mut map) = cache.lock() {
        map.insert(path.to_string(), (fp.size, fp.mtime_ms, name.clone()));
        save_cache(&map);
    }
    name
}

/// Group rows by cwd, groups ordered by their newest session.
pub fn group_session_rows(rows: Vec<SessionListRow>) -> Vec<(String, Vec<SessionListRow>)> {
    let mut groups: Vec<(String, Vec<SessionListRow>)> = Vec::new();
    for row in rows {
        let name = row
            .cwd
            .rsplit(['/', '\\'])
            .next()
            .filter(|part| !part.is_empty())
            .unwrap_or(&row.cwd)
            .to_string();
        match groups.iter_mut().find(|(group, _)| *group == name) {
            Some((_, sessions)) => sessions.push(row),
            None => groups.push((name, vec![row])),
        }
    }
    groups
}

#[cfg(test)]
mod session_list_scan_tests {
    use super::*;

    #[test]
    fn scans_headers_and_titles() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-list-{}", std::process::id()));
        let project = dir.join("--tmp--");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(
            project.join("a.jsonl"),
            "{\"type\":\"session\",\"id\":\"s1\",\"cwd\":\"/tmp\"}\n{\"type\":\"message\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"hello world\"}]}}\n",
        )
        .unwrap();
        let rows = scan_session_list_std(&dir.to_string_lossy());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "s1");
        assert_eq!(rows[0].title, "hello world");
        let groups = group_session_rows(rows);
        assert_eq!(groups[0].0, "tmp");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
