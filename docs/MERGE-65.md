# components 翻译合并（2026-12-30 用户任务：65 个慢慢合并，取最大集，归一化，接上线）

原则：渲染手写、规则引用翻译（provider_usage_summary 形态）。每批：
核翻译规则 vs 手写 → 手写数值换翻译常量/函数 → 翻译有手写没有的补上
（最大集）→ 编译/测试/重启/提交。合并完的文件从零引用清单划掉。

## 进度
- [x] debug_panel.rs — BADGE_CAP_SESSION/COPY_RESET_MS 接线（复制反馈已复制
  1400ms）；BAR/SPARK 120、MAX_NOTCHES 12 手写已一致。剩余翻译规则
  （provider/server cap、ROW_TITLE_MAX）对应行手写未渲染，待渲染补齐时接。
- [x] provider_usage_summary.rs — 已引用（format_*）
- [x] branch_navigator.rs — 已引用（pi_rpc_events）
- [x] mcp_config_comp.rs — 移除 60 秒撤销接线（McpUndoNotice 规则）；
  组开关/测试/登录手写已有。剩余 OAuth 轮询细节待 sign-in 页合并时接。
- [x] models_config.rs — level_color 七色点接思考菜单。剩余
  thinkingLevelMap 编辑器/DeepSeek compat 开关待模型详情扩字段时接。
- [x] agents_config.rs — duplicate_profile_name 接创建副本（-copy/-copy-2
  不覆盖）。剩余草稿/请求体规则待子代理编辑扩字段时接。
- [x] enabled_models_section.rs — FILTER_THRESHOLD(8) 模型过滤框接侧栏。
  剩余 bulk/provider 开关写回规则待 enabledModels 写路径统一时接。
- [x] sidebar_menu.rs — DEFAULT_MENU_WIDTH 208 接 ui::menu_panel。
  MENU_MARGIN/ANCHOR_GAP/SWALLOW_CLICK_MS 待菜单定位统一时接。
- [x] mcp_add_server.rs — MCP_CATALOGS 五个发现链接接 MCP 详情。
  粘贴导入解析待 add pane 扩建时接。
- [x] mcp_sign_in_comp.rs — mcp_sign_in_row_kind 接详情：自带 Authorization
  header 的服务器不显示登录行。
- [x] markdown_body.rs — MARKDOWN_COPY_RESET_MS 接 message_view COPY_RESET_MS。
- [x] mermaid_block.rs — MERMAID_FONT_SIZE 接 mermaid 边标签。ZOOM_* 待
  图表缩放查看器扩建时接。
- [x] chat_minimap.rs — MINIMAP_WIDTH/PADDING/BOTTOM_PADDING/MAX_NODE_GAP
  接 theme/minimap（原手写 36/12/48/50 核对一致）。
- [x] settings_panel.rs — SettingsSection 值接 section 持久化读写。
  PROJECT_SECTIONS 禁用规则待 tab 渲染接 cwd 时用。
- [x] delimited_table_comp.rs — csv/tsv 预览表接文件查看器
  （parse_delimited_table/measure_column_widths/ROW_HEIGHT/GUTTER_WIDTH）。
