//! Translated from pi-web `lib/provider-credential-store.ts`: storing and removing a provider
//! credential in pi's `auth.json` under the same lock pi's `AuthStorage` takes.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_links::ParseJsonc;
use crate::lib::model_sampling_params::json_stringify_pretty;
use crate::lib::provider_listing::ProviderCredentialType;

pub const MODULE: &str = "lib/provider-credential-store.ts";

/// `AUTH_FILE_WRITE_OPTIONS`: UTF-8, mode `0o600`.
pub const AUTH_FILE_MODE: u32 = 0o600;

/// The mode `ensureAuthFile()` gives the directory it makes.
pub const AUTH_DIR_MODE: u32 = 0o700;

/// `lockfile.lock()` options: `retries`, `stale`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockOptions {
    pub retries: u32,
    pub factor: u32,
    pub min_timeout_ms: u64,
    pub max_timeout_ms: u64,
    pub randomize: bool,
    pub stale_ms: u64,
}

/// `updateStoredCredentials()`'s lock: 10 retries doubling from 100 ms to 10 s, randomized, and a
/// lock older than 30 s is considered stale.
pub const AUTH_LOCK_OPTIONS: LockOptions = LockOptions {
    retries: 10,
    factor: 2,
    min_timeout_ms: 100,
    max_timeout_ms: 10_000,
    randomize: true,
    stale_ms: 30_000,
};

/// `auth.json` and its lock, as the host provides them.
///
/// TODO(untranslated): `node:fs` (`existsSync`, `mkdirSync`, `readFileSync`, `writeFileSync`,
/// `chmodSync`) and `proper-lockfile` (`lock()`, its `onCompromised` callback and the release
/// function) belong to the host. `lock()` returns a handle `release()` takes, and
/// `compromised_error()` reports what `onCompromised` recorded.
pub trait AuthFileIo {
    fn exists(&self, path: &str) -> bool;
    fn make_dir(&self, path: &str, mode: u32) -> Result<(), String>;
    fn read_text(&self, path: &str) -> Result<String, String>;
    fn write_text(&self, path: &str, text: &str, mode: u32) -> Result<(), String>;
    fn chmod(&self, path: &str, mode: u32) -> Result<(), String>;
    /// `dirname(path)`.
    fn dirname(&self, path: &str) -> String;
    fn lock(&self, path: &str, options: &LockOptions) -> Result<u64, String>;
    fn release(&self, path: &str, handle: u64) -> Result<(), String>;
    /// The error `onCompromised` was given, once the lock has been compromised.
    fn compromised_error(&self) -> Option<String>;
}

/// `CredentialRemovalResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CredentialRemovalResult {
    Removed,
    NotFound,
    TypeMismatch {
        /// The type `auth.json` holds, or `unknown` when it holds something else.
        stored_type: String,
    },
}

impl CredentialRemovalResult {
    pub fn status(&self) -> &'static str {
        match self {
            Self::Removed => "removed",
            Self::NotFound => "not_found",
            Self::TypeMismatch { .. } => "type_mismatch",
        }
    }
}

/// `ensureAuthFile()`: the directory and an empty `{}` file, both private.
pub fn ensure_auth_file(auth_path: &str, io: &dyn AuthFileIo) -> Result<(), String> {
    let parent = io.dirname(auth_path);
    if !io.exists(&parent) {
        io.make_dir(&parent, AUTH_DIR_MODE)?;
    }
    if !io.exists(auth_path) {
        io.write_text(auth_path, "{}", AUTH_FILE_MODE)?;
        io.chmod(auth_path, AUTH_FILE_MODE)?;
    }
    Ok(())
}

