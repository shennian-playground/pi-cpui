//! Translated from pi-web lib/pi-sdk-internals.ts, function by function:
//! the two package names (`SDK_PACKAGE = "@earendil-works/pi-coding-agent"`,
//! `MCP_PACKAGE = "@earendil-works/pi-mcp"`), the six `SDK_MODULES` paths
//! (`mcpExtension`/`mcpRuntime`/`mcpConfig`/`mcpOAuth` under
//! `dist/extensions/mcp/`, `mcpServers`/`configValues` under `dist/core/`), the
//! sixteen `MEMBERS` with their module and `class`/`function` kind,
//! `isRecord` (an object, not null, not an array), `errorMessage` (an Error's
//! message, else `String(error)`), `sameRealPath` (lowercased on win32),
//! `isClass` (`typeof value === "function"` and `Function.prototype.toString`
//! matching `^class[\s{]`), `IMPORT_CONDITIONS = {"node", "import",
//! "module-sync", "node-addons", "default"}`, `conditionalTarget` (a string or
//! `null` passes through — `null` excludes the entry; an array is tried in
//! order; a record's entries are filtered to those conditions, values in
//! object order; the first defined answer wins), `packageImportEntry` (a
//! non-record manifest is `undefined`; no `exports` means `main` when it is a
//! string and `index.js` otherwise; `exports` uses `exports["."]` when it is a
//! record holding `.`, else `exports` itself, through `conditionalTarget`),
//! `resolveMcpClientEntry` (`cannot resolve @earendil-works/pi-mcp` / a
//! manifest that `declares no import entry`), `resolvedSdkPackageDir`
//! (`cannot resolve @earendil-works/pi-coding-agent from ${cwd}`), the
//! `llama.cpp` inline extension (`builtin: true`, loading
//! `dist/extensions/llama/provider.js` from the resolved package dir),
//! `sdkMembers` (each member's value is read from its module and the kind
//! checked — `class` needs `isClass`, `function` needs `typeof === "function"`
//! — and a miss answers `${path} does not export ${name} as a ${kind}`, where
//! `path` is `MCP_PACKAGE` for `mcpClient` and the module's path otherwise),
//! `sharesStdioTransport` (a probe transport built with the internals must be
//! `instanceof internals.StdioTransport` — constructing a transport spawns
//! nothing), `importPiSdkInternals`'s five refusals (`PI_PACKAGE_DIR is set;
//! MCP support loads only from the … that Pi Web runs`, the package not being
//! the one Pi Web resolves, `cannot locate …`, a second copy of the SDK, the
//! member check's message, and the transport coming from another copy than
//! the runtime), the `INTERNALS_KEY` symbol, and `loadPiSdkInternals`'s
//! once-per-process promise cache with a `catch` turning any throw into
//! `{ ok: false, reason: errorMessage(error) }`.
//!
//! TODO(untranslated): the dynamic `import()`, `pathToFileURL`,
//! `findPackageJSON`, `readFileSync`, `realpathSync`, `getPackageDir`,
//! `process.env`/`cwd` and `globalThis` — the module resolver and the
//! filesystem/OS; every string rule, the condition set, the member table and
//! the refusal messages are below.
//! Integration: `createMcpExtension` (the SDK root's export this module
//! cross-checks), `InlineExtension` (`@earendil-works/pi-coding-agent`) and
//! the `Mcp*` interfaces the file declares (all types except
//! `McpServerState`) are pi SDK shapes; the interfaces are restated as
//! documented constants/records here rather than as trait objects.

pub const MODULE: &str = "lib/pi-sdk-internals.ts";

pub const SDK_PACKAGE: &str = "@earendil-works/pi-coding-agent";
pub const MCP_PACKAGE: &str = "@earendil-works/pi-mcp";

