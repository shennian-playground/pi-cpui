//! Translated from pi-web app/api/skills/search/route.ts.
//!
//! POST /api/skills/search queries skills.sh, falling back to
//! `npx skills find` when the API fails. The HTTP and npx calls are
//! integration work; the limit clamp, install formatting, and output parsing
//! are translated below.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/skills/search/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SKILLS_SEARCH_DYNAMIC: &str = "force-dynamic";

/// The limit bounds.
pub const SKILLS_SEARCH_DEFAULT_LIMIT: u32 = 50;
pub const SKILLS_SEARCH_MIN_LIMIT: u32 = 1;
pub const SKILLS_SEARCH_MAX_LIMIT: u32 = 50;

/// `process.env.SKILLS_API_URL || "https://skills.sh"`.
pub const SKILLS_SEARCH_API_FALLBACK: &str = "https://skills.sh";

/// The fallback npx timeout and refusal.
pub const SKILLS_SEARCH_TIMEOUT_MS: u64 = 20_000;
pub const SKILLS_SEARCH_QUERY_REQUIRED: &str = "query required";
pub const SKILLS_SEARCH_BAD_REQUEST: u16 = 400;
pub const SKILLS_SEARCH_ERROR_STATUS: u16 = 500;

/// `parseLimit(value)`: a finite number, floored then clamped to 1..=50.
pub fn skills_search_limit(value: Option<f64>) -> u32 {
    match value {
        Some(value) if value.is_finite() => {
            (value.floor() as i64).clamp(
                SKILLS_SEARCH_MIN_LIMIT as i64,
                SKILLS_SEARCH_MAX_LIMIT as i64,
            ) as u32
        }
        _ => SKILLS_SEARCH_DEFAULT_LIMIT,
    }
}

/// `(count / unit).toFixed(1)` with JavaScript's half-away-from-zero tie
/// rounding, then a trailing `.0` removed.
pub fn compact_installs(count: u64, unit: u64) -> String {
    let scaled = (count as f64 / unit as f64) * 10.0;
    let rounded = (scaled + 0.5).floor() as i64;
    let text = format!("{}.{}", rounded / 10, (rounded % 10).abs());
    text.strip_suffix(".0").unwrap_or(&text).to_string()
}

/// `formatInstalls(count)`: 999,950 rounds to 1000K, which reads as 1M.
pub fn format_installs(count: Option<u64>) -> String {
    let Some(count) = count else {
        return String::new();
    };
    if count == 0 {
        return String::new();
    }
    let thousands = compact_installs(count, 1_000);
    if count >= 1_000_000 || thousands == "1000" {
        return format!("{}M installs", compact_installs(count, 1_000_000));
    }
    if count >= 1_000 {
        return format!("{thousands}K installs");
    }
    format!("{count} install{}", if count == 1 { "" } else { "s" })
}

/// `parseInstallCount(installs)` — the number before K/M/B, or 0.
pub fn parse_install_count(installs: &str) -> f64 {
    let trimmed = installs.trim();
    let without_installs = trimmed
        .strip_suffix(" installs")
        .or_else(|| trimmed.strip_suffix(" install"))
        .unwrap_or(trimmed)
        .trim();
    let (number, multiplier) = match without_installs.chars().last() {
        Some('B') => (&without_installs[..without_installs.len() - 1], 1_000_000_000.0),
        Some('M') => (&without_installs[..without_installs.len() - 1], 1_000_000.0),
        Some('K') => (&without_installs[..without_installs.len() - 1], 1_000.0),
        _ => (without_installs, 1.0),
    };
    number
        .trim()
        .parse::<f64>()
        .map(|value| value * multiplier)
        .unwrap_or(0.0)
}

fn valid_package_token(token: &str) -> bool {
    let Some((owner, rest)) = token.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && !rest.is_empty()
        && owner
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, '.' | '-' | '_'))
        && rest
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, '.' | '-' | '_' | '@' | ':'))
}

/// One parsed API result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSearchResult {
    pub package: String,
    pub installs: String,
    pub url: String,
}

/// The package-and-installs line:
/// `owner/repo@skill  NNK installs`.
pub fn parse_package_line(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if !line.ends_with(" installs") {
        return None;
    }
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() != 3 {
        return None;
    }
    if !valid_package_token(tokens[0]) {
        return None;
    }
    let count = tokens[1];
    let number = count.trim_end_matches(['K', 'M', 'B']);
    if number.is_empty()
        || !number
            .chars()
            .all(|ch| ch.is_ascii_digit() || ch == '.' || ch == ',')
    {
        return None;
    }
    Some((tokens[0].to_string(), format!("{} installs", tokens[1])))
}

/// `parseSearchOutput(raw)` after ANSI stripping: package lines and the
/// `└ https://...` line below each.
pub fn parse_search_output(raw: &str) -> Vec<SkillSearchResult> {
    let lines: Vec<&str> = raw.split('\n').collect();
    let mut results = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some((package, installs)) = parse_package_line(line) else {
            continue;
        };
        let url_line = lines
            .get(index + 1)
            .map(|line| line.trim())
            .map(|line| line.strip_prefix('└').unwrap_or(line).trim())
            .unwrap_or("");
        results.push(SkillSearchResult {
            package,
            installs,
            url: if url_line.starts_with("https://") {
                url_line.to_string()
            } else {
                String::new()
            },
        });
    }
    results
}

