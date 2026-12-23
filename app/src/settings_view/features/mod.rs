pub mod undo_close;
pub use undo_close::UndoCloseView;

cfg_if::cfg_if! {
    if #[cfg(feature = "local_tty")] {
        use warpui::{SingletonEntity, ViewContext};

        use crate::editor::EditorView;
        use crate::localization::text_owned;
        use crate::terminal::general_settings::{GeneralSettings, GeneralSettingsChangedEvent};

        fn set_path_placeholder(editor: &mut EditorView, label: &'static str, ctx: &mut ViewContext<EditorView>) {
            editor.set_placeholder_text(text_owned(label), ctx);
            ctx.subscribe_to_model(&GeneralSettings::handle(ctx), move |editor, _, event, ctx| {
                if matches!(event, GeneralSettingsChangedEvent::Language { .. }) {
                    editor.set_placeholder_text(text_owned(label), ctx);
                }
            });
        }

        pub mod startup_shell;
        pub use startup_shell::StartupShellView;

        pub mod working_directory;
        pub use working_directory::WorkingDirectoryView;
    }
}
