use std::time::Duration;

use warp::features::FeatureFlag;
use warp::integration_testing::clipboard::write_to_clipboard;
use warp::integration_testing::input::{
    AutosuggestionState, assert_autosuggestion_state, input_contains_string, input_is_empty,
    latest_buffer_operations_are_empty, open_inline_model_selector_from_chip,
    tab_completions_menu_is_open, toggle_inline_model_selector_from_chip,
};
use warp::integration_testing::step::new_step_with_default_assertions;
use warp::integration_testing::terminal::util::{
    ExpectedExitStatus, current_shell_starter_and_version,
};
use warp::integration_testing::terminal::{
    execute_command_for_single_terminal_in_tab, wait_until_bootstrapped_single_pane_for_tab,
};
use warp::integration_testing::view_getters::{
    single_input_view_for_tab, single_terminal_view_for_tab,
};
use warp::terminal::shell::ShellType;
use warpui_core::integration::TestStep;
use warpui_core::{Event, async_assert_eq};

use super::new_builder;
use crate::Builder;

#[cfg(target_os = "macos")]
pub fn test_lite_local_completions() -> Builder {
    use std::os::unix::fs::PermissionsExt;

    use warp::integration_testing::terminal::{
        assert_active_block_received_precmd, assert_focused_editor_in_tab,
        assert_input_editor_contents, run_alt_grid_program, run_completer,
    };
    use warpui_core::async_assert;

    use crate::util::{ShellRcType, write_rc_files_for_test};

    FeatureFlag::WarpLite.set_enabled(true);
    let run = |command: &str| {
        execute_command_for_single_terminal_in_tab(
            0,
            command.to_owned(),
            ExpectedExitStatus::Success,
            (),
        )
    };
    let clear = || {
        TestStep::new("Cancel the completion and discard the draft")
            .with_keystrokes(&["escape", "ctrl-e", "ctrl-u"])
            .set_timeout(Duration::from_secs(3))
            .add_assertion(assert_input_editor_contents(0, ""))
    };
    let complete_branch = |prefix: &'static str| {
        run_completer(0, format!("{prefix} feature-l")).add_assertion(move |app, window_id| {
            single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                let draft = view.buffer_text(ctx);
                async_assert_eq!(draft.trim_end(), format!("{prefix} feature-local"))
            })
        })
    };
    new_builder()
        .with_real_display()
        .use_tmp_filesystem_for_test_root_directory()
        .with_setup(|utils| {
            let git = utils.test_dir().join("git");
            std::fs::write(
                &git,
                r#"#!/bin/sh
if [ -f "$HOME/fail-branches" ] && [ "$1 $2" = "--no-optional-locks branch" ]; then
  touch "$HOME/branch-failed"
  exit 128
fi
exec /usr/bin/git "$@"
"#,
            )
            .unwrap();
            std::fs::set_permissions(git, std::fs::Permissions::from_mode(0o755)).unwrap();
            write_rc_files_for_test(
                utils.test_dir(),
                "export PATH=\"$HOME:$PATH\"\nalias gco='git checkout'",
                [ShellRcType::Zsh, ShellRcType::Bash],
            );
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(run(
            "git init -qb main && git -c user.name=Test -c user.email=test@localhost \
             commit --allow-empty -qm initial && git branch feature-local",
        ))
        .with_step(run(
            "mkdir '中文 目录' && touch '中文 目录/hello world' '中文 目录/hello warp'",
        ))
        .with_step(run_completer(0, "git che"))
        .with_step(clear())
        .with_step(run("touch fail-branches"))
        .with_step(
            TestStep::new("Keep editing when the branch generator exits 128")
                .with_typed_characters(&["git checkout feature-l"])
                .with_keystrokes(&["tab"])
                .set_timeout(Duration::from_secs(5))
                .add_assertion(|_, _| {
                    let home = std::env::var_os("HOME").unwrap();
                    async_assert!(std::path::Path::new(&home).join("branch-failed").exists())
                })
                .add_assertion(assert_input_editor_contents(0, "git checkout feature-l")),
        )
        .with_step(clear())
        .with_step(run("mv fail-branches recovered"))
        .with_step(complete_branch("git checkout"))
        .with_step(clear())
        .with_step(complete_branch("gco"))
        .with_step(clear())
        .with_step(run("alias gcnew='git checkout'"))
        .with_step(complete_branch("gcnew"))
        .with_step(clear())
        .with_step(
            run("alias gcnew='git switch'").add_assertion(|app, window_id| {
                single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                    let session = view.active_session(ctx).unwrap();
                    async_assert_eq!(session.alias_value("gcnew"), Some("git switch"))
                })
            }),
        )
        .with_step(complete_branch("gcnew"))
        .with_step(clear())
        .with_step(run("unalias gcnew").add_assertion(|app, window_id| {
            single_input_view_for_tab(app, window_id, 0).read(app, |view, ctx| {
                let session = view.active_session(ctx).unwrap();
                async_assert_eq!(session.alias_value("gcnew"), None)
            })
        }))
        .with_step(run("test \"$(git branch --show-current)\" = main"))
        .with_step(
            run_completer(0, "cd 中文")
                .add_assertion(assert_input_editor_contents(0, r"cd 中文\ 目录/")),
        )
        .with_step(clear())
        .with_step(TestStep::new("Start a draft").with_typed_characters(&["cat "]))
        .with_step(
            TestStep::new("Insert a path without executing the draft")
                .with_action(|app, window_id, _| {
                    single_terminal_view_for_tab(app, window_id, 0).update(app, |view, ctx| {
                        view.attach_path_as_context("中文 目录/hello world".as_ref(), ctx);
                    });
                })
                .add_assertion(assert_input_editor_contents(
                    0,
                    "cat '中文 目录/hello world'",
                )),
        )
        .with_step(clear())
        .with_step(run("cd '中文 目录'"))
        .with_step(
            run_completer(0, "cat hello")
                .add_assertion(assert_input_editor_contents(0, r"cat hello\ w")),
        )
        .with_step(clear())
        .with_step(
            TestStep::new("Complete a spaced filename in the middle of the command")
                .with_typed_characters(&[r"cat hello\ wo 后缀"])
                .with_keystrokes(&["left", "left", "left", "tab"])
                .set_timeout(Duration::from_secs(3))
                .add_assertion(assert_input_editor_contents(0, r"cat hello\ world 后缀")),
        )
        .with_step(
            TestStep::new("Keep the draft during IME confirmation")
                .with_keystrokes_in_composing(&["enter"])
                .set_timeout(Duration::from_secs(3))
                .add_assertion(assert_input_editor_contents(0, r"cat hello\ world 后缀")),
        )
        .with_step(clear())
        .with_steps(run_alt_grid_program(
            "/usr/bin/vim -Nu NONE -i NONE -n 'hello world'",
            0,
            0,
            TestStep::new("Leave Vim without saving")
                .with_keystrokes(&["escape"])
                .with_typed_characters(&[":q!"])
                .with_keystrokes(&["enter"]),
            vec![
                TestStep::new("Send keys directly to Vim")
                    .with_typed_characters(&["i", "vim-input"])
                    .with_keystrokes(&["tab"])
                    .with_typed_characters(&["after-tab"])
                    .set_timeout(Duration::from_secs(5))
                    .add_assertion(|app, window_id| {
                        single_terminal_view_for_tab(app, window_id, 0).read(app, |view, _| {
                            let output = view.model.lock().alt_screen().output_to_string();
                            async_assert!(
                                output.contains("vim-input") && output.contains("after-tab")
                            )
                        })
                    }),
            ],
        ))
        .with_step(
            TestStep::new("Wait for the prompt after Vim exits")
                .set_timeout(Duration::from_secs(5))
                .add_assertion(assert_active_block_received_precmd(0, 0))
                .add_assertion(assert_focused_editor_in_tab(0)),
        )
        .with_step(
            TestStep::new("Continue typing in the shell after Vim")
                .with_typed_characters(&["test ! -s 'hello world' && touch ../vim-returned"])
                .add_assertion(assert_input_editor_contents(
                    0,
                    "test ! -s 'hello world' && touch ../vim-returned",
                )),
        )
        .with_step(
            TestStep::new("Check that the shell executed the draft")
                .with_keystrokes(&["enter"])
                .set_timeout(Duration::from_secs(5))
                .add_assertion(|_, _| {
                    let home = std::env::var_os("HOME").unwrap();
                    async_assert!(std::path::Path::new(&home).join("vim-returned").exists())
                }),
        )
}

