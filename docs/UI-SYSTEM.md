# UI 体系收敛（2026-12-30 用户方向：慢慢解决手写 UI 重复，形成自己的 UI 体系）

## 现状盘点（2026-12-30 实测）
- `src/components/` 100 个文件 91257 行；真渲染（用到 `Ui<`）的只有 11 个：
  settings_pages(1430)、chat_window(4907)、app_shell(3766)、message_view(7172)、
  chat_input(3691)、settings_dialog(1311)、file_icons、minimap、
  project_worktree_picker、session_sidebar(4790)、directory_picker。
- 其余 ~89 个是纯逻辑翻译（常量/几何/格式化/测试），零渲染。它们与手写渲染
  重复的方式：手写处把同一组数字/规则再写一遍，翻译模块只剩测试在守。
- 重复形状实测：`hover HOVER` 72 处、`children_with_response` 213 处、
  `rounded(6)` 44 处；按钮/横幅/chip/菜单行/字段行各文件各写一份
  （config_button、ptr、toggle_switch、select_box、checkbox_row 已是
  settings 侧的雏形，但只在 settings 用）。

## 原则
1. 原语进 `src/ui.rs`：一个形状一个函数，几何/颜色数值只在原语里出现一次，
   注释标 pi-web 出处。调用点只传语义（Tone、标题、正文、是否可关）。
2. 迁移按渲染文件逐个来，每批：抽原语 → 迁调用点 → 编译/测试/重启/提交。
   不大爆炸重写，不改视觉数值（迁移前后像素一致，用户验收口径不变）。
3. 纯逻辑翻译模块：被原语/渲染真正引用后保留；只剩测试守常量的，
   数值并入原语注释后删模块（删前列清删什么、留什么、怎么恢复）。
4. 新 UI 一律先找原语，没有再加原语，不在调用点手写形状。

## 原语清单（按重复度排）
- [x] banner（Tone/标题/正文/可关）— ModelNoticeBanner 形
- [x] chip（Tone/填充）— BadgeRun 形
- [x] icon_button（方形 ghost）
- [x] ghost/text button（config_button 上提 ui.rs）
- [x] menu_row / menu_panel（项目菜单已迁，其余菜单逐个迁）
- [x] field_label/field_box/group_label/section_title/section_desc 上提
- [x] section_header（section_title+section_desc）
- [x] toggle/checkbox/scope_tag/status_dot/ptr/hover 上提；select 上提（ui::select 状态外置）
- [x] tooltip 包装（ui::tooltip 全局一套，生产调用点全迁）
- [x] pre_scroll（工具输出/详情 pre 边框滚动框）

## 迁移顺序
1. chat_input 横幅群（scope/compact/notice）→ banner
2. debug SSE chip → chip；各处 icon 按钮 → icon_button
3. settings_pages 原语上提 ui.rs，settings_dialog 共用
4. session_sidebar / app_shell 菜单行 → menu_row
5. message_view 卡片框 → scroll_frame
6. 纯逻辑模块逐个核：引用了留、只剩测试的并入后删
