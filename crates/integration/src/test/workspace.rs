//! Integration tests for workspace-level behavior.

use std::fs;
use std::time::Duration;

use pathfinder_geometry::rect::RectF;
use pathfinder_geometry::vector::{Vector2F, vec2f};
use settings::Setting as _;
use warp::cmd_or_ctrl_shift;
use warp::features::FeatureFlag;
use warp::integration_testing::clipboard::assert_clipboard_contains_string;
use warp::integration_testing::command_palette::assert_command_palette_is_closed;
use warp::integration_testing::pane_group::assert_focused_pane_index;
use warp::integration_testing::step::new_step_with_default_assertions;
use warp::integration_testing::terminal::util::{
    ExpectedExitStatus, current_shell_starter_and_version,
};
use warp::integration_testing::terminal::{
    assert_active_session_local_path, assert_command_executed_for_single_terminal_in_tab,
    assert_focused_editor_in_tab, assert_input_editor_contents,
    assert_long_running_block_executing_for_single_terminal_in_tab, execute_command,
    execute_command_for_single_terminal_in_tab, run_alt_grid_program, wait_until_bootstrapped_pane,
    wait_until_bootstrapped_single_pane_for_tab,
};
use warp::integration_testing::view_getters::{
    command_palette_view, pane_group_view, terminal_view, workspace_view,
};
use warp::integration_testing::window::{
    add_and_save_window, assert_num_windows_open, save_active_window_id,
};
use warp::integration_testing::workspace::{
    assert_focused_tab_index, assert_tab_count, press_native_modal_button,
};
use warp::search::command_palette::mixer::CommandPaletteItemAction;
use warp::settings::PaneSettings;
use warp::terminal::shell::ShellType;
use warp::themes::theme::AnsiColorIdentifier;
use warp::workspace::tab_settings::{TabSettings, VerticalTabsDisplayGranularity};
use warp::workspace::{NEW_TAB_BUTTON_POSITION_ID, WorkspaceAction};
use warpui_core::event::{Event, ModifiersState};
use warpui_core::integration::{AssertionCallback, AssertionOutcome, StepDataMap, TestStep};
use warpui_core::keymap::DescriptionContext;
use warpui_core::windowing::WindowManager;
use warpui_core::{
    EntityId, SingletonEntity, TypedActionView, WindowId, async_assert, async_assert_eq,
};

use super::new_builder;
use crate::Builder;
use crate::util::skip_if_powershell_core_2303;

const SOURCE_WINDOW_KEY: &str = "source window";
const TARGET_WINDOW_KEY: &str = "target window";
const DETACHED_WINDOW_KEY: &str = "detached window";
const METADATA_TAB_TITLE: &str = "Integration Metadata Tab";
const METADATA_BRANCH: &str = "main";
const METADATA_CLICKED_PANE_TITLE: &str = "Integration Metadata Clicked Pane";
const METADATA_PANE_TITLE: &str = "Integration Metadata Pane";
const METADATA_PANE_BRANCH: &str = "pane-branch";
const METADATA_PANE_DIRECTORY: &str = "active-pane";
const CYCLE_TAB_COLOR_BINDING: &str = "workspace:cycle_active_tab_color";
const CYCLE_TAB_COLOR_LABEL: &str = "Cycle current tab color";
const CYCLE_TAB_COLOR_DISPLAY_LABEL: &str = "Cycle Current Tab Color";
const CYCLE_TAB_COLOR_SENTINEL: &str = "cycle-color-sentinel";
const CYCLE_TAB_COLOR_TERMINAL_ID: &str = "cycle tab color terminal id";

fn tab_position_id(tab_index: usize) -> String {
    format!("tab_position_{tab_index}")
}

fn vertical_tab_pane_row_position_id(app: &mut warpui_core::App, window_id: WindowId) -> String {
    let workspace = workspace_view(app, window_id);
    let pane_group = workspace.read(app, |workspace, _ctx| {
        workspace
            .get_pane_group_view(0)
            .expect("pane group should exist")
            .clone()
    });
    let pane_group_id = pane_group.id();
    pane_group.read(app, |pane_group, ctx| {
        let pane_id = pane_group.focused_pane_id(ctx);
        format!("vertical_tabs:pane_row:{pane_group_id:?}:{pane_id}")
    })
}

fn vertical_tab_pane_row_position_id_for_pane_index(
    app: &mut warpui_core::App,
    window_id: WindowId,
    pane_index: usize,
) -> String {
    let workspace = workspace_view(app, window_id);
    let pane_group = workspace.read(app, |workspace, _ctx| {
        workspace
            .get_pane_group_view(0)
            .expect("pane group should exist")
            .clone()
    });
    let pane_group_id = pane_group.id();
    pane_group.read(app, |pane_group, _ctx| {
        let pane_id = pane_group
            .pane_id_from_index(pane_index)
            .expect("pane should exist at index");
        format!("vertical_tabs:pane_row:{pane_group_id:?}:{pane_id}")
    })
}

fn first_vertical_tab_pane_row_position_id(
    app: &mut warpui_core::App,
    window_id: WindowId,
) -> String {
    vertical_tab_pane_row_position_id_for_pane_index(app, window_id, 0)
}

fn assert_tab_color(expected: Option<AnsiColorIdentifier>) -> AssertionCallback {
    Box::new(move |app, window_id| {
        let workspace = workspace_view(app, window_id);
        workspace.read(app, |workspace, _| {
            async_assert_eq!(
                workspace.get_tab_color(0),
                expected,
                "active tab color should match the expected cycle state"
            )
        })
    })
}

fn with_cycle_tab_color_invariants(
    step: TestStep,
    expected: Option<AnsiColorIdentifier>,
) -> TestStep {
    step.add_assertion(assert_tab_color(expected))
        .add_assertion(assert_focused_tab_index(0))
        .add_assertion(assert_focused_pane_index(0, 0))
        .add_assertion(assert_focused_editor_in_tab(0))
        .add_assertion(assert_input_editor_contents(0, CYCLE_TAB_COLOR_SENTINEL))
        .add_named_assertion_with_data_from_prior_step(
            "Focused terminal view remains unchanged",
            |app, window_id, data| {
                let original_id = *data
                    .get::<_, EntityId>(CYCLE_TAB_COLOR_TERMINAL_ID)
                    .expect("initial terminal view id should be saved");
                let current_id = terminal_view(app, window_id, 0, 0).id();
                async_assert_eq!(current_id, original_id)
            },
        )
}

fn assert_selected_cycle_tab_color_binding() -> AssertionCallback {
    Box::new(move |app, window_id| {
        let palette = command_palette_view(app, window_id);
        palette.read(app, |palette, ctx| {
            let Some(result) = palette.selected_search_result(ctx) else {
                return AssertionOutcome::failure(
                    "command palette should have a selected result".to_string(),
                );
            };
            let CommandPaletteItemAction::AcceptBinding { binding } = result.accept_result() else {
                return AssertionOutcome::failure(
                    "selected result should be an editable binding".to_string(),
                );
            };
            let has_cycle_action = matches!(
                binding
                    .action
                    .as_ref()
                    .and_then(|action| action.as_any().downcast_ref::<WorkspaceAction>()),
                Some(WorkspaceAction::CycleActiveTabColor)
            );
            async_assert!(
                binding.name == CYCLE_TAB_COLOR_BINDING
                    && binding.description.in_context(DescriptionContext::Default)
                        == CYCLE_TAB_COLOR_DISPLAY_LABEL
                    && has_cycle_action,
                "selected result should be the exact cycle-tab-color binding"
            )
        })
    })
}

fn should_run_tab_context_menu_metadata_test() -> bool {
    let (starter, _) = current_shell_starter_and_version();
    starter.shell_type() != ShellType::PowerShell
}

fn set_active_tab_name(name: &'static str) -> TestStep {
    TestStep::new("Set active tab name").with_action(move |app, window_id, _| {
        let workspace = workspace_view(app, window_id);
        workspace.update(app, |workspace, ctx| {
            workspace.handle_action(&WorkspaceAction::SetActiveTabName(name.to_string()), ctx);
        });
    })
}

fn set_active_pane_name(name: &'static str) -> TestStep {
    TestStep::new("Set active pane name").with_action(move |app, window_id, _| {
        let workspace = workspace_view(app, window_id);
        let pane_group = workspace.read(app, |workspace, _ctx| {
            workspace
                .get_pane_group_view(0)
                .expect("pane group should exist")
                .clone()
        });
        pane_group.update(app, |pane_group, ctx| {
            let pane_id = pane_group.focused_pane_id(ctx);
            let pane = pane_group
                .pane_by_id(pane_id)
                .expect("focused pane should exist");
            pane.pane_configuration().update(ctx, |configuration, ctx| {
                configuration.set_custom_vertical_tabs_title(name, ctx);
            });
        });
    })
}

