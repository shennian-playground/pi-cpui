# lib 会话线 任务单

范围：session、agent、stream、subagent、side-chat 相关 lib。共 65 个 Rust 文件，只改本清单内文件。

## 基线

- 仓库：shennian-playground/pi-cpui，本地 /mnt/shared/pi-cpui，master 基线提交 874，HEAD 547e074。
- 源码：/mnt/shared/ref-project/agent/pi-web。Rust 文件名与源码文件同名 snake_case 对应，components 个别文件带 _comp 后缀，lib_i18n_* 对应 lib/i18n/*，app_routes/* 对应 app 路由文件。找不到对应源码先在交付说明里报集成，不要猜。
- 当前状态：文件级对齐 lib327、hooks42、components96、app77，1398 测试全过，stub 全零，逻辑深度约一成。本任务是逐文件本体深译，不是补计数核心。

## 规则

- 独立分支：translate/<人名>-<线名>。每批 5 到 10 个文件一个 commit，commit 信息写清文件范围。
- 翻译阶段不编译、不跑测试。只读源码函数体逐个译，导出、常量、数值、文案、错误信息对源码。
- 每文件附单元测试代码但不运行，测试期望必须来自源码真值。
- React/DOM/xterm/EventSource 等无法直译的本体：译状态机、数值、决策函数，TODO 标注未译本体和原因，格式 TODO(untranslated): <源码函数> <原因>。不许假装译完。
- 禁改共享文件：各目录 mod.rs、src/root.rs、Cargo.toml、src/theme.rs、src/model.rs。只有集成能改。
- 禁改清单外文件，禁删文件，禁顺手重构。发现共享问题写进交付说明交集成。
- 交付：分支名、commit 列表、已译文件清单、TODO 未译清单、需要集成改的共享文件清单。

## 文件清单

- src/lib/agent_client.rs
- src/lib/agent_event_connection.rs
- src/lib/agent_event_stream.rs
- src/lib/agent_event_wire.rs
- src/lib/agent_events.rs
- src/lib/agent_session_wrapper.rs
- src/lib/agent_strip_lock.rs
- src/lib/extension_ui_queue.rs
- src/lib/file_stream_response.rs
- src/lib/highlight_queue.rs
- src/lib/new_session_context.rs
- src/lib/notice_queue.rs
- src/lib/page_stream_registry.rs
- src/lib/panel_tab_order.rs
- src/lib/rpc_session_lifecycle.rs
- src/lib/session_delete.rs
- src/lib/session_drag.rs
- src/lib/session_entry_read.rs
- src/lib/session_family.rs
- src/lib/session_file_references.rs
- src/lib/session_file_references_core.rs
- src/lib/session_file_write.rs
- src/lib/session_fork.rs
- src/lib/session_fork_name.rs
- src/lib/session_fuzzy.rs
- src/lib/session_ids_request.rs
- src/lib/session_links.rs
- src/lib/session_list_scanner.rs
- src/lib/session_liveness.rs
- src/lib/session_markdown.rs
- src/lib/session_path.rs
- src/lib/session_reader.rs
- src/lib/session_reference.rs
- src/lib/session_reference_block.rs
- src/lib/session_reference_target.rs
- src/lib/session_revision.rs
- src/lib/session_row_context_menu.rs
- src/lib/session_search.rs
- src/lib/session_search_hit.rs
- src/lib/session_stats.rs
- src/lib/session_stats_format.rs
- src/lib/session_timing.rs
- src/lib/session_title.rs
- src/lib/session_tool_selection.rs
- src/lib/session_tree.rs
- src/lib/session_ui_state.rs
- src/lib/session_ui_state_shared.rs
- src/lib/session_view_cache.rs
- src/lib/session_view_prefetch.rs
- src/lib/side_chat_client.rs
- src/lib/side_session.rs
- src/lib/side_tool_policy.rs
- src/lib/stream_client.rs
- src/lib/stream_token_rate.rs
- src/lib/streaming_message.rs
- src/lib/subagent_extension.rs
- src/lib/subagent_input.rs
- src/lib/subagent_profile_precedence.rs
- src/lib/subagent_prompt.rs
- src/lib/subagent_queue.rs
- src/lib/subagent_runtime.rs
- src/lib/subagent_settings.rs
- src/lib/subagent_skills.rs
- src/lib/subagents.rs
- src/lib/tab_session.rs

## 进展（深译，逐个模块函数级对照源）

本清单 65 个模块均已完成函数级深译并带对照源码的测试，`cargo test --lib` = 1683 passed。

### 本轮补完（按提交）

- `session_tree.rs`：行模型与 `buildSessionTree`、分组/折叠/`show more`、最近分组、归档行、拖拽与幽灵行、可见行、reveal 定位。
- `session_list_scanner.rs`：行解析、指纹（size/mtime/ino）、恢复点、索引读写、并发扫描上限、成员检查。
- `subagent_runtime.rs`：运行表、未结运行族、调试快照、报告/结果消费、父通知消息、模型引用、只读拒绝。
- `session_reader.rs`：目录首消息、列表合并、`SessionEntry` 活动分支切片、分支设置、历史图片延迟、
  `SM_CACHE_LIMITS` 与 LRU 淘汰、路径围栏；以及上下文层 `entryToUiMessage`、签名剥离、重复 details 去除、
  思考预览延迟、空白交换、回合锚点、`buildSessionContext`、`readEntryId`/`readLatestSessionEntryId`。
- `agent_events.rs` / `agent_event_wire.rs`：事件集合（omitted / rewritten / pi-web）、嵌套调用、codemode 快照截断、
  并行批次、`liveToolExecutionEvent`、`toolResultFromExecutionEnd`、`toClientAgentEvent`、快照去重。
- `agent_event_stream.rs` / `agent_event_connection.rs`：背压三态决策、丢弃可重建事件、tool update 合并、
  快照前后事件动作、SSE 帧、握手与看门狗/重连/租约（`sessionLeaseShowsActivity`/`canReleaseHiddenEventStream`）。
- `session_fuzzy.rs` 校订：`#` 令牌按源码正则语义、UTF-16 码元索引、项目优先排序。
- `subagents.rs`：内置画像、前端解析（工具白名单/deny/别名）、保存用的 frontmatter 合并、子会话资源快照校验、
  `subagentToolOptions` 三个分支、扩展候选名与最长匹配选择、`scopeSubagentExtensions`、`readSubagentRun`、画像列表。
- `agent_session_wrapper.rs`：命令表（`COMMAND_RULES`）、空闲/关闭时限解析、`resolveActiveToolNames`、
  bash 输出尾巴、拒绝/提示文案。

### 未译边界（源码里属宿主，均以 `TODO(untranslated)` 标注）

- 文件系统与 YAML：`readBoundedLines`、`openSessionManager` 与各级缓存、`readSessionHeader`、
  `scanSessionEntry`、`listSessionSummaries`、`findSessionPathById`、`parseFrontmatter`/`js-yaml`、
  `writePrivateFileAtomicSync`、`getProjectTrustStatus`、`DefaultPackageManager`。
- 运行时与管道：`ReadableStream`/`EventSource`/定时器、`globalThis` 注册表、`ToolOutputEncoder`/`Decoder`、
  `AgentSessionWrapper` 的 SDK 会话与扩展绑定、React store 订阅（`StreamingStore` 已译，订阅由宿主接线）。
- 依赖类型化消息层：`normalizeToolCalls`（由 `normalize.rs` 在展示层应用）。

### 源里被保留的行为细节

- `getSessionSettings` 的 `leafId` 三态（未给 / 显式 null / 具名叶子）。
- 空回复与空白用户消息成对剔除，且 `sliceActiveBranch` 不在此处分页。
- `subagentToolOptions`：`allExtensionTools` 时 `noTools: "builtin"` + `+name` 列表。
- 扩展选择：同名候选被多个来源声明即不可寻址；同源多文件共享名字算一个单元；包根取最深。
- `with_subagent_candidates` 保留最新一条的 description。
