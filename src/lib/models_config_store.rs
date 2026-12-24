//! Translated from pi-web `lib/models-config-store.ts`: reading and writing pi's `models.json`.

use crate::lib::jsonc::strip_json_comments;
use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_links::ParseJsonc;
use crate::lib::mcp_json_error::error_message;
use crate::lib::model_sampling_params::json_stringify_pretty;
use crate::lib::models_cache::invalidate_models_cache;

pub const MODULE: &str = "lib/models-config-store.ts";

/// `MODEL_COST_KEYS`.
pub const MODEL_COST_KEYS: [&str; 4] = ["input", "output", "cacheRead", "cacheWrite"];

/// `normalizeModelCost()`: a cost group with every key, or `None` when it is unusable (then the caller
/// drops it).
fn normalize_model_cost(value: &ConfigValue) -> Option<ConfigValue> {
    let entries = value.as_object()?;
    let provided: Vec<&str> = MODEL_COST_KEYS
        .iter()
        .copied()
        .filter(|key| {
            entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| !matches!(value, ConfigValue::Undefined))
                .unwrap_or(false)
        })
        .collect();
    if provided.is_empty() {
        return None;
    }
    let usable = provided.iter().all(|key| {
        matches!(
            entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            Some(ConfigValue::Number(number)) if number.is_finite()
        )
    });
    if !usable {
        return None;
    }
    let mut normalized: Vec<(String, ConfigValue)> = entries.to_vec();
    for key in MODEL_COST_KEYS {
        let value = entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
            // `value[key] ?? 0`
            .filter(|value| !matches!(value, ConfigValue::Undefined | ConfigValue::Null))
            .unwrap_or(ConfigValue::Number(0.0));
        match normalized.iter_mut().find(|(name, _)| name == key) {
            Some(slot) => slot.1 = value,
            None => normalized.push((key.to_string(), value)),
        }
    }
    Some(ConfigValue::Object(normalized))
}

/// A deep copy, `structuredClone()`.
fn clone_value(value: &ConfigValue) -> ConfigValue {
    value.clone()
}

fn with_entry(
    entries: Vec<(String, ConfigValue)>,
    key: &str,
    value: Option<ConfigValue>,
) -> Vec<(String, ConfigValue)> {
    let mut entries = entries;
    match value {
        Some(value) => match entries.iter_mut().find(|(name, _)| name == key) {
            Some(slot) => slot.1 = value,
            None => entries.push((key.to_string(), value)),
        },
        None => entries.retain(|(name, _)| name != key),
    }
    entries
}

/// Complete partial cost groups with zero; omit a cost group only when it is empty.
pub fn normalize_models_config_costs(data: &ConfigValue) -> ConfigValue {
    let mut normalized = clone_value(data);
    let Some(providers) = normalized.get("providers").cloned() else {
        return normalized;
    };
    if providers.as_object().is_none() {
        return normalized;
    }
    let mut providers = providers.entries();
    for index in 0..providers.len() {
        let provider = providers[index].1.clone();
        if provider.as_object().is_none() {
            continue;
        }
        let Some(ConfigValue::Array(models)) = provider.get("models").cloned() else {
            continue;
        };
        let mut models = models;
        for model in models.iter_mut() {
            if model.as_object().is_none() || model.get("cost").is_none() {
                continue;
            }
            let cost = model.get("cost").cloned().unwrap_or(ConfigValue::Undefined);
            let entries = model.entries();
            *model = ConfigValue::Object(match normalize_model_cost(&cost) {
                Some(cost) => with_entry(entries, "cost", Some(cost)),
                None => with_entry(entries, "cost", None),
            });
        }
        providers[index].1 = ConfigValue::Object(with_entry(
            provider.entries(),
            "models",
            Some(ConfigValue::Array(models)),
        ));
    }
    normalized = ConfigValue::Object(with_entry(
        normalized.entries(),
        "providers",
        Some(ConfigValue::Object(providers)),
    ));
    normalized
}

/// `isWrittenModel()`: the store drops models with a blank id before writing.
fn is_written_model(model: &ConfigValue) -> bool {
    if model.as_object().is_none() {
        return true;
    }
    match model.get("id") {
        Some(ConfigValue::String(id)) => !id.trim().is_empty(),
        _ => true,
    }
}

