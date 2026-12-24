//! Translated from pi-web lib/path-listing.ts, function by function:
//! `PATH_LISTING_LIMIT = 200` ("matches one completion lists; a broader
//! directory narrows as more is typed"), `parseAtPath(cwd, raw)` (the prefix
//! from `splitAtPath`; null when there is none; `displayBase.startsWith("~/")`
//! resolves against `runtimeHome()` after the `~/` is sliced off, anything
//! else against `cwd`; the result carries `displayBase`, `directory` and
//! `namePrefix`) and `listAtPath(cwd, raw)` (a null parse answers
//! `{ entries: [], truncated: false }`; reads the directory with directory
//! entries; per entry skips `isAlwaysHiddenEntry`, resolves `isDirectory`
//! through `resolveDirentIsDirectory` — a symlink to a directory lists as one
//! and a broken one as neither, `null` is skipped — and pushes
//! `{ path: `${displayBase}${name}`, isDir }`; `filterPathEntries(entries,
//! displayBase, namePrefix)` then the cap: more than 200 matches are sliced
//! to 200 with `truncated: true`, else the whole list with `truncated:
//! false`).
//!
//! TODO(untranslated): `readdir`, `path.resolve`, `Dirent` and
//! `fs.realpathSync` (through `resolveDirentIsDirectory`) — filesystem; the
//! parse rule, the entry filter and the cap are below.
//! Integration: `splitAtPath`/`AtPathPrefix` (lib/at-path.ts),
//! `runtimeHome` (lib/runtime-home.ts), `resolveDirentIsDirectory`
//! (lib/file-dirent.ts), `filterPathEntries`/`FileIndexEntry`/
//! `PathListingResponse` (lib/file-fuzzy.ts) and `isAlwaysHiddenEntry`
//! (lib/file-tree-visibility.ts) are other lines' files.

pub const MODULE: &str = "lib/path-listing.ts";

/// Matches one completion lists; a broader directory narrows as more is typed.
pub const PATH_LISTING_LIMIT: usize = 200;

/// `AtPathPrefix`, as `splitAtPath` answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtPathPrefix {
    /// The prefix as it shows under the menu (e.g. `~/Dev/`).
    pub display_base: String,
    /// The part of the last segment already typed.
    pub name_prefix: String,
}

/// `AtPath`: the prefix plus the directory whose entries are listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtPath {
    pub display_base: String,
    pub directory: String,
    pub name_prefix: String,
}

/// One entry the menu lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileIndexEntry {
    pub path: String,
    pub is_dir: bool,
}

/// The response `listAtPath` answers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PathListingResponse {
    pub entries: Vec<FileIndexEntry>,
    pub truncated: bool,
}

/// `parseAtPath(cwd, raw)`: `~/`-prefixed prefixes resolve against the
/// runtime home after the two characters are sliced off; everything else
/// resolves against `cwd`. Null when `splitAtPath` found no directory part.
pub fn parse_at_path(
    cwd: &str,
    prefix: Option<AtPathPrefix>,
    resolve: impl Fn(&str, &str) -> String,
    runtime_home: &str,
) -> Option<AtPath> {
    let prefix = prefix?;
    let directory = if prefix.display_base.starts_with("~/") {
        resolve(runtime_home, &prefix.display_base[2..])
    } else {
        resolve(cwd, &prefix.display_base)
    };
    Some(AtPath {
        display_base: prefix.display_base,
        directory,
        name_prefix: prefix.name_prefix,
    })
}

/// `listAtPath`'s per-entry filter: a name `isAlwaysHiddenEntry` rejects is
/// skipped; a directory-ness of `None` (a broken symlink) is skipped too;
/// otherwise the entry's displayed path is `displayBase + name`.
pub fn listing_entry(
    display_base: &str,
    name: &str,
    always_hidden: bool,
    is_dir: Option<bool>,
) -> Option<FileIndexEntry> {
    if always_hidden {
        return None;
    }
    let is_dir = is_dir?;
    Some(FileIndexEntry {
        path: format!("{display_base}{name}"),
        is_dir,
    })
}

/// The cap: more than `PATH_LISTING_LIMIT` matches are sliced to the limit
/// with `truncated: true`; at or under it everything is returned as is.
pub fn cap_listing(matched: Vec<FileIndexEntry>) -> PathListingResponse {
    if matched.len() > PATH_LISTING_LIMIT {
        PathListingResponse {
            entries: matched.into_iter().take(PATH_LISTING_LIMIT).collect(),
            truncated: true,
        }
    } else {
        PathListingResponse {
            entries: matched,
            truncated: false,
        }
    }
}

