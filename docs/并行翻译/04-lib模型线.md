# lib 模型线 任务单

范围：model、provider、mcp、plugin、extension 相关 lib。共 56 个 Rust 文件，只改本清单内文件。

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

- src/lib/builtin_extensions.rs
- src/lib/deferred_provider_models.rs
- src/lib/enabled_models.rs
- src/lib/enabled_models_runtime.rs
- src/lib/extension_dialog_fit.rs
- src/lib/extension_frame.rs
- src/lib/extension_ui_host.rs
- src/lib/extension_ui_theme.rs
- src/lib/extension_widgets.rs
- src/lib/mcp_add.rs
- src/lib/mcp_command.rs
- src/lib/mcp_config_file.rs
- src/lib/mcp_config_key.rs
- src/lib/mcp_config_read.rs
- src/lib/mcp_config_values.rs
- src/lib/mcp_entry_request.rs
- src/lib/mcp_host.rs
- src/lib/mcp_import.rs
- src/lib/mcp_import_cli.rs
- src/lib/mcp_import_core.rs
- src/lib/mcp_import_json.rs
- src/lib/mcp_import_links.rs
- src/lib/mcp_json_error.rs
- src/lib/mcp_override.rs
- src/lib/mcp_read_only_policy.rs
- src/lib/mcp_secrets.rs
- src/lib/mcp_server_display.rs
- src/lib/mcp_sign_in.rs
- src/lib/mcp_sign_out.rs
- src/lib/mcp_status.rs
- src/lib/mcp_test.rs
- src/lib/mcp_tool_display.rs
- src/lib/mcp_transport.rs
- src/lib/mcp_undo.rs
- src/lib/model_catalog.rs
- src/lib/model_catalog_refresh.rs
- src/lib/model_context.rs
- src/lib/model_discovery.rs
- src/lib/model_discovery_auth.rs
- src/lib/model_image_limits.rs
- src/lib/model_onboarding.rs
- src/lib/model_provider_check.rs
- src/lib/model_runtime.rs
- src/lib/model_sampling_params.rs
- src/lib/model_scope.rs
- src/lib/models_cache.rs
- src/lib/models_config_store.rs
- src/lib/oauth_login_text.rs
- src/lib/plugin_updates.rs
- src/lib/provider_credential_store.rs
- src/lib/provider_default_model.rs
- src/lib/provider_listing.rs
- src/lib/provider_listing_runtime.rs
- src/lib/provider_usage.rs
- src/lib/provider_usage_ids.rs
- src/lib/web_plugins.rs
