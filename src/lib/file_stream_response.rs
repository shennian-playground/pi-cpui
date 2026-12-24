//! Translated from pi-web lib/file-stream-response.ts, function by function, as far
//! as it is not Node's streams.
//!
//! A file's bytes as a response, honoring one `Range`. The bytes themselves are the
//! host's to read and write (`fs.createReadStream`, the backpressure in
//! `createFileBodyStream()`); what this module decides is the status, the headers and
//! which slice to send.

use std::path::Path;

use crate::lib::content_disposition::content_disposition;
use crate::lib::frame_ancestors::frame_ancestors_directive;

/// The part of the file to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamFileBody {
    /// No `Range`: the whole file.
    Full,
    /// A `206`: these bytes, both ends included.
    Range { start: u64, end: u64 },
    /// A `416`: no body.
    Empty,
}

/// The response `streamFile()` builds.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamFileResponse {
    pub status: u16,
    /// In the order the source sets them.
    pub headers: Vec<(String, String)>,
    pub body: StreamFileBody,
}

/// `Object.assign()`: `extraHeaders` are set last, so a caller can replace the
/// defaults (the HTML preview's own policy).
fn apply_headers(headers: &mut Vec<(String, String)>, extra: &[(String, String)]) {
    for (name, value) in extra {
        match headers
            .iter_mut()
            // `Object.assign()` replaces only the same string key; a
            // differently-cased name is a second header, as in the source.
            .find(|(existing, _)| existing == name)
        {
            Some((_, existing)) => *existing = value.clone(),
            None => headers.push((name.clone(), value.clone())),
        }
    }
}

/// `^bytes=(\d*)-(\d*)$`: the two ends of the range, each possibly empty.
fn parse_range(range_header: &str) -> Option<(Option<u64>, Option<u64>)> {
    let rest = range_header.strip_prefix("bytes=")?;
    let (start, end) = rest.split_once('-')?;
    if end.contains('-') {
        return None;
    }
    let parse = |text: &str| -> Option<Option<u64>> {
        if text.is_empty() {
            return Some(None);
        }
        // `\d*` is ASCII digits; Rust's `parse::<u64>()` would also take a
        // leading '+'.
        if !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        text.parse::<u64>().ok().map(Some)
    };
    Some((parse(start)?, parse(end)?))
}

fn not_satisfiable(headers: Vec<(String, String)>, file_size: u64) -> StreamFileResponse {
    let mut headers = headers;
    headers.push((
        "Content-Range".to_string(),
        format!("bytes */{}", file_size),
    ));
    StreamFileResponse {
        status: 416,
        headers,
        body: StreamFileBody::Empty,
    }
}

/// `streamFile()`.
///
/// `file_path` is only read for its base name; `file_size` is `fs.Stats.size`, and
/// `frame_ancestors` is `frameAncestorsDirective()`'s source (`PI_WEB_FRAME_ANCESTORS`).
pub fn stream_file(
    file_path: &Path,
    file_size: u64,
    content_type: &str,
    range_header: Option<&str>,
    as_download: bool,
    extra_headers: &[(String, String)],
    frame_ancestors: Option<&str>,
) -> StreamFileResponse {
    let file_name = file_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut headers: Vec<(String, String)> = vec![
        ("Content-Type".to_string(), content_type.to_string()),
        // no-transform: Next gzips compressible route responses (SVG among them), a
        // 206 included, which turns a byte range into the range of a different body;
        // file bytes go out as stored.
        (
            "Cache-Control".to_string(),
            "no-cache, no-transform".to_string(),
        ),
        ("Accept-Ranges".to_string(), "bytes".to_string()),
        (
            "Content-Disposition".to_string(),
            content_disposition(
                if as_download { "attachment" } else { "inline" },
                &file_name,
                "download",
            ),
        ),
        ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
    ];
    // SVG is the only preview type a browser executes as a document. A
    // repo-controlled SVG navigated to directly (for example through a link in a
    // transcript) would otherwise run script in the Pi Web origin, where it can call
    // any /api route. These headers only affect document rendering; <img> preview
    // embedding ignores them.
    if content_type == "image/svg+xml" {
        headers.push((
            "Content-Security-Policy".to_string(),
            format!(
                "default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; {}",
                frame_ancestors_directive(frame_ancestors)
            ),
        ));
        headers.push(("Referrer-Policy".to_string(), "no-referrer".to_string()));
    }
    apply_headers(&mut headers, extra_headers);

    let Some(range_header) = range_header else {
        let mut headers = headers;
        headers.push(("Content-Length".to_string(), file_size.to_string()));
        return StreamFileResponse {
            status: 200,
            headers,
            body: StreamFileBody::Full,
        };
    };

    let Some((start, end)) = parse_range(range_header) else {
        return not_satisfiable(headers, file_size);
    };
    if start.is_none() && end.is_none() {
        return not_satisfiable(headers, file_size);
    }

    let (start_given, end_given) = (start.is_some(), end.is_some());
    let (mut start, mut end) = (
        start.unwrap_or(0),
        end.unwrap_or(file_size.saturating_sub(1)),
    );
    // `bytes=-500`: the last 500 bytes.
    if !start_given && end_given {
        let suffix_length = end;
        start = file_size.saturating_sub(suffix_length);
        end = file_size.saturating_sub(1);
    }

    if end < start || start >= file_size {
        return not_satisfiable(headers, file_size);
    }

    end = end.min(file_size.saturating_sub(1));
    let chunk_size = end - start + 1;
    let mut headers = headers;
    headers.push(("Content-Length".to_string(), chunk_size.to_string()));
    headers.push((
        "Content-Range".to_string(),
        format!("bytes {}-{}/{}", start, end, file_size),
    ));
    StreamFileResponse {
        status: 206,
        headers,
        body: StreamFileBody::Range { start, end },
    }
}

