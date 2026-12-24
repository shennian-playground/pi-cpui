//! Translated from pi-web `lib/mcp-config-values.ts`: which values of an `mcp.json` entry
//! pi resolves before it connects, and the `PI_WEB_PASSWORD` rule over them.
//!
//! Client-safe, with no runtime imports: the add pane previews and pre-blocks with the same
//! walk the server-side reader, the transport and the routes use, so a change to which
//! fields pi resolves is made once.

pub const MODULE: &str = "lib/mcp-config-values.ts";

pub const WEB_PASSWORD_VARIABLE: &str = "PI_WEB_PASSWORD";

/// A JSON value as the SDK's config files hold it. `Undefined` stands for a missing key.
#[derive(Clone, Debug, PartialEq)]
pub enum ConfigValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<ConfigValue>),
    Object(Vec<(String, ConfigValue)>),
}

impl ConfigValue {
    pub fn object<K: Into<String>>(entries: Vec<(K, ConfigValue)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn get(&self, key: &str) -> Option<&ConfigValue> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some_and(|value| *value != Self::Undefined)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// `isRecord()`: an object, not an array.
    pub fn as_object(&self) -> Option<&[(String, ConfigValue)]> {
        match self {
            Self::Object(entries) => Some(entries),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut ConfigValue> {
        match self {
            Self::Object(entries) => entries
                .iter_mut()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// Sets an own enumerable property, as `JSON.parse` does, so `__proto__` is a key like any
    /// other; a key that is there keeps its position, a new one is appended last.
    pub fn set_key(&mut self, key: &str, value: ConfigValue) {
        if let Self::Object(entries) = self {
            match entries.iter_mut().find(|(name, _)| name == key) {
                Some((_, current)) => *current = value,
                None => entries.push((key.to_string(), value)),
            }
        }
    }

    /// `delete entry[key]`.
    pub fn remove_key(&mut self, key: &str) -> bool {
        if let Self::Object(entries) = self {
            let before = entries.len();
            entries.retain(|(name, _)| name != key);
            return entries.len() != before;
        }
        false
    }

    /// `Object.entries()`: a record's own entries, in order.
    pub fn entries(&self) -> Vec<(String, ConfigValue)> {
        match self {
            Self::Object(entries) => entries.clone(),
            _ => Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigFieldKind {
    Env,
    Header,
    OauthClientSecret,
}

impl ConfigFieldKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Env => "env",
            Self::Header => "header",
            Self::OauthClientSecret => "oauth-client-secret",
        }
    }
}

/// `McpConfigFieldRef`: the field a value sits in; a header or env field carries its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigFieldRef {
    pub kind: ConfigFieldKind,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpResolvedConfigValue {
    pub kind: ConfigFieldKind,
    pub name: Option<String>,
    pub value: String,
}

impl McpResolvedConfigValue {
    pub fn field_ref(&self) -> McpConfigFieldRef {
        McpConfigFieldRef {
            kind: self.kind,
            name: self.name.clone(),
        }
    }
}

/// The SDK's value parsers `find_web_password_field()` needs; the browser passes its port
/// of them.
pub struct McpConfigValueParsers<'a> {
    pub is_command_config_value: &'a dyn Fn(&str) -> bool,
    pub get_config_value_env_var_names: &'a dyn Fn(&str) -> Vec<String>,
}

/// `stringEntries()`: a record's string-valued entries only.
pub fn string_entries(value: &ConfigValue) -> Vec<(String, String)> {
    match value {
        ConfigValue::Object(entries) => entries
            .iter()
            .filter_map(|(name, value)| match value {
                ConfigValue::String(text) => Some((name.clone(), text.clone())),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The values pi resolves in this process before it connects: `${NAME}`, `$NAME`, `!command`.
///
/// The SDK's transport resolves a stdio entry's `env`, and an HTTP entry's headers and
/// `oauth.clientSecret`, telling them apart by whether `url` is present. Anything else is
/// used as written. Accepts an entry the SDK has not validated: values that are not strings
/// are skipped.
pub fn resolved_config_values(config: &ConfigValue) -> Vec<McpResolvedConfigValue> {
    if config.as_object().is_none() {
        return Vec::new();
    }
    if !config.has("url") {
        return string_entries(config.get("env").unwrap_or(&ConfigValue::Undefined))
            .into_iter()
            .map(|(name, value)| McpResolvedConfigValue {
                kind: ConfigFieldKind::Env,
                name: Some(name),
                value,
            })
            .collect();
    }
    let mut values: Vec<McpResolvedConfigValue> =
        string_entries(config.get("headers").unwrap_or(&ConfigValue::Undefined))
            .into_iter()
            .map(|(name, value)| McpResolvedConfigValue {
                kind: ConfigFieldKind::Header,
                name: Some(name),
                value,
            })
            .collect();
    let client_secret = config
        .get("oauth")
        .filter(|oauth| oauth.as_object().is_some())
        .and_then(|oauth| oauth.get("clientSecret"));
    if let Some(ConfigValue::String(secret)) = client_secret {
        values.push(McpResolvedConfigValue {
            kind: ConfigFieldKind::OauthClientSecret,
            name: None,
            value: secret.clone(),
        });
    }
    values
}

/// The value of `config` that references `PI_WEB_PASSWORD`, or `None`.
///
/// Values resolve against this process's environment, which still holds the password, so
/// removing it from the server's environment is not enough. Names compare
/// case-insensitively, as Windows resolves them. A `!command` can read the variable without
/// a `$` reference, so any mention counts; the SDK still runs it with this process's whole
/// environment.
pub fn find_web_password_field(
    config: &ConfigValue,
    parsers: &McpConfigValueParsers<'_>,
) -> Option<McpConfigFieldRef> {
    for resolved in resolved_config_values(config) {
        let references = if (parsers.is_command_config_value)(&resolved.value) {
            resolved
                .value
                .to_uppercase()
                .contains(WEB_PASSWORD_VARIABLE)
        } else {
            (parsers.get_config_value_env_var_names)(&resolved.value)
                .iter()
                .any(|name| name.to_uppercase() == WEB_PASSWORD_VARIABLE)
        };
        if references {
            return Some(resolved.field_ref());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsers() -> McpConfigValueParsers<'static> {
        McpConfigValueParsers {
            is_command_config_value: &|value| value.starts_with('!'),
            get_config_value_env_var_names: &|value| {
                let mut names = Vec::new();
                let mut chars = value.chars().peekable();
                while let Some(character) = chars.next() {
                    if character != '$' {
                        continue;
                    }
                    match chars.peek() {
                        Some('{') => {
                            chars.next();
                            let mut name = String::new();
                            for next in chars.by_ref() {
                                if next == '}' {
                                    break;
                                }
                                name.push(next);
                            }
                            names.push(name);
                        }
                        Some('$') | Some('!') => {
                            chars.next();
                        }
                        _ => {
                            let mut name = String::new();
                            while let Some(next) = chars.peek() {
                                if next.is_ascii_alphanumeric() || *next == '_' {
                                    name.push(*next);
                                    chars.next();
                                } else {
                                    break;
                                }
                            }
                            if !name.is_empty() {
                                names.push(name);
                            }
                        }
                    }
                }
                names
            },
        }
    }

    fn entry(entries: Vec<(String, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    #[test]
    fn a_stdio_entry_resolves_its_env_only() {
        let config = entry(vec![
            (
                "env".to_string(),
                ConfigValue::object(vec![
                    ("TOKEN", ConfigValue::String("${TOKEN}".to_string())),
                    ("NUM", ConfigValue::Number(1.0)),
                ]),
            ),
            (
                "headers".to_string(),
                ConfigValue::object(vec![("X", ConfigValue::String("v".to_string()))]),
            ),
        ]);
        let values = resolved_config_values(&config);
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].kind, ConfigFieldKind::Env);
        assert_eq!(values[0].name.as_deref(), Some("TOKEN"));
        assert_eq!(values[0].value, "${TOKEN}");
        assert_eq!(ConfigFieldKind::Env.as_str(), "env");
        assert_eq!(ConfigFieldKind::Header.as_str(), "header");
        assert_eq!(
            ConfigFieldKind::OauthClientSecret.as_str(),
            "oauth-client-secret"
        );
    }

    #[test]
    fn an_http_entry_resolves_headers_and_the_client_secret() {
        let config = entry(vec![
            (
                "url".to_string(),
                ConfigValue::String("https://x".to_string()),
            ),
            (
                "headers".to_string(),
                ConfigValue::object(vec![(
                    "Authorization",
                    ConfigValue::String("!vault get x".to_string()),
                )]),
            ),
            (
                "oauth".to_string(),
                ConfigValue::object(vec![(
                    "clientSecret",
                    ConfigValue::String("${SECRET}".to_string()),
                )]),
            ),
        ]);
        let values = resolved_config_values(&config);
        assert_eq!(values.len(), 2);
        assert_eq!(values[0].kind, ConfigFieldKind::Header);
        assert_eq!(values[0].name.as_deref(), Some("Authorization"));
        assert_eq!(values[1].kind, ConfigFieldKind::OauthClientSecret);
        assert_eq!(values[1].name, None);
        assert_eq!(
            values[1].field_ref(),
            McpConfigFieldRef {
                kind: ConfigFieldKind::OauthClientSecret,
                name: None
            }
        );
    }

    #[test]
    fn anything_but_an_object_resolves_to_nothing() {
        assert!(resolved_config_values(&ConfigValue::Null).is_empty());
        assert!(resolved_config_values(&ConfigValue::Array(Vec::new())).is_empty());
        assert!(resolved_config_values(&entry(vec![])).is_empty());
    }

    #[test]
    fn the_password_is_found_by_reference_or_by_mention() {
        let parsers = parsers();
        let by_reference = entry(vec![
            (
                "url".to_string(),
                ConfigValue::String("https://x".to_string()),
            ),
            (
                "headers".to_string(),
                ConfigValue::object(vec![(
                    "X-Key",
                    ConfigValue::String("${pi_web_password}".to_string()),
                )]),
            ),
        ]);
        assert_eq!(
            find_web_password_field(&by_reference, &parsers),
            Some(McpConfigFieldRef {
                kind: ConfigFieldKind::Header,
                name: Some("X-Key".to_string())
            })
        );

        let by_command = entry(vec![(
            "env".to_string(),
            ConfigValue::object(vec![(
                "KEY",
                ConfigValue::String("!printenv pi_web_password".to_string()),
            )]),
        )]);
        assert!(find_web_password_field(&by_command, &parsers).is_some());

        let other = entry(vec![(
            "env".to_string(),
            ConfigValue::object(vec![("KEY", ConfigValue::String("${OTHER}".to_string()))]),
        )]);
        assert_eq!(find_web_password_field(&other, &parsers), None);
        assert_eq!(WEB_PASSWORD_VARIABLE, "PI_WEB_PASSWORD");
        assert_eq!(MODULE, "lib/mcp-config-values.ts");
    }

    #[test]
    fn a_field_ref_keeps_the_name_it_has() {
        let config = entry(vec![(
            "env".to_string(),
            ConfigValue::object(vec![("A", ConfigValue::String("v".to_string()))]),
        )]);
        let values = resolved_config_values(&config);
        assert_eq!(
            string_entries(&config),
            Vec::new(),
            "env is not an entry list of strings"
        );
        assert_eq!(
            string_entries(config.get("env").unwrap()),
            vec![("A".to_string(), "v".to_string())]
        );
        assert_eq!(values[0].field_ref().name.as_deref(), Some("A"));
    }
}
