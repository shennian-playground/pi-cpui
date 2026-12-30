# Translation archive

Deleted translation modules that have no native counterpart. Recover any
file with `git show <commit>:<path>`; the deletion commit's parent is the
last tree containing them.

## Batch 1 (2026-12-30): app_routes + hooks

Next.js server routes and React hooks: native pi-cpui uses pi-rust RPC
and direct files, there is no such server or React state layer.
Parent HEAD before deletion: eb00f71

```
src/app_routes/api_agent_debug_route.rs
src/app_routes/api_agent_id_bash_output_route.rs
src/app_routes/api_agent_id_events_route.rs
src/app_routes/api_agent_id_lease_route.rs
src/app_routes/api_agent_id_route.rs
src/app_routes/api_agent_new_route.rs
src/app_routes/api_agent_running_route.rs
src/app_routes/api_app_update_route.rs
src/app_routes/api_auth_api_key_provider_route.rs
src/app_routes/api_auth_login_provider_route.rs
src/app_routes/api_auth_logout_provider_route.rs
src/app_routes/api_auth_providers_route.rs
src/app_routes/api_cwd_browse_route.rs
src/app_routes/api_cwd_validate_route.rs
src/app_routes/api_default_cwd_route.rs
src/app_routes/api_file_index_browse_route.rs
src/app_routes/api_file_index_route.rs
src/app_routes/api_files_path_route.rs
src/app_routes/api_git_diff_route.rs
src/app_routes/api_git_status_route.rs
src/app_routes/api_home_route.rs
src/app_routes/api_html_preview_token_path_route.rs
src/app_routes/api_http_proxy_route.rs
src/app_routes/api_mcp_route.rs
src/app_routes/api_mcp_sign_in_flowid_route.rs
src/app_routes/api_mcp_sign_in_route.rs
src/app_routes/api_models_config_catalog_route.rs
src/app_routes/api_models_config_discover_route.rs
src/app_routes/api_models_config_route.rs
src/app_routes/api_models_default_route.rs
src/app_routes/api_models_enabled_route.rs
src/app_routes/api_models_refresh_route.rs
src/app_routes/api_models_route.rs
src/app_routes/api_notices_route.rs
src/app_routes/api_open_in_explorer_route.rs
src/app_routes/api_plugins_check_route.rs
src/app_routes/api_plugins_route.rs
src/app_routes/api_project_trust_route.rs
src/app_routes/api_provider_usage_query_route.rs
src/app_routes/api_push_config_route.rs
src/app_routes/api_push_subscribe_route.rs
src/app_routes/api_queue_modes_route.rs
src/app_routes/api_sessions_delete_route.rs
src/app_routes/api_sessions_id_auto_name_route.rs
src/app_routes/api_sessions_id_context_route.rs
src/app_routes/api_sessions_id_entries_entryid_thinking_route.rs
src/app_routes/api_sessions_id_entries_entryid_tool_result_image_route.rs
src/app_routes/api_sessions_id_entries_entryid_user_image_route.rs
src/app_routes/api_sessions_id_export_route.rs
src/app_routes/api_sessions_id_fork_route.rs
src/app_routes/api_sessions_id_route.rs
src/app_routes/api_sessions_id_state_route.rs
src/app_routes/api_sessions_route.rs
src/app_routes/api_sessions_search_route.rs
src/app_routes/api_sessions_stats_route.rs
src/app_routes/api_sessions_ui_state_route.rs
src/app_routes/api_skills_check_route.rs
src/app_routes/api_skills_content_route.rs
src/app_routes/api_skills_install_route.rs
src/app_routes/api_skills_route.rs
src/app_routes/api_skills_search_route.rs
src/app_routes/api_skills_update_route.rs
src/app_routes/api_starter_project_route.rs
src/app_routes/api_subagents_id_route.rs
src/app_routes/api_subagents_profiles_route.rs
src/app_routes/api_subagents_settings_route.rs
src/app_routes/api_terminal_id_events_route.rs
src/app_routes/api_terminal_id_route.rs
src/app_routes/api_terminal_route.rs
src/app_routes/api_tools_settings_route.rs
src/app_routes/api_web_auth_route.rs
src/app_routes/api_web_plugins_route.rs
src/app_routes/api_worktrees_route.rs
src/app_routes/layout.rs
src/app_routes/login_page.rs
src/app_routes/manifest_webmanifest_route.rs
src/app_routes/mod.rs
src/app_routes/page.rs
src/hooks/mod.rs
src/hooks/use_agent_session.rs
src/hooks/use_audio.rs
src/hooks/use_back_to_close.rs
src/hooks/use_chat_appearance.rs
src/hooks/use_custom_project_path.rs
src/hooks/use_debounced_query.rs
src/hooks/use_drag_drop.rs
src/hooks/use_drop_read_marks.rs
src/hooks/use_enter_send_mode.rs
src/hooks/use_extension_ui.rs
src/hooks/use_files_placement.rs
src/hooks/use_file_watch.rs
src/hooks/use_font_preferences.rs
src/hooks/use_group_drag.rs
src/hooks/use_horizontal_strip.rs
src/hooks/use_i18n.rs
src/hooks/use_is_mobile.rs
src/hooks/use_keyboard_shortcuts.rs
src/hooks/use_math_plugins.rs
src/hooks/use_notice_queue.rs
src/hooks/use_notification_preferences.rs
src/hooks/use_page_hidden.rs
src/hooks/use_prism_languages.rs
src/hooks/use_resizable_panel.rs
src/hooks/use_scrollbar_visibility.rs
src/hooks/use_session_catalog.rs
src/hooks/use_session_event_stream.rs
src/hooks/use_session_models.rs
src/hooks/use_session_ui_state.rs
src/hooks/use_sidebar_motion.rs
src/hooks/use_skip_offscreen_rows.rs
src/hooks/use_stored_choice.rs
src/hooks/use_streaming_selector.rs
src/hooks/use_terminal_columns.rs
src/hooks/use_terminal_theme.rs
src/hooks/use_theme.rs
src/hooks/use_token_menu.rs
src/hooks/use_transcript_scroll.rs
src/hooks/use_turn_navigation.rs
src/hooks/use_viewport_height.rs
src/hooks/use_web_cards.rs
src/hooks/use_worktree_listing.rs
  33405 总计
```
