//! Translated from pi-web
//! app/api/skills/search/route.ts
//! (route core).
//!
//! POST /api/skills/search —
//! search the skills registry
//! through skills.sh, falling
//! back to `npx skills find`
//! when the API fails.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/search/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_SEARCH_DYNAMIC: &str = "force-dynamic";

/// `const SEARCH_API_BASE =
/// process.env.SKILLS_API_URL
/// || "https://skills.sh"`.
pub const SKILLS_SEARCH_API_DEFAULT: &str = "https://skills.sh";
pub const SKILLS_SEARCH_API_ENV: &str = "SKILLS_API_URL";

/// The limit bounds.
pub const SKILLS_SEARCH_DEFAULT_LIMIT: u32 = 50;
pub const SKILLS_SEARCH_MIN_LIMIT: u32 = 1;
pub const SKILLS_SEARCH_MAX_LIMIT: u32 = 50;

/// The npx timeout.
pub const SKILLS_SEARCH_NPX_TIMEOUT_MS: u64 = 20_000;

/// The error bodies.
pub const SKILLS_SEARCH_QUERY_REQUIRED: &str = "query required";

/// `process.env.SKILLS_API_URL
/// || "https://skills.sh"`.
pub fn search_api_base(env_value: Option<&str>) -> String {
    env_value
        .filter(|value| !value.is_empty())
        .unwrap_or(SKILLS_SEARCH_API_DEFAULT)
        .to_string()
}

/// `parseLimit`: a number,
/// finite, floored, clamped to
/// [1, 50], default 50.
pub fn parse_limit(value: Option<f64>) -> u32 {
    let num = match value {
        Some(num) if num.is_finite() => num,
        _ => return SKILLS_SEARCH_DEFAULT_LIMIT,
    };
    let floored = num.floor();
    if floored < SKILLS_SEARCH_MIN_LIMIT as f64 {
        SKILLS_SEARCH_MIN_LIMIT
    } else if floored > SKILLS_SEARCH_MAX_LIMIT as f64 {
        SKILLS_SEARCH_MAX_LIMIT
    } else {
        floored as u32
    }
}

/// `(count / unit).toFixed(1)
/// .replace(/\.0$/, "")`.
pub fn compact_installs(count: f64, unit: f64) -> String {
    let fixed = format!("{:.1}", count / unit);
    fixed.strip_suffix(".0").unwrap_or(&fixed).to_string()
}

/// `formatInstalls(count)`: empty
/// for a missing or non-positive
/// count; unit follows the
/// rounding — 999,950 rounds
/// to 1000K, which reads as 1M.
pub fn format_installs(count: Option<i64>) -> String {
    let count = match count {
        Some(count) if count > 0 => count,
        _ => return String::new(),
    };
    let thousands = compact_installs(count as f64, 1_000.0);
    if count >= 1_000_000 || thousands == "1000" {
        return format!("{}M installs", compact_installs(count as f64, 1_000_000.0));
    }
    if count >= 1_000 {
        return format!("{}K installs", thousands);
    }
    format!("{} install{}", count, if count == 1 { "" } else { "s" })
}

/// `parseInstallCount(installs)`:
/// `^([\d.]+)([KMB])?\s+installs?$`
/// → value × multiplier.
pub fn parse_install_count(installs: &str) -> f64 {
    let trimmed = installs.trim();
    let mut rest = trimmed;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    if digits.is_empty() {
        return 0.0;
    }
    rest = &rest[digits.len()..];
    let mut multiplier = 1.0;
    if let Some(first) = rest.chars().next() {
        if matches!(first, 'K' | 'M' | 'B') {
            multiplier = match first {
                'B' => 1_000_000_000.0,
                'M' => 1_000_000.0,
                'K' => 1_000.0,
                _ => 1.0,
            };
            rest = &rest[1..];
        }
    }
    let rest = rest.trim_start();
    if !(rest == "install" || rest == "installs") {
        return 0.0;
    }
    let value = match digits.parse::<f64>() {
        Ok(value) if value.is_finite() => value,
        _ => return 0.0,
    };
    value * multiplier
}

/// One parsed `npx skills
/// find` result line: the
/// package and its install
/// count, plus the URL line
/// that follows (`└ https://…`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSearchResult {
    pub package: String,
    pub installs: String,
    pub url: String,
}