/// Ensures that tab completions are hidden when the completions menu is opened
/// but re-appear when the menu is closed.
pub fn test_autosuggestions_are_hidden_when_opening_tab_completions() -> Builder {
    FeatureFlag::RemoveAutosuggestionDuringTabCompletions.set_enabled(true);

    new_builder()
        // Ensure that $HOME contains a directory as a tab-completion candidate.
        .with_setup(|utils| {
            let dir = utils.test_dir();
            std::fs::create_dir(dir.join("foo")).expect("must be able to create dirs for test");
        })
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        // Execute a command so that we can generate autosuggestions.
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "cd .".into(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Insert 'cd' into input")
                .with_typed_characters(&["cd "])
                .add_named_assertion(
                    "Ensure cd is in input",
                    input_contains_string(0, String::from("cd ")),
                )
                .add_named_assertion(
                    "Ensure autosuggestion is present",
                    assert_autosuggestion_state(
                        0,
                        AutosuggestionState::ActiveWithText(String::from(".")),
                    ),
                ),
        )
        .with_step(
            new_step_with_default_assertions("Open tab completions menu")
                .with_keystrokes(&["tab"])
                .add_named_assertion(
                    "Ensure tab completions menu is open",
                    tab_completions_menu_is_open(0, true),
                )
                .add_named_assertion(
                    "Ensure autosuggestion is closed",
                    assert_autosuggestion_state(0, AutosuggestionState::Closed),
                ),
        )
        .with_step(
            new_step_with_default_assertions("Close tab completions menu")
                .with_keystrokes(&["escape"])
                .add_named_assertion(
                    "Ensure tab completions menu is closed",
                    tab_completions_menu_is_open(0, false),
                )
                .add_named_assertion(
                    "Ensure autosuggestion is closed",
                    assert_autosuggestion_state(
                        0,
                        AutosuggestionState::ActiveWithText(String::from(".")),
                    ),
                ),
        )
}

