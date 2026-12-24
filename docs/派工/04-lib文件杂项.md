# 派工单 04-lib文件杂项

分支：`translate/4-lib-file-misc`（从当前主线 HEAD 切）
工作量：54 条 TODO，43 个文件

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

### src/lib/bounded_form_data.rs
- :79 /// TODO(untranslated): parseFormDataWithinLimit — the actual multipart parser

### src/lib/codemode_settings.rs
- :11 //! TODO(untranslated): readCodemodePreference / writeCodemodePreference /
- :16 //! TODO(untranslated): projectCodemodePreference / projectCodemodeMode /

### src/lib/custom_ui_terminal.rs
- :7 //! TODO(untranslated): the JS property-descriptor shape (`enumerable`,

### src/lib/debug_snapshot.rs
- :6 //! TODO(untranslated): the registry getters (`getRpcSessionDebugSnapshots`,

### src/lib/default_cwd_name.rs
- :41 /// TODO(untranslated): reading the process's local UTC offset — Rust std has

### src/lib/default_preferences.rs
- :5 //! TODO(untranslated): writeDefaultPreferences — `SettingsManager`

### src/lib/edit_preview.rs
- :12 //! TODO(untranslated): editPreviewEdits' JSON-string `edits` branch — decoding

### src/lib/exact_system_prompt.rs
- :7 //! TODO(untranslated): createExactSystemPromptExtension — the returned value is

### src/lib/file_manage_client.rs
- :6 //! TODO(untranslated): createFolder / moveFileEntry / deleteFileEntry /

### src/lib/file_tree_visibility.rs
- :8 //! TODO(untranslated): readOnlyGitEnvironment — the SDK's read-only git env is

### src/lib/file_upload.rs
- :255 /// TODO(untranslated): replaceFileContents (async) — the async variant exists

### src/lib/file_upload_client.rs
- :6 //! TODO(untranslated): uploadFiles — `FormData`, `XMLHttpRequest` and progress

### src/lib/forget_requested_cwd.rs
- :6 //! TODO(untranslated): forgetRequestedCwd's `router.replace` and

### src/lib/frontmatter.rs
- :6 //! TODO(untranslated): parseFrontmatter's `js-yaml` load — the YAML parser is a

### src/lib/git_changes.rs
- :6 //! TODO(untranslated): the AbortSignal cancellation and the async read

### src/lib/git_environment.rs
- :5 //! TODO(untranslated): sanitizeProjectCommandEnvironment — removing PORT,

### src/lib/global_settings_file.rs
- :6 //! TODO(untranslated): readGlobalSettings / updateGlobalSettings — the
- :248 /// TODO(untranslated): readGlobalSettings — the lock and file read (see the
- :250 /// TODO(untranslated): updateGlobalSettings — mkdir, lock, the 0600 initial

### src/lib/history_image_response.rs
- :6 //! TODO(untranslated): historyImageResponse — `NextResponse`, `Request` URL

### src/lib/html_preview.rs
- :7 //! TODO(untranslated): grantHtmlPreview's `crypto.randomBytes` token — random
- :9 //! TODO(untranslated): declaredCharset — parse5 finds the `<meta>`; this scan
- :11 //! TODO(untranslated): htmlPreviewPage — the storage shim and the picker are

### src/lib/html_preview_pick.rs
- :6 //! TODO(untranslated): tagHtmlSourceLines / HTML_PREVIEW_PICK_SCRIPT — parse5

### src/lib/http_dispatcher.rs
- :6 //! TODO(untranslated): configureHttpDispatcher / setHttpProxy /

### src/lib/idle_message_read.rs
- :6 //! TODO(untranslated): createIdleMessageReads' async loop — awaiting pending

### src/lib/key_serializer.rs
- :7 //! TODO(untranslated): serializeByKey's async task chaining — the task is a

### src/lib/lib_i18n_format.rs
- :6 //! TODO(untranslated): Intl.RelativeTimeFormat / toLocaleTimeString — `Intl` is
- :9 //! TODO(untranslated): translateMessage's console.warn in development.

### src/lib/lib_i18n_locales.rs
- :6 //! TODO(untranslated): loadLocale's dynamic `import()` chunks — lazy module

### src/lib/markdown_lib.rs
- :6 //! TODO(untranslated): normalizeDisplayMath — the `$$`/fence/raw-HTML pass
- :9 //! TODO(untranslated): loadKatex — dynamic `import()` of the KaTeX chunk.
- :10 //! TODO(untranslated): jumpToMarkdownFragment — `closest`, `querySelector` and

### src/lib/markdown_list_continuation.rs
- :6 //! TODO(untranslated): getMarkdownListIndentEdit — the Tab/Shift+Tab
- :323 /// TODO(untranslated): getMarkdownListIndentEdit — see the module TODO.

### src/lib/npx.rs
- :6 //! TODO(untranslated): runNpx — `execFile` with timeout/cwd and captured

### src/lib/open_in_file_manager.rs
- :26 //! TODO(untranslated): `child_process.spawn`, `detached`/`ignore` stdio,

### src/lib/page_debug.rs
- :23 //! TODO(untranslated): `WeakRef`, `EventSource` and its `write`/`readyState`

### src/lib/patch.rs
- :34 //! TODO(untranslated): none — the module is string parsing and row building;

### src/lib/path_listing.rs
- :17 //! TODO(untranslated): `readdir`, `path.resolve`, `Dirent` and

### src/lib/path_security.rs
- :23 //! TODO(untranslated): `fs.realpathSync` and the platform's `sep` — the

### src/lib/paths.rs
- :24 //! TODO(untranslated): `fs.realpathSync` and Node's `path.win32`/`path.posix`

### src/lib/perf.rs
- :20 //! TODO(untranslated): `crypto.randomUUID`, `performance.now`, the response

### src/lib/pi_sdk_internals.rs
- :37 //! TODO(untranslated): the dynamic `import()`, `pathToFileURL`,

### src/lib/pi_types.rs
- :24 //! TODO(untranslated): the `@earendil-works/pi-coding-agent`,
- :31 //! TODO(untranslated): the session handle's methods — they are the pi SDK

### src/lib/plantuml.rs
- :19 //! TODO(untranslated): `CompressionStream`, `Blob`/`Response`, `TextEncoder`

### src/lib/prism_language_table.rs
- :19 //! TODO(untranslated): the dynamic `import("refractor/<module>")` each entry
- :23 //! TODO(untranslated): the `Syntax` type from `refractor/core` — the prism

### src/lib/prism_languages.rs
- :22 //! TODO(untranslated): `refractor.register`/`refractor.registered` and the

### src/lib/regular_file.rs
- :17 //! TODO(untranslated): `openSync`/`fstatSync`/`readSync`/`readFileSync`/

### src/lib/terminal_client.rs
- :23 //! TODO(untranslated): `fetch` and `AbortSignal.timeout(15_000)` — the network;

### src/lib/terminal_manager.rs
- :36 //! TODO(untranslated): `node-pty` spawn/write/resize/kill, `execFile`, the