/// `updateStoredCredentials()`: the credentials under the lock, `update` decides what to change.
///
/// `update` receives the parsed `auth.json` and answers `(result, changed)`; a `changed` answer is
/// written back with two-space JSON and mode `0o600`.
pub fn update_stored_credentials<T>(
    auth_path: &str,
    io: &dyn AuthFileIo,
    update: &dyn Fn(&mut Vec<(String, ConfigValue)>) -> (T, bool),
    parse: ParseJsonc<'_>,
) -> Result<T, String> {
    ensure_auth_file(auth_path, io)?;
    let handle = io.lock(auth_path, &AUTH_LOCK_OPTIONS)?;
    let outcome = (|| -> Result<T, String> {
        // `throwIfCompromised()`: the lock the update would write under is gone.
        if let Some(error) = io.compromised_error() {
            return Err(error);
        }
        // Read as pi's AuthStorage does: an empty file holds no credentials, and a byte-order mark
        // (Notepad, Windows PowerShell 5.1's UTF-8) is not JSON.
        let content = io.read_text(auth_path)?;
        let content = content
            .strip_prefix('\u{feff}')
            .unwrap_or(&content)
            .to_string();
        let parsed = if content.is_empty() {
            ConfigValue::Object(Vec::new())
        } else {
            parse(&content)?
        };
        if parsed.as_object().is_none() {
            return Err("Invalid auth.json: expected an object".to_string());
        }
        let mut credentials = parsed.entries();
        let (result, changed) = update(&mut credentials);
        if changed {
            if let Some(error) = io.compromised_error() {
                return Err(error);
            }
            io.write_text(
                auth_path,
                &json_stringify_pretty(&ConfigValue::Object(credentials)),
                AUTH_FILE_MODE,
            )?;
            io.chmod(auth_path, AUTH_FILE_MODE)?;
            if let Some(error) = io.compromised_error() {
                return Err(error);
            }
        }
        Ok(result)
    })();
    // `.finally()`: the lock is always released, and its error is less useful than the one above.
    let _ = io.release(auth_path, handle);
    outcome
}

/// Store a provider credential without triggering a model-catalog refresh.
pub fn store_provider_credential(
    provider_id: &str,
    credential: &ConfigValue,
    auth_path: &str,
    io: &dyn AuthFileIo,
    parse: ParseJsonc<'_>,
) -> Result<(), String> {
    update_stored_credentials(
        auth_path,
        io,
        &|credentials: &mut Vec<(String, ConfigValue)>| {
            match credentials.iter_mut().find(|(key, _)| key == provider_id) {
                Some(slot) => slot.1 = credential.clone(),
                None => credentials.push((provider_id.to_string(), credential.clone())),
            }
            ((), true)
        },
        parse,
    )
}

