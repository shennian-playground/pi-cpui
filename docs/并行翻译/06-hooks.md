# hooks 任务单

范围：全部 hooks。共 42 个 Rust 文件，只改本清单内文件。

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

- src/hooks/use_agent_session.rs
- src/hooks/use_audio.rs
- src/hooks/use_back_to_close.rs
- src/hooks/use_chat_appearance.rs
- src/hooks/use_custom_project_path.rs
- src/hooks/use_debounced_query.rs
- src/hooks/use_drag_drop.rs
- src/hooks/use_drop_read_marks.rs
- src/hooks/use_enter_send_mode.rs
- src/hooks/use_extension_ui.rs
- src/hooks/use_file_watch.rs
- src/hooks/use_files_placement.rs
- src/hooks/use_font_preferences.rs
- src/hooks/use_group_drag.rs
- src/hooks/use_horizontal_strip.rs
- src/hooks/use_i18n.rs
- src/hooks/use_is_mobile.rs
- src/hooks/use_keyboard_shortcuts.rs
- src/hooks/use_math_plugins.rs
- src/hooks/use_notice_queue.rs
- src/hooks/use_notification_preferences.rs
- src/hooks/use_page_hidden.rs
- src/hooks/use_prism_languages.rs
- src/hooks/use_resizable_panel.rs
- src/hooks/use_scrollbar_visibility.rs
- src/hooks/use_session_catalog.rs
- src/hooks/use_session_event_stream.rs
- src/hooks/use_session_models.rs
- src/hooks/use_session_ui_state.rs
- src/hooks/use_sidebar_motion.rs
- src/hooks/use_skip_offscreen_rows.rs
- src/hooks/use_stored_choice.rs
- src/hooks/use_streaming_selector.rs
- src/hooks/use_terminal_columns.rs
- src/hooks/use_terminal_theme.rs
- src/hooks/use_theme.rs
- src/hooks/use_token_menu.rs
- src/hooks/use_transcript_scroll.rs
- src/hooks/use_turn_navigation.rs
- src/hooks/use_viewport_height.rs
- src/hooks/use_web_cards.rs
- src/hooks/use_worktree_listing.rs