/// The package-line regex's
/// fields:
/// `^([\w.\-]+\/[\w.\-@:]+)\s+
/// ([\d.,]+[KMB]?\s+installs)$`.
pub fn parse_package_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let package = parts.next()?;
    let installs = parts.next()?.trim();
    let installs = installs.split_whitespace().collect::<Vec<_>>();
    if installs.len() != 2 {
        return None;
    }
    let count = installs[0];
    if installs[1] != "installs" {
        return None;
    }
    let units: String = count
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    if units.is_empty() {
        return None;
    }
    let suffix = &count[units.len()..];
    if suffix.len() > 1 || suffix.chars().any(|c| !matches!(c, 'K' | 'M' | 'B')) {
        return None;
    }
    let (owner, rest) = package.split_once('/')?;
    if owner.is_empty() || rest.is_empty() {
        return None;
    }
    if owner.chars().any(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')) {
        return None;
    }
    if rest.chars().any(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' || c == '@' || c == ':')) {
        return None;
    }
    Some((package.to_string(), format!("{} {}", count, installs[1])))
}

/// `parseSearchOutput`:
/// ansi-stripped lines; a
/// package line takes the next
/// line's `└ `-stripped URL
/// when it starts with
/// `https://`.
pub fn parse_search_output(lines: &[String]) -> Vec<SkillSearchResult> {
    let mut results = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some((package, installs)) = parse_package_line(&lines[i]) {
            let url = lines
                .get(i + 1)
                .map(|line| {
                    let trimmed = line.trim();
                    trimmed.strip_prefix("└").map(|rest| rest.trim()).unwrap_or(trimmed).to_string()
                })
                .filter(|line| line.starts_with("https://"))
                .unwrap_or_default();
            results.push(SkillSearchResult { package, installs, url });
        }
        i += 1;
    }
    results
}

/// `searchSkillsApi`'s URL:
/// `${SEARCH_API_BASE}/api/search?q=${encodeURIComponent(query)}&limit=${limit}`.
/// The percent-encoding of
/// JS `encodeURIComponent` is
/// left to the runtime; the
/// query here is kept as given.
pub fn search_api_url(base: &str, query: &str, limit: u32) -> String {
    format!("{}/api/search?q={}&limit={}", base, query, limit)
}

/// `const pkg =
/// `${source || slug}@${name}``
/// — None when the name is
/// blank or both source and
/// slug are blank.
pub fn api_skill_package(
    name: Option<&str>,
    source: Option<&str>,
    slug: Option<&str>,
) -> Option<String> {
    let name = name.map(|name| name.trim()).filter(|name| !name.is_empty())?;
    let source = source.map(|source| source.trim()).filter(|source| !source.is_empty());
    let slug = slug.map(|slug| slug.trim()).filter(|slug| !slug.is_empty());
    if source.is_none() && slug.is_none() {
        return None;
    }
    Some(format!("{}@{}", source.or(slug).unwrap_or(""), name))
}

/// The API skill URL:
/// `slug ? `${SEARCH_API_BASE}/${slug}` : ""`.
pub fn api_skill_url(base: &str, slug: Option<&str>) -> String {
    match slug.map(|slug| slug.trim()).filter(|slug| !slug.is_empty()) {
        Some(slug) => format!("{}/{}", base, slug),
        None => String::new(),
    }
}