pub fn test_inline_model_selector_restores_prompt_on_dismissal() -> Builder {
    FeatureFlag::RestorePromptOnInlineModelSelectorSearch.set_enabled(true);

    let original_prompt = "explain this tricky rust lifetime";
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("Type prompt before opening model selector")
                .with_typed_characters(&[original_prompt])
                .add_named_assertion(
                    "Prompt is present before opening selector",
                    input_contains_string(0, original_prompt.to_owned()),
                ),
        )
        .with_step(open_inline_model_selector_from_chip())
        .with_step(
            new_step_with_default_assertions("Type model search")
                .with_typed_characters(&["claude"])
                .add_named_assertion(
                    "Model search text is in the input",
                    input_contains_string(0, "claude".to_owned()),
                ),
        )
        .with_step(
            new_step_with_default_assertions("Dismiss model selector")
                .with_keystrokes(&["escape"])
                .add_named_assertion(
                    "Original prompt is restored after dismissal",
                    input_contains_string(0, original_prompt.to_owned()),
                ),
        )
}

pub fn test_inline_model_selector_restores_prompt_on_model_selection() -> Builder {
    FeatureFlag::RestorePromptOnInlineModelSelectorSearch.set_enabled(true);

    let original_prompt = "summarize this output without losing details";
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("Type prompt before opening model selector")
                .with_typed_characters(&[original_prompt])
                .add_named_assertion(
                    "Prompt is present before opening selector",
                    input_contains_string(0, original_prompt.to_owned()),
                ),
        )
        .with_step(open_inline_model_selector_from_chip())
        .with_step(
            new_step_with_default_assertions("Type model search")
                .with_typed_characters(&["auto"])
                .add_named_assertion(
                    "Model search text is in the input",
                    input_contains_string(0, "auto".to_owned()),
                ),
        )
        .with_step(
            new_step_with_default_assertions("Select highlighted model")
                .with_keystrokes(&["enter"])
                .add_named_assertion(
                    "Original prompt is restored after model selection",
                    input_contains_string(0, original_prompt.to_owned()),
                ),
        )
}

pub fn test_inline_model_selector_restores_prompt_on_chip_toggle_close() -> Builder {
    FeatureFlag::RestorePromptOnInlineModelSelectorSearch.set_enabled(true);

    let original_prompt = "refactor this into smaller modules";
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            new_step_with_default_assertions("Type prompt before opening model selector")
                .with_typed_characters(&[original_prompt])
                .add_named_assertion(
                    "Prompt is present before opening selector",
                    input_contains_string(0, original_prompt.to_owned()),
                ),
        )
        .with_step(open_inline_model_selector_from_chip())
        .with_step(
            new_step_with_default_assertions("Type model search")
                .with_typed_characters(&["claude"])
                .add_named_assertion(
                    "Model search text is in the input",
                    input_contains_string(0, "claude".to_owned()),
                ),
        )
        .with_step(
            toggle_inline_model_selector_from_chip().add_named_assertion(
                "Original prompt is restored after toggling closed",
                input_contains_string(0, original_prompt.to_owned()),
            ),
        )
}