/// Removes a provider credential only when its current stored type matches.
///
/// The comparison and write share the same proper-lockfile lock used by pi's AuthStorage, so a
/// concurrent login cannot be deleted by a stale UI request.
pub fn remove_stored_credential_if_type(
    provider_id: &str,
    expected_type: ProviderCredentialType,
    auth_path: &str,
    io: &dyn AuthFileIo,
    parse: ParseJsonc<'_>,
) -> Result<CredentialRemovalResult, String> {
    update_stored_credentials(
        auth_path,
        io,
        &|credentials: &mut Vec<(String, ConfigValue)>| {
            let Some(slot) = credentials.iter().position(|(key, _)| key == provider_id) else {
                return (CredentialRemovalResult::NotFound, false);
            };
            let stored_type = match credentials[slot].1.get("type") {
                Some(ConfigValue::String(kind)) => kind.clone(),
                _ => "unknown".to_string(),
            };
            if stored_type != expected_type.as_str() {
                return (CredentialRemovalResult::TypeMismatch { stored_type }, false);
            }
            credentials.remove(slot);
            (CredentialRemovalResult::Removed, true)
        },
        parse,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    #[derive(Default)]
    struct MemoryIo {
        files: RefCell<Vec<(String, String, u32)>>,
        dirs: RefCell<Vec<(String, u32)>>,
        locks: RefCell<Vec<String>>,
        releases: RefCell<Vec<u64>>,
        compromised: RefCell<Option<String>>,
        compromised_on_write: bool,
        writes: RefCell<usize>,
        next_handle: RefCell<u64>,
    }

    impl AuthFileIo for MemoryIo {
        fn exists(&self, path: &str) -> bool {
            self.files.borrow().iter().any(|(key, _, _)| key == path)
                || self.dirs.borrow().iter().any(|(key, _)| key == path)
        }

        fn make_dir(&self, path: &str, mode: u32) -> Result<(), String> {
            self.dirs.borrow_mut().push((path.to_string(), mode));
            Ok(())
        }

        fn read_text(&self, path: &str) -> Result<String, String> {
            match self.files.borrow().iter().find(|(key, _, _)| key == path) {
                Some((_, text, _)) => Ok(text.clone()),
                None => Err(format!("ENOENT: no such file, open '{path}'")),
            }
        }

        fn write_text(&self, path: &str, text: &str, mode: u32) -> Result<(), String> {
            *self.writes.borrow_mut() += 1;
            if self.compromised_on_write {
                *self.compromised.borrow_mut() = Some("Lock compromised".to_string());
            }
            let mut files = self.files.borrow_mut();
            match files.iter_mut().find(|(key, _, _)| key == path) {
                Some(slot) => {
                    slot.1 = text.to_string();
                    slot.2 = mode;
                }
                None => files.push((path.to_string(), text.to_string(), mode)),
            }
            Ok(())
        }

        fn chmod(&self, path: &str, mode: u32) -> Result<(), String> {
            if let Some(slot) = self
                .files
                .borrow_mut()
                .iter_mut()
                .find(|(key, _, _)| key == path)
            {
                slot.2 = mode;
            }
            Ok(())
        }

        fn dirname(&self, path: &str) -> String {
            match path.rfind('/') {
                Some(0) => "/".to_string(),
                Some(index) => path[..index].to_string(),
                None => ".".to_string(),
            }
        }

        fn lock(&self, path: &str, _options: &LockOptions) -> Result<u64, String> {
            self.locks.borrow_mut().push(path.to_string());
            *self.next_handle.borrow_mut() += 1;
            Ok(*self.next_handle.borrow())
        }

        fn release(&self, _path: &str, handle: u64) -> Result<(), String> {
            self.releases.borrow_mut().push(handle);
            Err("unlock failed".to_string())
        }

        fn compromised_error(&self) -> Option<String> {
            self.compromised.borrow().clone()
        }
    }

    fn parse(text: &str) -> Result<ConfigValue, String> {
        let mut chars = text.trim().chars().peekable();
        parse_value(&mut chars)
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
                            entries.push((key, parse_value(chars)?));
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

    fn api_key() -> ConfigValue {
        object(vec![("type", s("api_key")), ("key", s("sk-1"))])
    }

    #[test]
    fn a_credential_is_stored_and_the_file_stays_private() {
        let io = MemoryIo::default();
        store_provider_credential("acme", &api_key(), "/home/me/.pi/auth.json", &io, &parse)
            .unwrap();
        // The directory and the file were made first, both private.
        assert_eq!(
            io.dirs.borrow().as_slice(),
            &[("/home/me/.pi".to_string(), AUTH_DIR_MODE)]
        );
        let files = io.files.borrow();
        let (_, text, mode) = &files[0];
        assert_eq!(*mode, AUTH_FILE_MODE);
        assert_eq!(text, "{\n  \"acme\": {\n    \"type\": \"api_key\",\n    \"key\": \"sk-1\"\n  }\n}");
        assert_eq!(*io.releases.borrow(), vec![1], "the lock is released");
        assert_eq!(
            *io.locks.borrow(),
            vec!["/home/me/.pi/auth.json".to_string()]
        );
    }

    #[test]
    fn an_empty_or_bom_prefixed_file_holds_no_credentials() {
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/a/auth.json".to_string(),
            "\u{feff}".to_string(),
            AUTH_FILE_MODE,
        ));
        store_provider_credential("acme", &api_key(), "/a/auth.json", &io, &parse).unwrap();
        assert!(io.files.borrow()[0].1.contains("\"acme\""));
    }

    #[test]
    fn a_file_that_is_not_an_object_is_refused() {
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/a/auth.json".to_string(),
            "[1]".to_string(),
            AUTH_FILE_MODE,
        ));
        let error =
            store_provider_credential("acme", &api_key(), "/a/auth.json", &io, &parse).unwrap_err();
        assert_eq!(error, "Invalid auth.json: expected an object");
        assert_eq!(*io.writes.borrow(), 0, "nothing is written");
        assert_eq!(*io.releases.borrow(), vec![1], "the lock is still released");
    }

    #[test]
    fn a_compromised_lock_is_reported() {
        let io = MemoryIo {
            compromised_on_write: true,
            ..MemoryIo::default()
        };
        let error =
            store_provider_credential("acme", &api_key(), "/a/auth.json", &io, &parse).unwrap_err();
        assert_eq!(error, "Lock compromised");
        assert_eq!(*io.releases.borrow(), vec![1]);
    }

    #[test]
    fn a_credential_is_removed_only_when_its_type_matches() {
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/a/auth.json".to_string(),
            "{\"acme\":{\"type\":\"api_key\"},\"other\":{\"type\":\"oauth\"}}".to_string(),
            AUTH_FILE_MODE,
        ));
        let removed = remove_stored_credential_if_type(
            "acme",
            ProviderCredentialType::ApiKey,
            "/a/auth.json",
            &io,
            &parse,
        )
        .unwrap();
        assert_eq!(removed, CredentialRemovalResult::Removed);
        assert_eq!(removed.status(), "removed");
        assert_eq!(
            io.files.borrow()[0].1,
            "{\n  \"other\": {\n    \"type\": \"oauth\"\n  }\n}",
            "only the one credential goes"
        );

        // A different stored type is left alone and reported.
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/a/auth.json".to_string(),
            "{\"acme\":{\"type\":\"oauth\"}}".to_string(),
            AUTH_FILE_MODE,
        ));
        let mismatch = remove_stored_credential_if_type(
            "acme",
            ProviderCredentialType::ApiKey,
            "/a/auth.json",
            &io,
            &parse,
        )
        .unwrap();
        assert_eq!(
            mismatch,
            CredentialRemovalResult::TypeMismatch {
                stored_type: "oauth".to_string()
            }
        );
        assert_eq!(mismatch.status(), "type_mismatch");
        assert_eq!(*io.writes.borrow(), 0, "nothing is written");

        // An entry that is not a credential is `unknown`.
        let io = MemoryIo::default();
        io.files.borrow_mut().push((
            "/a/auth.json".to_string(),
            "{\"acme\":\"sk-1\"}".to_string(),
            AUTH_FILE_MODE,
        ));
        assert_eq!(
            remove_stored_credential_if_type(
                "acme",
                ProviderCredentialType::ApiKey,
                "/a/auth.json",
                &io,
                &parse,
            )
            .unwrap()
            .status(),
            "type_mismatch"
        );

        // A provider that is not there.
        let io = MemoryIo::default();
        let missing = remove_stored_credential_if_type(
            "gone",
            ProviderCredentialType::OAuth,
            "/a/auth.json",
            &io,
            &parse,
        )
        .unwrap();
        assert_eq!(missing, CredentialRemovalResult::NotFound);
        assert_eq!(missing.status(), "not_found");
        // The file did not exist: `ensureAuthFile()` made it empty and nothing else was written.
        assert_eq!(*io.writes.borrow(), 1);
        assert_eq!(io.files.borrow()[0].1, "{}");
    }

    #[test]
    fn the_lock_options_are_the_sources() {
        assert_eq!(AUTH_LOCK_OPTIONS.retries, 10);
        assert_eq!(AUTH_LOCK_OPTIONS.factor, 2);
        assert_eq!(AUTH_LOCK_OPTIONS.min_timeout_ms, 100);
        assert_eq!(AUTH_LOCK_OPTIONS.max_timeout_ms, 10_000);
        assert!(AUTH_LOCK_OPTIONS.randomize);
        assert_eq!(AUTH_LOCK_OPTIONS.stale_ms, 30_000);
        assert_eq!(AUTH_FILE_MODE, 0o600);
        assert_eq!(AUTH_DIR_MODE, 0o700);
    }
}

