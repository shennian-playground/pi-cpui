# 派工单 05-components核心

分支：`translate/5-components`（从当前主线 HEAD 切）
工作量：48 条 TODO，27 个文件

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

### src/components/agents_config.rs
- :1432 // TODO(untranslated): AgentsConfig <div className="agents-feature-setting"> and
- :1436 // TODO(untranslated): Toggle — a <label><input type="checkbox"> wrapper, whose
- :1438 // TODO(untranslated): ModelSelector — the popover's positioning and keyboard

### src/components/ansi_text.rs
- :5 //! TODO(untranslated): `AnsiText`'s `ansi_up` render (`new AnsiUp()`,

### src/components/app_shell.rs
- :1152 /// TODO(untranslated): the top panel dropdowns themselves (Agents switcher,

### src/components/chat_minimap.rs
- :8 //! TODO(untranslated): ChatMinimap/ChatMinimapTurnsList/AssistantOutline the

### src/components/debug_panel_state.rs
- :1054 /// TODO(untranslated): `createDebugPoller` `fetch`/`AbortController`/timer

### src/components/dismiss_button.rs
- :5 //! TODO(untranslated): the `<button>`/`<svg>` body itself (a renderer's job).

### src/components/entry_label.rs
- :5 //! TODO(untranslated): the `<svg>` and `<span>` bodies (a renderer's job).

### src/components/file_explorer.rs
- :1421 // TODO(untranslated): FileExplorer's `return (...)` — the upload pickers
- :1424 // TODO(untranslated): InlineNameInput — the input's selection range (the name
- :1428 // TODO(untranslated): collectDroppedItems()/readDroppedFolder() — the File and

### src/components/file_icons.rs
- :5 //! TODO(untranslated): the `<span className="catppuccin-file-icon">` element

### src/components/file_viewer.rs
- :1365 // TODO(untranslated): highlightedSourceView / SourceCodeRenderer /
- :1372 // TODO(untranslated): useDiffLayout — a ResizeObserver on the viewer's box;
- :1374 // TODO(untranslated): the <img>/<audio>/<video>/<iframe> elements, the
- :1382 // TODO(untranslated): the pick protocol's postMessage plumbing and the
- :1385 // TODO(untranslated): useFileDraft / saveTextFile / rebaseFileDraft — the draft

### src/components/get_started.rs
- :84 /// TODO(untranslated): `ModelsSettingsTarget` is a union in

### src/components/long_lived_ui_tab.rs
- :16 //! TODO(untranslated): `normalizeCustomPanelLines`/`terminalWidth` live in
- :107 /// TODO(untranslated): grapheme segmentation and the East Asian width tables —
- :200 // TODO(untranslated): `applyTerminalModifiers(data, modifiers)` — pi-web

### src/components/mcp_add_helpers.rs
- :7 //! TODO(untranslated): the importer itself — `parseMcpImport`,
- :16 //! TODO(untranslated): `btoa`/`encodeURIComponent` in the example install
- :645 /// TODO(untranslated): `fillMcpImportFields` (pi-web lib/mcp-import-values.ts)
- :680 /// TODO(untranslated): `resolvedConfigValues`, `isCommandConfigValue`,

### src/components/mcp_add_server.rs
- :10 //! TODO(untranslated): McpAddServer/McpImportNotes/McpAddNames/

### src/components/mcp_config_comp.rs
- :11 //! TODO(untranslated): McpConfig/McpConfigView and the row components

### src/components/mcp_config_helpers.rs
- :7 //! TODO(untranslated): the `fetch` round trips themselves (`requestMcpJson`,
- :1393 /// TODO(untranslated): the `fetch(..., { cache: "no-store" })` call and reading
- :2502 /// TODO(untranslated): `new Date(time)`'s local year, month and day — the

### src/components/mcp_sign_in_comp.rs
- :10 //! TODO(untranslated): McpSignInRow/McpSignInAuthorize/McpSignInOutcome the

### src/components/mcp_sign_in_helpers.rs
- :8 //! TODO(untranslated): the requests themselves (`requestSignIn`, the
- :159 /// TODO(untranslated): `new URL(url).href` — there is no URL parser in std, so

### src/components/mermaid_block.rs
- :8 //! TODO(untranslated): MermaidBlock/CodeBlock/PreviewFrame/DiagramZoomDialog

### src/components/message_view.rs
- :4437 // TODO(untranslated): loadThinkingContent's fetch — the cache, the key, the URL
- :4439 // TODO(untranslated): UserMessageView's withUploads — restoreHistoryUploads is
- :4441 // TODO(untranslated): BashExecutionView's loadFullOutput — the URL, the error
- :4443 // TODO(untranslated): MessageCopyButton's copyText — a clipboard call; the
- :4445 // TODO(untranslated): SafeMarkdownBody's useI18n copy and the oversized
- :4448 // TODO(untranslated): useWebCardForCall and PluginToolCard — another file's

### src/components/minimap.rs
- :3 //! TODO(untranslated): this file has no pi-web counterpart — the source's

### src/components/models_config.rs
- :14 //! TODO(untranslated): ModelsConfig and its detail panes (ProviderDetail,

### src/components/oauth_paste_panel.rs
- :46 /// TODO(untranslated): `new URL(url)` and `parsed.href` — there is no URL

### src/components/plant_uml_block.rs
- :7 //! TODO(untranslated): PlantUmlBlock/PlantUmlPreviewBody/PlantUmlImage the

### src/components/session_sidebar.rs
- :114 // TODO(untranslated): the `sidebar` function above draws a placeholder column;

### src/components/sidebar_menu.rs
- :14 //! TODO(untranslated): SidebarMenu/SidebarMenuSurface/MenuItemButton/

### src/components/turn_written_files.rs
- :4 //! TODO(untranslated): the `<div>`/`<button>` bodies and `getFileIcon(name, 12)`
