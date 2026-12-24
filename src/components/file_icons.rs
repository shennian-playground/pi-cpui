//! Translated from pi-web components/FileIcons.tsx, function by function:
//! `CATPPUCCIN_ICONS_ROOT`, `CatppuccinIcon`'s CSS variables, `FolderIcon`,
//! `GenericFileIcon`, `EXTENSION_ICONS`, `getSpecialFileIcon`, `getFileIcon`.
//!
//! TODO(untranslated): the `<span className="catppuccin-file-icon">` element
//! itself — it draws a Catppuccin SVG through two CSS variables, which is a
//! renderer's job. Everything the element is given (the icon name, the size,
//! the light and dark URLs) is below.

pub const MODULE: &str = "components/FileIcons.tsx";
pub const FILE_ICONS_COMPONENT: &str = "FileIcons";

/// The default icon size when a caller names none.
pub const FILE_ICON_DEFAULT_SIZE: f32 = 14.0;

/// Where the Catppuccin set is served from.
pub const CATPPUCCIN_ICONS_ROOT: &str = "/icons/catppuccin";

/// The two CSS variables the icon span sets.
pub const CATPPUCCIN_ICON_LIGHT_VAR: &str = "--catppuccin-icon-light";
pub const CATPPUCCIN_ICON_DARK_VAR: &str = "--catppuccin-icon-dark";
pub const CATPPUCCIN_ICON_CLASS: &str = "catppuccin-file-icon";
/// The span hides the decorative icon from assistive tech.
pub const CATPPUCCIN_ICON_ARIA_HIDDEN: bool = true;

/// The flavour folders: Latte for the light scheme, Mocha for the dark one.
pub const CATPPUCCIN_LIGHT_FLAVOUR: &str = "latte";
pub const CATPPUCCIN_DARK_FLAVOUR: &str = "mocha";

/// The URL the light variable carries for an icon.
pub fn catppuccin_icon_light_url(name: &str) -> String {
    format!("url({CATPPUCCIN_ICONS_ROOT}/{CATPPUCCIN_LIGHT_FLAVOUR}/{name}.svg)")
}

/// The URL the dark variable carries for an icon.
pub fn catppuccin_icon_dark_url(name: &str) -> String {
    format!("url({CATPPUCCIN_ICONS_ROOT}/{CATPPUCCIN_DARK_FLAVOUR}/{name}.svg)")
}

/// `CatppuccinIcon({ name, size = 14 })`: the icon's name, size and both URLs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatppuccinIcon {
    pub name: &'static str,
    pub size: u32,
    pub light_url: String,
    pub dark_url: String,
}

pub fn catppuccin_icon(name: &'static str, size: u32) -> CatppuccinIcon {
    CatppuccinIcon {
        name,
        size,
        light_url: catppuccin_icon_light_url(name),
        dark_url: catppuccin_icon_dark_url(name),
    }
}

/// `FolderIcon`: the open or closed folder.
pub fn folder_icon_name(open: bool) -> &'static str {
    if open {
        "_folder_open"
    } else {
        "_folder"
    }
}

pub fn folder_icon(size: u32, open: bool) -> CatppuccinIcon {
    catppuccin_icon(folder_icon_name(open), size)
}

/// `GenericFileIcon`.
pub fn generic_file_icon(size: u32) -> CatppuccinIcon {
    catppuccin_icon("_file", size)
}

/// `EXTENSION_ICONS`: the icon an extension gets, before the generic file.
pub const EXTENSION_ICONS: [(&str, &str); 33] = [
    ("ts", "typescript"),
    ("tsx", "typescript-react"),
    ("js", "javascript"),
    ("mjs", "javascript"),
    ("cjs", "javascript"),
    ("jsx", "javascript-react"),
    ("py", "python"),
    ("json", "json"),
    ("jsonl", "json"),
    ("css", "css"),
    ("less", "css"),
    ("scss", "sass"),
    ("html", "html"),
    ("htm", "html"),
    ("md", "markdown"),
    ("mdx", "markdown"),
    ("yaml", "yaml"),
    ("yml", "yaml"),
    ("toml", "toml"),
    ("sh", "bash"),
    ("bash", "bash"),
    ("zsh", "bash"),
    ("fish", "bash"),
    ("rs", "rust"),
    ("go", "go"),
    ("sql", "database"),
    ("graphql", "graphql"),
    ("gql", "graphql"),
    ("tf", "terraform"),
    ("hcl", "terraform"),
    ("docx", "ms-word"),
    ("pdf", "pdf"),
    ("lock", "lock"),
];

