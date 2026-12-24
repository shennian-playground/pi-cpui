//! Translated from pi-web lib/subagent-input.ts, function by function.
//!
//! The files an `Agent` call inlines into its child's first user message:
//! `input_files` paths, read under the session's cwd, capped in count and total
//! bytes. The caps exist because the copy could fill most of a child's context
//! window and make it compact before its first tool call (#1199).

use std::path::{Path, PathBuf};

/// `MAX_SUBAGENT_INPUT_FILES`.
pub const MAX_SUBAGENT_INPUT_FILES: usize = 8;

/// `MAX_SUBAGENT_INPUT_BYTES`: 512 KB.
pub const MAX_SUBAGENT_INPUT_BYTES: u64 = 512 * 1024;

/// pi's own estimate (`estimateTokens()` in its compaction module): about four
/// characters a token.
pub const CHARS_PER_TOKEN: u64 = 4;

/// The inlined copy may take about a tenth of the child's context window.
pub const CONTEXT_WINDOW_SHARE: u64 = 10;

/// `interface SubagentInputFile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentInputFile {
    /// The path as the child sees it: relative to the session's cwd, with `/`.
    pub path: String,
    pub content: String,
}

/// `interface SubagentInputLimits`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentInputLimits {
    /// Total bytes the files may hold; `MAX_SUBAGENT_INPUT_BYTES` when absent.
    pub max_bytes: Option<u64>,
    /// The child's model, named in the refusal when its context window set
    /// `max_bytes`.
    pub model: Option<String>,
}

/// The model a child runs, as far as its window matters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentInputModel {
    pub provider: String,
    pub id: String,
    pub context_window: Option<u64>,
}

/// `subagentInputLimits()`: the files arrive inside the child's first user message,
/// so a copy at the flat limit (about 131k tokens by pi's chars/4) could fill most
/// of a child's window. The limit counts bytes: chars/4 for ASCII, fewer characters
/// for multi-byte text. A model whose window is unknown (0) keeps the flat limit.
pub fn subagent_input_limits(model: Option<&SubagentInputModel>) -> SubagentInputLimits {
    let Some(model) = model else {
        return SubagentInputLimits::default();
    };
    let Some(context_window) = model.context_window else {
        return SubagentInputLimits::default();
    };
    if context_window == 0 {
        return SubagentInputLimits::default();
    }
    let max_bytes = (context_window * CHARS_PER_TOKEN) / CONTEXT_WINDOW_SHARE;
    if max_bytes < MAX_SUBAGENT_INPUT_BYTES {
        SubagentInputLimits {
            max_bytes: Some(max_bytes),
            model: Some(format!("{}/{}", model.provider, model.id)),
        }
    } else {
        SubagentInputLimits::default()
    }
}

/// `formatInputLimit()`: `123-byte` · `512 KB`.
pub fn format_input_limit(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{}-byte", bytes)
    } else {
        format!("{} KB", bytes / 1024)
    }
}

/// `toSlashPath()`: `/` separators, whatever the platform uses.
pub fn to_slash_path(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<String>>()
        .join("/")
}

/// `isPathWithinRoots()` (lib/path-security.ts): the path is a root, or inside one.
pub fn is_path_within_roots(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path == root || path.starts_with(root))
}

