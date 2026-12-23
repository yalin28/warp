use settings::Setting as _;
use warpui::integration::TestStep;
use warpui::{SingletonEntity, async_assert};

use crate::integration_testing::view_getters::workspace_view;
use crate::undo_close::{UndoCloseSettings, UndoCloseStack};
use crate::workspace::Workspace;

/// Mock pressing a button on the Warp-native quit modal. Note that this modal is currently only
/// used on Linux, not macOS.
pub fn press_native_modal_button(button_index: usize) -> TestStep {
    TestStep::new("Press a native modal button")
        .with_action(move |app, _, _data| {
            let active_window = app
                .read(|ctx| ctx.windows().active_window())
                .expect("no active window");
            let workspace = workspace_view(app, active_window);
            app.update(|ctx| {
                assert!(
                    workspace.as_ref(ctx).is_native_quit_modal_open(ctx),
                    "Native modal should be open"
                );
                Workspace::press_native_modal_button(&workspace, button_index, ctx);
            });
        })
        .add_assertion(|app, window_id| {
            let workspace = workspace_view(app, window_id);
            workspace.read(app, |workspace, ctx| {
                async_assert!(
                    !workspace.is_native_quit_modal_open(ctx),
                    "Native modal is still open"
                )
            })
        })
}

/// Trigger undo close (restore closed pane/tab/window) action.
pub fn trigger_undo_close() -> TestStep {
    TestStep::new("Trigger undo close").with_action(move |app, _, _data| {
        app.update(|ctx| {
            UndoCloseStack::handle(ctx).update(ctx, |stack, model_ctx| {
                stack.undo_close(model_ctx);
            });
        });
    })
}

pub fn disable_undo_close() -> TestStep {
    TestStep::new("Disable undo close for immediate shell termination").with_action(|app, _, _| {
        UndoCloseSettings::handle(app).update(app, |settings, ctx| {
            settings.enabled.set_value(false, ctx).unwrap();
            assert!(!*settings.enabled);
        });
    })
}

#[cfg(target_os = "macos")]
pub fn check_lite_native_menus() -> Vec<TestStep> {
    use warpui::platform::menu::MenuItem;

    use crate::app_menus;
    use crate::integration_testing::settings::set_interface_language;
    use crate::localization::{self, AppLanguage};

    fn check_items(items: &[MenuItem]) {
        let mut separator = true;
        for item in items {
            if let MenuItem::Custom(custom) = item {
                let name = &custom.properties.name;
                assert!(!name.is_empty() && name != "<NO DESCRIPTION>");
                if let Some(children) = &custom.submenu {
                    // Open Recent and Launch Configurations populate on demand.
                    if !children.is_empty() {
                        check_items(children);
                    }
                }
            }
            let previous = separator;
            separator = matches!(item, MenuItem::Separator);
            assert!(!previous || !separator);
        }
        assert!(!separator);
    }

    let check = |language| {
        TestStep::new("Check local menus and bindings").with_action(move |app, _, _| {
            app.update(|ctx| {
                assert_eq!(localization::current_language(), language);
                let mut state = crate::quit_warning::UnsavedStateSummary::for_tabs(vec![], ctx);
                state.total_long_running_commands = 2;
                let dialog = state.dialog().on_confirm(|_| {}).build();
                let error = crate::settings::SettingsFileError::InvalidSettings(vec![
                    "appearance.blocks.show_block_dividers".into(),
                ]);
                let (heading, description) = error.heading_and_description();
                assert!(description.contains("appearance.blocks.show_block_dividers"));
                let (title, message, confirm, error_heading) = match language {
                    AppLanguage::SimplifiedChinese => (
                        "关闭这些标签页？",
                        "仍有 2 个进程在运行。",
                        "确认关闭",
                        "设置文件有误",
                    ),
                    AppLanguage::English => (
                        "Close tabs?",
                        "You have 2 processes running.",
                        "Yes, close",
                        "Your settings file contains an error.",
                    ),
                };
                assert_eq!(dialog.message_text, title);
                assert_eq!(dialog.info_text, message);
                assert_eq!(dialog.button_data[0].title, confirm);
                assert_eq!(heading, error_heading);
                let bar = app_menus::menu_bar(ctx);
                let titles: Vec<_> = bar.menus.iter().map(|menu| menu.title.as_str()).collect();
                match language {
                    AppLanguage::English => assert_eq!(
                        titles,
                        ["Warp", "File", "Edit", "View", "Tab", "Blocks", "Window"]
                    ),
                    AppLanguage::SimplifiedChinese => assert_eq!(
                        titles,
                        ["Warp", "文件", "编辑", "视图", "标签页", "块", "窗口"]
                    ),
                }
                for menu in &bar.menus {
                    check_items(&menu.menu_items);
                }
                let dock = app_menus::dock_menu();
                assert_eq!(dock.title, localization::text_owned("New Window"));
                check_items(&dock.menu_items);
                for name in [
                    "workspace:search_drive",
                    "workspace:open_mcp_servers",
                    "workspace:toggle_warp_drive",
                    "workspace:left_panel_warp_drive",
                    "workspace:toggle_conversation_list_view",
                    "workspace:left_panel_agent_conversations",
                    "workspace:create_team_notebook",
                    "workspace:create_personal_workflow",
                    "workspace:create_team_env_vars",
                    "workspace:create_personal_ai_prompt",
                    "workspace:show_invite_modal",
                    "terminal:share_current_session",
                    "terminal:stop_sharing_current_session",
                    "pane:share_pane_contents",
                    "input:toggle_natural_language_command_search",
                ] {
                    assert!(
                        ctx.get_binding_by_name(name).is_none(),
                        "Unexpected binding {name}"
                    );
                }
                assert!(
                    ctx.get_binding_by_name("workspace:toggle_left_panel")
                        .is_some()
                );
            });
        })
    };
    vec![
        check(AppLanguage::SimplifiedChinese),
        set_interface_language(AppLanguage::English),
        check(AppLanguage::English),
        set_interface_language(AppLanguage::SimplifiedChinese),
        check(AppLanguage::SimplifiedChinese),
    ]
}