fn enable_vertical_tabs(display_granularity: VerticalTabsDisplayGranularity) -> TestStep {
    FeatureFlag::VerticalTabs.set_enabled(true);
    new_step_with_default_assertions("Enable vertical tabs").add_assertion(
        move |app, _window_id| {
            TabSettings::handle(app).update(app, |settings, ctx| {
                settings
                    .use_vertical_tabs
                    .set_value(true, ctx)
                    .expect("vertical tabs setting should update");
                settings
                    .vertical_tabs_display_granularity
                    .set_value(display_granularity, ctx)
                    .expect("vertical tabs display granularity should update");
                async_assert!(
                    *settings.use_vertical_tabs
                        && *settings.vertical_tabs_display_granularity.value()
                            == display_granularity
                )
            })
        },
    )
}

fn open_horizontal_tab_context_menu(step_name: &'static str) -> TestStep {
    new_step_with_default_assertions(step_name)
        .with_right_click_on_saved_position(tab_position_id(0))
}

fn open_vertical_tab_context_menu(step_name: &'static str) -> TestStep {
    new_step_with_default_assertions(step_name)
        .with_right_click_on_saved_position_fn(vertical_tab_pane_row_position_id)
}
fn open_first_vertical_tab_pane_context_menu(step_name: &'static str) -> TestStep {
    new_step_with_default_assertions(step_name)
        .with_right_click_on_saved_position_fn(first_vertical_tab_pane_row_position_id)
}

fn add_tab_context_metadata_setup_steps(builder: Builder) -> Builder {
    builder
        .set_should_run_test(should_run_tab_context_menu_metadata_test)
        .use_tmp_filesystem_for_test_root_directory()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(set_active_tab_name(METADATA_TAB_TITLE))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            format!(
                "git init -b {METADATA_BRANCH}; git config user.email \"test@test.com\"; git config user.name \"Git TestUser\""
            ),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "touch file".into(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Git branch metadata should be populated")
                .set_timeout(Duration::from_secs(15))
                .add_assertion(assert_current_git_branch(0, METADATA_BRANCH)),
        )
}

