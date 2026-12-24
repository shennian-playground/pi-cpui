//! Translated from pi-web lib/npm-source.ts.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedNpmSource {
    pub name: String,
    pub spec: String,
    pub version: Option<String>,
}

/// `parseNpmSource`: `npm:@scope/pkg@1.2.3` -> name, spec and version.
pub fn parse_npm_source(source: &str) -> Option<ParsedNpmSource> {
    let rest = source.strip_prefix("npm:")?;
    let spec = rest.trim().to_string();
    // `^(@?[^@]+(?:\/[^@]+)?)(?:@(.+))?$`: a scoped name keeps its first `@`,
    // the version follows the next one.
    let version_at = if spec.starts_with('@') {
        spec[1..].find('@').map(|index| index + 1)
    } else {
        spec.find('@')
    };
    match version_at {
        Some(index) => {
            let name = &spec[..index];
            let version = &spec[index + 1..];
            if name.is_empty() || version.is_empty() {
                return Some(ParsedNpmSource { name: spec.clone(), spec, version: None });
            }
            Some(ParsedNpmSource { name: name.to_string(), spec, version: Some(version.to_string()) })
        }
        None => Some(ParsedNpmSource { name: spec.clone(), spec, version: None }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scoped_and_plain_specs() {
        assert_eq!(
            parse_npm_source("npm:@scope/pkg@1.2.3"),
            Some(ParsedNpmSource { name: "@scope/pkg".into(), spec: "@scope/pkg@1.2.3".into(), version: Some("1.2.3".into()) })
        );
        assert_eq!(
            parse_npm_source("npm:pkg@next"),
            Some(ParsedNpmSource { name: "pkg".into(), spec: "pkg@next".into(), version: Some("next".into()) })
        );
        assert_eq!(
            parse_npm_source("npm:pkg"),
            Some(ParsedNpmSource { name: "pkg".into(), spec: "pkg".into(), version: None })
        );
        assert_eq!(
            parse_npm_source("npm: @scope/pkg ").unwrap().name,
            "@scope/pkg"
        );
    }

    #[test]
    fn non_npm_sources_are_undefined() {
        assert_eq!(parse_npm_source("git:https://x"), None);
        assert_eq!(parse_npm_source(""), None);
        assert_eq!(parse_npm_source("pkg"), None);
    }

    #[test]
    fn malformed_trailing_at_falls_back_to_the_name() {
        assert_eq!(
            parse_npm_source("npm:pkg@"),
            Some(ParsedNpmSource { name: "pkg@".into(), spec: "pkg@".into(), version: None })
        );
    }
}