fn sanitize_models_config(data: &ConfigValue) -> ConfigValue {
    let Some(providers) = data.get("providers") else {
        return data.clone();
    };
    let Some(entries) = providers.as_object() else {
        return data.clone();
    };
    let mut kept = Vec::new();
    for (provider_id, provider) in entries {
        if provider.as_object().is_none() {
            kept.push((provider_id.clone(), provider.clone()));
            continue;
        }
        let Some(ConfigValue::Array(models)) = provider.get("models") else {
            kept.push((provider_id.clone(), provider.clone()));
            continue;
        };
        let models: Vec<ConfigValue> = models
            .iter()
            .filter(|model| is_written_model(model))
            .cloned()
            .collect();
        kept.push((
            provider_id.clone(),
            ConfigValue::Object(with_entry(
                provider.entries(),
                "models",
                Some(ConfigValue::Array(models)),
            )),
        ));
    }
    ConfigValue::Object(with_entry(
        data.entries(),
        "providers",
        Some(ConfigValue::Object(kept)),
    ))
}

/// `getModelsConfigPath()`: `models.json` in pi's agent directory.
pub fn get_models_config_path(agent_dir: &str) -> String {
    let separator = if agent_dir.ends_with('/') || agent_dir.is_empty() {
        ""
    } else {
        "/"
    };
    format!("{agent_dir}{separator}models.json")
}

/// The file operations `readModelsConfig()` and `writeModelsConfig()` need.
///
/// TODO(untranslated): `node:fs` (`existsSync`, `readFileSync`, `mkdirSync`, `lstatSync`,
/// `realpathSync`) and `writePrivateFileAtomicSync()` belong to the host; a caller supplies them.
pub trait ModelsConfigIo {
    fn exists(&self, path: &str) -> bool;
    fn read_text(&self, path: &str) -> Result<String, String>;
    fn write_text(&self, path: &str, text: &str) -> Result<(), String>;
    fn make_dir(&self, path: &str) -> Result<(), String>;
    /// `lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink()`.
    fn is_symbolic_link(&self, path: &str) -> bool;
    fn realpath(&self, path: &str) -> Result<String, String>;
    /// `dirname(path)`.
    fn dirname(&self, path: &str) -> String;
}

/// models.json exists but its contents cannot be used, so it must not be replaced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelsConfigReadError {
    pub message: String,
}

impl ModelsConfigReadError {
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_string(),
        }
    }
}

/// Reads models.json with the same leniency as pi's loader (BOM, `//` comments, trailing commas).
/// `strip_json_comments()` also drops block comments, which pi rejects, and returns pi's own result for
/// every file pi accepts. A file pi accepts must never read as empty here: the panel saves its whole
/// draft, so an empty read would delete every provider on the next save. Unusable contents throw
/// instead.
pub fn read_models_config(
    models_path: &str,
    io: &dyn ModelsConfigIo,
    parse: ParseJsonc<'_>,
) -> Result<ConfigValue, ModelsConfigReadError> {
    let empty = || ConfigValue::object(vec![("providers", ConfigValue::Object(Vec::new()))]);
    if !io.exists(models_path) {
        return Ok(empty());
    }
    let content = match io.read_text(models_path) {
        Ok(content) => content,
        Err(error) => {
            return Err(ModelsConfigReadError::new(&format!(
                "Failed to read {models_path}: {error}"
            )))
        }
    };
    // `.replace(/^\uFEFF/, "")`: a leading byte order mark.
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    if content.trim().is_empty() {
        return Ok(empty());
    }
    let parsed = match parse(&strip_json_comments(content)) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(ModelsConfigReadError::new(&format!(
                "Failed to read {models_path}: {}",
                error_message(&error)
            )))
        }
    };
    if parsed.as_object().is_none() {
        return Err(ModelsConfigReadError::new(&format!(
            "Failed to read {models_path}: expected a JSON object"
        )));
    }
    Ok(parsed)
}

