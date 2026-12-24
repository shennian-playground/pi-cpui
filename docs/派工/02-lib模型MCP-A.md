# 派工单 02-lib模型MCP-A

分支：`translate/2-lib-model-mcp-a`（从当前主线 HEAD 切）
工作量：38 条 TODO，20 个文件

## 铁律
- 只改本单清单内文件；清单外一律不改，发现共享问题写交付说明交集成。
- 共享文件冻结：各目录 mod.rs、src/root.rs、Cargo.toml、src/theme.rs、src/model.rs，只有集成（接线员7号）能改。
- 先 cat pi-web 对应源码函数体再译，不凭导出名猜；导出名/常量/数值/文案/错误信息与源码一致，命名保持现有 snake_case。
- React/DOM/xterm/EventSource/fetch 等无法直译的本体：译状态机/数值/决策函数，TODO(untranslated) 标注未译本体和原因，不许假装译完，不许删 TODO 糊弄计数。
- 每文件附单元测试，测试期望来自源码真值，追加测试模块名唯一（用 _depth_tests 后缀防重名）。
- 翻译阶段不编译、不跑测试（多人环境打架），只做语法自查；编译测试由集成统一做。
- 不要 docs/TODO分类.md「不要」段的 266 条，不要顺手译非核心，不要接真 agent，不要读真会话。
- 每批 5-10 个文件一个 commit，commit 信息写清文件范围；不 merge 别人分支，不 push 主线，只交自己分支。
## 交付格式
分支名、commit 列表、已译文件清单、仍留 TODO(untranslated) 清单及原因、需集成改的共享文件清单。

## 文件与 TODO 清单

### src/lib/builtin_extensions.rs
- :6 //! TODO(untranslated): `createPiWebBuiltinExtensions`, `createSubagentMcpExtensions`,
- :11 //! TODO(untranslated): `runCodemodeSelfTest`'s `definition.execute()` and the QuickJS
- :13 //! TODO(untranslated): `JSON.parse` in `readSettingsExtensions` — the crate has no JSON

### src/lib/deferred_provider_models.rs
- :13 //! TODO(untranslated): `withDeferredProviderModels` returns a `Proxy` that overrides

### src/lib/enabled_models_runtime.rs
- :10 //! TODO(untranslated): `resolveModelScopeWithDiagnostics()` — the SDK's minimatch/fuzzy
- :13 //! TODO(untranslated): `SettingsManager` — `createEnabledModelsSettingsManager`,

### src/lib/extension_frame.rs
- :12 //! TODO(untranslated): the dispose callback re-entering `set()` (`dispose()` may call
- :15 //! TODO(untranslated): `prepareGitBranchSource()` / `createGitBranchSource()` — they

### src/lib/extension_ui_host.rs
- :13 //! TODO(untranslated): `createExtensionUiContext()` — it returns a pi `ExtensionUiContextLike`
- :17 //! TODO(untranslated): `AbortController`/`AbortSignal` — `stopExtensionUi`, the stop signal a
- :20 //! TODO(untranslated): `setTimeout`/`clearTimeout` — the timer is modelled by
- :22 //! TODO(untranslated): `randomUUID()` — ids come from `next_id`, which is a counter, not a UUID.
- :23 //! TODO(untranslated): the web card module resolution (`resolveWebCards`,
- :1405 /// TODO(untranslated): `claim.onMessage(JSON.parse(json))` — the call is reported as

### src/lib/extension_ui_theme.rs
- :11 //! TODO(untranslated): `loadPaletteTheme` — it imports the SDK's
- :15 //! TODO(untranslated): `PaletteTheme`'s inherited `Theme` methods (chalk's own

### src/lib/extension_widgets.rs
- :4 //! TODO(untranslated): the widgets a factory returns are components the page renders

### src/lib/mcp_add.rs
- :9 //! TODO(untranslated): `parseMcpImport()` / `fillMcpImportFields()` / `suggestFreeName()` —

### src/lib/mcp_config_file.rs
- :18 //! TODO(untranslated): `proper-lockfile`, `writeFileExactModeAtomicSync()`, `mkdirSync()` and

### src/lib/mcp_config_key.rs
- :9 //! TODO(untranslated): `createHmac("sha256", randomBytes(32))` — the crate has no crypto

### src/lib/mcp_config_read.rs
- :16 //! TODO(untranslated): `node:fs` (`openSync`/`fstatSync`/`readSync`/`realpathSync`/`lstatSync`)
- :20 //! TODO(untranslated): `lib/codemode-settings.ts`, `lib/mcp-status.ts`, `lib/mcp-sign-out.ts`

### src/lib/mcp_entry_request.rs
- :10 //! TODO(untranslated): `Request`/`Response.json` — the route's HTTP answer is `McpEntryRefusal`
- :13 //! TODO(untranslated): `statSync`/`realpath`/`homedir()`/`getAgentDir()` — the file system and

### src/lib/mcp_host.rs
- :22 //! TODO(untranslated): `HostInstance`/`McpHost` — the registration bookkeeping (sync,
- :27 //! TODO(untranslated): `watchConnection()`/`watchTransport()` add listeners and own `send`,
- :30 //! TODO(untranslated): `node:fs` (`openSync`/`fstatSync`/`readSync`/`realpathSync`) in

### src/lib/mcp_import.rs
- :26 //! TODO(untranslated): `parseJsonc` is a callback (`ParseJsonc`), as everywhere in this crate;

### src/lib/mcp_import_cli.rs
- :11 //! TODO(untranslated): `JSON.parse`/`parseJsonc` is a callback here (`ParseJsonc`), as everywhere in

### src/lib/mcp_import_core.rs
- :11 //! TODO(untranslated): the source's regular expressions (`VALUE_TOKEN`, `PLACEHOLDER_TOKEN`,
- :14 //! TODO(untranslated): `new URL()`/`url.toString()`/`btoa()` — `parse_url()` and `url_to_string()`
- :1601 /// TODO(untranslated): `String.prototype.normalize("NFKD")` — a Unicode decomposition table. This

### src/lib/mcp_import_json.rs
- :557 /// TODO(untranslated): `lib/shell-words.ts` — this is a minimal splitter for the one place the

### src/lib/mcp_import_links.rs
- :30 /// TODO(untranslated): `parseJsonc` — a JSON parser, which this crate has no dependency for.

### src/lib/mcp_read_only_policy.rs
- :10 //! TODO(untranslated): `InlineExtension`/`pi.on("tool_call")`/`pi.getAllTools()` — the crate has
- :14 //! TODO(untranslated): `readSessionToolSelection(ctx.sessionManager.getEntries())`
- :16 //! TODO(untranslated): `SDK_BUILTIN_TOOLS` (`lib/subagents.ts`, not in this line's manifest) —

### src/lib/mcp_secrets.rs
- :16 //! TODO(untranslated): the source's regular expressions — the crate has no regex engine, so each