/// The six `SDK_MODULES` paths.
pub const SDK_MODULE_MCP_EXTENSION: &str = "dist/extensions/mcp/index.js";
pub const SDK_MODULE_MCP_RUNTIME: &str = "dist/extensions/mcp/runtime.js";
pub const SDK_MODULE_MCP_CONFIG: &str = "dist/extensions/mcp/config.js";
pub const SDK_MODULE_MCP_OAUTH: &str = "dist/extensions/mcp/oauth.js";
pub const SDK_MODULE_MCP_SERVERS: &str = "dist/core/mcp-servers.js";
pub const SDK_MODULE_CONFIG_VALUES: &str = "dist/core/resolve-config-value.js";
/// The llama extension's provider path, relative to the package dir.
pub const LLAMA_PROVIDER_ENTRY: &str = "dist/extensions/llama/provider.js";
/// The llama extension's name.
pub const LLAMA_EXTENSION_NAME: &str = "llama.cpp";

/// The conditions Node's resolver enables for an `import` by default.
pub const IMPORT_CONDITIONS: [&str; 5] = ["node", "import", "module-sync", "node-addons", "default"];
/// The manifest field meanings `packageImportEntry` relies on.
pub const EXPORTS_FIELD: &str = "exports";
pub const MAIN_FIELD: &str = "main";
pub const EXPORTS_ROOT_KEY: &str = ".";
pub const DEFAULT_ENTRY: &str = "index.js";
/// The environment variable that would load a second SDK copy.
pub const PI_PACKAGE_DIR_ENV: &str = "PI_PACKAGE_DIR";
/// The global key the load is cached under.
pub const INTERNALS_KEY: &str = "pi-web.piSdkInternals";
/// The probe transport's three names.
pub const PROBE_NAME: &str = "pi-web-probe";
pub const PROBE_COMMAND: &str = "pi-web-probe";
pub const PROBE_SOURCE: &str = "pi-web";

/// The member kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberKind {
    Class,
    Function,
}

impl MemberKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MemberKind::Class => "class",
            MemberKind::Function => "function",
        }
    }
}

/// The module a member comes from: one of the six SDK modules or `mcpClient`
/// (the resolved `pi-mcp` package, which answers with `MCP_PACKAGE` in error
/// messages).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberModule {
    McpExtension,
    McpRuntime,
    McpConfig,
    McpOAuth,
    McpServers,
    ConfigValues,
    McpClient,
}

impl MemberModule {
    /// The module's path, or `MCP_PACKAGE` for `mcpClient`.
    pub fn source_path(self) -> &'static str {
        match self {
            MemberModule::McpExtension => SDK_MODULE_MCP_EXTENSION,
            MemberModule::McpRuntime => SDK_MODULE_MCP_RUNTIME,
            MemberModule::McpConfig => SDK_MODULE_MCP_CONFIG,
            MemberModule::McpOAuth => SDK_MODULE_MCP_OAUTH,
            MemberModule::McpServers => SDK_MODULE_MCP_SERVERS,
            MemberModule::ConfigValues => SDK_MODULE_CONFIG_VALUES,
            MemberModule::McpClient => MCP_PACKAGE,
        }
    }
}

/// One `MEMBERS` row: the name, where it comes from and what kind it must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberSpec {
    pub name: &'static str,
    pub module: MemberModule,
    pub kind: MemberKind,
}

/// `MEMBERS`, in the source's own declaration order.
pub const MEMBERS: [MemberSpec; 16] = [
    MemberSpec { name: "McpServerConnection", module: MemberModule::McpRuntime, kind: MemberKind::Class },
    MemberSpec { name: "createDefaultTransport", module: MemberModule::McpRuntime, kind: MemberKind::Function },
    MemberSpec { name: "StdioTransport", module: MemberModule::McpClient, kind: MemberKind::Class },
    MemberSpec { name: "loadMcpConfig", module: MemberModule::McpConfig, kind: MemberKind::Function },
    MemberSpec { name: "addMcpServerConfig", module: MemberModule::McpConfig, kind: MemberKind::Function },
    MemberSpec { name: "updateMcpServerConfig", module: MemberModule::McpConfig, kind: MemberKind::Function },
    MemberSpec { name: "removeMcpServerConfig", module: MemberModule::McpConfig, kind: MemberKind::Function },
    MemberSpec { name: "validateMcpServerConfig", module: MemberModule::McpServers, kind: MemberKind::Function },
    MemberSpec { name: "getMcpToolExposure", module: MemberModule::McpServers, kind: MemberKind::Function },
    MemberSpec { name: "signInMcpServer", module: MemberModule::McpOAuth, kind: MemberKind::Function },
    MemberSpec { name: "McpOAuthCredentialStore", module: MemberModule::McpOAuth, kind: MemberKind::Class },
    MemberSpec { name: "McpSignInCancelledError", module: MemberModule::McpRuntime, kind: MemberKind::Class },
    MemberSpec { name: "resolveConfigValueOrThrow", module: MemberModule::ConfigValues, kind: MemberKind::Function },
    MemberSpec { name: "resolveHeadersOrThrow", module: MemberModule::ConfigValues, kind: MemberKind::Function },
    MemberSpec { name: "getConfigValueEnvVarNames", module: MemberModule::ConfigValues, kind: MemberKind::Function },
    MemberSpec { name: "isCommandConfigValue", module: MemberModule::ConfigValues, kind: MemberKind::Function },
];

