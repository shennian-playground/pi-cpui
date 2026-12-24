//! Translated from pi-web lib/page-stream-registry.ts, function by function.
//!
//! Open terminal and file-watch event streams with the page that opened them, for
//! the Debug panel's connected pages; an agent's own streams are listed by
//! lib/agent-event-stream.ts. Each takes a connection of the browser's HTTP/1.1
//! pool, so the panel counts them per page with the agent's. Labels only: nothing
//! decides access by them. Server only.
//!
//! The source shares one registry across route bundles with
//! `Symbol.for("pi-web:page-streams")` on `globalThis`; here the crate holds one
//! process-wide [`PageStreamRegistry`] behind a mutex (see
//! [`register_page_stream`] / [`list_page_streams`]) and a host may instead own a
//! registry value itself.

use std::sync::{Mutex, OnceLock};

use crate::lib::session_liveness::is_valid_liveness_holder;
use crate::lib::stream_client::{describe_stream_client, HeaderMap, StreamClient};

/// `type PageStreamKind = "terminal" | "file-watch"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageStreamKind {
    Terminal,
    FileWatch,
}

impl PageStreamKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PageStreamKind::Terminal => "terminal",
            PageStreamKind::FileWatch => "file-watch",
        }
    }
}

/// `interface PageStreamLabel extends StreamClient`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageStreamLabel {
    pub kind: PageStreamKind,
    /// The page id the stream was opened with (`?holder=`); `None` for an older page.
    pub holder: Option<String>,
    /// `StreamClient.address`.
    pub address: Option<String>,
    /// `StreamClient.client`.
    pub client: Option<String>,
}

impl PageStreamLabel {
    pub fn stream_client(&self) -> StreamClient {
        StreamClient {
            address: self.address.clone(),
            client: self.client.clone(),
        }
    }
}

/// `new URL(url).searchParams.get(name)`: the first value of the parameter,
/// `+` read as a space and `%XX` decoded; `None` when absent.
pub fn query_param(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    let query = query.split('#').next().unwrap_or("");
    for pair in query.split('&') {
        let (key, value) = match pair.split_once('=') {
            Some((key, value)) => (key, value),
            None => (pair, ""),
        };
        if decode_form_component(key) == name {
            return Some(decode_form_component(value));
        }
    }
    None
}

fn decode_form_component(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
                match hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                    Some(byte) => {
                        out.push(byte);
                        index += 3;
                    }
                    None => {
                        out.push(b'%');
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `pageStreamLabel()`: the stream's page and client, from its request's
/// `?holder=` and headers.
pub fn page_stream_label(kind: PageStreamKind, url: &str, headers: &HeaderMap) -> PageStreamLabel {
    let holder = query_param(url, "holder");
    let client = describe_stream_client(headers);
    PageStreamLabel {
        kind,
        holder: if is_valid_liveness_holder(holder.as_deref()) {
            holder
        } else {
            None
        },
        address: client.address,
        client: client.client,
    }
}

/// The registry `Symbol.for("pi-web:page-streams")` holds: labels in
/// registration order, each with the token its release uses.
#[derive(Default)]
pub struct PageStreamRegistry {
    entries: Vec<(u64, PageStreamLabel)>,
    next_id: u64,
}

impl PageStreamRegistry {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 0,
        }
    }

    /// `registerPageStream()`: lists one open stream until the returned token is
    /// released; releasing again does nothing.
    pub fn register(&mut self, label: PageStreamLabel) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.entries.push((id, label));
        id
    }

    pub fn release(&mut self, id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|(entry_id, _)| *entry_id != id);
        self.entries.len() != before
    }

    /// `listPageStreams()`: copies, so a caller cannot mutate the registry.
    pub fn list(&self) -> Vec<PageStreamLabel> {
        self.entries.iter().map(|(_, label)| label.clone()).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn page_streams() -> &'static Mutex<PageStreamRegistry> {
    static REGISTRY: OnceLock<Mutex<PageStreamRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(PageStreamRegistry::new()))
}

/// The process-wide `registerPageStream()`: the source's `Symbol.for` registry.
pub fn register_page_stream(label: PageStreamLabel) -> u64 {
    page_streams()
        .lock()
        .expect("page stream registry poisoned")
        .register(label)
}

/// The process-wide release; releasing again does nothing.
pub fn release_page_stream(id: u64) -> bool {
    page_streams()
        .lock()
        .expect("page stream registry poisoned")
        .release(id)
}

/// The process-wide `listPageStreams()`.
pub fn list_page_streams() -> Vec<PageStreamLabel> {
    page_streams()
        .lock()
        .expect("page stream registry poisoned")
        .list()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";

    #[test]
    fn a_streams_label_is_its_page_from_holder_and_its_client_from_the_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for".into(), "192.168.32.6".into());
        headers.insert("user-agent".into(), UA.into());
        let label = page_stream_label(
            PageStreamKind::Terminal,
            "http://localhost/api/terminal/t1/events?holder=mvth86th-nw4hseqy&after=4",
            &headers,
        );
        assert_eq!(
            label,
            PageStreamLabel {
                kind: PageStreamKind::Terminal,
                holder: Some("mvth86th-nw4hseqy".into()),
                address: Some("192.168.32.6".into()),
                client: Some("Chrome · Windows".into()),
            }
        );

        let odd = page_stream_label(
            PageStreamKind::FileWatch,
            "http://localhost/api/files/a?type=watch&holder=%3Cx%3E",
            &HeaderMap::new(),
        );
        assert_eq!(odd.holder, None);
        assert_eq!(odd.kind.as_str(), "file-watch");
        assert_eq!(odd.address, None);
    }

    #[test]
    fn listed_until_released_once_however_often_the_release_runs() {
        let mut registry = PageStreamRegistry::new();
        let label = PageStreamLabel {
            kind: PageStreamKind::FileWatch,
            holder: Some("page-1".into()),
            address: None,
            client: None,
        };
        let id = registry.register(label.clone());
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.list(), vec![label]);
        assert!(registry.release(id));
        assert!(!registry.release(id));
        assert!(registry.is_empty());
    }

    #[test]
    fn labels_are_copied_out_of_the_registry() {
        let mut registry = PageStreamRegistry::new();
        registry.register(PageStreamLabel {
            kind: PageStreamKind::Terminal,
            holder: None,
            address: None,
            client: None,
        });
        let mut listed = registry.list();
        listed[0].holder = Some("mutated".into());
        assert_eq!(registry.list()[0].holder, None);
    }

    #[test]
    fn the_process_wide_registry_matches_the_symbol_registry() {
        let before = list_page_streams().len();
        let id = register_page_stream(PageStreamLabel {
            kind: PageStreamKind::FileWatch,
            holder: Some("page-1".into()),
            address: None,
            client: None,
        });
        assert_eq!(list_page_streams().len(), before + 1);
        assert!(release_page_stream(id));
        assert!(!release_page_stream(id));
        assert_eq!(list_page_streams().len(), before);
    }

    #[test]
    fn query_params_are_decoded_like_url_search_params() {
        assert_eq!(query_param("http://x/a?holder=abc&after=4", "holder").as_deref(), Some("abc"));
        assert_eq!(query_param("http://x/a?holder=%3Cx%3E", "holder").as_deref(), Some("<x>"));
        assert_eq!(query_param("http://x/a?holder=a+b", "holder").as_deref(), Some("a b"));
        assert_eq!(query_param("http://x/a?type=watch", "holder"), None);
        assert_eq!(query_param("http://x/a", "holder"), None);
    }
}