fn add_active_pane_context_metadata_setup_steps(builder: Builder) -> Builder {
    builder
        .with_step(set_active_pane_name(METADATA_CLICKED_PANE_TITLE))
        .with_step(
            new_step_with_default_assertions("Create active split pane")
                .with_keystrokes(&[cmd_or_ctrl_shift("d")]),
        )
        .with_step(wait_until_bootstrapped_pane(0, 1))
        .with_step(set_active_pane_name(METADATA_PANE_TITLE))
        .with_step(execute_command(
            0,
            1,
            format!(
                "mkdir {METADATA_PANE_DIRECTORY}; cd {METADATA_PANE_DIRECTORY}; git init -b {METADATA_PANE_BRANCH}; git config user.email \"test@test.com\"; git config user.name \"Git TestUser\"; touch file"
            ),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Active pane git branch metadata should be populated")
                .set_timeout(Duration::from_secs(15))
                .add_assertion(assert_current_git_branch(1, METADATA_PANE_BRANCH)),
        )
}

fn add_horizontal_tab_context_metadata_copy_steps(
    builder: Builder,
    open_tab_context_menu: fn(&'static str) -> TestStep,
) -> Builder {
    builder
        .with_step(
            open_tab_context_menu("Open tab context menu for title copy").add_assertion(
                assert_saved_positions_absent(&[
                    "Copy branch",
                    "Copy pane title",
                    "Copy working directory",
                    "Copy pull request link",
                ]),
            ),
        )
        .with_step(
            new_step_with_default_assertions("Copy tab title from tab context menu")
                .with_click_on_saved_position("Copy tab title")
                .add_assertion(assert_clipboard_contains_string(
                    METADATA_TAB_TITLE.to_string(),
                )),
        )
}

fn add_vertical_tab_context_metadata_copy_steps(
    builder: Builder,
    open_tab_context_menu: fn(&'static str) -> TestStep,
) -> Builder {
    builder
        .with_step(open_tab_context_menu(
            "Open tab context menu for branch copy",
        ))
        .with_step(
            new_step_with_default_assertions("Copy branch from tab context menu")
                .with_click_on_saved_position("Copy branch")
                .add_assertion(assert_clipboard_contains_string(
                    METADATA_BRANCH.to_string(),
                )),
        )
        .with_step(open_tab_context_menu(
            "Open tab context menu for title copy",
        ))
        .with_step(
            new_step_with_default_assertions("Copy tab title from tab context menu")
                .with_click_on_saved_position("Copy tab title")
                .add_assertion(assert_clipboard_contains_string(
                    METADATA_TAB_TITLE.to_string(),
                )),
        )
        .with_step(open_tab_context_menu(
            "Open tab context menu for working directory copy",
        ))
        .with_step(
            new_step_with_default_assertions("Copy working directory from tab context menu")
                .with_click_on_saved_position("Copy working directory")
                .add_assertion(assert_clipboard_contains_home()),
        )
}

fn add_vertical_pane_context_metadata_copy_steps(
    builder: Builder,
    open_tab_context_menu: fn(&'static str) -> TestStep,
) -> Builder {
    builder
        .with_step(open_tab_context_menu(
            "Open pane context menu for branch copy",
        ))
        .with_step(
            new_step_with_default_assertions("Copy branch from pane context menu")
                .with_click_on_saved_position("Copy branch")
                .add_assertion(assert_clipboard_contains_string(
                    METADATA_BRANCH.to_string(),
                )),
        )
        .with_step(open_tab_context_menu(
            "Open pane context menu for title copy",
        ))
        .with_step(
            new_step_with_default_assertions("Copy pane title from pane context menu")
                .with_click_on_saved_position("Copy pane title")
                .add_assertion(assert_clipboard_contains_string(
                    METADATA_CLICKED_PANE_TITLE.to_string(),
                )),
        )
        .with_step(open_tab_context_menu(
            "Open pane context menu for working directory copy",
        ))
        .with_step(
            new_step_with_default_assertions("Copy working directory from pane context menu")
                .with_click_on_saved_position("Copy working directory")
                .add_assertion(assert_clipboard_contains_home()),
        )
}

fn assert_current_git_branch(
    pane_index: usize,
    expected_branch: &'static str,
) -> AssertionCallback {
    Box::new(move |app, window_id| {
        let terminal_view = terminal_view(app, window_id, 0, pane_index);
        terminal_view.read(app, |terminal_view, ctx| {
            async_assert_eq!(
                terminal_view.current_git_branch(ctx),
                Some(expected_branch.to_string())
            )
        })
    })
}

fn assert_saved_positions_absent(labels: &'static [&'static str]) -> AssertionCallback {
    Box::new(move |app, window_id| {
        let presenter = app.presenter(window_id).expect("presenter should exist");
        let presenter = presenter.borrow();
        let position_cache = presenter.position_cache();
        async_assert!(
            labels
                .iter()
                .all(|label| position_cache.get_position(label).is_none())
        )
    })
}

fn assert_clipboard_contains_home() -> AssertionCallback {
    Box::new(|app, _window_id| {
        let clipboard = app.update(|ctx| ctx.clipboard().read());
        let content = match clipboard.paths {
            Some(paths) => paths.join(" "),
            None => clipboard.plain_text,
        };
        let home = std::env::var("HOME").expect("HOME should be set for integration tests");

        async_assert_eq!(content, home)
    })
}

fn focus_other_window(other_window_key: &'static str, known_window_key: &'static str) -> TestStep {
    TestStep::new("Focus other window").with_action(move |app, _, data| {
        let known_window_id = *data
            .get::<_, WindowId>(known_window_key)
            .expect("saved window id should exist");
        let other_window_id = app
            .window_ids()
            .into_iter()
            .find(|window_id| *window_id != known_window_id)
            .expect("other window should exist");
        data.insert(other_window_key, other_window_id);
        app.update(|ctx| {
            WindowManager::as_ref(ctx).show_window_and_focus_app(other_window_id);
        });
    })
}

fn dispatch_mouse_event(app: &mut warpui_core::App, window_id: WindowId, event: Event) {
    let window = app.read(|ctx| {
        ctx.windows()
            .platform_window(window_id)
            .expect("platform window should exist")
    });
    app.update(|ctx| {
        (window.callbacks().event_callback)(event, ctx);
    });
}

fn tab_bounds(app: &mut warpui_core::App, window_id: WindowId, tab_index: usize) -> RectF {
    let presenter = app.presenter(window_id).expect("presenter should exist");

    presenter
        .borrow()
        .position_cache()
        .get_position(tab_position_id(tab_index))
        .unwrap_or_else(|| panic!("tab_position_{tab_index} should exist for {window_id:?}"))
}

fn tab_center(app: &mut warpui_core::App, window_id: WindowId, tab_index: usize) -> Vector2F {
    tab_bounds(app, window_id, tab_index).center()
}

fn source_local_point_for_screen_point(
    app: &mut warpui_core::App,
    source_window_id: WindowId,
    screen_point: Vector2F,
) -> Vector2F {
    let source_bounds = app
        .window_bounds(&source_window_id)
        .expect("source window bounds should exist");
    screen_point - source_bounds.origin()
}

fn tab_screen_point(
    app: &mut warpui_core::App,
    window_id: WindowId,
    tab_index: usize,
    x_offset: f32,
    y_offset: f32,
) -> Vector2F {
    let bounds = tab_bounds(app, window_id, tab_index);
    let window_bounds = app
        .window_bounds(&window_id)
        .expect("window bounds should exist");
    window_bounds.origin() + vec2f(bounds.min_x() + x_offset, bounds.min_y() + y_offset)
}

fn focus_saved_window(window_key: &'static str) -> TestStep {
    TestStep::new("Focus saved window").with_action(move |app, _, data| {
        let window_id = *data
            .get::<_, WindowId>(window_key)
            .expect("saved window id should exist");
        app.update(|ctx| {
            WindowManager::as_ref(ctx).show_window_and_focus_app(window_id);
        });
    })
}

fn set_saved_window_origin(window_key: &'static str, origin: Vector2F) -> TestStep {
    TestStep::new("Move saved window").with_action(move |app, _, data| {
        let window_id = *data
            .get::<_, WindowId>(window_key)
            .expect("saved window id should exist");
        let size = app
            .window_bounds(&window_id)
            .expect("window bounds should exist")
            .size();
        app.update(|ctx| {
            ctx.set_and_cache_window_bounds(window_id, RectF::new(origin, size));
        });
    })
}

fn assert_total_tab_count(
    expected_total_tab_count: usize,
) -> impl FnMut(&mut warpui_core::App, WindowId) -> AssertionOutcome {
    move |app, _| {
        let total_tab_count = app
            .window_ids()
            .into_iter()
            .map(|window_id| {
                let workspace = workspace_view(app, window_id);
                workspace.read(app, |view, _ctx| view.tab_count())
            })
            .sum::<usize>();
        async_assert_eq!(total_tab_count, expected_total_tab_count)
    }
}

fn drag_tabs_feature_enabled() -> bool {
    cfg!(feature = "drag_tabs_to_windows")
}

pub fn test_cycle_active_tab_color_with_keybinding() -> Builder {
    new_builder()
        .with_setup(|_utils| {
            warp::integration_testing::create_file_with_contents(
                format!(r#""{CYCLE_TAB_COLOR_BINDING}": ctrl-alt-shift-U"#).as_bytes(),
                &warp::integration_testing::keybindings::keybinding_file_path(),
            );
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(with_cycle_tab_color_invariants(
            new_step_with_default_assertions("Seed terminal input and capture focused terminal")
                .with_typed_characters(&[CYCLE_TAB_COLOR_SENTINEL])
                .with_action(|app, window_id, data| {
                    data.insert(
                        CYCLE_TAB_COLOR_TERMINAL_ID,
                        terminal_view(app, window_id, 0, 0).id(),
                    );
                }),
            None,
        ))
        .with_step(with_cycle_tab_color_invariants(
            new_step_with_default_assertions("Cycle active tab from no color to red")
                .with_keystrokes(&["ctrl-alt-shift-U"]),
            Some(AnsiColorIdentifier::Red),
        ))
        .with_step(with_cycle_tab_color_invariants(
            new_step_with_default_assertions("Cycle active tab from red to green")
                .with_keystrokes(&["ctrl-alt-shift-U"]),
            Some(AnsiColorIdentifier::Green),
        ))
        .with_step(
            TestStep::new("Select exact cycle color action in Command Palette")
                .with_keystrokes(&[cmd_or_ctrl_shift("p")])
                .with_typed_characters(&[CYCLE_TAB_COLOR_LABEL])
                .add_assertion(assert_selected_cycle_tab_color_binding())
                .add_assertion(assert_tab_color(Some(AnsiColorIdentifier::Green)))
                .add_assertion(assert_focused_tab_index(0))
                .add_assertion(assert_focused_pane_index(0, 0))
                .add_assertion(assert_input_editor_contents(0, CYCLE_TAB_COLOR_SENTINEL)),
        )
        .with_step(with_cycle_tab_color_invariants(
            TestStep::new("Run cycle color action from Command Palette")
                .with_keystrokes(&["enter"])
                .add_assertion(assert_command_palette_is_closed()),
            Some(AnsiColorIdentifier::Yellow),
        ))
}

pub fn test_active_session_follows_focus() -> Builder {
    new_builder()
        .set_should_run_test(skip_if_powershell_core_2303)
        .with_setup(|utils| {
            fs::create_dir(utils.test_dir().join("dir1")).expect("Couldn't create subdirectory");
            fs::create_dir(utils.test_dir().join("dir2")).expect("Couldn't create subdirectory");
        })
        .with_step(
            new_step_with_default_assertions("Ensure initial active session is set")
                .add_assertion(assert_active_session_local_path("~")),
        )
        .with_step(
            new_step_with_default_assertions("Create another session in the same tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("d")]),
        )
        .with_step(wait_until_bootstrapped_pane(0, 1))
        .with_step(
            execute_command(0, 1, "cd dir1".to_string(), ExpectedExitStatus::Success, ())
                .add_assertion(assert_active_session_local_path("~/dir1")),
        )
        .with_step(
            new_step_with_default_assertions("Switch to the first session")
                .with_keystrokes(&["cmdorctrl-meta-left"])
                .add_assertion(assert_active_session_local_path("~")),
        )
        .with_step(
            new_step_with_default_assertions("Open a new tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("t")]),
        )
        .with_step(wait_until_bootstrapped_pane(1, 0))
        .with_step(
            execute_command(1, 0, "cd dir2".to_string(), ExpectedExitStatus::Success, ())
                .add_assertion(assert_active_session_local_path("~/dir2")),
        )
        .with_step(
            new_step_with_default_assertions("Switch to the first tab")
                .with_keystrokes(&["cmdorctrl-1"])
                .add_assertion(assert_active_session_local_path("~")),
        )
        .with_step(
            new_step_with_default_assertions("Close the tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("w"), cmd_or_ctrl_shift("w")])
                .add_assertion(assert_active_session_local_path("~/dir2")),
        )
}

pub fn test_tab_context_menu_copies_metadata() -> Builder {
    let builder = add_tab_context_metadata_setup_steps(new_builder());
    add_horizontal_tab_context_metadata_copy_steps(builder, open_horizontal_tab_context_menu)
}

pub fn test_vertical_tab_context_menu_copies_metadata() -> Builder {
    let builder = add_tab_context_metadata_setup_steps(new_builder())
        .with_step(enable_vertical_tabs(VerticalTabsDisplayGranularity::Tabs));
    add_vertical_tab_context_metadata_copy_steps(builder, open_vertical_tab_context_menu)
}

pub fn test_vertical_pane_context_menu_copies_metadata() -> Builder {
    let builder = add_active_pane_context_metadata_setup_steps(
        add_tab_context_metadata_setup_steps(new_builder())
            .with_step(enable_vertical_tabs(VerticalTabsDisplayGranularity::Panes)),
    );
    add_vertical_pane_context_metadata_copy_steps(
        builder,
        open_first_vertical_tab_pane_context_menu,
    )
}

pub fn test_focus_panes_on_hover() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("Create a new session in a split pane")
                .with_keystrokes(&[cmd_or_ctrl_shift("d")])
                .add_assertion(assert_focused_pane_index(0, 1)),
        )
        .with_step(wait_until_bootstrapped_pane(0, 1))
        .with_step(
            new_step_with_default_assertions("Enable focus pane on hover").add_assertion(
                |app, _| {
                    PaneSettings::handle(app).update(app, |settings, ctx| {
                        settings
                            .focus_panes_on_hover
                            .set_value(true, ctx)
                            .expect("error updating setting");
                        async_assert!(*settings.focus_panes_on_hover)
                    })
                },
            ),
        )
        .with_step(
            // Hover the already-focused second pane first to clear the divider overlay's
            // hovered state. Otherwise, in debug builds the divider's hover-out swallows the
            // next mouse move and the following hover into pane 0 never reaches the pane.
            new_step_with_default_assertions("Move mouse off the pane divider")
                .with_hover_on_saved_position_fn(|app, window_id| {
                    let terminal_view = terminal_view(app, window_id, 0, 1);
                    terminal_view.read(app, |terminal, _| terminal.terminal_position_id())
                })
                .add_assertion(assert_focused_pane_index(0, 1)),
        )
        .with_step(
            new_step_with_default_assertions("Hover over the initial pane's terminal")
                .with_hover_on_saved_position_fn(|app, window_id| {
                    let terminal_view = terminal_view(app, window_id, 0, 0);
                    terminal_view.read(app, |terminal, _| terminal.terminal_position_id())
                })
                .add_assertion(assert_focused_pane_index(0, 0)),
        )
        .with_step(
            new_step_with_default_assertions("Hover back over the second pane's terminal")
                .with_hover_on_saved_position_fn(|app, window_id| {
                    let terminal_view = terminal_view(app, window_id, 0, 1);
                    terminal_view.read(app, |terminal, _| terminal.terminal_position_id())
                })
                .add_assertion(assert_focused_pane_index(0, 1)),
        )
        .with_step(
            new_step_with_default_assertions("Create another new session in a split pane")
                .with_keystrokes(&[cmd_or_ctrl_shift("d")]),
        )
        .with_step(wait_until_bootstrapped_pane(0, 2))
        .with_step(
            new_step_with_default_assertions(
                "Make sure the pane is focused even though the mouse is over the first pane",
            )
            .add_assertion(assert_focused_pane_index(0, 2)),
        )
        .with_step(
            new_step_with_default_assertions("Disable focus pane on hover").add_assertion(
                |app, _| {
                    PaneSettings::handle(app).update(app, |settings, ctx| {
                        settings
                            .focus_panes_on_hover
                            .set_value(false, ctx)
                            .expect("error updating setting");
                        async_assert!(!*settings.focus_panes_on_hover)
                    })
                },
            ),
        )
        .with_step(
            new_step_with_default_assertions(
                "Hover over the initial pane's terminal and make sure it's not focused",
            )
            .with_hover_on_saved_position_fn(|app, window_id| {
                let terminal_view = terminal_view(app, window_id, 0, 0);
                terminal_view.read(app, |terminal, _| terminal.terminal_position_id())
            })
            .add_assertion(assert_focused_pane_index(0, 2)),
        )
}

pub fn test_close_tab_with_long_running_process() -> Builder {
    new_builder()
        .set_should_run_test(|| cfg!(any(target_os = "linux", target_os = "freebsd")))
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("Open a new tab")
                .with_click_on_saved_position(NEW_TAB_BUTTON_POSITION_ID),
        )
        .with_step(wait_until_bootstrapped_single_pane_for_tab(1))
        .with_step(
            TestStep::new("Execute long-running command")
                .with_typed_characters(&["python3"])
                .with_keystrokes(&["enter"])
                .add_assertion(
                    assert_long_running_block_executing_for_single_terminal_in_tab(true, 1),
                ),
        )
        .with_step(
            new_step_with_default_assertions("Close the tab with a long-running command")
                .with_hover_over_saved_position("close_tab_button:1")
                .with_click_on_saved_position("close_tab_button:1")
                .add_assertion(assert_tab_count(2))
                .add_assertion(
                    assert_long_running_block_executing_for_single_terminal_in_tab(true, 1),
                ),
        )
        .with_step(press_native_modal_button(0))
        .with_step(TestStep::new("Wait for tab to close").add_assertion(assert_tab_count(1)))
}

pub fn test_reorder_tabs_with_drag() -> Builder {
    new_builder()
        .set_should_run_test(drag_tabs_feature_enabled)
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo source-zero".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Open a new tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("t")]),
        )
        .with_step(wait_until_bootstrapped_single_pane_for_tab(1))
        .with_step(execute_command_for_single_terminal_in_tab(
            1,
            "echo source-one".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            TestStep::new("Drag the second tab to the first position")
                .with_action(|app, window_id, _| {
                    let start = tab_center(app, window_id, 1);
                    dispatch_mouse_event(
                        app,
                        window_id,
                        Event::LeftMouseDown {
                            position: start,
                            modifiers: ModifiersState::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                    );
                })
                .with_action(|app, window_id, _| {
                    let start = tab_center(app, window_id, 1);
                    dispatch_mouse_event(
                        app,
                        window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(12.0, 0.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, window_id, _| {
                    let target_bounds = tab_bounds(app, window_id, 0);
                    let target = vec2f(target_bounds.min_x() + 5.0, target_bounds.center().y());
                    dispatch_mouse_event(
                        app,
                        window_id,
                        Event::LeftMouseDragged {
                            position: target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, window_id, _| {
                    let target_bounds = tab_bounds(app, window_id, 0);
                    let target = vec2f(target_bounds.min_x() + 5.0, target_bounds.center().y());
                    dispatch_mouse_event(
                        app,
                        window_id,
                        Event::LeftMouseUp {
                            position: target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .add_assertion(assert_focused_tab_index(0))
                .add_assertion(assert_command_executed_for_single_terminal_in_tab(
                    0,
                    "echo source-one".to_string(),
                ))
                .add_assertion(assert_command_executed_for_single_terminal_in_tab(
                    1,
                    "echo source-zero".to_string(),
                )),
        )
}

pub fn test_detach_tab_to_new_window_with_drag() -> Builder {
    new_builder()
        .set_should_run_test(drag_tabs_feature_enabled)
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            execute_command_for_single_terminal_in_tab(
                0,
                "echo source-zero".to_string(),
                ExpectedExitStatus::Success,
                (),
            )
            .add_assertion(save_active_window_id(SOURCE_WINDOW_KEY)),
        )
        .with_step(
            new_step_with_default_assertions("Open a new tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("t")]),
        )
        .with_step(wait_until_bootstrapped_single_pane_for_tab(1))
        .with_step(execute_command_for_single_terminal_in_tab(
            1,
            "echo source-one".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            TestStep::new("Detach the second tab into a standalone window")
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDown {
                            position: start,
                            modifiers: ModifiersState::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(12.0, 0.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(0.0, 140.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    let drop_position = start + vec2f(220.0, 220.0);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: drop_position,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    let drop_position = start + vec2f(220.0, 220.0);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseUp {
                            position: drop_position,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .add_assertion(assert_num_windows_open(2))
                .add_assertion(assert_total_tab_count(2))
                .add_assertion(assert_tab_count(1)),
        )
        .with_step(
            focus_other_window(DETACHED_WINDOW_KEY, SOURCE_WINDOW_KEY)
                .add_assertion(assert_tab_count(1))
                .add_assertion(assert_focused_editor_in_tab(0))
                .add_assertion(assert_command_executed_for_single_terminal_in_tab(
                    0,
                    "echo source-one".to_string(),
                )),
        )
        .with_step(focus_saved_window(SOURCE_WINDOW_KEY).add_assertion(assert_tab_count(1)))
}

pub fn test_attach_tab_to_other_window_and_continue_drag() -> Builder {
    attach_tab_to_other_window(new_builder().set_should_run_test(drag_tabs_feature_enabled))
}

#[cfg(target_os = "macos")]
pub fn test_lite_drag_between_windows() -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    FeatureFlag::DragTabsToWindows.set_enabled(true);
    attach_tab_to_other_window(new_builder().with_real_display())
}

fn attach_tab_to_other_window(builder: Builder) -> Builder {
    builder
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            execute_command_for_single_terminal_in_tab(
                0,
                "echo source-zero".to_string(),
                ExpectedExitStatus::Success,
                (),
            )
            .add_assertion(save_active_window_id(SOURCE_WINDOW_KEY)),
        )
        .with_step(
            new_step_with_default_assertions("Open a new tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("t")]),
        )
        .with_step(wait_until_bootstrapped_single_pane_for_tab(1))
        .with_step(execute_command_for_single_terminal_in_tab(
            1,
            "echo source-one".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(add_and_save_window(TARGET_WINDOW_KEY))
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo target-only".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(set_saved_window_origin(
            SOURCE_WINDOW_KEY,
            vec2f(100.0, 100.0),
        ))
        .with_step(set_saved_window_origin(
            TARGET_WINDOW_KEY,
            vec2f(900.0, 100.0),
        ))
        .with_step(focus_saved_window(SOURCE_WINDOW_KEY))
        .with_step(
            TestStep::new("Attach the dragged tab into another window and keep dragging")
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDown {
                            position: start,
                            modifiers: ModifiersState::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(12.0, 0.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(0.0, 140.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let target_window_id = *data
                        .get::<_, WindowId>(TARGET_WINDOW_KEY)
                        .expect("saved target window id should exist");
                    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
                    let attach_before = tab_screen_point(
                        app,
                        target_window_id,
                        0,
                        8.0,
                        target_tab_bounds.height() / 2.0,
                    );
                    let source_local_target =
                        source_local_point_for_screen_point(app, source_window_id, attach_before);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let target_window_id = *data
                        .get::<_, WindowId>(TARGET_WINDOW_KEY)
                        .expect("saved target window id should exist");
                    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
                    let reorder_after = tab_screen_point(
                        app,
                        target_window_id,
                        0,
                        target_tab_bounds.width() + 40.0,
                        target_tab_bounds.height() / 2.0,
                    );
                    let source_local_target =
                        source_local_point_for_screen_point(app, source_window_id, reorder_after);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseUp {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .add_assertion(assert_num_windows_open(2))
                .add_assertion(assert_total_tab_count(3)),
        )
        .with_step(
            focus_saved_window(TARGET_WINDOW_KEY)
                .add_assertion(assert_tab_count(2))
                .add_assertion(assert_focused_tab_index(1))
                .add_assertion(assert_focused_editor_in_tab(1)),
        )
        .with_step(focus_saved_window(SOURCE_WINDOW_KEY).add_assertion(assert_tab_count(1)))
}

/// Regression test for a cross-window tab drag that re-enters the source
/// window's own tab bar (a "put-back") and then drags back out again, all
/// within one continuous gesture. Previously the put-back performed a live
/// view-tree transfer back into the source and dragging out reversed it via
/// `reverse_handoff`, which cancelled the drag's shared `DraggableState` —
/// orphaning the gesture so no further drag events were processed (no preview
/// followed the cursor and no window was brought to the foreground). The drop
/// would then never transfer the tab, leaving the preview window stranded.
///
/// Now the source's tab bar is treated like any other target (`GhostInTarget`),
/// so the gesture survives the oscillation and the final drop on the target
/// window transfers the tab as expected (two windows, not a stranded third).
pub fn test_multi_tab_drag_back_to_source_and_out_again() -> Builder {
    new_builder()
        .set_should_run_test(drag_tabs_feature_enabled)
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            execute_command_for_single_terminal_in_tab(
                0,
                "echo source-zero".to_string(),
                ExpectedExitStatus::Success,
                (),
            )
            .add_assertion(save_active_window_id(SOURCE_WINDOW_KEY)),
        )
        .with_step(
            new_step_with_default_assertions("Open a new tab")
                .with_keystrokes(&[cmd_or_ctrl_shift("t")]),
        )
        .with_step(wait_until_bootstrapped_single_pane_for_tab(1))
        .with_step(execute_command_for_single_terminal_in_tab(
            1,
            "echo source-one".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(add_and_save_window(TARGET_WINDOW_KEY))
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo target-only".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(set_saved_window_origin(
            SOURCE_WINDOW_KEY,
            vec2f(100.0, 100.0),
        ))
        .with_step(set_saved_window_origin(
            TARGET_WINDOW_KEY,
            vec2f(900.0, 100.0),
        ))
        .with_step(focus_saved_window(SOURCE_WINDOW_KEY))
        .with_step(
            TestStep::new("Detach, hover target, return to source, leave again, drop on target")
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDown {
                            position: start,
                            modifiers: ModifiersState::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(12.0, 0.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 1);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(0.0, 140.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                // Hover the target window's tab bar (GhostInTarget on target).
                .with_action(drag_over_target_tab_bar)
                .with_action(drag_over_target_tab_bar)
                // Return to the source window's own tab bar. In the buggy
                // version this performed a live put-back; now it is a ghost.
                .with_action(drag_over_source_tab_bar)
                .with_action(drag_over_source_tab_bar)
                // Leave the source again and hover the target once more. In
                // the buggy version this reverse-handoff cancelled the drag.
                .with_action(drag_over_target_tab_bar)
                .with_action(drag_over_target_tab_bar)
                // Release over the target: the tab should transfer there.
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let target_window_id = *data
                        .get::<_, WindowId>(TARGET_WINDOW_KEY)
                        .expect("saved target window id should exist");
                    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
                    let drop_point = tab_screen_point(
                        app,
                        target_window_id,
                        0,
                        8.0,
                        target_tab_bounds.height() / 2.0,
                    );
                    let source_local_target =
                        source_local_point_for_screen_point(app, source_window_id, drop_point);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseUp {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                // Two windows (not a stranded preview) and the tab moved out
                // of the source and into the target.
                .add_assertion(assert_num_windows_open(2))
                .add_assertion(assert_total_tab_count(3)),
        )
        .with_step(focus_saved_window(TARGET_WINDOW_KEY).add_assertion(assert_tab_count(2)))
        .with_step(focus_saved_window(SOURCE_WINDOW_KEY).add_assertion(assert_tab_count(1)))
}

/// Dispatches a drag event whose cursor lands on the target window's tab bar,
/// addressed to the source window (which owns the active drag gesture).
fn drag_over_target_tab_bar(
    app: &mut warpui_core::App,
    _window_id: WindowId,
    data: &mut StepDataMap,
) {
    let source_window_id = *data
        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
        .expect("saved source window id should exist");
    let target_window_id = *data
        .get::<_, WindowId>(TARGET_WINDOW_KEY)
        .expect("saved target window id should exist");
    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
    let over_target = tab_screen_point(
        app,
        target_window_id,
        0,
        8.0,
        target_tab_bounds.height() / 2.0,
    );
    let source_local_target =
        source_local_point_for_screen_point(app, source_window_id, over_target);
    dispatch_mouse_event(
        app,
        source_window_id,
        Event::LeftMouseDragged {
            position: source_local_target,
            modifiers: ModifiersState::default(),
        },
    );
}

/// Dispatches a drag event whose cursor lands back on the source window's own
/// tab bar (the put-back case), addressed to the source window.
fn drag_over_source_tab_bar(
    app: &mut warpui_core::App,
    _window_id: WindowId,
    data: &mut StepDataMap,
) {
    let source_window_id = *data
        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
        .expect("saved source window id should exist");
    let source_tab_bounds = tab_bounds(app, source_window_id, 0);
    let over_source = tab_screen_point(
        app,
        source_window_id,
        0,
        8.0,
        source_tab_bounds.height() / 2.0,
    );
    let source_local_target =
        source_local_point_for_screen_point(app, source_window_id, over_source);
    dispatch_mouse_event(
        app,
        source_window_id,
        Event::LeftMouseDragged {
            position: source_local_target,
            modifiers: ModifiersState::default(),
        },
    );
}

pub fn test_single_tab_handoff_continues_drag() -> Builder {
    new_builder()
        .set_should_run_test(drag_tabs_feature_enabled)
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            execute_command_for_single_terminal_in_tab(
                0,
                "echo single-source".to_string(),
                ExpectedExitStatus::Success,
                (),
            )
            .add_assertion(save_active_window_id(SOURCE_WINDOW_KEY)),
        )
        .with_step(add_and_save_window(TARGET_WINDOW_KEY))
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "echo target-only".to_string(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(set_saved_window_origin(
            SOURCE_WINDOW_KEY,
            vec2f(100.0, 100.0),
        ))
        .with_step(set_saved_window_origin(
            TARGET_WINDOW_KEY,
            vec2f(900.0, 100.0),
        ))
        .with_step(focus_saved_window(SOURCE_WINDOW_KEY))
        .with_step(
            TestStep::new("Attach a single-tab window and then drag it back out")
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 0);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDown {
                            position: start,
                            modifiers: ModifiersState::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let start = tab_center(app, source_window_id, 0);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: start + vec2f(12.0, 0.0),
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let target_window_id = *data
                        .get::<_, WindowId>(TARGET_WINDOW_KEY)
                        .expect("saved target window id should exist");
                    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
                    let attach_before = tab_screen_point(
                        app,
                        target_window_id,
                        0,
                        8.0,
                        target_tab_bounds.height() / 2.0,
                    );
                    let source_local_target =
                        source_local_point_for_screen_point(app, source_window_id, attach_before);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let target_window_id = *data
                        .get::<_, WindowId>(TARGET_WINDOW_KEY)
                        .expect("saved target window id should exist");
                    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
                    let below_target = tab_screen_point(
                        app,
                        target_window_id,
                        0,
                        target_tab_bounds.width() / 2.0,
                        target_tab_bounds.height() + 160.0,
                    );
                    let source_local_target =
                        source_local_point_for_screen_point(app, source_window_id, below_target);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .with_action(|app, _, data| {
                    let source_window_id = *data
                        .get::<_, WindowId>(SOURCE_WINDOW_KEY)
                        .expect("saved source window id should exist");
                    let target_window_id = *data
                        .get::<_, WindowId>(TARGET_WINDOW_KEY)
                        .expect("saved target window id should exist");
                    let target_tab_bounds = tab_bounds(app, target_window_id, 0);
                    let drop_point = tab_screen_point(
                        app,
                        target_window_id,
                        0,
                        target_tab_bounds.width() / 2.0 + 120.0,
                        target_tab_bounds.height() + 220.0,
                    );
                    let source_local_target =
                        source_local_point_for_screen_point(app, source_window_id, drop_point);
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseDragged {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                    dispatch_mouse_event(
                        app,
                        source_window_id,
                        Event::LeftMouseUp {
                            position: source_local_target,
                            modifiers: ModifiersState::default(),
                        },
                    );
                })
                .add_assertion(assert_num_windows_open(2))
                .add_assertion(assert_total_tab_count(2)),
        )
        .with_step(
            focus_saved_window(SOURCE_WINDOW_KEY)
                .add_assertion(assert_tab_count(1))
                .add_assertion(assert_focused_editor_in_tab(0)),
        )
        .with_step(focus_saved_window(TARGET_WINDOW_KEY).add_assertion(assert_tab_count(1)))
}

// Manual real-display checks for the Lite tab strip and its overlay.
pub fn test_lite_session_picker() -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    let open =
        || TestStep::new("Open local sessions").with_click_on_saved_position("lite_session_picker");
    new_builder()
        .with_real_display()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            TestStep::new("Split and focus the second pane")
                .with_click_on_saved_position("lite_split_right"),
        )
        .with_step(wait_until_bootstrapped_pane(0, 1))
        .with_step(TestStep::new("Leave a draft").with_typed_characters(&["a", "b"]))
        .with_step(TestStep::new("New tab").with_keystrokes(&[cmd_or_ctrl_shift("t")]))
        .with_step(wait_until_bootstrapped_single_pane_for_tab(1))
        .with_step(execute_command_for_single_terminal_in_tab(
            1,
            "cd /tmp".to_owned(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            TestStep::new("Open local sessions from the keyboard").with_keystrokes(&["cmd-j"]),
        )
        .with_step(TestStep::new("Capture sessions").with_take_screenshot("sessions.png"))
        .with_step(TestStep::new("Select the previous tab").with_keystrokes(&["up"]))
        .with_step(
            TestStep::new("Return to the split tab")
                .with_keystrokes(&["enter"])
                .add_assertion(assert_focused_tab_index(0))
                .add_assertion(assert_focused_pane_index(0, 1)),
        )
        .with_step(
            TestStep::new("Continue the draft in the same pane")
                .with_typed_characters(&["c"])
                .add_assertion(|app, window_id| {
                    let input =
                        warp::integration_testing::view_getters::input_view(app, window_id, 0, 1);
                    input.read(app, |view, ctx| {
                        async_assert_eq!(view.buffer_text(ctx), "abc")
                    })
                }),
        )
        .with_step(open())
        .with_step(TestStep::new("Search by directory").with_typed_characters(&["t", "m", "p"]))
        .with_step(
            TestStep::new("Choose the match")
                .with_keystrokes(&["enter"])
                .add_assertion(assert_focused_tab_index(1)),
        )
        .with_step(open())
        .with_step(
            TestStep::new("Cancel without sending text to shell")
                .with_typed_characters(&["q", "q", "q"])
                .with_keystrokes(&["enter", "escape"])
                .add_assertion(assert_tab_count(2))
                .add_assertion(assert_focused_editor_in_tab(1))
                .add_assertion(assert_input_editor_contents(1, "")),
        )
        .with_step(open())
        .with_step(
            TestStep::new("Create a local session")
                .with_keystrokes(&["down", "enter"])
                .add_assertion(assert_tab_count(3)),
        )
        .with_step(wait_until_bootstrapped_single_pane_for_tab(2))
        .with_step(
            TestStep::new("Start a program in a session with the same directory")
                .with_typed_characters(&["sleep 30"])
                .with_keystrokes(&["enter"])
                .set_timeout(Duration::from_secs(5))
                .add_assertion(
                    assert_long_running_block_executing_for_single_terminal_in_tab(true, 2),
                ),
        )
        .with_step(open())
        .with_step(
            TestStep::new("Switch with number shortcut")
                .with_keystrokes(&["cmdorctrl-2"])
                .add_assertion(assert_focused_tab_index(1))
                .add_assertion(assert_focused_editor_in_tab(1)),
        )
        .with_step(
            TestStep::new("Search by running program")
                .with_keystrokes(&["cmd-j"])
                .with_typed_characters(&["sleep"]),
        )
        .with_step(TestStep::new("Capture program match").with_take_screenshot("program.png"))
        .with_step(
            TestStep::new("Switch to the running program")
                .with_keystrokes(&["enter"])
                .add_assertion(assert_focused_tab_index(2)),
        )
        .with_step(
            TestStep::new("Interrupt the program in its original pane")
                .with_keystrokes(&["ctrl-c"])
                .set_timeout(Duration::from_secs(5))
                .add_assertion(assert_focused_editor_in_tab(2)),
        )
        .with_step(
            TestStep::new("Resume editing after the interrupt")
                .with_typed_characters(&["echo 继续"])
                .add_assertion(assert_input_editor_contents(2, "echo 继续")),
        )
}

pub fn test_lite_tab_close() -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    let mut builder = new_builder()
        .with_real_display()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0));
    for index in 1..10 {
        builder = builder
            .with_step(TestStep::new("New tab").with_keystrokes(&[cmd_or_ctrl_shift("t")]))
            .with_step(wait_until_bootstrapped_single_pane_for_tab(index));
    }
    let point = std::rc::Rc::new(std::cell::Cell::new(Vector2F::zero()));
    let saved = point.clone();
    builder
        .with_step(TestStep::new("Reveal close").with_hover_over_saved_position(tab_position_id(1)))
        .with_step(TestStep::new("Capture tab hover").with_take_screenshot("tab.png"))
        .with_step(
            TestStep::new("Hover close").with_hover_over_saved_position("close_tab_button:1"),
        )
        .with_step(TestStep::new("Capture close hover").with_take_screenshot("hover.png"))
        .with_step(
            TestStep::new("Press close without activating the tab")
                .with_event_fn(move |app, window_id| {
                    let presenter = app.presenter(window_id).unwrap();
                    let rect = presenter
                        .borrow()
                        .position_cache()
                        .get_position("close_tab_button:1")
                        .unwrap();
                    saved.set(rect.center());
                    Event::LeftMouseDown {
                        position: rect.center(),
                        modifiers: Default::default(),
                        click_count: 1,
                        is_first_mouse: false,
                    }
                })
                .add_assertion(assert_focused_tab_index(9)),
        )
        .with_step(TestStep::new("Capture press").with_take_screenshot("pressed.png"))
        .with_step(
            TestStep::new("Release outside to cancel")
                .with_event(Event::MouseMoved {
                    position: vec2f(400., 300.),
                    cmd: false,
                    shift: false,
                    is_synthetic: false,
                })
                .with_event(Event::LeftMouseUp {
                    position: vec2f(400., 300.),
                    modifiers: Default::default(),
                })
                .add_assertion(assert_tab_count(10))
                .add_assertion(assert_focused_tab_index(9)),
        )
        .with_step(
            TestStep::new("Close the second tab")
                .with_hover_over_saved_position("close_tab_button:1")
                .with_click_on_saved_position("close_tab_button:1")
                .add_assertion(assert_tab_count(9))
                .add_assertion(assert_focused_tab_index(8)),
        )
        .with_step(
            TestStep::new("Verify close position stays fixed").add_assertion({
                let expected = point.clone();
                move |app, window_id| {
                    let presenter = app.presenter(window_id).unwrap();
                    let rect = presenter
                        .borrow()
                        .position_cache()
                        .get_position("close_tab_button:1")
                        .unwrap();
                    async_assert!(
                        (rect.center().x() - expected.get().x()).abs() < 1.,
                        "Close button moved from {:?} to {:?}",
                        expected.get(),
                        rect.center()
                    )
                }
            }),
        )
        .with_step(
            TestStep::new("Close its successor at the same point")
                .with_action(move |app, window_id, _| {
                    let position = point.get();
                    dispatch_mouse_event(
                        app,
                        window_id,
                        Event::LeftMouseDown {
                            position,
                            modifiers: Default::default(),
                            click_count: 2,
                            is_first_mouse: false,
                        },
                    );
                    dispatch_mouse_event(
                        app,
                        window_id,
                        Event::LeftMouseUp {
                            position,
                            modifiers: Default::default(),
                        },
                    );
                })
                .add_assertion(assert_tab_count(8))
                .add_assertion(assert_focused_tab_index(7)),
        )
}

#[cfg(target_os = "macos")]
pub fn test_lite_vim_session() -> Builder {
    use warp::integration_testing::terminal::assert_active_block_received_precmd;

    FeatureFlag::WarpLite.set_enabled(true);
    let mut steps = Vec::new();
    for round in 0..12 {
        let maximize = round % 2 == 0;
        let (keys, marker) = if maximize {
            ("G", "row-1000")
        } else {
            ("gg", "row-0001")
        };
        steps.push(
            TestStep::new("Resize the active Vim pane")
                .with_click_on_saved_position("lite_zoom_pane")
                .add_assertion(move |app, window_id| {
                    pane_group_view(app, window_id, 0).read(app, |group, ctx| {
                        async_assert_eq!(group.is_focused_pane_maximized(ctx), maximize)
                    })
                })
                .add_assertion(assert_focused_pane_index(0, 1)),
        );
        steps.push(
            TestStep::new("Scroll and check the edge of a long file")
                .with_typed_characters(&[keys])
                .set_timeout(Duration::from_secs(5))
                .add_assertion(move |app, window_id| {
                    terminal_view(app, window_id, 0, 1).read(app, |view, _| {
                        let output = view.model.lock().alt_screen().output_to_string();
                        async_assert!(output.contains(marker), "Missing {marker}")
                    })
                })
                .set_post_step_pause(Duration::from_secs(5)),
        );
    }
    new_builder()
        .with_real_display()
        .use_tmp_filesystem_for_test_root_directory()
        .with_setup(|utils| {
            let content: String = (1..=1000)
                .map(|i| format!("row-{i:04} 测试内容\n"))
                .collect();
            fs::write(utils.test_dir().join("中文 长文件.txt"), content).unwrap();
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(TestStep::new("Leave a draft").with_typed_characters(&["echo 草稿"]))
        .with_step(TestStep::new("Split right").with_click_on_saved_position("lite_split_right"))
        .with_step(wait_until_bootstrapped_pane(0, 1))
        .with_steps(run_alt_grid_program(
            r#"/usr/bin/vim -Nu NONE -i NONE -n "$HOME/中文 长文件.txt""#,
            0,
            1,
            TestStep::new("Quit Vim")
                .with_typed_characters(&[":q!"])
                .with_keystrokes(&["enter"]),
            steps,
        ))
        .with_step(
            TestStep::new("Wait for the shell")
                .set_timeout(Duration::from_secs(5))
                .add_assertion(assert_active_block_received_precmd(0, 1)),
        )
        .with_step(
            TestStep::new("Return to the original draft")
                .with_click_on_saved_position("lite_close_pane")
                .set_timeout(Duration::from_secs(5))
                .add_assertion(assert_focused_pane_index(0, 0))
                .add_assertion(assert_input_editor_contents(0, "echo 草稿")),
        )
}

#[cfg(target_os = "macos")]
pub fn test_lite_frame_timing() -> Builder {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Instant;

    use warp::integration_testing::terminal::{
        assert_long_running_block_executing, execute_long_running_command_for_pane,
    };
    use warp::integration_testing::view_getters::input_view;

    FeatureFlag::WarpLite.set_enabled(true);
    let sample = |label: &'static str, event: Event| {
        let drawn = Rc::new(Cell::new(false));
        let done = drawn.clone();
        TestStep::new(label)
            .with_action(move |app, window_id, _| {
                let drawn = drawn.clone();
                app.update(|ctx| {
                    let window = ctx.windows().platform_window(window_id).unwrap();
                    let start = Instant::now();
                    ctx.on_next_frame_drawn(window_id, move || {
                        println!("lite-frame {label} {} us", start.elapsed().as_micros());
                        drawn.set(true);
                    });
                    (window.callbacks().event_callback)(event.clone(), ctx);
                });
            })
            .set_timeout(Duration::from_secs(5))
            .add_assertion(move |_, _| async_assert!(done.get()))
            .add_assertion(assert_long_running_block_executing(true, 0, 1))
            .add_assertion(assert_focused_pane_index(0, 0))
    };
    let mut builder = new_builder()
        .with_real_display()
        .use_tmp_filesystem_for_test_root_directory()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(TestStep::new("Split right").with_click_on_saved_position("lite_split_right"))
        .with_step(wait_until_bootstrapped_pane(0, 1))
        .with_step(TestStep::new("Size the test window").with_action(|app, window_id, _| {
            app.update(|ctx| {
                ctx.set_and_cache_window_bounds(window_id, RectF::new(vec2f(0., 0.), vec2f(960., 640.)))
            });
        }))
        .with_step(execute_long_running_command_for_pane(
            0,
            1,
            r#"/usr/bin/perl -e '$|=1; for (1..3000) { print "frame-test $_\n" x 64; select undef,undef,undef,0.016 }'"#,
        ))
        .with_step(
            TestStep::new("Focus the idle pane")
                .with_click_on_saved_position_fn(|app, window_id| {
                    terminal_view(app, window_id, 0, 0).read(app, |view, _| view.terminal_position_id())
                })
                .add_assertion(assert_focused_pane_index(0, 0)),
        );
    for count in 1..=12 {
        builder = builder.with_step(
            sample("input", Event::TypedCharacters { chars: "x".into() }).add_assertion(
                move |app, window_id| {
                    input_view(app, window_id, 0, 0).read(app, |view, ctx| {
                        async_assert_eq!(view.buffer_text(ctx), "x".repeat(count))
                    })
                },
            ),
        );
    }
    let modifiers = ModifiersState::default();
    let start = vec2f(480., 180.);
    builder = builder.with_step(
        TestStep::new("Grab divider").with_event(Event::LeftMouseDown {
            position: start,
            modifiers,
            click_count: 1,
            is_first_mouse: false,
        }),
    );
    for index in 1..=12 {
        builder = builder.with_step(sample(
            "drag",
            Event::LeftMouseDragged {
                position: start + vec2f(8. * index as f32, 0.),
                modifiers,
            },
        ));
    }
    builder.with_step(
        TestStep::new("Release divider")
            .with_event(Event::LeftMouseUp {
                position: start + vec2f(96., 0.),
                modifiers,
            })
            .add_assertion(|app, window_id| {
                let columns = [0, 1].map(|pane| {
                    terminal_view(app, window_id, 0, pane)
                        .read(app, |view, _| view.size_info().columns())
                });
                async_assert!(columns[0] > columns[1])
            }),
    )
}

// Manual real-display checks: the screenshots are reviewed at both logical window sizes.
pub fn test_lite_layout_wide() -> Builder {
    lite_layout(vec2f(1440., 900.))
}

pub fn test_lite_layout_narrow() -> Builder {
    lite_layout(vec2f(960., 640.))
}

fn split_grid_sizes(app: &mut warpui_core::App, window_id: WindowId) -> [(usize, usize); 3] {
    [0, 1, 2].map(|index| {
        terminal_view(app, window_id, 3, index).read(app, |view, _| {
            let size = view.size_info();
            (size.columns(), size.rows())
        })
    })
}

fn lite_layout(size: Vector2F) -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    FeatureFlag::VerticalTabs.set_enabled(true);
    let capture = |file: &'static str| TestStep::new(file).with_take_screenshot(file);
    let move_to_terminal = || {
        TestStep::new("Move pointer away from toolbar").with_event(Event::MouseMoved {
            position: vec2f(600., 300.),
            cmd: false,
            shift: false,
            is_synthetic: false,
        })
    };
    let resize = TestStep::new("Set logical window size")
        .with_action(move |app, window_id, _| {
            app.update(|ctx| {
                ctx.set_and_cache_window_bounds(window_id, RectF::new(vec2f(0., 0.), size))
            });
        })
        .add_named_assertion(
            "window matches the requested bounds",
            move |app, window_id| {
                async_assert_eq!(app.window_bounds(&window_id).unwrap().size(), size)
            },
        );
    let directory = "工作空间/终端布局与交互验收/含 空格的中文目录/本地会话与多窗格测试";
    // Repaint on SIGWINCH when the PTY switches from block layout to the full grid.
    let corners = concat!(
        r#"sh -c 'draw() { set -- $(stty size); "#,
        r#"printf "\033[2J\033[HA %sx%s\033[1;%sHB\033[%s;1HC\033[%s;%sHD\033[H" "#,
        r#""$1" "$2" "$2" "$1" "$1" "$2"; }; trap draw WINCH; "#,
        r#"printf "\033[?1049h"; draw; read -r line; printf "\033[?1049l"'"#,
    );
    let check_corners = TestStep::new("Check all four terminal corners")
        .set_timeout(Duration::from_secs(5))
        .add_named_assertion(
            "PTY size and final cell agree with grid",
            |app, window_id| {
                terminal_view(app, window_id, 0, 0).read(app, |view, _| {
                    let size = view.size_info();
                    let output = view.model.lock().alt_screen().output_to_string();
                    let expected = format!("A {}x{}", size.rows(), size.columns());
                    async_assert!(
                        output.starts_with(&expected)
                            && output.contains('B')
                            && output.contains('C')
                            && output.trim_end().ends_with('D'),
                        "Expected {expected} and corner markers, got {output:?}"
                    )
                })
            },
        );
    let mut builder = new_builder()
        .with_real_display()
        .use_tmp_filesystem_for_test_root_directory()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(resize)
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            format!("mkdir -p '{directory}' && cd '{directory}'"),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(capture("single.png"))
        .with_step(TestStep::new("Increase font four steps").with_keystrokes(&["alt-shift->"; 4]))
        .with_step(capture("large.png"))
        .with_steps(run_alt_grid_program(
            corners,
            0,
            0,
            TestStep::new("Return to normal grid").with_keystrokes(&["enter"]),
            vec![check_corners, capture("edges.png")],
        ))
        .with_step(TestStep::new("Reset terminal font").with_keystrokes(&["alt-shift-<"; 4]));
    for index in 1..10 {
        builder = builder
            .with_step(TestStep::new("Open local tab").with_keystrokes(&[cmd_or_ctrl_shift("t")]))
            .with_step(wait_until_bootstrapped_single_pane_for_tab(index));
        if index == 3 {
            builder = builder
                .with_step(
                    TestStep::new("Split right").with_click_on_saved_position("lite_split_right"),
                )
                .with_step(wait_until_bootstrapped_pane(3, 1))
                .with_step(
                    TestStep::new("Split down").with_click_on_saved_position("lite_split_down"),
                )
                .with_step(wait_until_bootstrapped_pane(3, 2))
                .with_step(capture("split.png"))
                .with_step(TestStep::new("Save grid dimensions").with_action(
                    |app, window_id, data| {
                        data.insert("split-grid", split_grid_sizes(app, window_id));
                    },
                ))
                .with_step(
                    TestStep::new("Reveal inactive pane controls")
                        .with_event(Event::MouseMoved {
                            position: vec2f(160., 64.),
                            cmd: false,
                            shift: false,
                            is_synthetic: false,
                        })
                        .add_named_assertion_with_data_from_prior_step(
                            "hover preserves all grid dimensions",
                            |app, window_id, data| {
                                let before =
                                    data.get::<_, [(usize, usize); 3]>("split-grid").unwrap();
                                async_assert_eq!(&split_grid_sizes(app, window_id), before)
                            },
                        )
                        .add_assertion(assert_focused_pane_index(3, 2)),
                )
                .with_step(
                    move_to_terminal().add_named_assertion_with_data_from_prior_step(
                        "leaving the pane header preserves all grid dimensions",
                        |app, window_id, data| {
                            let before = data.get::<_, [(usize, usize); 3]>("split-grid").unwrap();
                            async_assert_eq!(&split_grid_sizes(app, window_id), before)
                        },
                    ),
                )
                .with_step(
                    TestStep::new("Reverse direction while resizing a split")
                        .with_action(move |app, window_id, _| {
                            let start = vec2f(size.x() / 2., 180.);
                            let modifiers = ModifiersState::default();
                            dispatch_mouse_event(
                                app,
                                window_id,
                                Event::LeftMouseDown {
                                    position: start,
                                    modifiers,
                                    click_count: 1,
                                    is_first_mouse: false,
                                },
                            );
                            for offset in [18., 65., -42., -75., 28., 60.] {
                                dispatch_mouse_event(
                                    app,
                                    window_id,
                                    Event::LeftMouseDragged {
                                        position: start + vec2f(offset, 0.),
                                        modifiers,
                                    },
                                );
                            }
                            dispatch_mouse_event(
                                app,
                                window_id,
                                Event::LeftMouseUp {
                                    position: start + vec2f(60., 0.),
                                    modifiers,
                                },
                            );
                        })
                        .set_timeout(Duration::from_secs(3))
                        .add_named_assertion_with_data_from_prior_step(
                            "the left grid grows and both right grids shrink",
                            |app, window_id, data| {
                                let before =
                                    data.get::<_, [(usize, usize); 3]>("split-grid").unwrap();
                                let after = split_grid_sizes(app, window_id);
                                async_assert!(
                                    after[0].0 > before[0].0
                                        && after[1].0 < before[1].0
                                        && after[2].0 < before[2].0,
                                    "grids before {before:?}, after {after:?}"
                                )
                            },
                        )
                        .add_assertion(assert_focused_pane_index(3, 2)),
                )
                .with_step(
                    TestStep::new("Zoom")
                        .with_click_on_saved_position("lite_zoom_pane")
                        .add_assertion(|app, window_id| {
                            pane_group_view(app, window_id, 3).read(app, |group, ctx| {
                                async_assert!(group.is_focused_pane_maximized(ctx))
                            })
                        }),
                )
                .with_step(capture("zoom.png"))
                .with_step(
                    TestStep::new("Restore")
                        .with_click_on_saved_position("lite_zoom_pane")
                        .add_assertion(|app, window_id| {
                            pane_group_view(app, window_id, 3).read(app, |group, ctx| {
                                async_assert!(
                                    !group.is_focused_pane_maximized(ctx)
                                        && group.visible_pane_count() == 3
                                )
                            })
                        })
                        .add_assertion(assert_focused_pane_index(3, 2)),
                );
        }
    }
    builder
        .with_step(
            TestStep::new("Hover over a background tab")
                .with_hover_over_saved_position(tab_position_id(1))
                .add_assertion(assert_tab_count(10))
                .add_assertion(assert_focused_tab_index(9)),
        )
        .with_step(capture("ten.png"))
        .with_step(
            TestStep::new("Close a background tab without moving focus")
                .with_hover_over_saved_position("close_tab_button:1")
                .with_click_on_saved_position("close_tab_button:1")
                .add_assertion(assert_tab_count(9))
                .add_assertion(assert_focused_tab_index(8)),
        )
        .with_step(move_to_terminal())
        .with_step(TestStep::new("Open picker").with_click_on_saved_position("lite_session_picker"))
        .with_step(move_to_terminal())
        .with_step(capture("picker.png"))
        .with_step(
            TestStep::new("Return to the saved split")
                .with_keystrokes(&["escape", "cmdorctrl-3"])
                .add_assertion(assert_focused_tab_index(2))
                .add_assertion(assert_focused_pane_index(2, 2)),
        )
        .with_step(
            TestStep::new("Switch to vertical tabs").with_action(|app, _, _| {
                TabSettings::handle(app).update(app, |settings, ctx| {
                    settings.use_vertical_tabs.set_value(true, ctx).unwrap()
                });
            }),
        )
        .with_step(capture("vertical.png"))
        .with_step(TestStep::new("Open picker above vertical tabs").with_keystrokes(&["cmd-j"]))
        .with_step(capture("vertical-picker.png"))
        .with_step(
            TestStep::new("Move to the previous tab from the vertical picker")
                .with_keystrokes(&["up", "enter"])
                .add_assertion(assert_focused_tab_index(1)),
        )
}

#[cfg(target_os = "macos")]
pub fn test_lite_native_menus() -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    new_builder()
        .with_real_display()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_steps(warp::integration_testing::workspace::check_lite_native_menus())
}

#[cfg(target_os = "macos")]
pub fn test_lite_local_entries() -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    FeatureFlag::SettingsFile.set_enabled(true);
    new_builder()
        .with_real_display()
        .with_setup(|_| {
            let config = warp_core::paths::warp_home_mcp_config_file_path().unwrap();
            fs::create_dir_all(config.parent().unwrap()).unwrap();
            let marker = config.with_file_name("unexpected-mcp-start");
            let server = serde_json::json!({
                "mcpServers": {
                    "lite-test": { "command": "/usr/bin/touch", "args": [marker] }
                }
            });
            fs::write(config, server.to_string()).unwrap();
            let settings = warp::settings::user_preferences_toml_file_path();
            std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
            std::fs::write(&settings, "[general]\nlanguage = \"english\"\n").unwrap();
            std::fs::write(
                settings.with_file_name("keybindings.yaml"),
                r#"
"workspace:search_drive": ctrl-alt-9
"terminal:toggle_teams_modal": ctrl-alt-8
"workspace:toggle_left_panel": ctrl-alt-7
"#,
            )
            .unwrap();
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "git --version".to_owned(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(warp::integration_testing::assertions::go_offline())
        .with_step(warp::integration_testing::assertions::go_online())
        .with_step(warp::integration_testing::workspace::check_lite_local_entries())
        .with_step(
            TestStep::new("Local commands remain available")
                .with_keystrokes(&[cmd_or_ctrl_shift("t")])
                .add_assertion(assert_tab_count(2)),
        )
}