// TODO(untranslated): `createFileBodyStream()` — `fs.createReadStream`, the
// `ReadableStream` controller's `enqueue`/`close`/`error`, and the pause/resume the
// desired size drives (a client slower than the disk must not make the whole file
// pile up in memory). The slice to send is `StreamFileBody`; the host streams it with
// the same backpressure.

#[cfg(test)]
mod tests {
    use super::*;

    fn header<'a>(response: &'a StreamFileResponse, name: &str) -> Option<&'a str> {
        response
            .headers
            .iter()
            .find(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn a_plain_request_serves_the_whole_file() {
        let response = stream_file(
            Path::new("/repo/notes.md"),
            10,
            "text/markdown",
            None,
            false,
            &[],
            None,
        );
        assert_eq!(response.status, 200);
        assert_eq!(response.body, StreamFileBody::Full);
        assert_eq!(header(&response, "Content-Type"), Some("text/markdown"));
        assert_eq!(header(&response, "Cache-Control"), Some("no-cache, no-transform"));
        assert_eq!(header(&response, "Accept-Ranges"), Some("bytes"));
        assert_eq!(
            header(&response, "Content-Disposition"),
            Some("inline; filename=\"notes.md\"; filename*=UTF-8''notes.md")
        );
        assert_eq!(header(&response, "X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(header(&response, "Content-Length"), Some("10"));
        assert_eq!(header(&response, "Content-Range"), None);
    }

    #[test]
    fn an_svg_gets_the_preview_policy() {
        let response = stream_file(
            Path::new("/repo/logo.svg"),
            10,
            "image/svg+xml",
            None,
            false,
            &[],
            Some("https://host"),
        );
        assert_eq!(
            header(&response, "Content-Security-Policy"),
            Some(
                "default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'self' https://host"
            )
        );
        assert_eq!(header(&response, "Referrer-Policy"), Some("no-referrer"));
    }

    #[test]
    fn a_download_is_an_attachment() {
        let response = stream_file(
            Path::new("/repo/notes.md"),
            10,
            "text/markdown",
            None,
            true,
            &[],
            None,
        );
        assert!(header(&response, "Content-Disposition")
            .unwrap()
            .starts_with("attachment; "));
    }

    #[test]
    fn extra_headers_are_set_last() {
        let extra = vec![
            ("Content-Type".to_string(), "text/html".to_string()),
            ("X-Extra".to_string(), "1".to_string()),
        ];
        let response = stream_file(
            Path::new("/repo/a.html"),
            10,
            "text/plain",
            None,
            false,
            &extra,
            None,
        );
        assert_eq!(header(&response, "Content-Type"), Some("text/html"));
        assert_eq!(header(&response, "X-Extra"), Some("1"));
    }

    #[test]
    fn a_range_is_answered_with_a_206() {
        let response = stream_file(
            Path::new("/repo/a.bin"),
            100,
            "application/octet-stream",
            Some("bytes=0-9"),
            false,
            &[],
            None,
        );
        assert_eq!(response.status, 206);
        assert_eq!(response.body, StreamFileBody::Range { start: 0, end: 9 });
        assert_eq!(header(&response, "Content-Length"), Some("10"));
        assert_eq!(header(&response, "Content-Range"), Some("bytes 0-9/100"));

        // An open end runs to the last byte.
        let open = stream_file(
            Path::new("/repo/a.bin"),
            100,
            "application/octet-stream",
            Some("bytes=90-"),
            false,
            &[],
            None,
        );
        assert_eq!(open.body, StreamFileBody::Range { start: 90, end: 99 });
        assert_eq!(header(&open, "Content-Range"), Some("bytes 90-99/100"));

        // An end past the file is cut to it.
        let cut = stream_file(
            Path::new("/repo/a.bin"),
            100,
            "application/octet-stream",
            Some("bytes=95-500"),
            false,
            &[],
            None,
        );
        assert_eq!(cut.body, StreamFileBody::Range { start: 95, end: 99 });

        // A suffix range counts back from the end.
        let suffix = stream_file(
            Path::new("/repo/a.bin"),
            100,
            "application/octet-stream",
            Some("bytes=-10"),
            false,
            &[],
            None,
        );
        assert_eq!(suffix.body, StreamFileBody::Range { start: 90, end: 99 });
        assert_eq!(header(&suffix, "Content-Range"), Some("bytes 90-99/100"));
    }

    #[test]
    fn a_range_that_cannot_be_satisfied_is_a_416() {
        for range_header in ["bytes=200-", "bytes=-0", "bytes=abc", "bytes=", "bytes=5-1", "items=0-9"] {
            let response = stream_file(
                Path::new("/repo/a.bin"),
                100,
                "application/octet-stream",
                Some(range_header),
                false,
                &[],
                None,
            );
            assert_eq!(response.status, 416, "for {range_header}");
            assert_eq!(response.body, StreamFileBody::Empty);
            assert_eq!(header(&response, "Content-Range"), Some("bytes */100"));
        }
        // An empty file refuses any range.
        let empty = stream_file(
            Path::new("/repo/empty"),
            0,
            "application/octet-stream",
            Some("bytes=0-"),
            false,
            &[],
            None,
        );
        assert_eq!(empty.status, 416);
    }

    #[test]
    fn the_range_header_is_parsed_as_the_source_reads_it() {
        assert_eq!(parse_range("bytes=0-9"), Some((Some(0), Some(9))));
        assert_eq!(parse_range("bytes=-9"), Some((None, Some(9))));
        assert_eq!(parse_range("bytes=9-"), Some((Some(9), None)));
        assert_eq!(parse_range("bytes=--"), None);
        assert_eq!(parse_range("bytes=1-2-3"), None);
        assert_eq!(parse_range("bytes=a-1"), None);
        assert_eq!(parse_range("bytes=1-1 "), None);
    }
}

#[cfg(test)]
mod file_stream_response_depth_tests {
    use super::*;

    fn header<'a>(response: &'a StreamFileResponse, name: &str) -> Option<&'a str> {
        response
            .headers
            .iter()
            .find(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
    }

    fn range(size: u64, range_header: &str) -> StreamFileResponse {
        stream_file(
            Path::new("/repo/a.bin"),
            size,
            "application/octet-stream",
            Some(range_header),
            false,
            &[],
            None,
        )
    }

    #[test]
    fn the_range_regex_accepts_only_ascii_digits() {
        assert_eq!(parse_range("bytes=+1-2"), None);
        assert_eq!(parse_range("bytes=1-+2"), None);
        assert_eq!(parse_range("bytes=01-02"), Some((Some(1), Some(2))));
        // Larger than u64: the source's Number is finite, but the range is then
        // refused by the satisfiability check; a parse failure is a 416 too.
        let huge = range(10, "bytes=99999999999999999999999999-");
        assert_eq!(huge.status, 416);
    }

    #[test]
    fn a_suffix_larger_than_the_file_starts_at_zero() {
        let response = range(10, "bytes=-500");
        assert_eq!(response.status, 206);
        assert_eq!(response.body, StreamFileBody::Range { start: 0, end: 9 });
        assert_eq!(header(&response, "Content-Range"), Some("bytes 0-9/10"));
        assert_eq!(header(&response, "Content-Length"), Some("10"));
        // A zero-length suffix asks for nothing.
        assert_eq!(range(10, "bytes=-0").status, 416);
    }

    #[test]
    fn a_start_at_or_past_the_size_is_not_satisfiable() {
        assert_eq!(range(10, "bytes=10-").status, 416);
        assert_eq!(range(10, "bytes=10-20").status, 416);
        assert_eq!(range(10, "bytes=9-9").status, 206);
        // The empty file serves fully without a range, but refuses any range.
        let full = stream_file(
            Path::new("/repo/empty"),
            0,
            "application/octet-stream",
            None,
            false,
            &[],
            None,
        );
        assert_eq!(full.status, 200);
        assert_eq!(header(&full, "Content-Length"), Some("0"));
        assert_eq!(range(0, "bytes=-1").status, 416);
        assert_eq!(range(0, "bytes=0-0").status, 416);
    }

    #[test]
    fn extra_headers_replace_only_the_exact_key() {
        let extra = vec![
            ("content-type".to_string(), "text/lower".to_string()),
            ("X-A".to_string(), "1".to_string()),
        ];
        let response = stream_file(
            Path::new("/repo/a.md"),
            3,
            "text/markdown",
            None,
            false,
            &extra,
            None,
        );
        // Both spellings are present, as `Object.assign()` would leave them.
        assert_eq!(header(&response, "Content-Type"), Some("text/markdown"));
        assert_eq!(header(&response, "content-type"), Some("text/lower"));
        assert_eq!(header(&response, "X-A"), Some("1"));
        assert_eq!(response.headers.len(), 7);
    }

    #[test]
    fn the_svg_policy_comes_before_extra_headers() {
        let extra = vec![(
            "Content-Security-Policy".to_string(),
            "default-src 'self'".to_string(),
        )];
        let response = stream_file(
            Path::new("/repo/x.svg"),
            1,
            "image/svg+xml",
            None,
            false,
            &extra,
            None,
        );
        assert_eq!(
            header(&response, "Content-Security-Policy"),
            Some("default-src 'self'")
        );
        // The rest of the SVG policy is replaced with the key.
        assert_eq!(header(&response, "Referrer-Policy"), Some("no-referrer"));
    }
}
