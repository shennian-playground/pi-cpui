# 逻辑接真审计（2026-12-29 首审；2026-12-31 二审：settings 全部核完，legacy 工具删并入 ui_lab）

真接的：发送/引导/后续/停止（prompt/steer/follow_up/abort）、模型/thinking/工具预设（set_* 真命令）、压缩（5365f60 起）、侧栏会话/项目菜单、文件上传复制、设置模型保存、右面板文件编辑保存、复制按钮、搜索/时钟/抽屉等纯 UI 开关。

假/半假（待修，按优先级）：
1. ~~附件~~ 已接真：attached_images 状态机（预览/移除/10张/10MB/image mime）。
2. ~~文件行 … 按钮~~ 已接真 1e62dea：菜单七项（插入路径/复制绝对路径/下载/文件管理器显示/重命名/新建文件夹/删除确认）。
3. ~~终端~~ 已接真：右面板 terminal tab。
4. ~~主题色板~~ 已接真 9732b18：13 套 palette 从 globals.css data-theme 机械提取。
5. 语言选择：只记 cfg.selected，不切 i18n、不持久化生效。
6. ~~生成标题~~ 已接真 bbc05e7：ephemeral pi -p --no-session、session_info 追加、状态标签。
7. 声音开关：本轮起持久化（cfg sound-enabled，对 web localStorage pi-sound-enabled）。
8. 无 agent 发送：原 mock 假回复，本轮改恢复草稿+错误横幅。

settings 复核（2026-12-31 二审）：默认展开思考（app.rs:1147 set_thinking_default_expanded）、发送按键（chat_input.rs:851 ctrl_enter）、引导/后续送达（steeringMode/followUpMode 写 settings.json）、提示四开关（write_pi_notice 写 notices.*）、文件浏览器位置（session_sidebar.rs:326）、内置工具（defaultTools 写 settings.json）、字体名与字号（fonts.rs ui-weight/mono-weight/chat-font-size）、网络代理（2a10a6e http.rs configured_proxy 读 httpProxy）全部已接真。仍缺：语言选择（i18n，用户定以后做）、后台推送（无原生等价）；已补：top panel Escape/外点关闭（0ff23dc，app.rs 调用 lib/top_panel_dismiss 规则，此前有库未接线）。已补：session_tool_selection 会话 pin（8f5a619）、turn anchors 全规则（376e84b/6dc72d9）、stopReason/errorMessage 渲染（0b60632/e348041/35634e2）、queue modes RPC 推送（56ed178）。

**大缺口（未做）**：MCP 会话连接状态（pi-web 的 origin:"session" 来自 server 端 mcp-host；cpui 无结构化来源，发 /mcp 会污染会话，不做；下批候选）。①会话行菜单只有置顶/归档/读未读，pi-web 完整菜单（open-new-tab/insert-into-chat/copy-id/rename/fork/delete）缺失，fork 需移植 lib/session-fork.ts 207 行；②项目分组菜单简化版；③排队消息行 QueuedMessageRow 缺失（pi RPC 只回 pendingMessageCount）；④transcript notices 消息级 4 类未接（需移植 transcript-notices-server 514 行）。lib/ 下未调用模块多为 pi-web server HTTP API 翻译（subagents/provider_listing 等），cpui 不走 HTTP，属正常死代码。reset 按钮已接真。