/// The icon an extension gets, if it has one.
pub fn extension_icon(ext: &str) -> Option<&'static str> {
    EXTENSION_ICONS
        .iter()
        .find(|(held, _)| *held == ext)
        .map(|(_, icon)| *icon)
}

/// `getSpecialFileIcon`: a whole file name's own icon, before the extension.
pub fn special_file_icon(name: &str) -> Option<&'static str> {
    if name == "dockerfile" || name.starts_with("dockerfile.") {
        return Some("docker");
    }
    if name == ".env" || name.starts_with(".env.") {
        return Some("env");
    }
    if matches!(name, ".gitignore" | ".gitattributes" | ".gitmodules") {
        return Some("git");
    }
    if name == "package-lock.json" {
        return Some("npm-lock");
    }
    if name == "bun.lock" {
        return Some("bun-lock");
    }
    if matches!(
        name,
        "next.config.js" | "next.config.mjs" | "next.config.cjs" | "next.config.ts"
    ) {
        return Some("next");
    }
    if matches!(
        name,
        ".eslintrc"
            | ".eslintrc.js"
            | ".eslintrc.json"
            | ".eslintrc.yml"
            | "eslint.config.mjs"
            | "eslint.config.js"
    ) {
        return Some("eslint");
    }
    if matches!(name, "yarn.lock" | "pnpm-lock.yaml" | "cargo.lock") {
        return Some("lock");
    }
    if [".config.ts", ".config.js", ".config.mjs", ".config.cjs"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
    {
        return Some("config");
    }
    None
}

/// `getFileIcon(name, size)`: the special name, else the extension, else the
/// generic file.
pub fn file_icon(name: &str, size: u32) -> CatppuccinIcon {
    let lower = name.to_lowercase();
    if let Some(icon) = special_file_icon(&lower) {
        return catppuccin_icon(icon, size);
    }
    // `lower.split(".").pop() ?? ""`
    let ext = lower.rsplit('.').next().unwrap_or("");
    match extension_icon(ext) {
        Some(icon) => catppuccin_icon(icon, size),
        None => generic_file_icon(size),
    }
}

/// The icon's name alone, as the source's `getFileIcon` picks it.
pub fn file_icon_name(name: &str) -> &'static str {
    file_icon(name, FILE_ICON_DEFAULT_SIZE as u32).name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_root_match_source() {
        assert_eq!(FILE_ICONS_COMPONENT, "FileIcons");
        assert_eq!(CATPPUCCIN_ICONS_ROOT, "/icons/catppuccin");
        assert_eq!(CATPPUCCIN_LIGHT_FLAVOUR, "latte");
        assert_eq!(CATPPUCCIN_DARK_FLAVOUR, "mocha");
        assert_eq!(FILE_ICON_DEFAULT_SIZE, 14.0);
    }

    #[test]
    fn the_urls_are_css_variables_with_a_flavour() {
        assert_eq!(
            catppuccin_icon_light_url("rust"),
            "url(/icons/catppuccin/latte/rust.svg)"
        );
        assert_eq!(
            catppuccin_icon_dark_url("rust"),
            "url(/icons/catppuccin/mocha/rust.svg)"
        );
        let icon = catppuccin_icon("_file", 14);
        assert_eq!(icon.size, 14);
        assert_eq!(icon.light_url, "url(/icons/catppuccin/latte/_file.svg)");
    }

    #[test]
    fn folders_switch_by_state() {
        assert_eq!(folder_icon_name(true), "_folder_open");
        assert_eq!(folder_icon_name(false), "_folder");
        assert_eq!(folder_icon(14, true).name, "_folder_open");
    }

    #[test]
    fn the_generic_icon_is_the_file() {
        assert_eq!(generic_file_icon(14).name, "_file");
        assert_eq!(generic_file_icon(12).size, 12);
    }

    #[test]
    fn special_names_win_over_extensions() {
        assert_eq!(special_file_icon("dockerfile"), Some("docker"));
        assert_eq!(special_file_icon("dockerfile.dev"), Some("docker"));
        assert_eq!(special_file_icon(".env"), Some("env"));
        assert_eq!(special_file_icon(".env.local"), Some("env"));
        assert_eq!(special_file_icon(".gitignore"), Some("git"));
        assert_eq!(special_file_icon("package-lock.json"), Some("npm-lock"));
        assert_eq!(special_file_icon("bun.lock"), Some("bun-lock"));
        assert_eq!(special_file_icon("next.config.ts"), Some("next"));
        assert_eq!(special_file_icon("eslint.config.js"), Some("eslint"));
        assert_eq!(special_file_icon("pnpm-lock.yaml"), Some("lock"));
        assert_eq!(special_file_icon("vite.config.ts"), Some("config"));
        assert_eq!(special_file_icon("main.rs"), None);
    }

    #[test]
    fn extensions_map_to_their_icons() {
        assert_eq!(extension_icon("ts"), Some("typescript"));
        assert_eq!(extension_icon("tsx"), Some("typescript-react"));
        assert_eq!(extension_icon("jsonl"), Some("json"));
        assert_eq!(extension_icon("less"), Some("css"));
        assert_eq!(extension_icon("mdx"), Some("markdown"));
        assert_eq!(extension_icon("gql"), Some("graphql"));
        assert_eq!(extension_icon("hcl"), Some("terraform"));
        assert_eq!(extension_icon("lock"), Some("lock"));
        assert_eq!(extension_icon("xyz"), None);
        // The table is the source's 33 entries.
        assert_eq!(EXTENSION_ICONS.len(), 33);
    }

    #[test]
    fn the_lookup_lowercases_first() {
        assert_eq!(file_icon_name("MAIN.TSX"), "typescript-react");
        assert_eq!(file_icon_name("Dockerfile.dev"), "docker");
        assert_eq!(file_icon_name("vite.config.ts"), "config");
        assert_eq!(file_icon_name("notes.md"), "markdown");
        // A dotfile has no extension: `.bashrc`.split(".").pop() is "bashrc".
        assert_eq!(file_icon_name("unknown.xyz"), "_file");
        assert_eq!(file_icon_name("Makefile"), "_file");
    }

    #[test]
    fn the_size_reaches_the_icon() {
        assert_eq!(file_icon("main.rs", 12).size, 12);
        assert_eq!(file_icon("main.rs", 12).name, "rust");
    }
}

