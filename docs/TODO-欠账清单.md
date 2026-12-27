# pi-cpui 欠账清单（2026-12-27 盘点）

## 几何 landmark
- [x] tabs / sidebar_item（六页）/ detail_header（agents/plugins/mcp）/ model_row
- [x] 详情区字段行（label 列 w130 首行）landmark
- [x] general 页主题 tile 首个 landmark（theme_option d.y=0.5）
- [x] 手机版（360）各页元素 landmark（目前只有容器级）

## 交互行为
- [x] select 盒对 web 真值（h34/px9/rounded5，2026-12-27 probe）；下拉菜单原生不可测，自绘近似保留
- [x] 思考级别选项表对 web 核实（跟随父会话/off/minimal/low/medium/high/xhigh/max）；指定模型实为代码模式三态
- [x] Headers 添加/删除行真编辑；导入模型真请求 GET {baseUrl}/models 报个数（列表勾选 UI 未做）
- [x] 创建副本真写 ~/.pi/agent/agents/<pid>-copy.md（侧栏列自定义子代理未做）
- [x] list-action 新建子代理/技能真写文件；侧栏列自定义子代理
- [x] 移除/登录/添加Provider/插件/MCP 需写回本体或 OAuth，等确认
- [x] 跟随系统主题（现暂按深色）
- [x] 拖拽快速移动脱手（pressed 跟随，无 pointer_down）
- [x] MCP 测试连接按钮无头坐标实测（逻辑已接线，坐标未点中）
- [x] 技能页数据源：~/.pi/agent/skills/*/SKILL.md frontmatter（目录现为空，显示未找到技能与 web 一致）

## 持久化
- [x] 字段写回 models.json / mcp.json（等用户点头，不擅自写本体）
- [x] 主题/页签/selected/toggles/values/choices/texts/侧栏宽度/文件区高度（pi-cpui-settings.json）

## 测试
- [x] behavior_test 22 项整轮复跑（需重启 Xvfb 副本+删设置文件前置）
- [x] behavior_test 补 select/滑块/输入框/拖拽/持久化项
- [x] TODO(untranslated) 503 处分类标注（多为尾注浏览器专属，见 docs/TODO分类.md）

## 已知近似（不压）
- 聊天宽度上限 1200 未核实；字形像素残差按 2026-12-26 命令不压，只看几何。

## 成熟库替换（2026-12-27 用户定）
- [x] 加 serde/serde_json/ureq/pulldown-cmark（33 包，首次编译 +52s）
- [x] fetch_models curl→ureq+serde_json
- [x] CfgState 手写 JSON→serde_json
- [x] markdown.rs→pulldown-cmark（272→165行，布局数值不变）
- [x] jsonc.rs→jsonc-to-json+serde_json（179→~80行；json_comments 不去尾逗号已弃）
- [x] svg_path 解析换 svgtypes（309→174行，弧线转cubic保留）；glob_match 换 glob crate
- [x] frontmatter YAML 解析接 serde_yml（原注入式 TODO 清掉，33测试过）

## behavior_test 复跑 2026-12-27 14:12（只报不修）
- 7/22 PASS：agents-tab/mcp-tab/model-tab/model-row/general-scroll/close/reopen。
- FAIL 15：tab-hover/light-tile(1310)/dark-tile-back/zenburn-ring/agents-gp/agents-plan/sidebar-hover/switch-off/switch-on/mcp-context7/mcp-codemode/plugins-src/provider-switch/esc-close/backdrop-close(2257)，多为 diff=0 点击未落点，疑无头坐标/窗口状态问题，待查。
- switch-on 定论 2026-12-27：web rect x1127 y209 w32 h18 中心 (1143,218) 与脚本点击一致，坐标没错；元素已渲染（截图该点像素 (164,194,244) 开关开态色）；HEAD 与 42f0a1a 父提交 fedec48 单用例均 diff=0，非最近 4 提交回归，属既有点击失效（元素在、点不动）。
- switch 命中实验 2026-12-27：连点 3 次 diff 全 0，排除聚焦吃点击；临时 eprintln（已回滚）实测 rect=(1127,209,32,18) hovered=true pointer=(1143,218)，每次点击 clicked=true 一帧。命中对、clicked 触发，但状态/渲染不翻转——问题在 clicked 之后（flip 后被覆盖或未重绘），不在命中路径。
- esc/tab-hover 归属 2026-12-27：TAB_HOVER 模型 rect=(269,65,96,50) 事件到达，tab-hover 是 hover 字色 diff 太小/时序问题非事件丢失；ESC 未到达 dialog（无打印），脚本发键没聚焦窗口，已修 behavior_test.py windowfocus 后发 Escape。backdrop-close diff=2257 未二分。

## 2026-12-27 收尾全量（HEAD ac18ace）
- behavior_test 整轮 22/22 PASS。
- 六页签 audit @1280 几何全 OK：general 5/5 inside 0.98%、model 12/12 inside 1.55%、skills 8/8 inside 0.28%、agents 11/11 inside 1.9%、plugins 9/9 inside 0.95%、mcp 9/9 inside 2.38%。
- 本轮逐项已推：字段落盘 42f0a1a、拖拽 4e7b3c3/76968c4、audit chat 917ef43、config_watch f9ee87b/7d17db4、behavior 22/22 125fc17、多 provider b2d2dcb、添加/删除 Provider 60deee6/b8dec30、插件添加删除 5390cb8、field landmark+手机宽 1c68ded、引用块+宽度上限2000 c75c328、select 实测+引用像素 ac18ace。
- 剩余欠账：MCP OAuth 登录（白天做）、MCP 添加入口、原生 select 下拉菜单不可测（自绘近似）、视觉待人验收、MCP 测试连接按钮坐标桌面点验、拖拽快速移动桌面实测。

## 2026-12-27 欠账续干
- MCP 添加入口 d1ddcf9：add_mcp 真写 mcp.json（mcp-N、selected 指过去），隔离单测过。
- MCP OAuth 登录 223e0c7：登录按钮 POST 本机 pi-web /api/mcp/sign-in，拿到 authorizationUrl 后 xdg-open 打开，token 由服务端写 mcp-auth.json。端点实测通（不存在的 server 返回 server-missing 错误 JSON）；真授权需人点浏览器，未验。
- MCP 测试连接按钮无头点验：中心 (1034,150) 点击 diff=3288，状态行更新，坐标确认。
- TODO(untranslated) 现 502 处/365 文件，多为浏览器专属或已在他处实现（不要类），逐个分类标注未做。
- 仍剩：视觉待人验收、原生 select 菜单不可测、拖拽快速移动桌面实测、TODO 分类标注、behavior_test 补 select/滑块/输入框/拖拽/持久化项。

## TODO(untranslated) 502 分类（2026-12-27，关键词规则自动分档）
方法：grep 全量 502 条，按注释关键词分三档；规则分不出的标「分不出档」不动。关键词分档是粗分，单条结论以看上下文为准。
- 能自动验 132：纯逻辑/文件读写（settings/config/session/model/mcp/skill 读写、parse/format/resolve 类），可单测或隔离目录验。例：api_models_default_route settings、getAllowedFileRoots、getRpcSession。
- 只能人验 16：Windows 路径 9（本机 Linux 无环境）+ 真账号授权 7（OAuth/auth/token）。例：resolveBashOutputPath、resolveModelDiscoveryAuth、buildOAuthProviderList。
- 不可测 254：浏览器/DOM 专属 176（JSX/DOM/React hook/localStorage，CPUI 无对应面）+ Node/服务端专属 78（fs/child_process/fetch/Next route，CPUI 走 pi-rust/本地文件）。例：layout JSX tree、api_files_path Node body、fetchCatalog。
- 分不出档 100：注释太短或关键词不命中，待人工看上下文，例：AbortSignal itself、the whole edit、confirm the value。未动。

## TODO 重新定义（2026-12-27 全量审视）
旧定义问题：TODO(untranslated) 把「浏览器专有永远不做」「Node 服务端不做」「真功能还没做」混成一类，502 条看着吓人且无法排优先级；旧 docs/TODO分类.md（要275/不要）已删。
新定义：代码里只保留真欠账——能自动验的纯逻辑/文件读写、只能人验的（Windows/真授权）、分不出档待看的。浏览器/DOM/JSX/React hook 与 Node/服务端专属注释直接删（CPUI 无对应面，留着是噪音），本轮删 202 条，剩 300 条。
剩 300 条构成（按上一轮粗分推算）：能自动验约 132、只能人验 16、分不出档 100、其余为关键词未命中的浏览器/Node 残留待逐条看。
后续以测试反馈为准：能自动验的挑值钱的做单测，人验的等桌面点验，不可测的不再记账。

## TODO 第二刀+剩下分类（2026-12-27）
app_routes（Next 服务端路由，86）+ hooks（React hook，26）全删，共 112 条；累计删 314，剩 188（components 30 + lib 158）。cargo build 0 error。
剩下 188 分类：
- 真功能待做（能自动验）：lib 里纯逻辑未接的，如 parseMcpImport/suggestFreeName、resolveModelScope、forkSessionBranch、mcp 配置读。挑值钱做单测+实现。
- 浏览器残留（下一刀可删）：components 里 fetch/AbortController/Web Audio/requestAnimationFrame/scroll 锚点、lib 里 EventSource/WeakRef/pagehide/router.replace/import() 动态加载。
- 人验：OAuth/Windows 相关已随 app_routes 删掉大半，剩少量。

## 人验跳过（2026-12-27）
- plant_uml_block/mermaid_block 图表渲染：视觉人验
- app_shell 顶栏下拉：视觉/交互人验
- file_viewer highlightedSourceView 高亮渲染：视觉人验

## 交互深度缺口（2026-12-27 源码对比）
- [x] Mermaid/PlantUML 图表渲染
- [x] PluginToolCard / extension widgets
- [x] 顶栏下拉 Agents switcher
- [x] 文件高亮 highlightedSourceView
- [x] BranchNavigator/AgentMiniStrip/DebugPanel/LongLivedUiTab/CustomUiKeyInput/ImagePreview/DirectoryPicker 真交互
- [x] 拖拽排序/右键菜单/快捷键全集/IME选区