/// The whole `listAtPath` after the directory read: entries built, filtered
/// by name (`filter` is `filterPathEntries`), then capped. Entry order is the
/// filter's (folders first).
pub fn list_from_names(
    display_base: &str,
    names: &[(&str, bool, Option<bool>)],
    filter: impl Fn(Vec<FileIndexEntry>, &str, &str) -> Vec<FileIndexEntry>,
    name_prefix: &str,
) -> PathListingResponse {
    let entries: Vec<FileIndexEntry> = names
        .iter()
        .filter_map(|(name, hidden, is_dir)| listing_entry(display_base, name, *hidden, *is_dir))
        .collect();
    cap_listing(filter(entries, display_base, name_prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_matches_source() {
        assert_eq!(PATH_LISTING_LIMIT, 200);
    }

    #[test]
    fn the_parse_resolves_tilde_and_cwd() {
        let resolve = |base: &str, rest: &str| format!("{base}/{rest}");
        let prefix = AtPathPrefix {
            display_base: "~/Dev/".into(),
            name_prefix: "ap".into(),
        };
        let parsed = parse_at_path("/work", Some(prefix), resolve, "/home/me").unwrap();
        assert_eq!(parsed.directory, "/home/me/Dev/");
        assert_eq!(parsed.name_prefix, "ap");
        assert_eq!(parsed.display_base, "~/Dev/");

        let prefix = AtPathPrefix {
            display_base: "src/".into(),
            name_prefix: String::new(),
        };
        let parsed = parse_at_path("/work", Some(prefix), resolve, "/home/me").unwrap();
        assert_eq!(parsed.directory, "/work/src/");

        assert!(parse_at_path("/work", None, resolve, "/home/me").is_none());
    }

    #[test]
    fn entries_are_filtered_and_capped() {
        assert_eq!(
            listing_entry("src/", "main.rs", false, Some(false)),
            Some(FileIndexEntry {
                path: "src/main.rs".into(),
                is_dir: false
            })
        );
        // Hidden and broken symlinks are skipped.
        assert_eq!(listing_entry("src/", ".git", true, Some(true)), None);
        assert_eq!(listing_entry("src/", "broken", false, None), None);
        // A directory entry with an unknown type is skipped too.
        assert_eq!(listing_entry("src/", "x", false, None), None);
    }

    #[test]
    fn the_cap_truncates_only_above_the_limit() {
        let many: Vec<FileIndexEntry> = (0..PATH_LISTING_LIMIT + 1)
            .map(|index| FileIndexEntry {
                path: format!("f{index}"),
                is_dir: false,
            })
            .collect();
        let capped = cap_listing(many.clone());
        assert!(capped.truncated);
        assert_eq!(capped.entries.len(), PATH_LISTING_LIMIT);

        let exact: Vec<FileIndexEntry> = many.into_iter().take(PATH_LISTING_LIMIT).collect();
        let capped = cap_listing(exact);
        assert!(!capped.truncated);
        assert_eq!(capped.entries.len(), PATH_LISTING_LIMIT);
    }

    #[test]
    fn the_listing_keeps_the_filters_and_caps() {
        let names: Vec<(&str, bool, Option<bool>)> = vec![
            ("src", false, Some(true)),
            (".git", true, Some(true)),
            ("main.rs", false, Some(false)),
            ("broken", false, None),
        ];
        // A filter that keeps directories first and matches the prefix.
        let filter = |entries: Vec<FileIndexEntry>, _base: &str, prefix: &str| {
            let mut matching: Vec<FileIndexEntry> = entries
                .into_iter()
                .filter(|entry| {
                    entry
                        .path
                        .rsplit('/')
                        .next()
                        .map(|name| name.starts_with(prefix))
                        .unwrap_or(false)
                })
                .collect();
            matching.sort_by_key(|entry| !entry.is_dir);
            matching
        };
        let listing = list_from_names("src/", &names, filter, "m");
        assert_eq!(
            listing.entries,
            vec![FileIndexEntry {
                path: "src/main.rs".into(),
                is_dir: false
            }]
        );
        assert!(!listing.truncated);

        let listing = list_from_names("src/", &names, filter, "");
        assert_eq!(listing.entries.len(), 2);
        // Folders first.
        assert!(listing.entries[0].is_dir);
    }
}