#[cfg(test)]
mod file_icons_depth_tests {
    use super::*;

    #[test]
    fn the_span_carries_both_flavour_urls_and_the_default_size() {
        let icon = file_icon("main.rs", FILE_ICON_DEFAULT_SIZE as u32);
        assert_eq!(
            icon.light_url,
            "url(/icons/catppuccin/latte/rust.svg)"
        );
        assert_eq!(icon.dark_url, "url(/icons/catppuccin/mocha/rust.svg)");
        assert_eq!(CATPPUCCIN_ICON_LIGHT_VAR, "--catppuccin-icon-light");
        assert_eq!(CATPPUCCIN_ICON_DARK_VAR, "--catppuccin-icon-dark");
        assert_eq!(CATPPUCCIN_ICON_CLASS, "catppuccin-file-icon");
        assert!(CATPPUCCIN_ICON_ARIA_HIDDEN);
    }

    #[test]
    fn folder_defaults_to_closed_and_generic_is_under_file() {
        assert_eq!(folder_icon(14, false).name, "_folder");
        assert_eq!(folder_icon(14, true).name, "_folder_open");
        assert_eq!(folder_icon(14, true).light_url, "url(/icons/catppuccin/latte/_folder_open.svg)");
        assert_eq!(generic_file_icon(14).name, "_file");
        assert_eq!(generic_file_icon(14).dark_url, "url(/icons/catppuccin/mocha/_file.svg)");
    }

    #[test]
    fn special_names_are_checked_after_lowercasing_in_file_icon() {
        assert_eq!(file_icon_name("PACKAGE-LOCK.JSON"), "npm-lock");
        assert_eq!(file_icon_name("Dockerfile"), "docker");
        assert_eq!(file_icon_name(".ENV.local"), "env");
        assert_eq!(file_icon_name("tsconfig.json"), "json");
        assert_eq!(file_icon_name("next.config.MJS"), "next");
        assert_eq!(file_icon_name("my.config.ts"), "config");
        assert_eq!(file_icon_name("README"), "_file");
    }

    #[test]
    fn every_extension_entry_maps_to_a_known_catppuccin_name() {
        for (ext, icon) in EXTENSION_ICONS {
            assert_eq!(extension_icon(ext), Some(icon));
            assert!(catppuccin_icon(icon, 14).light_url.contains(&format!("/{icon}.svg")));
        }
    }
}
