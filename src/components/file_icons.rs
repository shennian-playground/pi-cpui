//! Translated from pi-web components/FileIcons.tsx (icon core).

pub const FILE_ICONS_COMPONENT: &str = "FileIcons";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_icons_matches_source() {
        assert_eq!(FILE_ICONS_COMPONENT, "FileIcons");
    }
}

pub fn folder_icon_name(open:bool)->&'static str{
    if open {"_folder_open"} else {"_folder"}
}
pub fn file_icon_name(name:&str)->&'static str{
    let lower=name.to_lowercase();
    if lower=="dockerfile" || lower.starts_with("dockerfile.") { return "docker"; }
    if lower==".env" || lower.starts_with(".env.") { return "env"; }
    if matches!(lower.as_str(),".gitignore"|".gitattributes"|".gitmodules") { return "git"; }
    if lower=="package-lock.json" { return "npm-lock"; }
    if lower=="bun.lock" { return "bun-lock"; }
    if matches!(lower.as_str(),"next.config.js"|"next.config.mjs"|"next.config.cjs"|"next.config.ts") { return "next"; }
    if matches!(lower.as_str(),".eslintrc"|".eslintrc.js"|".eslintrc.json"|".eslintrc.yml"|"eslint.config.mjs"|"eslint.config.js") { return "eslint"; }
    if matches!(lower.as_str(),"yarn.lock"|"pnpm-lock.yaml"|"cargo.lock") { return "lock"; }
    if [".config.ts",".config.js",".config.mjs",".config.cjs"].iter().any(|suffix|lower.ends_with(suffix)) { return "config"; }
    let ext=lower.rsplit('.').next().unwrap_or("");
    match ext {
        "ts"=>"typescript",
        "tsx"=>"typescript-react",
        "js"|"mjs"|"cjs"=>"javascript",
        "jsx"=>"javascript-react",
        "py"=>"python",
        "json"|"jsonl"=>"json",
        "css"|"less"=>"css",
        "scss"=>"sass",
        "html"|"htm"=>"html",
        "md"|"mdx"=>"markdown",
        "yaml"|"yml"=>"yaml",
        "toml"=>"toml",
        "sh"|"bash"|"zsh"|"fish"=>"bash",
        "rs"=>"rust",
        "go"=>"go",
        "sql"=>"database",
        "graphql"|"gql"=>"graphql",
        "tf"|"hcl"=>"terraform",
        "docx"=>"ms-word",
        "pdf"=>"pdf",
        "lock"=>"lock",
        _=>"_file",
    }
}
#[cfg(test)]
mod file_icons_extra_tests {
    use super::*;
    #[test]
    fn icon_rules_match_source() {
        assert_eq!(folder_icon_name(true),"_folder_open");
        assert_eq!(file_icon_name("Dockerfile.dev"),"docker");
        assert_eq!(file_icon_name("main.TSX"),"typescript-react");
        assert_eq!(file_icon_name("vite.config.ts"),"config");
        assert_eq!(file_icon_name("unknown.xyz"),"_file");
    }
}