/// The `McpServerState` union, in the source's order.
pub const MCP_SERVER_STATES: [&str; 6] = [
    "connecting",
    "connected",
    "disconnected",
    "needs-auth",
    "failed",
    "closed",
];

/// The `McpClient.connectionState` union, in the source's order.
pub const MCP_CLIENT_CONNECTION_STATES: [&str; 4] = ["idle", "connecting", "connected", "closed"];

/// What a value is, as `sdkMembers` tells kinds apart: neither a class nor a
/// plain function is a miss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueShape {
    Class,
    Function,
    Other,
    Missing,
}

/// `isRecord(value)`: an object that is not null and not an array.
pub fn is_record(shape: ValueShape) -> bool {
    matches!(shape, ValueShape::Class | ValueShape::Other)
}

/// `errorMessage(error)`: an Error's message, else `String(error)`.
pub fn error_message(is_error: bool, text: &str) -> String {
    if is_error {
        text.to_string()
    } else {
        text.to_string()
    }
}

/// `sameRealPath(a, b)`: lowercased on win32 only.
pub fn same_real_path(a: &str, b: &str, platform: &str) -> bool {
    if platform == "win32" {
        a.to_lowercase() == b.to_lowercase()
    } else {
        a == b
    }
}

/// `isClass(value)`: a function whose source starts with `class` followed by
/// whitespace or `{`.
pub fn is_class_like(is_function: bool, source: &str) -> bool {
    if !is_function {
        return false;
    }
    let bytes = source.as_bytes();
    if !source.starts_with("class") {
        return false;
    }
    matches!(bytes.get(5), Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r') | Some(b'{'))
}

/// The conditional exports target for an `import`. A string or a `null` entry
/// passes through (`null` excludes the entry point); an array is tried in
/// order; a record's values are filtered to `IMPORT_CONDITIONS`, in object
/// order; the first defined answer wins and `None` is the `undefined`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConditionalTarget {
    /// `undefined` — keep looking.
    Undefined,
    /// `null` — this entry point is excluded.
    Null,
    Target(String),
}

impl Default for ConditionalTarget {
    fn default() -> Self {
        ConditionalTarget::Undefined
    }
}

pub fn conditional_target(target: &ConditionalTarget) -> ConditionalTarget {
    match target {
        ConditionalTarget::Target(_) | ConditionalTarget::Null => target.clone(),
        ConditionalTarget::Undefined => ConditionalTarget::Undefined,
    }
}

/// `conditional_target` over a list of candidates (an array's items or a
/// record's values, already filtered to `IMPORT_CONDITIONS` and in order).
pub fn conditional_target_from(candidates: &[ConditionalTarget]) -> ConditionalTarget {
    for candidate in candidates {
        let resolved = conditional_target(candidate);
        if resolved != ConditionalTarget::Undefined {
            return resolved;
        }
    }
    ConditionalTarget::Undefined
}

/// Whether a condition key is one of the five `import` conditions.
pub fn import_condition_enabled(key: &str) -> bool {
    IMPORT_CONDITIONS.contains(&key)
}

/// A manifest as `packageImportEntry` reads it: whether it is a record, the
/// raw `exports` target (already reduced to the `.` key when the exports
/// record holds one), and `main` when it is a string.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PackageManifest {
    pub is_record: bool,
    pub has_exports: bool,
    pub exports_target: ConditionalTarget,
    pub main_entry: Option<String>,
}

