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

## Batch 2 (2026-12-30): lib server-only 111 files

Parent HEAD: f065294. Triage in docs/LIB-TRIAGE.md.

- src/lib/transcript_notices_server.rs
- src/lib/rpc_manager.rs
- src/lib/mcp_host.rs
- src/lib/mcp_entry_request.rs
- src/lib/new_session_context.rs
- src/lib/terminal_manager.rs
- src/lib/request_security.rs
- src/lib/session_reference.rs
- src/lib/pi_sdk_internals.rs
- src/lib/subagent_prompt.rs
- src/lib/web_push.rs
- src/lib/agent_event_stream.rs
- src/lib/project_tree.rs
- src/lib/provider_credential_store.rs
- src/lib/session_ui_state.rs
- src/lib/model_catalog_refresh.rs
- src/lib/agent_event_connection.rs
- src/lib/debug_snapshot.rs
- src/lib/agent_session_wrapper.rs
- src/lib/skill_lock.rs
- src/lib/streaming_message.rs
- src/lib/session_fork.rs
- src/lib/chat_drop.rs
- src/lib/terminal_client.rs
- src/lib/stacked_dialog.rs
- src/lib/prism_language_table.rs
- src/lib/powershell_settings.rs
- src/lib/page_debug.rs
- src/lib/mcp_transport.rs
- src/lib/subagent_skills.rs
- src/lib/push_client.rs
- src/lib/web_auth.rs
- src/lib/file_stream_response.rs
- src/lib/text_edit_write.rs
- src/lib/session_delete.rs
- src/lib/api_types.rs
- src/lib/text_preview.rs
- src/lib/model_runtime.rs
- src/lib/oauth_login_text.rs
- src/lib/model_discovery_auth.rs
- src/lib/step_start.rs
- src/lib/file_upload.rs
- src/lib/path_listing.rs
- src/lib/chat_toolbar_feed.rs
- src/lib/open_in_file_manager.rs
- src/lib/session_view_prefetch.rs
- src/lib/prompt_recovery.rs
- src/lib/file_drafts.rs
- src/lib/subagent_queue.rs
- src/lib/subagent_input.rs
- src/lib/http_dispatcher.rs
- src/lib/tool_output_delta.rs
- src/lib/tab_session.rs
- src/lib/pi_types.rs
- src/lib/directory_browser.rs
- src/lib/history_image_response.rs
- src/lib/file_manage_client.rs
- src/lib/prism_languages.rs
- src/lib/user_attention.rs
- src/lib/tool_preset_preference.rs
- src/lib/html_preview_pick.rs
- src/lib/turn_views.rs
- src/lib/page_stream_registry.rs
- src/lib/npx.rs
- src/lib/highlight_queue.rs
- src/lib/notice_queue.rs
- src/lib/model_provider_check.rs
- src/lib/server_process.rs
- src/lib/linked_directory.rs
- src/lib/settings_draft.rs
- src/lib/session_ids_request.rs
- src/lib/browser_notifications.rs
- src/lib/session_drag.rs
- src/lib/side_chat_client.rs
- src/lib/skills_service.rs
- src/lib/message_keys.rs
- src/lib/provider_listing_runtime.rs
- src/lib/idle_message_read.rs
- src/lib/rpc_session_lifecycle.rs
- src/lib/bounded_form_data.rs
- src/lib/html_preview_pick_client.rs
- src/lib/chat_phase_label.rs
- src/lib/tool_execution_progress.rs
- src/lib/terminal_touch_paste.rs
- src/lib/file_access.rs
- src/lib/auth_throttle.rs
- src/lib/session_search_hit.rs
- src/lib/session_entry_read.rs
- src/lib/session_file_references.rs
- src/lib/startup_issues.rs
- src/lib/favicon_badge.rs
- src/lib/exact_system_prompt.rs
- src/lib/side_tool_policy.rs
- src/lib/file_tree_expansion.rs
- src/lib/message_signatures.rs
- src/lib/forget_requested_cwd.rs
- src/lib/app_update.rs
- src/lib/subagent_profile_precedence.rs
- src/lib/chat_only.rs
- src/lib/session_file_write.rs
- src/lib/session_links.rs
- src/lib/pi_offline.rs
- src/lib/login_destination.rs
- src/lib/file_watch_registry.rs
- src/lib/browser_storage.rs
- src/lib/codemode_workers.rs
- src/lib/file_version.rs
- src/lib/runtime_home.rs
- src/lib/lib_i18n_registry.rs
- src/lib/minimap_preview_lock.rs
- src/lib/is_record.rs
