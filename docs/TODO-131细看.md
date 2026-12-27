# TODO 131 细看（2026-12-27，功能一个不能砍）
原则：真功能留账排期；已实现/不适用的删注释；拿不准标待测，等并行测试反馈补。

## A 真功能待做（留账）
- session_fork: forkSessionBranch/createSideSession/forkSessionIntoCwd 会话分叉
- model_scope/enabled_models_runtime: resolveModelScopeWithDiagnostics 模型范围解析
- session_title: generateSessionTitle 自动命名
- file_viewer: useFileDraft/saveTextFile 文件草稿保存
- message_view: BashExecutionView loadFullOutput 全量输出、PluginToolCard 插件卡
- mcp_config_read: codemode-settings/mcp-status/mcp-sign-out 三模块
- codemode_settings: projectCodemodePreference/Mode 项目级代码模式
- composer_menus: getVisibleTopBoundary 菜单高度边界
- app_shell: 顶栏下拉（Agents switcher 等）
- chat_minimap/minimap: 会话小地图/大纲
- mermaid_block/plant_uml_block: 图表渲染块
- models_config/mcp_config_comp/mcp_add_server/sidebar_menu/mcp_sign_in_comp: 设置页组件本体（CPUI 已自绘，待核对功能齐不齐）

## B 已实现/不适用（可删注释，待确认）
- parseJsonc 回调类（mcp_import/mcp_import_links/mcp_import_cli）：已有 jsonc-to-json+serde_json
- fs 同步读类（readFileSync/statSync/openSync 等）：Rust std 对应，翻译件已用
- patch/project_groups 的 none 类：本就无未翻译
- pi SDK 接缝类（model_runtime/pi_types/subagent_extension 等）：pi-rust 对应，非 CPUI 功能
- globalThis/Symbol.for/CustomEvent/property-descriptor：JS 运行时概念，Rust 无对应

## C 待测反馈定
- 其余 lib 接缝（transport/async loop/multipart/UTC offset 等）：等并行测试报缺功能再补账。