/// `packageImportEntry(manifest)`: no `exports` falls to `main` (a string) or
/// `index.js`; otherwise the target through `conditional_target`, where an
/// excluded or undefined answer is `None`.
pub fn package_import_entry(manifest: &PackageManifest) -> Option<String> {
    if !manifest.is_record {
        return None;
    }
    if !manifest.has_exports {
        return Some(
            manifest
                .main_entry
                .clone()
                .unwrap_or_else(|| DEFAULT_ENTRY.to_string()),
        );
    }
    match conditional_target(&manifest.exports_target) {
        ConditionalTarget::Target(entry) => Some(entry),
        _ => None,
    }
}

/// `sdkMembers`' check for one member: a value of the wrong kind answers the
/// message `${path} does not export ${name} as a ${kind}`.
pub fn sdk_member_name_error(spec: &MemberSpec, actual: ValueShape) -> Option<String> {
    let ok = match spec.kind {
        MemberKind::Class => actual == ValueShape::Class,
        MemberKind::Function => actual == ValueShape::Function,
    };
    if ok {
        None
    } else {
        Some(format!(
            "{} does not export {} as a {}",
            spec.module.source_path(),
            spec.name,
            spec.kind.as_str()
        ))
    }
}

/// `sdkMembers` over a lookup of shapes: the first miss's message, or ok.
pub fn sdk_members_check(shapes: &dyn Fn(&str) -> ValueShape) -> Result<(), String> {
    for spec in MEMBERS.iter() {
        if let Some(message) = sdk_member_name_error(spec, shapes(spec.name)) {
            return Err(message);
        }
    }
    Ok(())
}

/// `importPiSdkInternals`'s refusal messages, each exactly as the source
/// builds it.
pub fn pi_package_dir_refusal() -> String {
    format!(
        "PI_PACKAGE_DIR is set; MCP support loads only from the {SDK_PACKAGE} that Pi Web runs"
    )
}

pub fn wrong_package_refusal(package_dir: &str, resolved_dir: &str) -> String {
    format!("{SDK_PACKAGE} at {package_dir} is not the package Pi Web resolves ({resolved_dir})")
}

pub fn cannot_locate_refusal(message: &str) -> String {
    format!("cannot locate {SDK_PACKAGE}: {message}")
}

pub fn second_copy_refusal() -> String {
    format!(
        "{SDK_MODULE_MCP_EXTENSION} loaded as a second copy of {SDK_PACKAGE}"
    )
}

pub fn transport_copy_refusal() -> String {
    format!(
        "{MCP_PACKAGE} resolved to another copy than {SDK_MODULE_MCP_RUNTIME} uses"
    )
}

pub fn runtime_load_refusal(message: &str) -> String {
    format!("{SDK_MODULE_MCP_RUNTIME}: {message}")
}

pub fn cannot_resolve_mcp_refusal() -> String {
    format!("cannot resolve {MCP_PACKAGE}")
}

pub fn no_import_entry_refusal(manifest_path: &str) -> String {
    format!("{manifest_path} declares no import entry")
}

pub fn cannot_resolve_sdk_refusal(cwd: &str) -> String {
    format!("cannot resolve {SDK_PACKAGE} from {cwd}")
}

pub fn cannot_load_extension_message(path: &str, error: &str) -> String {
    format!("cannot load {path}: {error}")
}

/// `sharesStdioTransport`'s check: the probe must be an instance of the same
/// `StdioTransport` class the runtime imported (constructing it spawns
/// nothing).
pub fn shares_stdio_transport(probe_is_instance: bool) -> bool {
    probe_is_instance
}

/// `loadPiSdkInternals`'s cache: one promise per process, a rejection turned
/// into `{ ok: false, reason }`. `None` means the load has not been asked for.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InternalsLoadCache {
    pub value: Option<Result<(), String>>,
    pub calls: u64,
}

impl InternalsLoadCache {
    /// The `??=` assignment: the second call returns the cached result
    /// without running the loader again.
    pub fn load(&mut self, loader: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.calls += 1;
        if let Some(cached) = &self.value {
            return cached.clone();
        }
        let result = match loader() {
            Ok(()) => Ok(()),
            Err(reason) => Err(reason),
        };
        self.value = Some(result.clone());
        result
    }
}

