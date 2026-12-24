//! Translated from pi-web lib/file-languages.ts.
//!
//! The language `/api/files?type=read` names for a file, by its extension. The
//! source view highlights every language here but text, pdf and word with the
//! Prism grammar of that name; "html" and "markdown" also turn on Preview.

use std::collections::HashMap;

/// `EXT_TO_LANGUAGE`, exactly the source table.
pub fn ext_to_language() -> HashMap<&'static str, &'static str> {
    [
        ("ts", "typescript"), ("tsx", "tsx"), ("mts", "typescript"), ("cts", "typescript"),
        ("js", "javascript"), ("jsx", "jsx"), ("mjs", "javascript"), ("cjs", "javascript"),
        ("py", "python"), ("rb", "ruby"), ("php", "php"), ("lua", "lua"), ("pl", "perl"), ("r", "r"),
        ("go", "go"), ("rs", "rust"), ("java", "java"), ("kt", "kotlin"), ("kts", "kotlin"), ("swift", "swift"),
        ("scala", "scala"), ("groovy", "groovy"), ("gradle", "groovy"), ("dart", "dart"), ("zig", "zig"),
        ("c", "c"), ("cpp", "cpp"), ("h", "c"), ("hpp", "cpp"), ("cs", "csharp"), ("mm", "objectivec"),
        ("ex", "elixir"), ("exs", "elixir"), ("hs", "haskell"), ("ml", "ocaml"), ("clj", "clojure"), ("nix", "nix"),
        ("html", "html"), ("htm", "html"), ("vue", "markup"), ("svelte", "markup"), ("astro", "markup"),
        ("css", "css"), ("scss", "scss"), ("less", "less"),
        ("json", "json"), ("jsonl", "json"), ("yaml", "yaml"), ("yml", "yaml"),
        ("toml", "toml"), ("ini", "ini"), ("cfg", "ini"), ("properties", "properties"),
        ("xml", "xml"), ("md", "markdown"), ("mdx", "markdown"), ("tex", "latex"),
        ("sh", "bash"), ("bash", "bash"), ("zsh", "bash"), ("fish", "bash"),
        ("ps1", "powershell"), ("psm1", "powershell"), ("bat", "batch"), ("cmd", "batch"),
        ("sql", "sql"), ("graphql", "graphql"), ("gql", "graphql"), ("proto", "protobuf"),
        ("dockerfile", "dockerfile"), ("tf", "hcl"), ("hcl", "hcl"), ("diff", "diff"), ("patch", "diff"),
        ("env", "bash"), ("gitignore", "bash"), ("txt", "text"),
        ("pdf", "pdf"), ("docx", "word"),
    ]
    .into_iter()
    .collect()
}

/// The language name for a path's extension, if the table knows it.
pub fn language_for_path(file_path: &str) -> Option<&'static str> {
    let name = file_path.replace('\\', "/");
    let name = name.rsplit('/').next().unwrap_or("");
    let dot = name.rfind('.')?;
    if dot == 0 {
        return None;
    }
    ext_to_language().get(name[dot + 1..].to_lowercase().as_str()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_the_source_entries() {
        let table = ext_to_language();
        assert_eq!(table.len(), 79);
        assert_eq!(table.get("ts"), Some(&"typescript"));
        assert_eq!(table.get("m"), None);
        assert_eq!(table.get("vue"), Some(&"markup"));
        assert_eq!(table.get("dockerfile"), Some(&"dockerfile"));
        assert_eq!(table.get("docx"), Some(&"word"));
    }

    #[test]
    fn lookups_are_case_insensitive_and_path_aware() {
        assert_eq!(language_for_path("/a/b/File.TS"), Some("typescript"));
        assert_eq!(language_for_path("C:\\a\\x.rs"), Some("rust"));
        assert_eq!(language_for_path("README"), None);
        assert_eq!(language_for_path(".env"), None);
        assert_eq!(language_for_path("a.unknown"), None);
    }

    #[test]
    fn markup_and_preview_languages_match_source() {
        assert_eq!(language_for_path("x.html"), Some("html"));
        assert_eq!(language_for_path("x.md"), Some("markdown"));
        assert_eq!(language_for_path("x.svelte"), Some("markup"));
        assert_eq!(language_for_path("x.txt"), Some("text"));
        assert_eq!(language_for_path("x.pdf"), Some("pdf"));
    }
}
