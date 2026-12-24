# 派工单 06-hooks杂项

分支：`translate/6-hooks-misc`（从当前主线 HEAD 切）
工作量：52 条 TODO，51 个文件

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

### src/hooks/use_agent_session.rs
- :25 //! TODO(untranslated): `handleAgentEvent` (about 390 lines of stream-event
- :32 //! TODO(untranslated): `handleSend`, `executeBash`, `handleAbort`, `loadSession`,

### src/hooks/use_audio.rs
- :21 //! TODO(untranslated): the Web Audio graph itself (`new AudioContext()`,

### src/hooks/use_chat_appearance.rs
- :16 //! TODO(untranslated): `useSyncExternalStore`, the `listeners` `Set` and

### src/hooks/use_custom_project_path.rs
- :23 //! TODO(untranslated): `fetch`, `AbortController`-less awaited responses and

### src/hooks/use_debounced_query.rs
- :15 //! TODO(untranslated): `fetch`, `AbortController`/`AbortSignal` and the

### src/hooks/use_enter_send_mode.rs
- :12 //! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and the

### src/hooks/use_extension_ui.rs
- :28 //! TODO(untranslated): `sendAgentCommand` and the `console.error` strings —

### src/hooks/use_file_watch.rs
- :21 //! TODO(untranslated): `EventSource`, `fetch`, `setTimeout`, `requestIdle*`

### src/hooks/use_files_placement.rs
- :10 //! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and

### src/hooks/use_group_drag.rs
- :37 //! TODO(untranslated): `PointerEvent`, `TouchEvent`, `setPointerCapture`,

### src/hooks/use_horizontal_strip.rs
- :16 //! TODO(untranslated): `WheelEvent`, `getBoundingClientRect`, `querySelector`,

### src/hooks/use_notice_queue.rs
- :19 //! TODO(untranslated): `useReducer`'s `noticeReducer`, the `setTimeout`s and

### src/hooks/use_notification_preferences.rs
- :13 //! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and

### src/hooks/use_resizable_panel.rs
- :38 //! TODO(untranslated): pointer capture, `focus({ preventScroll })`,

### src/hooks/use_scrollbar_visibility.rs
- :14 //! TODO(untranslated): `classList`, `addEventListener`/`removeEventListener`,

### src/hooks/use_session_catalog.rs
- :22 //! TODO(untranslated): `fetch`, `AbortController`, `setTimeout`/`setInterval`,

### src/hooks/use_session_event_stream.rs
- :37 //! TODO(untranslated): `EventSource`, `fetch`, `AbortController`, `setTimeout`/

### src/hooks/use_session_models.rs
- :32 //! TODO(untranslated): `fetch`, `AbortController`, `setTimeout`,

### src/hooks/use_session_ui_state.rs
- :27 //! TODO(untranslated): `fetch`, `BroadcastChannel`, `JSON` and the promise

### src/hooks/use_skip_offscreen_rows.rs
- :28 //! TODO(untranslated): `IntersectionObserver`, `ResizeObserver`,

### src/hooks/use_terminal_columns.rs
- :19 //! TODO(untranslated): `canvas.getContext("2d")`, `measureText`,

### src/hooks/use_terminal_theme.rs
- :8 //! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and

### src/hooks/use_theme.rs
- :31 //! TODO(untranslated): `useSyncExternalStore`/`useCallback` and the module

### src/hooks/use_transcript_scroll.rs
- :31 //! TODO(untranslated): `scrollTo`, `getBoundingClientRect`, `scrollHeight`/

### src/hooks/use_turn_navigation.rs
- :34 //! TODO(untranslated): `getBoundingClientRect`, `scrollTo`, `querySelectorAll`,

### src/hooks/use_web_cards.rs
- :16 //! TODO(untranslated): `fetch`, `AbortController`, `URLSearchParams`, `Set`

### src/lib/powershell_settings.rs
- :30 //! TODO(untranslated): `readGlobalSettings`/`updateGlobalSettings` and the

### src/lib/project_command_env.rs
- :41 //! TODO(untranslated): `createLocalBashOperations`/`createLocalPowerShellOperations`

### src/lib/project_groups.rs
- :14 //! TODO(untranslated): none — the module is grouping and sorting; the

### src/lib/project_identity.rs
- :13 //! TODO(untranslated): `path.win32`/`path.posix` normalize/parse — the OS's

### src/lib/project_trust.rs
- :38 //! TODO(untranslated): `lstatSync`/`readdirSync`/`realpathSync` and the SDK's

### src/lib/prompt_recovery.rs
- :22 //! TODO(untranslated): none — the module is pure string work; the

### src/lib/push_client.rs
- :28 //! TODO(untranslated): `PushManager`, `ServiceWorkerRegistration`,

### src/lib/refreshing_cache.rs
- :13 //! TODO(untranslated): `globalThis`, `Symbol.for`, `Date.now()` and the

### src/lib/request_security.rs
- :33 //! TODO(untranslated): `URL` parsing and `isIP` from `node:net` — the port

### src/lib/rpc_manager.rs
- :88 //! TODO(untranslated): `startRpcSession`'s SDK construction (the rest of the

### src/lib/runtime_home.rs
- :8 //! TODO(untranslated): `homedir()` from `node:os` — the runtime's answer is

### src/lib/search_tree.rs
- :13 //! TODO(untranslated): `localeCompare`'s locale collation — the port uses a

### src/lib/server_process.rs
- :22 //! TODO(untranslated): `process.kill`, `process.exit`, `setTimeout().unref()`,

### src/lib/skill_frontmatter.rs
- :106 /// TODO(untranslated): lib/skill-frontmatter.ts rootIndent 用 js-yaml 的

### src/lib/skill_lock.rs
- :35 //! TODO(untranslated): `existsSync`/`readFileSync` — the filesystem; the path

### src/lib/skill_updates.rs
- :44 //! TODO(untranslated): `fetch`, `execFile("git", …)`, `mkdtemp`/`rm` — the

### src/lib/skills_service.rs
- :11 //! TODO(untranslated): `DefaultResourceLoader.reload`/`getSkills` and

### src/lib/starter_project.rs
- :15 //! TODO(untranslated): `mkdirSync`/`writeFileSync` and `path.join` — the

### src/lib/step_start.rs
- :19 //! TODO(untranslated): `Date`/`toLocaleTimeString`/`toLocaleDateString` — the

### src/lib/text_edit_write.rs
- :22 //! TODO(untranslated): `withFileMutationQueue` (pi SDK), `fs.readFileSync`,

### src/lib/text_preview.rs
- :24 //! TODO(untranslated): `fs.openSync`/`readSync`/`closeSync` and `TextDecoder`

### src/lib/types.rs
- :13 //! TODO(untranslated): the SDK entry types (`@earendil-works/pi-coding-agent`)

### src/lib/web_card_shell.rs
- :30 //! TODO(untranslated): the iframe, `Blob`/`URL.createObjectURL`, `import()`,

### src/lib/web_push.rs
- :35 //! TODO(untranslated): `webpush.sendNotification`, `webpush.generateVAPIDKeys`,

### src/lib/worktree.rs
- :68 //! TODO(untranslated): `execFile("git", …)`, `fs.promises.realpath`/`lstat`,
