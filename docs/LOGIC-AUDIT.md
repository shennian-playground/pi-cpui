# 逻辑接真审计（2026-12-29 晚，167 个 clicked 处理逐文件过）

真接的：发送/引导/后续/停止（prompt/steer/follow_up/abort）、模型/thinking/工具预设（set_* 真命令）、压缩（5365f60 起）、侧栏会话/项目菜单、文件上传复制、设置模型保存、右面板文件编辑保存、复制按钮、搜索/时钟/抽屉等纯 UI 开关。

假/半假（待修，按优先级）：
1. 附件按钮：选文件只把 @路径 塞进输入框，图片靠发送时 @token 解析 base64（能发图），但无附件预览/移除/非图片文件处理，web 是 attachedImages 状态机。
2. ~~文件行 … 按钮~~ 已接真 1e62dea：菜单七项（插入路径/复制绝对路径/下载/文件管理器显示/重命名/新建文件夹/删除确认）。
3. 终端按钮：开系统终端，web 是右面板 terminal tab（注释自认 stand-in；右面板已有 tab 框架但无 terminal 实现）。
4. ~~主题色板~~ 已接真 9732b18：13 套 palette 从 globals.css data-theme 机械提取。
5. 语言选择：只记 cfg.selected，不切 i18n、不持久化生效。
6. ~~生成标题~~ 已接真 bbc05e7：ephemeral pi -p --no-session、session_info 追加、状态标签。
7. 声音开关：本轮起持久化（cfg sound-enabled，对 web localStorage pi-sound-enabled）。
8. 无 agent 发送：原 mock 假回复，本轮改恢复草稿+错误横幅。

settings 核完（2026-12-30）：cfg 变更即持久化；模型/MCP/插件保存真写文件；chat-width 真驱动栏宽。存了但没消费的：默认展开思考块/选中文字浮窗/发送按键（CPUI 无 modifier API）/引导后续送达方式/提示四开关/文件浏览器位置/内置工具/网络代理/字体名与字号；注册推送无原生等价。reset 按钮已接真。