/// `loadSubagentInputFiles()`: the files, or the refusal the call is answered with.
///
/// `cwd` is resolved through `realpath` first, and every requested path with it, so
/// a symlink cannot point outside the session's cwd.
pub fn load_subagent_input_files(
    cwd: &Path,
    requested_paths: &[String],
    limits: &SubagentInputLimits,
) -> Result<Vec<SubagentInputFile>, String> {
    let max_bytes = limits.max_bytes.unwrap_or(MAX_SUBAGENT_INPUT_BYTES);
    if requested_paths.len() > MAX_SUBAGENT_INPUT_FILES {
        return Err(format!(
            "Agent input_files accepts at most {} files",
            MAX_SUBAGENT_INPUT_FILES
        ));
    }

    let real_cwd = std::fs::canonicalize(cwd)
        .map_err(|_| format!("Agent input file does not exist: {}", cwd.display()))?;
    let allowed_roots = vec![real_cwd.clone()];
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut files: Vec<SubagentInputFile> = Vec::new();
    let mut total_bytes: u64 = 0;

    for requested_path in requested_paths {
        if requested_path.trim().is_empty() {
            return Err("Agent input_files paths must not be empty".to_string());
        }
        let file_path = std::fs::canonicalize(real_cwd.join(requested_path))
            .map_err(|_| format!("Agent input file does not exist: {}", requested_path))?;
        if !is_path_within_roots(&file_path, &allowed_roots) {
            return Err(format!(
                "Agent input file is outside the session cwd: {}",
                requested_path
            ));
        }
        let metadata = std::fs::metadata(&file_path)
            .map_err(|_| format!("Agent input file does not exist: {}", requested_path))?;
        if !metadata.is_file() {
            return Err(format!("Agent input path is not a file: {}", requested_path));
        }
        if seen.contains(&file_path) {
            continue;
        }
        seen.push(file_path.clone());

        let check_size = |bytes: u64| -> Result<(), String> {
            if total_bytes + bytes <= max_bytes {
                return Ok(());
            }
            let scope = match &limits.model {
                Some(model) => format!(" for {}, about a tenth of its context window", model),
                None => String::new(),
            };
            Err(format!(
                "Agent input_files exceeds the {} total limit{}. Pass fewer or smaller files, or name the paths in prompt if the subagent can read them.",
                format_input_limit(max_bytes),
                scope
            ))
        };
        check_size(metadata.len())?;
        let buffer = std::fs::read(&file_path)
            .map_err(|_| format!("Agent input file does not exist: {}", requested_path))?;
        check_size(buffer.len() as u64)?;
        total_bytes += buffer.len() as u64;

        let content = String::from_utf8(buffer).map_err(|_| {
            format!("Agent input file is not valid UTF-8 text: {}", requested_path)
        })?;
        let relative = file_path
            .strip_prefix(&real_cwd)
            .unwrap_or(&file_path)
            .to_path_buf();
        files.push(SubagentInputFile {
            path: to_slash_path(&relative),
            content,
        });
    }

    Ok(files)
}

