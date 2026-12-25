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
//! `listAtPath` is translated with `std::fs::read_dir` and
//! `path.resolve`'s lexical rules (the port's separator is
//! `/`); `resolveDirentIsDirectory` comes from
//! lib/file-dirent.ts. Integration: `splitAtPath`/`AtPathPrefix`
//! (lib/at-path.ts), `runtimeHome` (lib/runtime-home.ts),
//! `filterPathEntries`/`FileIndexEntry`/`PathListingResponse`
//! (lib/file-fuzzy.ts) and `isAlwaysHiddenEntry`
//! (lib/file-tree-visibility.ts) are other lines' files, used
//! as they are.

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

/// `path.resolve(base, path)`: the absolute, lexically
/// normalized path. A Windows drive path is not modelled
/// here (the port's separator is `/`).
fn resolve_against(base: &str, path: &str) -> String {
    let joined = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("{}/{}", base.trim_end_matches('/'), path)
    };
    let mut parts: Vec<&str> = Vec::new();
    let absolute = joined.starts_with('/');
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    if absolute {
        format!("/{}", parts.join("/"))
    } else if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// `listAtPath(cwd, raw, runtimeHome)`: one directory's
/// entries for the @ menu, displayed under the typed
/// prefix, matched by name and ordered folders first.
/// A directory that cannot be read answers the read
/// error, as the awaited `readdir` rejection
/// propagates.
pub fn list_at_path(
    cwd: &str,
    raw: &str,
    runtime_home: &str,
) -> std::io::Result<PathListingResponse> {
    use crate::lib::at_path::split_at_path;
    use crate::lib::file_dirent::{resolve_dirent_is_directory, DirentLike};
    use crate::lib::file_fuzzy::FileIndexEntry as FuzzyEntry;
    use crate::lib::file_tree_visibility::is_always_hidden_entry;

    let Some(prefix) = split_at_path(raw) else {
        return Ok(PathListingResponse {
            entries: Vec::new(),
            truncated: false,
        });
    };
    let directory = if prefix.display_base.starts_with("~/") {
        resolve_against(runtime_home, &prefix.display_base[2..])
    } else {
        resolve_against(cwd, &prefix.display_base)
    };
    let mut entries: Vec<FuzzyEntry> = Vec::new();
    for dirent in std::fs::read_dir(&directory)? {
        let dirent = dirent?;
        let name = dirent.file_name().to_string_lossy().into_owned();
        if is_always_hidden_entry(&name) {
            continue;
        }
        // A symlink to a directory lists as one; a broken
        // one as neither (`resolveDirentIsDirectory`).
        let file_type = dirent.file_type()?;
        let dirent_like = DirentLike {
            is_directory: file_type.is_dir(),
            is_file: file_type.is_file(),
        };
        let full_path = format!("{directory}/{name}");
        let Some(is_dir) =
            resolve_dirent_is_directory(dirent_like, std::path::Path::new(&full_path))
        else {
            continue;
        };
        entries.push(FuzzyEntry {
            path: format!("{}{name}", prefix.display_base),
            is_dir,
        });
    }
    let matched = crate::lib::file_fuzzy::filter_path_entries(
        &entries,
        &prefix.display_base,
        &prefix.name_prefix,
    );
    Ok(cap_listing(
        matched
            .into_iter()
            .map(|entry| FileIndexEntry {
                path: entry.path,
                is_dir: entry.is_dir,
            })
            .collect(),
    ))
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

#[cfg(test)]
mod path_listing_depth_tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-listing-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_directory_entries_are_listed_under_the_prefix() {
        let dir = temp_dir("list");
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src").join("main.rs"), "x").unwrap();
        std::fs::write(dir.join("src").join("lib.rs"), "x").unwrap();
        std::fs::write(dir.join("src").join(".hidden"), "x").unwrap();
        std::fs::create_dir_all(dir.join("src").join(".git")).unwrap();
        let listing =
            list_at_path(dir.to_str().unwrap(), "src/", dir.to_str().unwrap()).unwrap();
        // Only the always-hidden `.git` stays out; a dot
        // entry the user named is listed.
        assert!(listing
            .entries
            .iter()
            .any(|entry| entry.path == "src/main.rs"));
        assert!(listing
            .entries
            .iter()
            .any(|entry| entry.path == "src/lib.rs"));
        assert!(listing
            .entries
            .iter()
            .any(|entry| entry.path == "src/.hidden"));
        assert!(listing
            .entries
            .iter()
            .all(|entry| !entry.path.starts_with("src/.git")));
        assert!(!listing.truncated);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_tilde_prefix_resolves_against_the_runtime_home() {
        let home = temp_dir("home");
        std::fs::create_dir_all(home.join("Dev")).unwrap();
        std::fs::write(home.join("Dev").join("a.rs"), "x").unwrap();
        let listing =
            list_at_path("/elsewhere", "~/Dev/", home.to_str().unwrap()).unwrap();
        assert!(listing
            .entries
            .iter()
            .any(|entry| entry.path == "~/Dev/a.rs"));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_relative_prefix_resolves_against_the_cwd() {
        let dir = temp_dir("cwd");
        std::fs::create_dir_all(dir.join("nested")).unwrap();
        std::fs::write(dir.join("nested").join("b.rs"), "x").unwrap();
        std::fs::create_dir_all(dir.join("nested").join("deeper")).unwrap();
        let listing = list_at_path(dir.to_str().unwrap(), "nested/", "/unused").unwrap();
        assert!(listing
            .entries
            .iter()
            .any(|entry| entry.path == "nested/b.rs"));
        assert!(listing
            .entries
            .iter()
            .any(|entry| entry.path == "nested/deeper"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_directory_answers_the_read_error() {
        let error = list_at_path("/definitely/missing", "x/", "/unused").unwrap_err();
        assert!(!error.to_string().is_empty());
    }

    #[test]
    fn a_dot_segment_prefix_resolves_through_the_cwd() {
        let dir = temp_dir("dot");
        std::fs::create_dir_all(dir.join("inner")).unwrap();
        std::fs::write(dir.join("inner").join("c.rs"), "x").unwrap();
        // "../<tag>/inner/" from the temp dir's parent.
        let parent = dir.parent().unwrap().to_path_buf();
        let tag = dir.file_name().unwrap().to_string_lossy().into_owned();
        let listing =
            list_at_path(parent.to_str().unwrap(), &format!("../{tag}/inner/"), "/unused")
                .unwrap();
        assert!(listing.entries.iter().any(|entry| entry.path.ends_with("c.rs")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