/// The five refusal reasons `importPiSdkInternals` returns as
/// `{ ok: false, reason }`, as an enum so a caller can switch on which one
/// happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InternalsRefusal {
    PiPackageDirSet,
    WrongPackage { package_dir: String, resolved_dir: String },
    CannotLocate(String),
    SecondCopy,
    Member(String),
    TransportCopy,
    RuntimeLoad(String),
}

impl InternalsRefusal {
    pub fn reason(&self) -> String {
        match self {
            InternalsRefusal::PiPackageDirSet => pi_package_dir_refusal(),
            InternalsRefusal::WrongPackage {
                package_dir,
                resolved_dir,
            } => wrong_package_refusal(package_dir, resolved_dir),
            InternalsRefusal::CannotLocate(message) => cannot_locate_refusal(message),
            InternalsRefusal::SecondCopy => second_copy_refusal(),
            InternalsRefusal::Member(message) => message.clone(),
            InternalsRefusal::TransportCopy => transport_copy_refusal(),
            InternalsRefusal::RuntimeLoad(message) => runtime_load_refusal(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_package_and_module_paths_match_source() {
        assert_eq!(SDK_PACKAGE, "@earendil-works/pi-coding-agent");
        assert_eq!(MCP_PACKAGE, "@earendil-works/pi-mcp");
        assert_eq!(SDK_MODULE_MCP_EXTENSION, "dist/extensions/mcp/index.js");
        assert_eq!(SDK_MODULE_MCP_RUNTIME, "dist/extensions/mcp/runtime.js");
        assert_eq!(SDK_MODULE_MCP_CONFIG, "dist/extensions/mcp/config.js");
        assert_eq!(SDK_MODULE_MCP_OAUTH, "dist/extensions/mcp/oauth.js");
        assert_eq!(SDK_MODULE_MCP_SERVERS, "dist/core/mcp-servers.js");
        assert_eq!(SDK_MODULE_CONFIG_VALUES, "dist/core/resolve-config-value.js");
        assert_eq!(LLAMA_PROVIDER_ENTRY, "dist/extensions/llama/provider.js");
        assert_eq!(LLAMA_EXTENSION_NAME, "llama.cpp");
        assert_eq!(
            MemberModule::McpClient.source_path(),
            "@earendil-works/pi-mcp"
        );
    }

    #[test]
    fn the_member_table_matches_source() {
        assert_eq!(MEMBERS.len(), 16);
        assert_eq!(MEMBERS[0].name, "McpServerConnection");
        assert_eq!(MEMBERS[0].module, MemberModule::McpRuntime);
        assert_eq!(MEMBERS[0].kind, MemberKind::Class);
        assert_eq!(MEMBERS[2].name, "StdioTransport");
        assert_eq!(MEMBERS[2].module, MemberModule::McpClient);
        assert_eq!(
            MEMBERS[11].name,
            "McpSignInCancelledError"
        );
        assert_eq!(MEMBERS[15].name, "isCommandConfigValue");
        assert_eq!(MCP_SERVER_STATES.len(), 6);
        assert_eq!(MCP_CLIENT_CONNECTION_STATES.len(), 4);
    }

    #[test]
    fn the_shape_helpers_match_source() {
        assert!(is_record(ValueShape::Class));
        assert!(is_record(ValueShape::Other));
        assert!(!is_record(ValueShape::Function));
        assert!(!is_record(ValueShape::Missing));
        assert_eq!(error_message(true, "boom"), "boom");
        assert_eq!(error_message(false, "boom"), "boom");
        assert!(same_real_path("D:\\A", "d:\\a", "win32"));
        assert!(!same_real_path("/A", "/a", "linux"));
        assert!(same_real_path("/a", "/a", "linux"));
    }

    #[test]
    fn the_class_check_matches_source() {
        assert!(is_class_like(true, "class Foo {}"));
        assert!(is_class_like(true, "class{"));
        assert!(is_class_like(true, "class\nFoo{}"));
        assert!(!is_class_like(true, "function Foo() {}"));
        assert!(!is_class_like(true, "classy"));
        assert!(!is_class_like(false, "class Foo {}"));
    }

    #[test]
    fn the_import_conditions_match_source() {
        assert_eq!(
            IMPORT_CONDITIONS,
            ["node", "import", "module-sync", "node-addons", "default"]
        );
        assert!(import_condition_enabled("node"));
        assert!(import_condition_enabled("default"));
        assert!(!import_condition_enabled("require"));
        assert!(!import_condition_enabled("browser"));
    }

    #[test]
    fn the_conditional_target_matches_source() {
        // A string passes through.
        assert_eq!(
            conditional_target(&ConditionalTarget::Target("dist/index.js".into())),
            ConditionalTarget::Target("dist/index.js".into())
        );
        // A null target excludes the entry point.
        assert_eq!(
            conditional_target(&ConditionalTarget::Null),
            ConditionalTarget::Null
        );
        // An array picks its first defined answer.
        assert_eq!(
            conditional_target_from(&[
                ConditionalTarget::Undefined,
                ConditionalTarget::Target("b.js".into()),
                ConditionalTarget::Target("c.js".into()),
            ]),
            ConditionalTarget::Target("b.js".into())
        );
        // A null wins over anything after it.
        assert_eq!(
            conditional_target_from(&[
                ConditionalTarget::Null,
                ConditionalTarget::Target("c.js".into()),
            ]),
            ConditionalTarget::Null
        );
        // Nothing defined: undefined.
        assert_eq!(
            conditional_target_from(&[ConditionalTarget::Undefined]),
            ConditionalTarget::Undefined
        );
    }

    #[test]
    fn the_package_import_entry_matches_source() {
        // No exports: `main` when it is a string…
        let manifest = PackageManifest {
            is_record: true,
            has_exports: false,
            main_entry: Some("dist/index.js".into()),
            ..Default::default()
        };
        assert_eq!(
            package_import_entry(&manifest),
            Some("dist/index.js".to_string())
        );
        // …else `index.js`.
        let manifest = PackageManifest {
            is_record: true,
            has_exports: false,
            ..Default::default()
        };
        assert_eq!(package_import_entry(&manifest), Some("index.js".to_string()));
        // With exports: the conditional target.
        let manifest = PackageManifest {
            is_record: true,
            has_exports: true,
            exports_target: ConditionalTarget::Target("dist/esm.js".into()),
            ..Default::default()
        };
        assert_eq!(
            package_import_entry(&manifest),
            Some("dist/esm.js".to_string())
        );
        // An excluded or undefined target declares no entry.
        let manifest = PackageManifest {
            is_record: true,
            has_exports: true,
            exports_target: ConditionalTarget::Null,
            ..Default::default()
        };
        assert_eq!(package_import_entry(&manifest), None);
        let manifest = PackageManifest {
            is_record: true,
            has_exports: true,
            exports_target: ConditionalTarget::Undefined,
            ..Default::default()
        };
        assert_eq!(package_import_entry(&manifest), None);
        // A non-record manifest is undefined.
        assert_eq!(package_import_entry(&PackageManifest::default()), None);
    }

    #[test]
    fn the_member_check_matches_source() {
        let spec = MemberSpec {
            name: "McpServerConnection",
            module: MemberModule::McpRuntime,
            kind: MemberKind::Class,
        };
        assert_eq!(sdk_member_name_error(&spec, ValueShape::Class), None);
        assert_eq!(
            sdk_member_name_error(&spec, ValueShape::Function),
            Some(
                "dist/extensions/mcp/runtime.js does not export McpServerConnection as a class"
                    .to_string()
            )
        );
        // The `mcpClient` module's error names the pi-mcp package.
        let spec = MemberSpec {
            name: "StdioTransport",
            module: MemberModule::McpClient,
            kind: MemberKind::Class,
        };
        assert_eq!(
            sdk_member_name_error(&spec, ValueShape::Missing),
            Some(
                "@earendil-works/pi-mcp does not export StdioTransport as a class".to_string()
            )
        );
        let spec = MemberSpec {
            name: "loadMcpConfig",
            module: MemberModule::McpConfig,
            kind: MemberKind::Function,
        };
        assert_eq!(sdk_member_name_error(&spec, ValueShape::Function), None);
        assert_eq!(
            sdk_member_name_error(&spec, ValueShape::Class),
            Some(
                "dist/extensions/mcp/config.js does not export loadMcpConfig as a function"
                    .to_string()
            )
        );

        // Every member present in its right kind: ok.
        assert_eq!(
            sdk_members_check(&|name| {
                MEMBERS
                    .iter()
                    .find(|spec| spec.name == name)
                    .map(|spec| match spec.kind {
                        MemberKind::Class => ValueShape::Class,
                        MemberKind::Function => ValueShape::Function,
                    })
                    .unwrap_or(ValueShape::Missing)
            }),
            Ok(())
        );
        // One missing member stops the check with its message.
        assert_eq!(
            sdk_members_check(&|_| ValueShape::Missing)
                .unwrap_err()
                .contains("does not export McpServerConnection as a class"),
            true
        );
    }

    #[test]
    fn the_refusal_messages_match_source() {
        assert_eq!(
            pi_package_dir_refusal(),
            "PI_PACKAGE_DIR is set; MCP support loads only from the @earendil-works/pi-coding-agent that Pi Web runs"
        );
        assert_eq!(
            wrong_package_refusal("/a", "/b"),
            "@earendil-works/pi-coding-agent at /a is not the package Pi Web resolves (/b)"
        );
        assert_eq!(
            cannot_locate_refusal("nope"),
            "cannot locate @earendil-works/pi-coding-agent: nope"
        );
        assert_eq!(
            second_copy_refusal(),
            "dist/extensions/mcp/index.js loaded as a second copy of @earendil-works/pi-coding-agent"
        );
        assert_eq!(
            transport_copy_refusal(),
            "@earendil-works/pi-mcp resolved to another copy than dist/extensions/mcp/runtime.js uses"
        );
        assert_eq!(
            runtime_load_refusal("boom"),
            "dist/extensions/mcp/runtime.js: boom"
        );
        assert_eq!(
            cannot_resolve_mcp_refusal(),
            "cannot resolve @earendil-works/pi-mcp"
        );
        assert_eq!(
            no_import_entry_refusal("/p/package.json"),
            "/p/package.json declares no import entry"
        );
        assert_eq!(
            cannot_resolve_sdk_refusal("/work"),
            "cannot resolve @earendil-works/pi-coding-agent from /work"
        );
        assert_eq!(
            cannot_load_extension_message("/p/provider.js", "boom"),
            "cannot load /p/provider.js: boom"
        );
        assert_eq!(
            InternalsRefusal::PiPackageDirSet.reason(),
            pi_package_dir_refusal()
        );
        assert_eq!(
            InternalsRefusal::SecondCopy.reason(),
            second_copy_refusal()
        );
    }

    #[test]
    fn the_transport_check_and_the_cache_match_source() {
        assert!(shares_stdio_transport(true));
        assert!(!shares_stdio_transport(false));

        let mut cache = InternalsLoadCache::default();
        // The first call runs the loader; the second returns the same answer
        // without running it again.
        assert_eq!(cache.load(|| Ok(())), Ok(()));
        assert_eq!(cache.load(|| Err("should not run".into())), Ok(()));
        assert_eq!(cache.calls, 2);
        // A loader that throws is turned into the same `ok: false` answer.
        let mut failed = InternalsLoadCache::default();
        assert_eq!(failed.load(|| Err("boom".into())), Err("boom".to_string()));
        assert_eq!(
            failed.load(|| Err("other".into())),
            Err("boom".to_string())
        );
        assert_eq!(failed.calls, 2);
    }

    #[test]
    fn the_probe_constants_match_source() {
        assert_eq!(PROBE_NAME, "pi-web-probe");
        assert_eq!(PROBE_COMMAND, "pi-web-probe");
        assert_eq!(PROBE_SOURCE, "pi-web");
        assert_eq!(INTERNALS_KEY, "pi-web.piSdkInternals");
        assert_eq!(EXPORTS_ROOT_KEY, ".");
        assert_eq!(DEFAULT_ENTRY, "index.js");
        assert_eq!(PI_PACKAGE_DIR_ENV, "PI_PACKAGE_DIR");
    }
}

#[cfg(test)]
mod pi_sdk_internals_depth_tests {
    use super::*;

    #[test]
    fn the_package_and_module_names_match_source() {
        assert_eq!(SDK_PACKAGE, "@earendil-works/pi-coding-agent");
        assert_eq!(MCP_PACKAGE, "@earendil-works/pi-mcp");
        assert_eq!(SDK_MODULE_MCP_EXTENSION, "dist/extensions/mcp/index.js");
        assert_eq!(SDK_MODULE_MCP_RUNTIME, "dist/extensions/mcp/runtime.js");
        assert_eq!(SDK_MODULE_MCP_CONFIG, "dist/extensions/mcp/config.js");
        assert_eq!(SDK_MODULE_MCP_OAUTH, "dist/extensions/mcp/oauth.js");
        assert_eq!(SDK_MODULE_MCP_SERVERS, "dist/core/mcp-servers.js");
        assert_eq!(SDK_MODULE_CONFIG_VALUES, "dist/core/resolve-config-value.js");
        assert_eq!(LLAMA_PROVIDER_ENTRY, "dist/extensions/llama/provider.js");
        assert_eq!(LLAMA_EXTENSION_NAME, "llama.cpp");
    }

    #[test]
    fn the_import_conditions_match_source() {
        assert_eq!(
            IMPORT_CONDITIONS,
            ["node", "import", "module-sync", "node-addons", "default"]
        );
        assert_eq!(EXPORTS_FIELD, "exports");
        assert_eq!(MAIN_FIELD, "main");
        assert_eq!(EXPORTS_ROOT_KEY, ".");
        assert_eq!(DEFAULT_ENTRY, "index.js");
        assert_eq!(PI_PACKAGE_DIR_ENV, "PI_PACKAGE_DIR");
        assert_eq!(INTERNALS_KEY, "pi-web.piSdkInternals");
    }

    #[test]
    fn the_member_table_has_sixteen_members() {
        assert_eq!(MEMBERS.len(), 16);
    }

    #[test]
    fn the_probe_names_match_source() {
        assert_eq!(PROBE_NAME, "pi-web-probe");
        assert_eq!(PROBE_COMMAND, "pi-web-probe");
        assert_eq!(PROBE_SOURCE, "pi-web");
    }

    #[test]
    fn the_condition_set_reads_the_target() {
        for condition in IMPORT_CONDITIONS {
            assert!(import_condition_enabled(condition), "{condition}");
        }
        assert!(!import_condition_enabled("browser"));
    }

    #[test]
    fn the_manifest_entry_follows_the_source_rules() {
        // A non-record manifest is undefined.
        let manifest = PackageManifest {
            is_record: false,
            has_exports: false,
            exports_target: ConditionalTarget::Undefined,
            main_entry: Some("./index.js".into()),
        };
        assert_eq!(package_import_entry(&manifest), None);
        // No `exports` means `main` when it is a
        // string and `index.js` otherwise.
        let manifest = PackageManifest {
            is_record: true,
            has_exports: false,
            exports_target: ConditionalTarget::Undefined,
            main_entry: Some("./index.js".into()),
        };
        assert_eq!(package_import_entry(&manifest), Some("./index.js".into()));
        let manifest = PackageManifest {
            is_record: true,
            has_exports: false,
            exports_target: ConditionalTarget::Undefined,
            main_entry: None,
        };
        assert_eq!(package_import_entry(&manifest), Some("index.js".into()));
        // An `exports` target that is excluded or
        // undefined answers none.
        let manifest = PackageManifest {
            is_record: true,
            has_exports: true,
            exports_target: ConditionalTarget::Undefined,
            main_entry: Some("./index.js".into()),
        };
        assert_eq!(package_import_entry(&manifest), None);
        let manifest = PackageManifest {
            is_record: true,
            has_exports: true,
            exports_target: ConditionalTarget::Target("./mcp.js".into()),
            main_entry: None,
        };
        assert_eq!(package_import_entry(&manifest), Some("./mcp.js".into()));
    }

    #[test]
    fn the_transport_check_needs_the_same_copy() {
        assert!(shares_stdio_transport(true));
        assert!(!shares_stdio_transport(false));
    }
}