/// `appendSubagentInputFiles()`: the task with every file in a `<documents>`
/// block; the task unchanged when there are none.
pub fn append_subagent_input_files(task: &str, files: &[SubagentInputFile]) -> String {
    if files.is_empty() {
        return task.to_string();
    }
    let documents = files
        .iter()
        .map(|file| {
            format!(
                "<document path=\"{}\">\n{}\n</document>",
                crate::lib::session_revision::json_escape(&file.path),
                file.content
            )
        })
        .collect::<Vec<String>>()
        .join("\n\n");
    format!("{}\n\n<documents>\n{}\n</documents>", task, documents)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-subagent-input-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_limits_are_a_tenth_of_the_window_capped_at_the_flat_limit() {
        // 1000 tokens of window: 1000*4/10 = 400 bytes, under the flat limit.
        let small = SubagentInputModel {
            provider: "anthropic".into(),
            id: "claude".into(),
            context_window: Some(1000),
        };
        let limits = subagent_input_limits(Some(&small));
        assert_eq!(limits.max_bytes, Some(400));
        assert_eq!(limits.model.as_deref(), Some("anthropic/claude"));

        // A large window keeps the flat limit, and names no model.
        let large = SubagentInputModel {
            provider: "anthropic".into(),
            id: "claude".into(),
            context_window: Some(2_000_000),
        };
        assert_eq!(subagent_input_limits(Some(&large)), SubagentInputLimits::default());
        // Unknown (0) or absent window: the flat limit.
        let unknown = SubagentInputModel {
            provider: "p".into(),
            id: "m".into(),
            context_window: Some(0),
        };
        assert_eq!(subagent_input_limits(Some(&unknown)), SubagentInputLimits::default());
        assert_eq!(subagent_input_limits(None), SubagentInputLimits::default());
        assert_eq!(MAX_SUBAGENT_INPUT_BYTES, 512 * 1024);
    }

    #[test]
    fn the_limit_reads_in_bytes_or_kilobytes() {
        assert_eq!(format_input_limit(400), "400-byte");
        assert_eq!(format_input_limit(1023), "1023-byte");
        assert_eq!(format_input_limit(1024), "1 KB");
        assert_eq!(format_input_limit(524_288), "512 KB");
    }

    #[test]
    fn files_are_read_relative_to_the_cwd() {
        let dir = temp_dir("read");
        std::fs::write(dir.join("a.txt"), "alpha").unwrap();
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub/b.txt"), "beta").unwrap();
        let files = load_subagent_input_files(
            &dir,
            &["a.txt".to_string(), "sub/b.txt".to_string()],
            &SubagentInputLimits::default(),
        )
        .unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "a.txt");
        assert_eq!(files[0].content, "alpha");
        assert_eq!(files[1].path, "sub/b.txt");
        assert_eq!(files[1].content, "beta");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_repeated_path_is_read_once() {
        let dir = temp_dir("repeat");
        std::fs::write(dir.join("a.txt"), "alpha").unwrap();
        let files = load_subagent_input_files(
            &dir,
            &["a.txt".to_string(), "./a.txt".to_string()],
            &SubagentInputLimits::default(),
        )
        .unwrap();
        assert_eq!(files.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refusals_name_the_reason() {
        let dir = temp_dir("refusals");
        std::fs::write(dir.join("a.txt"), "alpha").unwrap();
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let outside = dir.parent().unwrap().join("outside.txt");
        std::fs::write(&outside, "x").unwrap();

        let error = load_subagent_input_files(
            &dir,
            &(0..9).map(|_| "a.txt".to_string()).collect::<Vec<_>>(),
            &SubagentInputLimits::default(),
        )
        .unwrap_err();
        assert_eq!(error, "Agent input_files accepts at most 8 files");

        let error = load_subagent_input_files(&dir, &["  ".to_string()], &SubagentInputLimits::default())
            .unwrap_err();
        assert_eq!(error, "Agent input_files paths must not be empty");

        let error = load_subagent_input_files(&dir, &["missing.txt".to_string()], &SubagentInputLimits::default())
            .unwrap_err();
        assert_eq!(error, "Agent input file does not exist: missing.txt");

        let error = load_subagent_input_files(&dir, &["sub".to_string()], &SubagentInputLimits::default())
            .unwrap_err();
        assert_eq!(error, "Agent input path is not a file: sub");

        let outside_name = outside.to_string_lossy().into_owned();
        let error = load_subagent_input_files(&dir, &[outside_name], &SubagentInputLimits::default())
            .unwrap_err();
        assert!(error.starts_with("Agent input file is outside the session cwd: "));

        let _ = std::fs::remove_file(&outside);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_total_bytes_are_capped() {
        let dir = temp_dir("bytes");
        std::fs::write(dir.join("a.txt"), "0123456789").unwrap();
        std::fs::write(dir.join("b.txt"), "0123456789").unwrap();
        let limits = SubagentInputLimits {
            max_bytes: Some(15),
            model: Some("p/m".to_string()),
        };
        let error = load_subagent_input_files(
            &dir,
            &["a.txt".to_string(), "b.txt".to_string()],
            &limits,
        )
        .unwrap_err();
        assert_eq!(
            error,
            "Agent input_files exceeds the 15-byte total limit for p/m, about a tenth of its context window. Pass fewer or smaller files, or name the paths in prompt if the subagent can read them."
        );
        // The same files fit under the default limit.
        assert_eq!(
            load_subagent_input_files(&dir, &["a.txt".to_string()], &SubagentInputLimits::default())
                .unwrap()
                .len(),
            1
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_utf8_content_is_refused() {
        let dir = temp_dir("utf8");
        std::fs::write(dir.join("bad.bin"), [0xff, 0xfe, 0x00]).unwrap();
        let error =
            load_subagent_input_files(&dir, &["bad.bin".to_string()], &SubagentInputLimits::default())
                .unwrap_err();
        assert_eq!(error, "Agent input file is not valid UTF-8 text: bad.bin");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_documents_block_wraps_every_file() {
        let files = vec![
            SubagentInputFile {
                path: "a.txt".into(),
                content: "alpha".into(),
            },
            SubagentInputFile {
                path: "sub/b.txt".into(),
                content: "beta".into(),
            },
        ];
        assert_eq!(
            append_subagent_input_files("do it", &files),
            "do it\n\n<documents>\n<document path=\"a.txt\">\nalpha\n</document>\n\n<document path=\"sub/b.txt\">\nbeta\n</document>\n</documents>"
        );
        assert_eq!(append_subagent_input_files("do it", &[]), "do it");
    }
}