/// The API JSON row projection.
pub fn api_search_result(
    name: Option<&str>,
    source: Option<&str>,
    slug: Option<&str>,
    installs: Option<u64>,
    api_base: &str,
) -> Option<SkillSearchResult> {
    let name = name.map(str::trim).filter(|value| !value.is_empty())?;
    let source = source.map(str::trim).filter(|value| !value.is_empty());
    let slug = slug.map(str::trim).filter(|value| !value.is_empty());
    if source.is_none() && slug.is_none() {
        return None;
    }
    Some(SkillSearchResult {
        package: format!("{}@{}", source.or(slug).unwrap_or(""), name),
        installs: format_installs(installs),
        url: slug
            .map(|slug| format!("{api_base}/{slug}"))
            .unwrap_or_default(),
    })
}

/// Sort order: higher install counts first (`parseInstallCount(b) - ...`).
pub fn sort_search_results(results: &mut [SkillSearchResult]) {
    results.sort_by(|a, b| {
        parse_install_count(&b.installs)
            .partial_cmp(&parse_install_count(&a.installs))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

// TODO(untranslated): stripAnsi (lib/ansi.ts), fetch to
// `${SKILLS_API_BASE}/api/search`, runNpx (lib/npx.ts), Request.json(),
// process.env, and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn limit_rules_match_source() {
        assert_eq!(skills_search_limit(None), 50);
        assert_eq!(skills_search_limit(Some(0.0)), 1);
        assert_eq!(skills_search_limit(Some(99.9)), 50);
        assert_eq!(skills_search_limit(Some(12.9)), 12);
        assert_eq!(skills_search_limit(Some(f64::NAN)), 50);
        assert_eq!(skills_search_limit(Some(f64::INFINITY)), 50);
    }

    #[test]
    fn install_formatting_matches_source() {
        assert_eq!(format_installs(None), "");
        assert_eq!(format_installs(Some(0)), "");
        assert_eq!(format_installs(Some(1)), "1 install");
        assert_eq!(format_installs(Some(2)), "2 installs");
        assert_eq!(format_installs(Some(999)), "999 installs");
        assert_eq!(format_installs(Some(1_000)), "1K installs");
        assert_eq!(format_installs(Some(1_500)), "1.5K installs");
        assert_eq!(format_installs(Some(999_950)), "1M installs");
        assert_eq!(format_installs(Some(1_200_000)), "1.2M installs");
        assert_eq!(compact_installs(1_000, 1_000), "1");
        assert_eq!(compact_installs(1_250, 1_000), "1.3");
        assert_eq!(parse_install_count("1.5K installs"), 1_500.0);
        assert_eq!(parse_install_count("2M installs"), 2_000_000.0);
        assert_eq!(parse_install_count("3 install"), 3.0);
        assert_eq!(parse_install_count("nope"), 0.0);
    }

    #[test]
    fn output_parsing_matches_source() {
        let raw = "owner/repo@skill  12.5K installs\n└ https://skills.sh/x\nother\n";
        let results = parse_search_output(raw);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].package, "owner/repo@skill");
        assert_eq!(results[0].installs, "12.5K installs");
        assert_eq!(results[0].url, "https://skills.sh/x");
        assert_eq!(
            parse_package_line("owner/repo@skill  12 installs"),
            Some(("owner/repo@skill".into(), "12 installs".into()))
        );
        assert_eq!(parse_package_line("not a package"), None);
        let api = api_search_result(
            Some(" skill "),
            Some(" owner/repo "),
            Some("owner/repo/skill"),
            Some(1_500),
            "https://skills.sh",
        )
        .unwrap();
        assert_eq!(api.package, "owner/repo@skill");
        assert_eq!(api.installs, "1.5K installs");
        assert_eq!(api.url, "https://skills.sh/owner/repo/skill");
        assert!(api_search_result(Some(""), None, None, None, "").is_none());
        assert!(api_search_result(Some("skill"), None, None, None, "").is_none());
        let mut results = vec![
            SkillSearchResult {
                package: "a".into(),
                installs: "1 install".into(),
                url: String::new(),
            },
            SkillSearchResult {
                package: "b".into(),
                installs: "2K installs".into(),
                url: String::new(),
            },
        ];
        sort_search_results(&mut results);
        assert_eq!(results[0].package, "b");
        assert_eq!(SKILLS_SEARCH_DYNAMIC, "force-dynamic");
        assert_eq!(SKILLS_SEARCH_TIMEOUT_MS, 20_000);
        assert_eq!(SKILLS_SEARCH_QUERY_REQUIRED, "query required");
        assert_eq!(SKILLS_SEARCH_API_FALLBACK, "https://skills.sh");
    }
}