#[cfg(target_os = "macos")]
pub fn check_lite_local_entries() -> TestStep {
    use std::fs;

    use url::Url;
    use warp_core::telemetry::TelemetryContextModel;
    use warpui::TypedActionView;

    use crate::ai::active_agent_views_model::ActiveAgentViewsModel;
    use crate::ai::agent_conversations_model::AgentConversationsModel;
    use crate::ai::blocklist::local_agent_task_sync_model::LocalAgentTaskSyncModel;
    #[cfg(feature = "agent_events")]
    use crate::ai::blocklist::orchestration_event_streamer::OrchestrationEventStreamer;
    #[cfg(feature = "agent_events")]
    use crate::ai::blocklist::orchestration_events::OrchestrationEventService;
    use crate::ai::blocklist::{BlocklistAIHistoryModel, BlocklistAIPermissions, QueuedQueryModel};
    use crate::ai::cloud_environments::CloudEnvironmentCatalog;
    use crate::ai::connected_self_hosted_workers::ConnectedSelfHostedWorkersModel;
    use crate::ai::document::ai_document_model::AIDocumentModel;
    use crate::ai::harness_availability::HarnessAvailabilityModel;
    use crate::ai::mcp::{
        FileBasedMCPManager, FileMCPWatcher, MCPGalleryManager, TemplatableMCPServerManager,
    };
    use crate::ai::restored_conversations::RestoredAgentConversations;
    use crate::channel::ChannelState;
    use crate::cloud_object::model::actions::ObjectActions;
    use crate::cloud_object::model::persistence::CloudModel;
    use crate::env_vars::manager::EnvVarCollectionManager;
    use crate::notebooks::manager::NotebookManager;
    use crate::palette::PaletteMode;
    use crate::server::cloud_objects::listener::Listener;
    use crate::server::cloud_objects::update_manager::UpdateManager;
    use crate::server::experiments::ServerExperiments;
    use crate::server::sync_queue::SyncQueue;
    use crate::server::telemetry::{PaletteSource, TelemetryCollector};
    use crate::terminal::cli_agent_sessions::CLIAgentSessionsModel;
    use crate::terminal::shared_session::manager::Manager as SharedSessionManager;
    use crate::terminal::shared_session::permissions_manager::SessionPermissionsManager;
    use crate::terminal::view::inline_banner::ByoLlmAuthBannerSessionState;
    use crate::user_config::{load_launch_configs, load_tab_configs};
    use crate::workflows::manager::WorkflowManager;
    use crate::workspace::WorkspaceAction;

    TestStep::new("Reject nonlocal links, bindings and mixed layouts").with_action(
        |app, window_id, _| {
            let workspace = workspace_view(app, window_id);
            let config = warp_core::paths::warp_home_mcp_config_file_path().unwrap();
            assert!(config.is_file());
            assert!(!config.with_file_name("unexpected-mcp-start").exists());
            assert!(crate::warp_managed_paths_watcher::active_mcp_config_file_path().is_none());
            let scheme = ChannelState::url_scheme();
            let accepts = |path: &str| {
                let url = Url::parse(&format!("{scheme}://{path}")).unwrap();
                crate::uri::validate_custom_uri(&url).is_ok()
            };
            for path in [
                "drive/notebook",
                "conversation/old",
                "shared_session/old",
                "codex",
                "team/settings",
                "mcp/callback",
                "linear",
                "settings/mcp?autoinstall=test",
                "settings?widget=agent",
                "action/auto-handoff-to-cloud",
                "action/create_environment",
                "action/cloud_agent_setup",
                "action/focus_cloud_mode",
            ] {
                assert!(!accepts(path), "Should reject {path}");
            }
            for path in [
                "action/new_tab",
                "action/new_window",
                "action/open-repo",
                "settings/appearance",
                "settings?widget=global_hotkey",
                "launch/local",
                "session/local",
            ] {
                assert!(accepts(path), "Should accept {path}");
            }
            let dir = tempfile::tempdir().unwrap();
            for mode in ["terminal", "cloud", "agent"] {
                fs::write(
                    dir.path().join(format!("{mode}.yaml")),
                    format!(
                        r#"name: {mode}
windows:
  - tabs:
      - layout:
          split_direction: vertical
          panes:
            - cwd: /tmp
            - cwd: /tmp
              pane_mode: {mode}
"#
                    ),
                )
                .unwrap();
                fs::write(
                    dir.path().join(format!("{mode}.toml")),
                    format!(
                        r#"name = "{mode}"
[[panes]]
id = "first"
type = "{mode}"
"#
                    ),
                )
                .unwrap();
            }
            let launches = load_launch_configs(dir.path());
            let (tabs, errors) = load_tab_configs(dir.path());
            assert!(errors.is_empty());
            assert_eq!(launches.len(), 1);
            assert_eq!(launches[0].name, "terminal");
            assert_eq!(tabs.len(), 1);
            assert_eq!(tabs[0].name, "terminal");

            app.update(|ctx| {
                assert!(!ctx.has_singleton_model::<crate::auth::auth_manager::AuthManager>());
                #[cfg(any(feature = "ai_providers", test))]
                assert!(!ctx.has_singleton_model::<::ai::api_keys::ApiKeyManager>());
                #[cfg(feature = "warp_managed_secrets")]
                assert!(!ctx.has_singleton_model::<warp_managed_secrets::ManagedSecretManager>());
                assert!(!ctx.has_singleton_model::<warp_server_client::iap::IapManager>());
                assert!(
                    !ctx.has_singleton_model::<crate::workspaces::team_tester::TeamTesterStatus>()
                );
                assert!(
                    !ctx.has_singleton_model::<crate::workspaces::user_profiles::UserProfiles>()
                );
                #[cfg(feature = "local_http_server")]
                assert!(!ctx.has_singleton_model::<http_server::HttpServer>());
                let state = crate::auth::AuthStateProvider::as_ref(ctx).get();
                assert!(!state.is_logged_in() && state.credentials().is_none());
                let workspaces = crate::workspaces::user_workspaces::UserWorkspaces::as_ref(ctx);
                assert!(workspaces.current_workspace().is_none() && !workspaces.has_teams());
                assert!(
                    !crate::server::server_api::ServerApiProvider::as_ref(ctx)
                        .get()
                        .has_transport()
                );
                assert!(!ctx.has_singleton_model::<TelemetryCollector>());
                assert!(!ctx.has_singleton_model::<TelemetryContextModel>());
                assert!(!ctx.has_singleton_model::<ServerExperiments>());
                assert!(!ctx.has_singleton_model::<CloudModel>());
                assert!(!ctx.has_singleton_model::<ObjectActions>());
                assert!(!ctx.has_singleton_model::<SyncQueue>());
                assert!(!ctx.has_singleton_model::<UpdateManager>());
                assert!(!ctx.has_singleton_model::<Listener>());
                assert!(!ctx.has_singleton_model::<NotebookManager>());
                assert!(!ctx.has_singleton_model::<WorkflowManager>());
                assert!(!ctx.has_singleton_model::<EnvVarCollectionManager>());
                assert!(!ctx.has_singleton_model::<SharedSessionManager>());
                assert!(!ctx.has_singleton_model::<SessionPermissionsManager>());
                assert!(!ctx.has_singleton_model::<AgentConversationsModel>());
                assert!(!ctx.has_singleton_model::<ActiveAgentViewsModel>());
                assert!(!ctx.has_singleton_model::<AIDocumentModel>());
                assert!(!ctx.has_singleton_model::<CloudEnvironmentCatalog>());
                assert!(!ctx.has_singleton_model::<BlocklistAIHistoryModel>());
                assert!(!ctx.has_singleton_model::<QueuedQueryModel>());
                #[cfg(feature = "agent_events")]
                assert!(!ctx.has_singleton_model::<OrchestrationEventService>());
                #[cfg(feature = "agent_events")]
                assert!(!ctx.has_singleton_model::<OrchestrationEventStreamer>());
                assert!(!ctx.has_singleton_model::<LocalAgentTaskSyncModel>());
                assert!(!ctx.has_singleton_model::<FileMCPWatcher>());
                assert!(!ctx.has_singleton_model::<FileBasedMCPManager>());
                assert!(!ctx.has_singleton_model::<TemplatableMCPServerManager>());
                assert!(!ctx.has_singleton_model::<MCPGalleryManager>());
                assert!(!ctx.has_singleton_model::<RestoredAgentConversations>());
                assert!(!ctx.has_singleton_model::<CLIAgentSessionsModel>());
                assert!(!ctx.has_singleton_model::<BlocklistAIPermissions>());
                assert!(!ctx.has_singleton_model::<HarnessAvailabilityModel>());
                assert!(!ctx.has_singleton_model::<ConnectedSelfHostedWorkersModel>());
                assert!(!ctx.has_singleton_model::<ByoLlmAuthBannerSessionState>());
                let auth = crate::auth::AuthStateProvider::as_ref(ctx).get();
                assert!(auth.user_id().is_none());
                assert!(auth.credentials().is_none());
                assert_eq!(
                    crate::localization::current_language(),
                    crate::localization::AppLanguage::English
                );
                assert_eq!(
                    crate::util::bindings::keybinding_name_to_keystroke(
                        "workspace:toggle_left_panel",
                        ctx
                    ),
                    warpui::keymap::Keystroke::parse("ctrl-alt-7").ok()
                );
                assert!(!crate::drive::settings::WarpDriveSettings::is_warp_drive_available(ctx));
                for name in [
                    "workspace:import_to_personal_drive",
                    "workspace:import_to_team_drive",
                    "workspace:export_all_warp_drive_objects",
                    "workspace:search_drive",
                    "workspace:check_for_updates",
                    "workspace:update_and_relaunch",
                    "workspace:show_invite_modal",
                    "terminal:share_current_session",
                    "workspace:install_cli",
                    "terminal:toggle_teams_modal",
                    "terminal:jump_to_latest_agent_message",
                    "terminal:load_agent_mode_conversation",
                    "workspace:init_project_rules",
                ] {
                    assert!(ctx.get_binding_by_name(name).is_none(), "Unexpected {name}");
                }
                workspace.update(ctx, |workspace, ctx| {
                    let was_open = workspace.is_left_panel_open(ctx);
                    for mode in [PaletteMode::WarpDrive, PaletteMode::Conversations] {
                        workspace.handle_action(
                            &WorkspaceAction::OpenPalette {
                                mode,
                                source: PaletteSource::Keybinding,
                                query: Some("old".to_owned()),
                            },
                            ctx,
                        );
                        assert!(!workspace.is_palette_open());
                    }
                    workspace.handle_action(&WorkspaceAction::ToggleConversationListView, ctx);
                    workspace.handle_action(&WorkspaceAction::ToggleWarpDrive, ctx);
                    workspace.handle_action(&WorkspaceAction::ExportAllWarpDriveObjects, ctx);
                    workspace.handle_action(&WorkspaceAction::OpenShareSessionModal(0), ctx);
                    assert_eq!(workspace.is_left_panel_open(ctx), was_open);
                });
            });
        },
    )
}
