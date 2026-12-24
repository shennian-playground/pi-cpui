# 派工单 01-lib会话线

分支：`translate/1-lib-session`（从当前主线 HEAD 切）
工作量：46 条 TODO，41 个文件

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

### src/lib/agent_client.rs
- :171 // TODO(untranslated): sendAgentCommand — the `fetch()` POST, its

### src/lib/agent_event_connection.rs
- :359 // TODO(untranslated): the transport and the state machine's own storage — the `EventSource`

### src/lib/agent_event_stream.rs
- :326 // TODO(untranslated): the transport — `ReadableStream`/`TextEncoder`, the heartbeat and

### src/lib/agent_session_wrapper.rs
- :286 // TODO(untranslated): the wrapper itself — `AgentSessionWrapper`'s SDK session, its

### src/lib/chat_lazy_load.rs
- :7 //! TODO(untranslated): captureScrollAnchor / restoreScrollAnchor — reading

### src/lib/composer_argument_completion.rs
- :7 //! TODO(untranslated): replaceArgumentCompletion — the native `setRangeText`

### src/lib/composer_images.rs
- :9 //! TODO(untranslated): restoreHistoryUploads — `fetch`, response headers and
- :11 //! TODO(untranslated): revokeImagePreview / attachPickedFiles — `URL.revokeObjectURL`

### src/lib/composer_menus.rs
- :7 //! TODO(untranslated): getVisibleTopBoundary / subscribeUpwardMenuMaxHeight —

### src/lib/composer_send.rs
- :7 //! TODO(untranslated): runLockedBuiltinCommand / builtinCommandFocusEffect /

### src/lib/composer_textarea.rs
- :7 //! TODO(untranslated): setTextareaRange / replaceTextareaRange — `setRangeText`,
- :11 //! TODO(untranslated): autoGrowTextarea / scrollTextareaCaretIntoView — style,

### src/lib/draft_store.rs
- :7 //! TODO(untranslated): scheduleStoredDraft's `setTimeout`/`pagehide`/

### src/lib/file_stream_response.rs
- :179 // TODO(untranslated): `createFileBodyStream()` — `fs.createReadStream`, the

### src/lib/new_session_context.rs
- :522 // TODO(untranslated): nothing — every rule here is pure. The sidebar that reports the

### src/lib/session_delete.rs
- :183 // TODO(untranslated): the file work of `deleteSessions()` — `readdirSync`,

### src/lib/session_drag.rs
- :59 // TODO(untranslated): readSessionDrag — `dataTransfer.types.includes(...)`,

### src/lib/session_fork.rs
- :302 // TODO(untranslated): forkSessionBranch / createSideSession / forkSessionIntoCwd —

### src/lib/session_list_scanner.rs
- :354 // TODO(untranslated): `createReadStream` — the host streams the file and calls this with the
- :632 // TODO(untranslated): the file system — `open`/`read`/`stat`/`createReadStream`, the

### src/lib/session_reader.rs
- :90 // TODO(untranslated): Windows paths — `path.resolve`/`path.relative` and `win32.sep` are the
- :629 // TODO(untranslated): `normalizeToolCalls()` — the display tool-call shape belongs
- :1061 // TODO(untranslated): the file system — `readBoundedLines()`/`readBoundedTailLines()`,

### src/lib/session_reference.rs
- :356 // TODO(untranslated): expandSessionReferences is `async` and awaits `resolve()`

### src/lib/session_revision.rs
- :42 // TODO(untranslated): fileFingerprint — `statSync()` supplies size, mtime and

### src/lib/session_row_context_menu.rs
- :43 // TODO(untranslated): dispatchSessionRowContextMenu — `new CustomEvent(name,

### src/lib/session_search.rs
- :441 // TODO(untranslated): the scan itself — `createReadStream`/`open`/`stat`, the resume

### src/lib/session_stats_format.rs
- :38 // TODO(untranslated): toFixed — ECMAScript's `toFixed` rounds exact ties away

### src/lib/session_title.rs
- :529 // TODO(untranslated): generateSessionTitle() — `getApiKey`, `streamFunction`,

### src/lib/session_tool_selection.rs
- :137 // TODO(untranslated): appendSessionToolSelection / appendClearedSessionToolSelection

### src/lib/session_tree.rs
- :965 // TODO(untranslated): Date's own zone — the caller passes the offset it knows; a day on

### src/lib/session_ui_state.rs
- :342 // TODO(untranslated): `loadState()`'s `statSync`/`readRegularFileText`, the

### src/lib/session_view_cache.rs
- :376 // TODO(untranslated): `globalThis.__piSessionViewCache` and

### src/lib/session_view_prefetch.rs
- :185 // TODO(untranslated): revalidateSessionView / prefetchSessionView /

### src/lib/side_chat_client.rs
- :99 // TODO(untranslated): createSideChat / deleteFamilyMember — `fetch()` with its

### src/lib/side_session.rs
- :184 // TODO(untranslated): getCurrentTools — it parses the tool declarations out of the

### src/lib/side_tool_policy.rs
- :49 // TODO(untranslated): createSideChatToolPolicyExtension — the `InlineExtension`

### src/lib/sidebar_actions.rs
- :43 //! TODO(untranslated): `fetch` — the network; the request shapes, the batching

### src/lib/subagent_extension.rs
- :558 // TODO(untranslated): `createSubagentExtension()` — the SDK's `Type.Object` parameter

### src/lib/subagent_prompt.rs
- :373 // TODO(untranslated): `convertToLlm()` and the `DefaultResourceLoader` construction

### src/lib/subagent_queue.rs
- :226 // TODO(untranslated): enqueue's promise — `new Promise`, `resolve`/`reject`,

### src/lib/subagent_runtime.rs
- :733 // TODO(untranslated): the SDK — `createSubagentController()`'s dispatch (`registerSession`,

### src/lib/subagent_settings.rs
- :272 // TODO(untranslated): `readStoredSettings()`'s `readFileSync` and `JSON.parse`,

### src/lib/subagent_skills.rs
- :177 // TODO(untranslated): `createSubagentSkillsBinding()` — `InlineExtension`'s

### src/lib/subagents.rs
- :1747 // TODO(untranslated): the file system and YAML — `readFileSync`/`parseFrontmatter()` in

### src/lib/transcript_notices_server.rs
- :68 //! TODO(untranslated): `readFileSync`/`statSync` and `getAgentDir` — the
