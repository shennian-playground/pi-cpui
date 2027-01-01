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

**已补齐（2026-12-31 三审）**：会话行菜单（置顶/重命名/分叉/已读未读/归档/插入对话/复制 ID/删除）与 fork_session_branch（5d23882）；项目分组菜单重置名/文件管理器（d4c3e83）；composer 会话引用 chip（d4c3e83）；QueuedMessageRow 面板（8fae1f7）；Recall queue（8948eca）；Retry banner（2402e49）；图片输入警告（da5aac5）；MissingCwdBanner（3baa82a）；ModelErrorBanner（6112837）；transcript notices 4 类（3c6ea72）；turn anchors 全规则；session_tool_selection pin；stopReason/errorMessage 渲染；queue modes RPC 推送；GetStarted 空页（7e78bd2）。

**已补（2026-12-31 四审）**：后台推送→桌面通知（notify-send，8f9f426）；hero 版本号读真实 pi-web/pi 包版本 + npm latest 更新链接（8f9f426）；MCP 会话连接状态从会话系统提示词 codemode 段推导（bd6deb0）；markdown：真实字形宽度（Ui::measure_text）、flowchart 边标签、class/er 关系框线（dc0cb3d）；中文假斜体角度改 Chromium 0.25 剪切（14.036°）；i18n 语言切换（cpui 全局文本过滤器 + zh-CN 反向字典含模板匹配，6 语言，持久化，5aad401）。

**性能（2026-12-31，大 session 108MB 审计）**：⑨统一增量索引 `lib/session_index.rs`（一次按行解析同时产出 stats/回合数/active_ms+标题/系统提示段/MCP 会话态/工具 pin/分支行；108MB 冷扫 371ms 一次，之后各视图 µs；LRU 16 条/512MB）；启动后台预暖最新 12 个会话；侧栏悬停 100ms 预取（prefetch_plan 立即/悬停）；scroll_perf 加 p95 预算门禁（chat 8ms/sidebar 3ms，PI_CPUI_PERF_NO_GATE 可关）。修了 5 处全文件读：①select_session 的 attach_transcript_notices（notices 全关跳过 + 缓存）②read_session_tool_selection_file（反向 memchr 扫描 + 增量缓存，425→48ms 冷/19µs 命中）③session_active_ms_and_title（增量 + serde_json，826→265ms 冷/19µs 命中）④count_file_user_turns（增量，原先每帧重读整文件）⑤sidebar search_hits（1MiB 流式分块 + ASCII 小写缓冲，不再整文件 read_to_string+lowercase）。⑥session_stats_from_file（增量 + serde_json：108MB 冷 263ms / 命中 16µs）⑦system_sections_from_session_file（增量 + serde_json：冷 86ms / 23µs）⑧branch_tree_rows（原先 19MB 文件跑 60s+ 不结束——通用树 walk 每步克隆整棵子树 O(n²)；改扁平 parent/children/label 状态 + 增量解析 + 迭代 DFS：108MB 冷 573ms / 命中 29µs，并加单测对比旧 tree walk 输出）。


**性能（2027-01-01，点开会话卡顿追查）**：`select_session` 冷打开 115MB 会话时同步做三件全文件读，主线程卡 ~1s：①`read_session_tool_selection_file` 触发统一索引冷解析 ~780ms；②`file_stats` 仍走独立的整文件 usage 扫描（另存 `pi-cpui-file-stats.txt`）~350ms；③首帧 minimap 的 `count_file_user_turns` 在索引冷时也会同步整文件解析 ~380ms（即便后台预热进行中也会重复解析）。修复：`file_stats` 改为委托统一索引 `file_totals`（实测 totals 与旧实现完全一致，且不再写独立缓存）；`select_session` 在索引未缓存时把工具 pin + usage 放入后台线程，打开路径只读 tail（~4-7ms）+ 首帧延迟取 `user_turn_count_cached`（无同步解析）；会话索引加 per-path 锁避免 hover/启动预热与点击重复解析；发消息前若 pin 仍未回则 `flush_session_meta_before_prompt` 保证 set_tools 在 prompt 之前； notices 也改后台构建（缓存命中仍同步）。实测 115MB 冷打开：select 6ms + 首帧 20ms（之后 1ms 帧），热切 4ms；旧路径冷打开 ~1.1s。