#[cfg(test)]
mod provider_credential_store_depth_tests {
    //! `ensureAuthFile()` and `updateStoredCredentials()`'s lock and error rules, from the source's
    //! bodies: a private `auth.json` holding `{}`, a byte-order mark that is not JSON, and a
    //! compromised lock that stops the write.
    use super::*;
    use std::cell::RefCell;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[derive(Default)]
    struct Files {
        files: RefCell<Vec<(String, String, u32)>>,
        dirs: RefCell<Vec<(String, u32)>>,
        writes: RefCell<usize>,
        compromised: RefCell<Option<String>>,
    }

    impl AuthFileIo for Files {
        fn exists(&self, path: &str) -> bool {
            self.files.borrow().iter().any(|(key, _, _)| key == path)
                || self.dirs.borrow().iter().any(|(key, _)| key == path)
        }
        fn make_dir(&self, path: &str, mode: u32) -> Result<(), String> {
            self.dirs.borrow_mut().push((path.to_string(), mode));
            Ok(())
        }
        fn read_text(&self, path: &str) -> Result<String, String> {
            match self.files.borrow().iter().find(|(key, _, _)| key == path) {
                Some((_, text, _)) => Ok(text.clone()),
                None => Err(format!("ENOENT: no such file, open '{path}'")),
            }
        }
        fn write_text(&self, path: &str, text: &str, mode: u32) -> Result<(), String> {
            *self.writes.borrow_mut() += 1;
            let mut files = self.files.borrow_mut();
            match files.iter_mut().find(|(key, _, _)| key == path) {
                Some(slot) => {
                    slot.1 = text.to_string();
                    slot.2 = mode;
                }
                None => files.push((path.to_string(), text.to_string(), mode)),
            }
            Ok(())
        }
        fn chmod(&self, path: &str, mode: u32) -> Result<(), String> {
            if let Some(slot) = self
                .files
                .borrow_mut()
                .iter_mut()
                .find(|(key, _, _)| key == path)
            {
                slot.2 = mode;
            }
            Ok(())
        }
        fn dirname(&self, path: &str) -> String {
            match path.rfind('/') {
                Some(0) => "/".to_string(),
                Some(index) => path[..index].to_string(),
                None => ".".to_string(),
            }
        }
        fn lock(&self, _path: &str, _options: &LockOptions) -> Result<u64, String> {
            Ok(1)
        }
        fn release(&self, _path: &str, _handle: u64) -> Result<(), String> {
            Ok(())
        }
        fn compromised_error(&self) -> Option<String> {
            self.compromised.borrow().clone()
        }
    }