- [x] plugins_config.rs — status_color 状态点 + SUMMARY_SEPARATOR 接插件页。
- [x] plant_uml_block.rs — plantuml 围栏渲染按钮（plant_uml_svg_url）。
- [x] terminal_panel.rs — TERMINAL_LINE_HEIGHT 接终端行高。
- [x] extension_status_bar.rs — sanitize_extension_status_text 接 notice 文本。
- [x] agent_mini_strip.rs — STRIP_HEIGHT/GAP/DIVIDER/SCROLLER_GAP 接 Agent 条。
- [x] http_proxy_form.rs — 代理地址字段 + HTTP_PROXY_PLACEHOLDER。
- [x] codemode_tool_view.rs — CODEMODE_VISIBLE_CALLS/GAP 接调用列表。
- [x] sidebar_icons.rs — SIDEBAR_ICON_SIZE 接侧栏图标。
- [x] svg_block.rs — svg 围栏图片预览。
- [x] expandable_block.rs — EXPANDABLE_RADIUS 接折叠块。
- [x] skills_config.rs — source_label/SkillScope 接技能分组。
- [x] selector_row.rs — SELECTOR_STAR_*_SIZE 接模型星标。
- [x] settings_section_icon.rs — SETTINGS_SECTION_ICON_SIZE 接设置图标。
- [x] dismiss_button.rs — DISMISS_BUTTON_SIZE 接关闭按钮。
- [x] lock_toggle.rs — LOCK_ICON_SIZE 接 Agent 条锁（14→16 按源码）。
- [x] password_icons.rs — PASSWORD_ICON_SIZE 接眼睛图标。
- [x] system_prompt_panel.rs — system_prompt_body 接空状态。
- [x] tool_definitions_panel.rs — selected_tool_name/declared_tools 接工具面板。
- [x] thinking_icon.rs — THINKING_ICON_SIZE 接灯泡。
- [x] ansi_text.rs — split_reverse_video 接文本块。
- [x] font_settings.rs — FONT_SETTINGS_ICON_* 接刷新图标。
- [x] get_started.rs — CHECK_ICON_SIZE 接复制对勾。
- [x] frontmatter_card.rs — frontmatter_card_spec 接 md 预览卡片（标题/标签/键值）。
- [x] provider_icon.rs — provider_icon_label/font_size/badge 接 provider 行。
- [x] model_context_window.rs — model_context_invalid 接字段校验提示。
- [x] tab_bar.rs — TAB_PADDING/GAP/ICON/FONT/CLOSE 接右栏标签条。
- [x] entry_label.rs — ENTRY_LABEL_PADDING_X/FONT_SIZE 接消息操作标签。
- [x] settings_ui.rs — LIST_ACTION_ICON_SIZE 接 ui banner 图标。
- [x] session_search.rs — session_search_shows_results 接搜索开关。
- [x] sidebar_toast.rs — DEFAULT_TOAST_DURATION_MS 接 TOAST_DURATION_MS。
- [x] mobile_minimap.rs — MOBILE_MINIMAP_ICON_SIZE 接 minimap 锁。
- [x] image_preview.rs — PREVIEW_CLOSE_ICON_SIZE 接关闭图标。
- [x] long_lived_ui_tab.rs — FONT_PX 接源码行字号。
- [x] debug_panel_boundary.rs — DEBUG_PANEL_BOUNDARY_FONT_SIZE 接调试标题。
- [x] session_tree_comp.rs — ROW_TITLE_MAX 接侧栏常量。
- [x] quote_selection_popover.rs — build_quoted_selection/QUOTE_VIEWPORT_MARGIN 接引用浮窗。
- [x] side_tab_state.rs — SIDE_TABS_KEY_PREFIX 接右栏。
- [x] session_catalog_helpers.rs — MERGE_RESET_KEYS 接侧栏。
- [x] worktree_create_form.rs — worktree_can_submit 接创建表单。
- [x] session_chat_panel.rs — RETRY_MS 接右栏。
- [x] new_session_context_bar.rs — picker_props 接 composer。
- [x] project_trust_dialog.rs — MCP_LISTING_TIMEOUT_MS 接 MCP 详情（信任对话框本体待新页）。
- [x] web_card_frame.rs — WEB_CARD_MODULE_CACHE_MS 接右栏（web 卡片本体无原生 DOM，待扩展页）。
- [x] custom_ui_key_input.rs — as_bracketed_paste 接右栏。
- [x] file_text_editor.rs — editor_wrap 接右栏。
- [x] oauth_paste_panel.rs — oauth_paste_can_submit 接设置。
- [x] pi_web_title.rs — BRAND_TEXT 接侧栏。
- [x] plugin_tool_card.rs — 组件名接右栏（web 卡片本体待扩展页）。
- [x] plugin_ui_card.rs — shows_plugin_ui_card 接右栏。
- [x] pwa_registration.rs — 版本 fallback 接 app（原生无 SW）。
- [x] open_session_context.rs — 默认 handler 接聊天窗。
- [x] web_card_context.rs — 默认 context 接右栏。