pub fn test_latest_buffer_operations() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        // Execute a command so that we can generate autosuggestions.
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "cd .".into(),
            ExpectedExitStatus::Success,
            (),
        ))
        .with_step(
            new_step_with_default_assertions("Check initial state").add_named_assertion(
                "Ensure the latest buffer operations start off empty",
                latest_buffer_operations_are_empty(0, true),
            ),
        )
        .with_step(
            new_step_with_default_assertions("Write into the input")
                .with_typed_characters(&["echo 'foo'"])
                .add_named_assertion(
                    "Ensure the input was written to",
                    input_contains_string(0, String::from("echo 'foo'")),
                )
                .add_named_assertion(
                    "Ensure the latest buffer operations are non-empty",
                    latest_buffer_operations_are_empty(0, false),
                ),
        )
        .with_step(
            new_step_with_default_assertions("Run the command with the current buffer text")
                .with_keystrokes(&["enter"])
                .add_named_assertion("Ensure the input is empty", input_is_empty(0))
                .add_named_assertion(
                    "Ensure the latest buffer operations are empty",
                    latest_buffer_operations_are_empty(0, true),
                ),
        )
}

pub fn test_middle_click_paste() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(write_to_clipboard(String::from("abc")).add_named_assertion(
            "Ensure the input is empty to start",
            input_contains_string(0, String::from("")),
        ))
        .with_step(
            TestStep::new("Middle click in the input editor")
                .with_event_fn(|app, window_id| {
                    let input_view = single_input_view_for_tab(app, window_id, 0);
                    input_view.update(app, |view, ctx| {
                        let mut position = ctx
                            .element_position_by_id(view.prompt_save_position_id())
                            .expect("prompt should have a position")
                            .origin();
                        // Move the position slightly so it's clearly over the editor.
                        position.set_x(position.x() + 10.);
                        position.set_y(position.y() + 5.);
                        Event::MiddleMouseDown {
                            position,
                            cmd: false,
                            shift: false,
                            click_count: 1,
                        }
                    })
                })
                .add_named_assertion(
                    "Ensure the text is pasted once",
                    input_contains_string(0, String::from("abc")),
                ),
        )
        .with_step(
            TestStep::new("Middle click on the prompt area")
                .with_event_fn(|app, window_id| {
                    let input_view = single_input_view_for_tab(app, window_id, 0);
                    input_view.update(app, |view, ctx| {
                        let mut position = ctx
                            .element_position_by_id(view.prompt_save_position_id())
                            .expect("prompt should have a position")
                            .origin();
                        // Move the position slightly so it's clearly over the prompt.
                        position.set_x(position.x() + 10.);
                        position.set_y(position.y() + 5.);
                        Event::MiddleMouseDown {
                            position,
                            cmd: false,
                            shift: false,
                            click_count: 1,
                        }
                    })
                })
                .add_named_assertion(
                    "Ensure the text is pasted again",
                    input_contains_string(0, String::from("abcabc")),
                ),
        )
}

/// Checks that the git branch prompt chip value is correctly populated.
pub fn test_git_prompt_chips() -> Builder {
    // Note that we can't use the OUT_DIR for the temp directory
    // here because that would put us in the warp repo. We need to
    // be in a place in the filesystem that's not already a git repo.
    new_builder()
        .set_should_run_test(|| {
            // TODO(alokedesai): Re-enable for Powershell once the cause of the flakiness has been
            // resolved.
            let (starter, _) = current_shell_starter_and_version();
            starter.shell_type() != ShellType::PowerShell
        })
        .use_tmp_filesystem_for_test_root_directory()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(execute_command_for_single_terminal_in_tab(
            0,
            "git init -b main; git config user.email \"test@test.com\"; git config user.name \"Git TestUser\"".into(),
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
            new_step_with_default_assertions("Git branch chip should be populated").set_timeout(Duration::from_secs(15)).add_assertion(|app, window_id| {
                    let terminal_view = single_terminal_view_for_tab(app, window_id, 0);
                    terminal_view.read(app, |terminal_view, ctx| {
                        terminal_view.input().read(ctx, |input_view, ctx| {
                            let git_branch = input_view.prompt_render_helper.git_branch(ctx);
                            async_assert_eq!(git_branch, Some("main".to_string()))
                        })
                    })
            }),
        )
}