    #[test]
    fn the_modes_and_the_lock_are_the_sources() {
        // `mode: 0o600` for the file, `0o700` for the directory it makes.
        assert_eq!(AUTH_FILE_MODE, 0o600);
        assert_eq!(AUTH_DIR_MODE, 0o700);
        // `retries: 10, factor: 2, minTimeout: 100, maxTimeout: 10_000, randomize: true, stale: 30_000`.
        assert_eq!(AUTH_LOCK_OPTIONS.retries, 10);
        assert_eq!(AUTH_LOCK_OPTIONS.factor, 2);
        assert_eq!(AUTH_LOCK_OPTIONS.min_timeout_ms, 100);
        assert_eq!(AUTH_LOCK_OPTIONS.max_timeout_ms, 10_000);
        assert!(AUTH_LOCK_OPTIONS.randomize);
        assert_eq!(AUTH_LOCK_OPTIONS.stale_ms, 30_000);
    }

    #[test]
    fn a_missing_file_is_made_private_and_empty() {
        let io = Files::default();
        ensure_auth_file("/home/me/.pi/auth.json", &io).unwrap();
        assert_eq!(
            io.dirs.borrow().as_slice(),
            &[("/home/me/.pi".to_string(), AUTH_DIR_MODE)]
        );
        assert_eq!(
            io.files.borrow().as_slice(),
            &[(
                "/home/me/.pi/auth.json".to_string(),
                "{}".to_string(),
                AUTH_FILE_MODE
            )]
        );
        // An existing file is left alone.
        let io = Files::default();
        io.dirs.borrow_mut().push(("/home/me/.pi".to_string(), AUTH_DIR_MODE));
        io.files.borrow_mut().push((
            "/home/me/.pi/auth.json".to_string(),
            "{\"acme\":{\"type\":\"api_key\"}}".to_string(),
            AUTH_FILE_MODE,
        ));
        ensure_auth_file("/home/me/.pi/auth.json", &io).unwrap();
        assert_eq!(*io.writes.borrow(), 0);
        assert_eq!(io.dirs.borrow().len(), 1);
    }

