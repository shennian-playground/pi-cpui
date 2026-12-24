# lib 会话线 任务单

范围：session、agent、stream、subagent、side-chat 相关 lib。共 65 个 Rust 文件，只改本清单内文件。

## 基线

- 仓库：shennian-playground/pi-cpui，本地 /mnt/shared/pi-cpui，master 基线提交 873，HEAD 2fa702a。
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
