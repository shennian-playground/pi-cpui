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

## 侧栏浮层菜单（2026-01-02）
pi-web 只有 `<SidebarMenu>` 一个菜单组件（components/SidebarMenu.tsx，portaled
到 document.body），所有侧栏弹菜单（行菜单、项目组菜单、归档三种、上传）都是
它按不同 items 渲染。cpui 侧统一为：
- 状态：`ShellMenu`（sidebar_menu.rs）：Row(path) / Group(cwd) / Archive(Bar|
  Group|Row) / Upload，`open_shell_menu` 取唯一打开的那个，`close_shell_menus`
  全关；点任一 ⋯ 先关其它菜单（互斥）。`group_menu` 按 cwd（=project.key），
  与 `group_rename`/`group_delete_confirm` 一致。
- 数据：`lib/sidebar_menus.rs` 的 `session_menu_items` / `group_menu_items` /
  `archive_menu_items` / `archive_group_menu_items` / `upload_menu_items`
  （标签、图标、shortcut、danger、disabled、顺序都在那里，均照 web 源码）。
- 渲染：`ui::sidebar_menu_surface`（w=menuWidth、p4、radius8、1px border、bg、
  shadow 0 6 20 rgba(0,0,0,.10)）+ `ui::sidebar_menu_entries`（分隔线
  h1 my4 mx2；行 h28 px8 gap8 radius5；左槽 14；shortcut 10px mono dim 右对齐；
  disabled .45；danger 红字 + hover 红 8%）+ `ui::menu_question_answers`
  （删除问句：12px 正文、6 间隙双按钮、确认 #ef4444）。
- 宽度（web `menuWidth`）：行 208 / 项目组 264 / 归档组 248 / 归档栏 280 /
  上传 208。放置 `place_sidebar_menu` 从 ⋯ 的 rect，align_end，下方 4px，
  翻上，8px 视口边距。
- 禁止：把菜单内嵌进列表流（会推挤会话行，用户明确拒绝）。
- 行内表单不是菜单：会话重命名/删除确认是行内（SessionTree is-renaming /
  is-confirming）；项目重命名是组头替换成输入框（GroupRowView is-renaming）。
- 文件树右键菜单暂用 `ui.dropdown_menu`（原生 popup），后续可迁到同一
  `sidebar_menu_surface` 以统一样式。

## 全应用浮层表面原语（2026-01-03 全统一）
`ui::surface_style(MenuShadow)` 是**唯一**的弹层外观：radius 8、1px border、
`--bg` 底，阴影由 `MenuShadow` 选（Dark 值来自 web 各浮层）：
- `Down`    `0 6 20 .10` 侧栏菜单 / 项目/工作树 picker / sidebar_panel 项目菜单
- `Up`      `0 -6 20 .12` composer 的 slash / history palette
- `UpSoft`  `0 -4 16 .10` thinking / tool / model 菜单
- `DownSoft` `0 4 16 .10`（预留，model 向下开）
- `None`    无阴影
用法：`ui.column().style(ui::surface_style(MenuShadow::X)).absolute()...` 或
`ui.overlay(...).style(ui::surface_style(...))`；布局（位置/宽高/padding）由调用方定，
**不许**再手写 `rounded(8).border(1).bg(BG).shadow(...)`。

已迁移：sidebar 全部菜单（Row/Group/Archive×3/Upload/File）走
`sidebar_menu_surface` + `sidebar_menu_entries`；chat_window 的 hero
project/worktree；app.rs 的 sidebar 项目菜单；chat_input 的 model/slash/
history/thinking/tool；ui::select_disabled 下拉；ui::menu_panel。

文件树行菜单从 `ui.dropdown_menu` 迁到 `ShellMenu::File`（同一浮层、同一
`file_menu_items` 条目与 shortcut/图标）。

## 代码形态（2026-01-03 第二轮：像 web 一样落点）
- 侧栏菜单的状态机、条目构建、渲染和动作执行全部在
  `src/components/sidebar_menu.rs`（对应 web `components/SidebarMenu.tsx` +
  `components/SessionSidebar.tsx` 的 menu 逻辑）：`ShellMenu`（唯一打开的菜单）、
  `open_shell_menu` / `close_shell_menus`、`build_shell_menu_items`、
  `show_shell_menu`、`run_shell_menu_action`。`app.rs` 只调用
  `show_shell_menu(self, ui)`。
- 条目数据仍只在 `src/lib/sidebar_menus.rs`（web `lib/sidebar-menus.ts` + `sidebar-actions.ts`
  的翻译），渲染只在 `ui::sidebar_menu_surface` / `sidebar_menu_entries` /
  `ui::menu_row_icon_ext` / `menu_question_answers`。
- 键盘：`ui::SidebarMenuKeys`（Down/Up/Home/End 在启用项间移动、字母 shortcut 激活、
  Enter 激活活动项）；`preempt_sidebar_menu_keys` 在 `Shell::ui()` 最开头运行，
  保证菜单打开时箭头/字母不会被 composer 输入历史、slash 面板或终端抢走。
  活动项用 `HOVER` 底高亮。
- `app.rs` 只保留 `Shell` 状态字段（各 `*_menu_*`）与调用点，不再含菜单逻辑。
