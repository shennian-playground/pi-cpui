# 逻辑接真审计（2026-12-29 晚，167 个 clicked 处理逐文件过）

真接的：发送/引导/后续/停止（prompt/steer/follow_up/abort）、模型/thinking/工具预设（set_* 真命令）、压缩（5365f60 起）、侧栏会话/项目菜单、文件上传复制、设置模型保存、右面板文件编辑保存、复制按钮、搜索/时钟/抽屉等纯 UI 开关。

假/半假（待修，按优先级）：
1. 附件按钮：选文件只把 @路径 塞进输入框，图片靠发送时 @token 解析 base64（能发图），但无附件预览/移除/非图片文件处理，web 是 attachedImages 状态机。
2. 文件行 … 按钮：直接打开文件，web 是菜单（重命名/删除/在文件管理器显示等，FileExplorer.tsx:223）。
3. 终端按钮：开系统终端，web 是右面板 terminal tab（注释自认 stand-in；右面板已有 tab 框架但无 terminal 实现）。
4. 主题色板：点选只切明暗，命名主题（雾青/松夜等）颜色不生效（theme.rs 只有 light/dark 两套）；名字已持久化（本轮修 load 丢名）。
5. 语言选择：只记 cfg.selected，不切 i18n、不持久化生效。
6. 生成标题：往会话发真 prompt 污染上下文，web 走独立标题生成；本轮加空会话/运行中守卫。
7. 声音开关：本轮起持久化（cfg sound-enabled，对 web localStorage pi-sound-enabled）。
8. 无 agent 发送：原 mock 假回复，本轮改恢复草稿+错误横幅。

未逐个深挖：settings_dialog 26 处、settings_pages 11 处多为配置表单（保存路径已验模型页，其余页待逐页核对写回）、directory_picker/minimap/worktree 已有真逻辑。