    #[test]
    fn the_removal_result_names_its_status() {
        assert_eq!(CredentialRemovalResult::Removed.status(), "removed");
        assert_eq!(CredentialRemovalResult::NotFound.status(), "not_found");
        assert_eq!(
            CredentialRemovalResult::TypeMismatch {
                stored_type: "oauth".to_string()
            }
            .status(),
            "type_mismatch"
        );
    }

    #[test]
    fn a_byte_order_mark_is_not_json() {
        // `content.replace(/^\uFEFF/, "")`: the mark is stripped before `JSON.parse`.
        let io = Files::default();
        io.files.borrow_mut().push((
            "/a/auth.json".to_string(),
            "\u{feff}{\"acme\":{\"type\":\"api_key\",\"key\":\"sk-1\"}}".to_string(),
            AUTH_FILE_MODE,
        ));
        let result = remove_stored_credential_if_type(
            "acme",
            ProviderCredentialType::ApiKey,
            "/a/auth.json",
            &io,
            &|text| Ok(parse_auth(text)),
        );
        assert_eq!(result.unwrap(), CredentialRemovalResult::Removed);
        let written = io.files.borrow()[0].1.clone();
        // `JSON.stringify(parsed, null, 2)`.
        assert_eq!(written, "{}");
    }

    #[test]
    fn a_compromised_lock_stops_before_and_after_the_update() {
        let io = Files::default();
        io.files
            .borrow_mut()
            .push(("/a/auth.json".to_string(), "{}".to_string(), AUTH_FILE_MODE));
        *io.compromised.borrow_mut() = Some("Lock compromised".to_string());
        let result = store_provider_credential(
            "acme",
            &ConfigValue::object(vec![("type", s("api_key"))]),
            "/a/auth.json",
            &io,
            &|text| Ok(parse_auth(text)),
        );
        assert_eq!(result, Err("Lock compromised".to_string()));
        assert_eq!(*io.writes.borrow(), 0, "nothing is written");
    }

    /// The few documents these tests write.
    fn parse_auth(text: &str) -> ConfigValue {
        let trimmed = text.trim();
        if trimmed == "{}" {
            return ConfigValue::object(Vec::<(String, ConfigValue)>::new());
        }
        ConfigValue::object(vec![(
            "acme",
            ConfigValue::object(vec![("type", s("api_key")), ("key", s("sk-1"))]),
        )])
    }
}