/// `writeModelsConfig()`: the normalised and sanitised config, written through a symbolic link.
pub fn write_models_config(
    data: &ConfigValue,
    models_path: &str,
    io: &dyn ModelsConfigIo,
    parse: ParseJsonc<'_>,
) -> Result<(), ModelsConfigReadError> {
    // Refuse to replace a file this panel could not read: the draft being saved was not built from it,
    // so writing would silently discard its contents.
    let _ = read_models_config(models_path, io, parse)?;
    let dir = io.dirname(models_path);
    if !io.exists(&dir) {
        io.make_dir(&dir).map_err(|error| {
            ModelsConfigReadError::new(&format!("Failed to write {models_path}: {error}"))
        })?;
    }
    let normalized = normalize_models_config_costs(&sanitize_models_config(data));
    // models.json may be a symbolic link (a dotfiles setup). The atomic write renames a temp file over
    // the destination path, which would replace the link itself and leave its target holding the old
    // contents, so write through the resolved path instead. A dangling link is refused: the read guard
    // above reports it as missing, and replacing it would silently break the user's link.
    let mut write_path = models_path.to_string();
    if io.is_symbolic_link(models_path) {
        write_path = io.realpath(models_path).map_err(|_| {
            ModelsConfigReadError::new(&format!(
                "Failed to write {models_path}: dangling symbolic link"
            ))
        })?;
    }
    io.write_text(&write_path, &json_stringify_pretty(&normalized))
        .map_err(|error| {
            ModelsConfigReadError::new(&format!("Failed to write {models_path}: {error}"))
        })?;
    invalidate_models_cache();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn n(value: f64) -> ConfigValue {
        ConfigValue::Number(value)
    }

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    /// An in-memory file system: path → contents, plus the links and directories it holds.
    #[derive(Default)]
    struct MemoryIo {
        files: RefCell<Vec<(String, String)>>,
        links: RefCell<Vec<(String, String)>>,
        dirs: RefCell<Vec<String>>,
        fail_read: bool,
        fail_write: bool,
    }

    impl ModelsConfigIo for MemoryIo {
        fn exists(&self, path: &str) -> bool {
            // `existsSync` follows a symbolic link: a dangling one does not exist.
            let target = match self.links.borrow().iter().find(|(key, _)| key == path) {
                Some((_, target)) => target.clone(),
                None => path.to_string(),
            };
            self.files.borrow().iter().any(|(key, _)| *key == target)
                || self.dirs.borrow().iter().any(|dir| dir == path)
        }

        fn read_text(&self, path: &str) -> Result<String, String> {
            // `readFileSync` follows a symbolic link.
            let target = match self.links.borrow().iter().find(|(key, _)| key == path) {
                Some((_, target)) => target.clone(),
                None => path.to_string(),
            };
            if self.fail_read {
                return Err(format!("EACCES: permission denied, open '{path}'"));
            }
            match self.files.borrow().iter().find(|(key, _)| *key == target) {
                Some((_, text)) => Ok(text.clone()),
                None => Err(format!("ENOENT: no such file or directory, open '{path}'")),
            }
        }

        fn write_text(&self, path: &str, text: &str) -> Result<(), String> {
            if self.fail_write {
                return Err("EACCES: permission denied".to_string());
            }
            let mut files = self.files.borrow_mut();
            match files.iter_mut().find(|(key, _)| key == path) {
                Some(slot) => slot.1 = text.to_string(),
                None => files.push((path.to_string(), text.to_string())),
            }
            Ok(())
        }

        fn make_dir(&self, path: &str) -> Result<(), String> {
            self.dirs.borrow_mut().push(path.to_string());
            Ok(())
        }

        fn is_symbolic_link(&self, path: &str) -> bool {
            self.links.borrow().iter().any(|(key, _)| key == path)
        }

        fn realpath(&self, path: &str) -> Result<String, String> {
            match self.links.borrow().iter().find(|(key, _)| key == path) {
                Some((_, target)) if self.files.borrow().iter().any(|(key, _)| key == target) => {
                    Ok(target.clone())
                }
                Some((_, target)) => Err(format!("ENOENT: {target}")),
                None => Ok(path.to_string()),
            }
        }

        fn dirname(&self, path: &str) -> String {
            match path.rfind('/') {
                Some(0) => "/".to_string(),
                Some(index) => path[..index].to_string(),
                None => ".".to_string(),
            }
        }
    }

    /// A `parseJsonc` stand-in: the tests write objects of numbers, strings and `null`.
    fn parse(text: &str) -> Result<ConfigValue, String> {
        let mut chars = text.trim().chars().peekable();
        let value = parse_value(&mut chars)?;
        while chars
            .peek()
            .is_some_and(|character| character.is_whitespace())
        {
            chars.next();
        }
        if chars.peek().is_some() {
            return Err("Unexpected token in JSON".to_string());
        }
        Ok(value)
    }

    fn parse_value(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<ConfigValue, String> {
        skip_space(chars);
        match chars.peek().copied() {
            Some('{') => {
                chars.next();
                let mut entries: Vec<(String, ConfigValue)> = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some('}') => {
                            chars.next();
                            return Ok(ConfigValue::Object(entries));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        Some('"') => {
                            let key = parse_string(chars)?;
                            skip_space(chars);
                            if chars.next() != Some(':') {
                                return Err("Unexpected token in JSON".to_string());
                            }
                            let value = parse_value(chars)?;
                            match entries.iter_mut().find(|(name, _)| *name == key) {
                                Some(slot) => slot.1 = value,
                                None => entries.push((key, value)),
                            }
                        }
                        _ => return Err("Unexpected token in JSON".to_string()),
                    }
                }
            }
            Some('[') => {
                chars.next();
                let mut items = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some(']') => {
                            chars.next();
                            return Ok(ConfigValue::Array(items));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        _ => items.push(parse_value(chars)?),
                    }
                }
            }
            Some('"') => Ok(ConfigValue::String(parse_string(chars)?)),
            Some('n') => expect(chars, "null").map(|_| ConfigValue::Null),
            Some('t') => expect(chars, "true").map(|_| ConfigValue::Bool(true)),
            Some('f') => expect(chars, "false").map(|_| ConfigValue::Bool(false)),
            _ => {
                let mut number = String::new();
                while let Some(character) = chars.peek().copied() {
                    if character.is_ascii_digit() || "+-.eE".contains(character) {
                        number.push(character);
                        chars.next();
                    } else {
                        break;
                    }
                }
                number
                    .parse::<f64>()
                    .map(ConfigValue::Number)
                    .map_err(|_| "Unexpected token in JSON".to_string())
            }
        }
    }

    fn skip_space(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
        while chars
            .peek()
            .is_some_and(|character| character.is_whitespace())
        {
            chars.next();
        }
    }

    fn expect(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
        word: &str,
    ) -> Result<(), String> {
        for expected in word.chars() {
            if chars.next() != Some(expected) {
                return Err("Unexpected token in JSON".to_string());
            }
        }
        Ok(())
    }

    fn parse_string(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<String, String> {
        if chars.next() != Some('"') {
            return Err("Unexpected token in JSON".to_string());
        }
        let mut text = String::new();
        loop {
            match chars.next() {
                Some('"') => return Ok(text),
                Some('\\') => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some(other) => text.push(other),
                    None => return Err("Unterminated string in JSON".to_string()),
                },
                Some(character) => text.push(character),
                None => return Err("Unterminated string in JSON".to_string()),
            }
        }
    }

    #[test]
    fn a_partial_cost_group_is_completed_with_zero() {
        let cost = normalize_model_cost(&object(vec![("input", n(3.0))])).unwrap();
        assert_eq!(
            cost,
            object(vec![
                ("input", n(3.0)),
                ("output", n(0.0)),
                ("cacheRead", n(0.0)),
                ("cacheWrite", n(0.0)),
            ])
        );
        // Other keys of the cost stay, after the four.
        let cost =
            normalize_model_cost(&object(vec![("input", n(1.0)), ("tier", s("bulk"))])).unwrap();
        assert_eq!(cost.get("tier"), Some(&s("bulk")));
        // Nothing to complete, or a key that is not a finite number: no cost at all.
        assert_eq!(
            normalize_model_cost(&object(vec![("tier", s("bulk"))])),
            None
        );
        assert_eq!(normalize_model_cost(&object(vec![("input", s("3"))])), None);
        assert_eq!(normalize_model_cost(&s("nope")), None);
    }

    #[test]
    fn the_cost_groups_of_a_config_are_normalized() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![
                        object(vec![
                            ("id", s("fast")),
                            ("cost", object(vec![("input", n(1.0))])),
                        ]),
                        object(vec![("id", s("broken")), ("cost", s("nope"))]),
                        object(vec![("id", s("plain"))]),
                    ]),
                )]),
            )]),
        )]);
        let next = normalize_models_config_costs(&config);
        let models = match next
            .get("providers")
            .and_then(|providers| providers.get("acme"))
            .and_then(|provider| provider.get("models"))
        {
            Some(ConfigValue::Array(models)) => models.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(
            models[0].get("cost"),
            Some(&object(vec![
                ("input", n(1.0)),
                ("output", n(0.0)),
                ("cacheRead", n(0.0)),
                ("cacheWrite", n(0.0)),
            ]))
        );
        assert_eq!(
            models[1].get("cost"),
            None,
            "an unusable cost group is dropped"
        );
        assert_eq!(models[2].get("cost"), None);
        // The input is not changed.
        assert_eq!(
            config
                .get("providers")
                .and_then(|providers| providers.get("acme"))
                .and_then(|provider| provider.get("models"))
                .and_then(|models| match models {
                    ConfigValue::Array(models) => models[0].get("cost").cloned(),
                    _ => None,
                }),
            Some(object(vec![("input", n(1.0))]))
        );
    }

    #[test]
    fn a_config_that_is_not_a_record_is_returned_as_is() {
        assert_eq!(normalize_models_config_costs(&s("nope")), s("nope"));
        let config = object(vec![("providers", s("nope"))]);
        assert_eq!(normalize_models_config_costs(&config), config);
    }

    #[test]
    fn the_store_drops_models_with_a_blank_id() {
        let config = object(vec![(
            "providers",
            object(vec![
                (
                    "acme",
                    object(vec![(
                        "models",
                        ConfigValue::Array(vec![
                            object(vec![("id", s("fast"))]),
                            object(vec![("id", s(" "))]),
                            object(vec![]),
                            s("not a model"),
                        ]),
                    )]),
                ),
                ("plain", s("not a provider")),
            ]),
        )]);
        let next = sanitize_models_config(&config);
        let models = match next
            .get("providers")
            .and_then(|providers| providers.get("acme"))
            .and_then(|provider| provider.get("models"))
        {
            Some(ConfigValue::Array(models)) => models.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(models.len(), 3, "only the blank id goes");
        assert_eq!(
            next.get("providers")
                .and_then(|providers| providers.get("plain")),
            Some(&s("not a provider"))
        );
    }

    #[test]
    fn the_path_is_models_json_in_the_agent_directory() {
        assert_eq!(
            get_models_config_path("/home/me/.pi"),
            "/home/me/.pi/models.json"
        );
        assert_eq!(
            get_models_config_path("/home/me/.pi/"),
            "/home/me/.pi/models.json"
        );
        assert_eq!(MODEL_COST_KEYS.len(), 4);
    }

    #[test]
    fn a_missing_file_reads_as_no_providers() {
        let io = MemoryIo::default();
        assert_eq!(
            read_models_config("/work/models.json", &io, &parse).unwrap(),
            object(vec![("providers", ConfigValue::Object(Vec::new()))])
        );
        // So does an empty one, and one holding only a byte order mark.
        let io = MemoryIo::default();
        io.files
            .borrow_mut()
            .push(("/work/models.json".to_string(), "\u{feff}  \n".to_string()));
        assert_eq!(
            read_models_config("/work/models.json", &io, &parse).unwrap(),
            object(vec![("providers", ConfigValue::Object(Vec::new()))])
        );
    }

    #[test]
    fn a_file_pi_accepts_is_read_with_its_comments_and_bom() {
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/work/models.json".to_string(),
            "\u{feff}{\n  // the gateway\n  \"providers\": {},\n}\n".to_string(),
        ));
        assert_eq!(
            read_models_config("/work/models.json", &io, &parse).unwrap(),
            object(vec![("providers", ConfigValue::Object(Vec::new()))])
        );
    }

    #[test]
    fn unusable_contents_are_refused_rather_than_read_as_empty() {
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/work/models.json".to_string(),
            "{\"providers\":".to_string(),
        ));
        let error = read_models_config("/work/models.json", &io, &parse).unwrap_err();
        assert!(
            error
                .message
                .starts_with("Failed to read /work/models.json: "),
            "{}",
            error.message
        );
        // A document that is not an object is refused too.
        let io = MemoryIo::default();
        io.files
            .borrow_mut()
            .push(("/work/models.json".to_string(), "[1]".to_string()));
        assert_eq!(
            read_models_config("/work/models.json", &io, &parse)
                .unwrap_err()
                .message,
            "Failed to read /work/models.json: expected a JSON object"
        );
        // A file that cannot be read names the error.
        let io = MemoryIo {
            fail_read: true,
            ..MemoryIo::default()
        };
        io.files
            .borrow_mut()
            .push(("/work/models.json".to_string(), "{}".to_string()));
        assert_eq!(
            read_models_config("/work/models.json", &io, &parse)
                .unwrap_err()
                .message,
            "Failed to read /work/models.json: EACCES: permission denied, open '/work/models.json'"
        );
    }

    #[test]
    fn a_save_writes_the_normalized_config_and_makes_the_directory() {
        let io = MemoryIo::default();
        io.files
            .borrow_mut()
            .push(("/work/.pi/models.json".to_string(), "{}".to_string()));
        write_models_config(
            &object(vec![(
                "providers",
                object(vec![(
                    "acme",
                    object(vec![(
                        "models",
                        ConfigValue::Array(vec![
                            object(vec![
                                ("id", s("fast")),
                                ("cost", object(vec![("input", n(1.0))])),
                            ]),
                            object(vec![("id", s(" "))]),
                        ]),
                    )]),
                )]),
            )]),
            "/work/.pi/models.json",
            &io,
            &parse,
        )
        .unwrap();
        let written = io.files.borrow()[0].1.clone();
        // `JSON.stringify(normalized, null, 2)`: two-space indent, one member per line.
        assert!(written.contains("\"cacheWrite\": 0"), "{written}");
        assert!(
            !written.contains("\"id\": \" \""),
            "a blank model is dropped"
        );
        assert_eq!(
            io.dirs.borrow().as_slice(),
            ["/work/.pi".to_string()],
            "a missing directory is made first"
        );
    }

    #[test]
    fn a_save_refuses_a_file_it_could_not_read() {
        let io = MemoryIo::default();
        io.files
            .borrow_mut()
            .push(("/work/models.json".to_string(), "{broken".to_string()));
        let error =
            write_models_config(&object(vec![]), "/work/models.json", &io, &parse).unwrap_err();
        assert!(error
            .message
            .starts_with("Failed to read /work/models.json: "));
        assert_eq!(io.files.borrow()[0].1, "{broken", "the file is left alone");
    }

    #[test]
    fn a_symbolic_link_is_written_through() {
        let io = MemoryIo::default();
        io.files
            .borrow_mut()
            .push(("/dotfiles/models.json".to_string(), "{}".to_string()));
        io.links.borrow_mut().push((
            "/work/.pi/models.json".to_string(),
            "/dotfiles/models.json".to_string(),
        ));
        write_models_config(&object(vec![]), "/work/.pi/models.json", &io, &parse).unwrap();
        assert_eq!(
            io.files.borrow()[0].1,
            "{}",
            "the target holds the new contents"
        );
        assert!(
            io.files
                .borrow()
                .iter()
                .all(|(path, _)| path != "/work/.pi/models.json"),
            "the link itself is not replaced"
        );
        // A dangling link is refused.
        let io = MemoryIo::default();
        io.links
            .borrow_mut()
            .push(("/work/models.json".to_string(), "/gone".to_string()));
        assert_eq!(
            write_models_config(&object(vec![]), "/work/models.json", &io, &parse)
                .unwrap_err()
                .message,
            "Failed to write /work/models.json: dangling symbolic link"
        );
    }

    #[test]
    fn a_write_that_fails_names_the_file() {
        let io = MemoryIo {
            fail_write: true,
            ..MemoryIo::default()
        };
        io.files
            .borrow_mut()
            .push(("/work/models.json".to_string(), "{}".to_string()));
        assert_eq!(
            write_models_config(&object(vec![]), "/work/models.json", &io, &parse)
                .unwrap_err()
                .message,
            "Failed to write /work/models.json: EACCES: permission denied"
        );
    }
}

