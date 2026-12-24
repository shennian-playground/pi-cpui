# 派工单 03-lib模型MCP-B

分支：`translate/3-lib-model-mcp-b`（从当前主线 HEAD 切）
工作量：37 条 TODO，21 个文件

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

### src/lib/mcp_server_display.rs
- :7 //! TODO(untranslated): `MessageKey` (`lib/i18n/types.ts`, not in this line's manifest) — the

### src/lib/mcp_sign_in.rs
- :29 //! TODO(untranslated): `runFlow()` / `openMcpSignInConnection()` / `createMcpSignInDeps()` — they need
- :34 //! TODO(untranslated): the registry lives on `globalThis` under `Symbol.for("pi-web:mcp-sign-in")`;

### src/lib/mcp_sign_out.rs
- :190 /// TODO(untranslated): `McpOAuthCredentialStore` / `McpOAuthServerStore` — the SDK's classes

### src/lib/mcp_status.rs
- :19 //! TODO(untranslated): `globalThis` — the store is `StatusStore`, one per process, which the
- :23 //! TODO(untranslated): `samePath()` (`lib/paths.ts`, not in this line's manifest) — it comes in

### src/lib/mcp_test.rs
- :25 //! TODO(untranslated): `openTestConnection()` / `observeTestConnection()` / `closeTestConnection()` /
- :30 //! TODO(untranslated): `globalThis` registries (`Symbol.for("pi-web:mcp-test-flights")`, `…-command-queue`)

### src/lib/mcp_tool_display.rs
- :11 //! TODO(untranslated): `JSON.parse`/`JSON.stringify` in `prettyMcpResultText()` — the crate has

### src/lib/mcp_transport.rs
- :47 /// TODO(untranslated): `sanitizeProjectCommandEnvironment` — `lib/project-command-env.ts` is not in
- :93 /// TODO(untranslated): `createDefaultTransport()` / `StdioTransport` / `getConfigValueEnvVarNames`
- :225 /// TODO(untranslated): `getConfigValueEnvVarNames` — the SDK's own walk (`pi-sdk-internals.ts`).

### src/lib/mcp_undo.rs
- :9 //! TODO(untranslated): `randomUUID()` — the token comes in (`hold_removed_entry()` takes it), so
- :11 //! TODO(untranslated): `setTimeout()`/`clearTimeout()` — a held removal expires by the clock at

### src/lib/model_catalog_refresh.rs
- :86 /// TODO(untranslated): `createModelRuntimeWithExtensions()` (`lib/model-runtime.ts`) and
- :226 /// TODO(untranslated): the source returns a `Promise` and its `finally()` runs on the event loop; the

### src/lib/model_discovery.rs
- :144 // TODO(untranslated): `String.prototype.toLocaleLowerCase()` is locale-aware; `to_lowercase()`

### src/lib/model_discovery_auth.rs
- :151 /// TODO(untranslated): the temporary directory, `ModelRuntime.create()` and its `getError()`,

### src/lib/model_runtime.rs
- :55 /// TODO(untranslated): `SettingsManager.create(cwd, agentDir, { projectTrusted })` is pi's SDK and
- :210 /// TODO(untranslated): `createAgentSessionServices()`, `createModelRuntimeWithExtensions()`,

### src/lib/model_sampling_params.rs
- :14 /// TODO(untranslated): `JSON.stringify()` is JavaScript's; the callback stands in for it.

### src/lib/model_scope.rs
- :124 /// TODO(untranslated): `resolveModelScopeWithDiagnostics()` (minimatch globs, fuzzy matching and the
- :209 // TODO(untranslated): `String.prototype.localeCompare()` is ICU collation; the crate has no locale

### src/lib/models_cache.rs
- :215 /// TODO(untranslated): `Promise.resolve().then(loader).finally()` and the promise identity check are

### src/lib/models_config_store.rs
- :181 /// TODO(untranslated): `node:fs` (`existsSync`, `readFileSync`, `mkdirSync`, `lstatSync`,

### src/lib/oauth_login_text.rs
- :105 /// TODO(untranslated): `lib/i18n/types.ts` (`MessageKey`, `Translate`) belongs to another manifest

### src/lib/plugin_updates.rs
- :166 /// TODO(untranslated): `sanitizeProjectCommandEnvironment()` lives in `lib/project-command-env.ts`,
- :249 /// TODO(untranslated): `getAgentDir()`, `getProjectTrustStatus()`, `SettingsManager.create()` and
- :309 // TODO(untranslated): `nodeCliInvocation()` (`lib/node-cli.ts`) is the host's half of that.
- :440 /// TODO(untranslated): `semver` is a dependency, not part of pi-web's source. The crate has no semver

### src/lib/provider_credential_store.rs
- :41 /// TODO(untranslated): `node:fs` (`existsSync`, `mkdirSync`, `readFileSync`, `writeFileSync`,

### src/lib/provider_usage.rs
- :257 /// TODO(untranslated): `ModelRuntime.create({ refreshOnCreate: false })`, `getProvider()`,
- :553 /// TODO(untranslated): `Date.parse()` also accepts a long tail of implementation-defined formats;

### src/lib/web_plugins.rs
- :170 // TODO(untranslated): `props()` and `onMessage` are live functions pi puts on its in-process event
- :233 // TODO(untranslated): `node:path` (`isAbsolute`, `resolve`, `relative`, `dirname`, `extname`) is the
- :399 /// TODO(untranslated): `node:fs.statSync()` is the host's, so `resolve_web_card_module()` and
- :485 /// TODO(untranslated): `realpathSync()`, `statSync()` and `readFileSync()` are `node:fs`, and
