//! Components mirroring pi-web structure for audit:
//! AppShell / SessionSidebar / ChatWindow / MessageView /
//! ChatInput / panel-layout, one module each.

pub mod app_shell;
pub mod chat_input;
pub mod chat_window;
pub mod message_view;
pub mod minimap;

pub mod session_sidebar;
pub mod entry_label;
pub mod dismiss_button;
pub mod lock_toggle;
pub mod expandable_block;
pub mod thinking_icon;
pub mod turn_written_files;
pub mod image_preview;
pub mod session_search;
pub mod selector_row;
pub mod tab_bar;
pub mod agent_mini_strip;
pub mod quote_selection_popover;
pub mod terminal_panel;
pub mod project_trust_dialog;
pub mod sidebar_icons;
pub mod model_selector;
pub mod directory_picker;
pub mod branch_navigator;
pub mod mermaid_block;
pub mod project_worktree_picker;
pub mod agent_session_panel;
pub mod chat_minimap;
pub mod agents_config;
pub mod sidebar_menu;
pub mod settings_ui;
pub mod settings_panel;
pub mod skills_config;
pub mod plugins_config;
pub mod session_tree_comp;
pub mod debug_panel;
pub mod file_explorer;
pub mod mcp_config_comp;
pub mod file_viewer;
pub mod models_config;
pub mod file_icons;
pub mod svg_block;
pub mod pi_web_title;
pub mod long_lived_ui_tab;
pub mod http_proxy_form;
pub mod mobile_minimap;
pub mod plant_uml_block;
pub mod sidebar_toast;
pub mod get_started;
pub mod provider_usage_summary;
pub mod terminal_extra_keys;
pub mod delimited_table_comp;
pub mod extension_status_bar;