#[cfg(test)]
mod models_config_store_depth_tests {
    //! `normalizeModelCost()` / `sanitizeModelsConfig()` from the source's bodies: which keys a cost
    //! group gets, which costs are dropped, and which models a save leaves out.
    use super::*;

    fn n(value: f64) -> ConfigValue {
        ConfigValue::Number(value)
    }

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn cost_entries(value: &ConfigValue) -> Vec<(String, ConfigValue)> {
        value
            .get("cost")
            .and_then(|cost| cost.as_object())
            .map(|entries| entries.to_vec())
            .unwrap_or_default()
    }

    #[test]
    fn the_cost_keys_are_the_sources() {
        assert_eq!(
            MODEL_COST_KEYS,
            ["input", "output", "cacheRead", "cacheWrite"]
        );
    }

    #[test]
    fn a_partial_cost_group_is_completed_in_the_source_order() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![object(vec![
                        ("id", s("fast")),
                        (
                            "cost",
                            object(vec![("cacheRead", n(2.0)), ("input", n(1.0))]),
                        ),
                    ])]),
                )]),
            )]),
        )]);
        let normalized = normalize_models_config_costs(&config);
        let models = normalized
            .get("providers")
            .and_then(|providers| providers.get("acme"))
            .and_then(|provider| provider.get("models"))
            .and_then(|models| match models {
                ConfigValue::Array(models) => Some(models.clone()),
                _ => None,
            })
            .unwrap();
        let cost = cost_entries(&models[0]);
        // The keys the file wrote keep their place; the missing ones are appended in
        // `MODEL_COST_KEYS` order with zero.
        assert_eq!(
            cost,
            vec![
                ("cacheRead".to_string(), n(2.0)),
                ("input".to_string(), n(1.0)),
                ("output".to_string(), n(0.0)),
                ("cacheWrite".to_string(), n(0.0)),
            ]
        );
    }

    #[test]
    fn an_unusable_cost_group_is_dropped() {
        // No key of the group, a non-number, or a non-finite number: `delete model.cost`.
        for cost in [
            object(vec![("note", s("x"))]),
            object(vec![("input", s("1"))]),
            object(vec![("input", n(f64::INFINITY))]),
            object(vec![("output", ConfigValue::Null)]),
            s("1"),
        ] {
            let config = object(vec![(
                "providers",
                object(vec![(
                    "acme",
                    object(vec![(
                        "models",
                        ConfigValue::Array(vec![object(vec![("id", s("fast")), ("cost", cost)])]),
                    )]),
                )]),
            )]);
            let normalized = normalize_models_config_costs(&config);
            let model = normalized
                .get("providers")
                .and_then(|providers| providers.get("acme"))
                .and_then(|provider| provider.get("models"))
                .and_then(|models| match models {
                    ConfigValue::Array(models) => Some(models[0].clone()),
                    _ => None,
                })
                .unwrap();
            assert!(model.get("cost").is_none(), "the cost group went");
            assert_eq!(model.get("id").unwrap().as_str(), Some("fast"));
        }
    }

    #[test]
    fn a_blank_model_id_is_left_out_of_a_save() {
        // `typeof model.id !== "string" || model.id.trim().length > 0`.
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![
                        object(vec![("id", s("fast"))]),
                        object(vec![("id", s(" "))]),
                        object(vec![("id", s(""))]),
                        object(vec![("note", s("no id"))]),
                    ]),
                )]),
            )]),
        )]);
        let sanitized = sanitize_models_config(&config);
        let models = sanitized
            .get("providers")
            .and_then(|providers| providers.get("acme"))
            .and_then(|provider| provider.get("models"))
            .and_then(|models| match models {
                ConfigValue::Array(models) => Some(models.len()),
                _ => None,
            })
            .unwrap();
        assert_eq!(models, 2, "only the blank ids went");
        // A provider without a `models` array is left as it is.
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![("api", s("openai-completions"))]),
            )]),
        )]);
        assert_eq!(sanitize_models_config(&config), config);
    }
}