/// The API results sort:
/// `parseInstallCount(b) -
/// parseInstallCount(a)`.
pub fn sort_by_installs(results: &mut [SkillSearchResult]) {
    results.sort_by(|a, b| {
        parse_install_count(&b.installs)
            .partial_cmp(&parse_install_count(&a.installs))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/// The POST flow, in source
/// order: QueryRequired (400),
/// ApiResults, NpxResults,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillsSearchDecision {
    QueryRequired,
    ApiResults,
    NpxResults,
    Failed,
}

pub fn skills_search_decision(
    query_present: bool,
    api_ok: bool,
    npx_ok: bool,
    npx_results_nonempty: bool,
) -> SkillsSearchDecision {
    if !query_present {
        return SkillsSearchDecision::QueryRequired;
    }
    if api_ok {
        return SkillsSearchDecision::ApiResults;
    }
    if npx_ok {
        SkillsSearchDecision::NpxResults
    } else if npx_results_nonempty {
        SkillsSearchDecision::NpxResults
    } else {
        SkillsSearchDecision::Failed
    }
}

// TODO(untranslated): stripAnsi
// (lib/ansi.ts), runNpx (lib/npx.ts),
// fetch/encodeURIComponent,
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn limits() {
        assert_eq!(parse_limit(None), 50);
        assert_eq!(parse_limit(Some(f64::NAN)), 50);
        assert_eq!(parse_limit(Some(-5.0)), 1);
        assert_eq!(parse_limit(Some(0.0)), 1);
        assert_eq!(parse_limit(Some(12.9)), 12);
        assert_eq!(parse_limit(Some(500.0)), 50);
    }
    #[test]
    fn install_formatting() {
        assert_eq!(format_installs(None), "");
        assert_eq!(format_installs(Some(0)), "");
        assert_eq!(format_installs(Some(-1)), "");
        assert_eq!(format_installs(Some(1)), "1 install");
        assert_eq!(format_installs(Some(2)), "2 installs");
        assert_eq!(format_installs(Some(1_500)), "1.5K installs");
        assert_eq!(format_installs(Some(999_950)), "1M installs");
        assert_eq!(format_installs(Some(2_000_000)), "2M installs");
        assert_eq!(compact_installs(1_000.0, 1_000.0), "1");
        assert_eq!(parse_install_count("1.5K installs"), 1_500.0);
        assert_eq!(parse_install_count("2M installs"), 2_000_000.0);
        assert_eq!(parse_install_count("3B installs"), 3_000_000_000.0);
        assert_eq!(parse_install_count("7 installs"), 7.0);
        assert_eq!(parse_install_count("7 install"), 7.0);
        assert_eq!(parse_install_count("nope"), 0.0);
    }
    #[test]
    fn package_line_and_output() {
        assert_eq!(
            parse_package_line("owner/repo@skill  12K installs"),
            Some(("owner/repo@skill".to_string(), "12K installs".to_string()))
        );
        assert!(parse_package_line("owner/repo 12K installs").is_some());
        assert_eq!(parse_package_line("owner/repo 500 installs"), Some(("owner/repo".to_string(), "500 installs".to_string())));
        assert_eq!(parse_package_line("bad  12K installs"), None);
        assert_eq!(parse_package_line("owner/repo  12K nope"), None);
        let lines = vec![
            "owner/repo@skill  12K installs".to_string(),
            "└ https://skills.sh/owner/repo/skill".to_string(),
            "other/repo@two  500 installs".to_string(),
        ];
        let results = parse_search_output(&lines);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].package, "owner/repo@skill");
        assert_eq!(results[0].url, "https://skills.sh/owner/repo/skill");
        assert_eq!(results[1].url, "");
    }
    #[test]
    fn api_helpers() {
        assert_eq!(search_api_base(None), "https://skills.sh");
        assert_eq!(search_api_base(Some("")), "https://skills.sh");
        assert_eq!(search_api_base(Some("https://x")), "https://x");
        assert_eq!(search_api_url("https://x", "q", 10), "https://x/api/search?q=q&limit=10");
        assert_eq!(api_skill_package(Some(" n "), Some(" s "), None), Some("s@n".to_string()));
        assert_eq!(api_skill_package(Some("n"), None, Some("slug")), Some("slug@n".to_string()));
        assert_eq!(api_skill_package(Some(" "), Some("s"), None), None);
        assert_eq!(api_skill_package(Some("n"), None, None), None);
        assert_eq!(api_skill_url("https://x", Some("slug")), "https://x/slug");
        assert_eq!(api_skill_url("https://x", None), "");
        let mut results = vec![
            SkillSearchResult { package: "a".into(), installs: "5 installs".into(), url: String::new() },
            SkillSearchResult { package: "b".into(), installs: "2K installs".into(), url: String::new() },
        ];
        sort_by_installs(&mut results);
        assert_eq!(results[0].package, "b");
    }
    #[test]
    fn decision_and_constants() {
        assert_eq!(skills_search_decision(false, true, true, true), SkillsSearchDecision::QueryRequired);
        assert_eq!(skills_search_decision(true, true, false, false), SkillsSearchDecision::ApiResults);
        assert_eq!(skills_search_decision(true, false, true, false), SkillsSearchDecision::NpxResults);
        assert_eq!(skills_search_decision(true, false, false, true), SkillsSearchDecision::NpxResults);
        assert_eq!(skills_search_decision(true, false, false, false), SkillsSearchDecision::Failed);
        assert_eq!(SKILLS_SEARCH_API_DEFAULT, "https://skills.sh");
        assert_eq!(SKILLS_SEARCH_API_ENV, "SKILLS_API_URL");
        assert_eq!(SKILLS_SEARCH_DEFAULT_LIMIT, 50);
        assert_eq!(SKILLS_SEARCH_MIN_LIMIT, 1);
        assert_eq!(SKILLS_SEARCH_MAX_LIMIT, 50);
        assert_eq!(SKILLS_SEARCH_NPX_TIMEOUT_MS, 20_000);
        assert_eq!(SKILLS_SEARCH_QUERY_REQUIRED, "query required");
        assert_eq!(SKILLS_SEARCH_DYNAMIC, "force-dynamic");
    }
}
