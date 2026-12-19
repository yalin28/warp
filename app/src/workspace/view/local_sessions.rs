use super::*;
use crate::localization::text_owned;
use crate::menu::MenuAction;

pub(super) const BUTTON_ID: &str = "lite_session_picker";

#[derive(Debug, Clone, Copy)]
pub(super) enum SessionTarget {
    Tab(EntityId),
    New,
}

pub(super) struct LocalSessions {
    button: MouseStateHandle,
    editor: ViewHandle<EditorView>,
    pub(super) menu: ViewHandle<Menu<SessionTarget>>,
    pub(super) open: bool,
}

impl Workspace {
    pub(super) fn build_local_sessions(ctx: &mut ViewContext<Self>) -> LocalSessions {
        let editor = ctx.add_typed_action_view(|ctx| {
            EditorView::single_line(
                SingleLineEditorOptions {
                    text: TextOptions::ui_text(Some(13.), Appearance::as_ref(ctx)),
                    propagate_and_no_op_vertical_navigation_keys:
                        PropagateAndNoOpNavigationKeys::Always,
                    ..Default::default()
                },
                ctx,
            )
        });
        let input = editor.clone();
        let menu = ctx.add_typed_action_view(move |_| {
            let mut menu = Menu::new()
                .with_width(320.)
                .with_menu_variant(MenuVariant::scrollable())
                .with_drop_shadow()
                .without_item_action_dispatch()
                .prevent_interaction_with_other_elements();
            menu.set_height(360.);
            menu.set_pinned_header_builder(move |app| {
                Container::new(ChildView::new(&input).finish())
                    .with_horizontal_padding(12.)
                    .with_vertical_padding(10.)
                    .with_border(
                        Border::bottom(1.)
                            .with_border_fill(Appearance::as_ref(app).theme().outline()),
                    )
                    .finish()
            });
            menu
        });
        ctx.subscribe_to_view(&menu, |me, menu, event, ctx| {
            if let MenuEvent::Close { via_select_item } = event {
                let target = menu
                    .as_ref(ctx)
                    .selected_item()
                    .and_then(|item| item.item_on_select_action().copied());
                if *via_select_item && let Some(target) = target {
                    match target {
                        SessionTarget::Tab(id) => me.activate_tab_by_pane_group_id(id, ctx),
                        SessionTarget::New => me.add_terminal_tab(false, ctx),
                    }
                }
                me.dismiss_local_sessions(true, ctx);
            }
        });
        ctx.subscribe_to_view(&editor, |me, editor, event, ctx| {
            let Some(picker) = me.local_sessions.as_ref().filter(|picker| picker.open) else {
                return;
            };
            match event {
                EditorEvent::Edited(_) => {
                    me.filter_local_sessions(&editor.as_ref(ctx).buffer_text(ctx), ctx)
                }
                EditorEvent::Escape => me.dismiss_local_sessions(true, ctx),
                EditorEvent::Navigate(NavigationKey::Up) => picker
                    .menu
                    .update(ctx, |menu, ctx| menu.select_previous(ctx)),
                EditorEvent::Navigate(NavigationKey::Down) => {
                    picker.menu.update(ctx, |menu, ctx| menu.select_next(ctx))
                }
                EditorEvent::Enter => picker
                    .menu
                    .update(ctx, |menu, ctx| menu.handle_action(&MenuAction::Enter, ctx)),
                _ => {}
            }
        });
        LocalSessions {
            button: MouseStateHandle::default(),
            editor,
            menu,
            open: false,
        }
    }

    pub(super) fn dismiss_local_sessions(
        &mut self,
        restore_focus: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some(picker) = self.local_sessions.as_mut()
            && picker.open
        {
            picker.open = false;
            if restore_focus {
                self.focus_active_tab(ctx);
            }
            ctx.notify();
        }
    }

    pub(super) fn toggle_local_sessions(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(picker) = self.local_sessions.as_mut() else {
            return;
        };
        if picker.open {
            self.dismiss_local_sessions(true, ctx);
            return;
        }
        picker.editor.update(ctx, |editor, ctx| {
            editor.set_placeholder_text(text_owned("Find a session"), ctx);
            editor.clear_buffer(ctx);
        });
        picker.open = true;
        ctx.focus(&picker.editor);
        self.filter_local_sessions("", ctx);
        ctx.notify();
    }

    fn filter_local_sessions(&self, query: &str, ctx: &mut ViewContext<Self>) {
        let Some(picker) = &self.local_sessions else {
            return;
        };
        let query = query.trim().to_lowercase();
        let mut items = Vec::new();
        let highlight = internal_colors::fg_overlay_2(Appearance::as_ref(ctx).theme());
        for (index, tab) in self.tabs.iter().enumerate() {
            let group = tab.pane_group.as_ref(ctx);
            let title = group.display_title(ctx);
            let mut details = Vec::new();
            if let Some(view) = group.focused_session_view(ctx) {
                let terminal = view.as_ref(ctx);
                if let Some(shell) = terminal.active_session_shell_type(ctx) {
                    details.push(shell.name().to_owned());
                }
                if let Some(directory) = terminal.display_working_directory(ctx) {
                    details.push(directory);
                }
                let model = terminal.model.lock();
                let blocks = model.block_list();
                let active = blocks.active_block();
                if active.bootstrap_stage().is_done() && active.is_executing() {
                    details.push(text_owned("Running"));
                } else if let Some(block) = blocks.blocks().iter().rev().take(3).find(|block| {
                    block.finished()
                        && block.bootstrap_stage().is_done()
                        && !block.is_background()
                        && !block.is_static()
                }) {
                    let code = block.exit_code().value();
                    details.push(if code == 0 {
                        text_owned("Completed")
                    } else {
                        format!("{} {code}", text_owned("Exit code"))
                    });
                }
            }
            let subtitle = details.join("  ·  ");
            if !title.to_lowercase().contains(&query) && !subtitle.to_lowercase().contains(&query) {
                continue;
            }
            let title = if index == self.active_tab_index {
                format!("{}    {title}   ✓", index + 1)
            } else {
                format!("{}    {title}", index + 1)
            };
            let row = MenuItemFields::new_with_stacked_label(title, subtitle)
                .with_clip_config(ClipConfig::start())
                .with_override_hover_background_color(highlight)
                .with_on_select_action(SessionTarget::Tab(tab.pane_group.id()));
            items.push(row.into_item());
        }
        if items.is_empty() {
            items.push(
                MenuItemFields::new(text_owned("No matching sessions"))
                    .with_disabled(true)
                    .into_item(),
            );
        }
        if query.is_empty() && ContextFlag::CreateNewSession.is_enabled() {
            items.push(
                MenuItemFields::new(text_owned("New local session"))
                    .with_icon(icons::Icon::Plus)
                    .with_override_hover_background_color(highlight)
                    .with_on_select_action(SessionTarget::New)
                    .into_item(),
            );
        }
        picker.menu.update(ctx, |menu, ctx| {
            menu.set_items(items, ctx);
            if query.is_empty() && self.active_tab_index < self.tabs.len() {
                menu.set_selected_by_index(self.active_tab_index, ctx);
            } else {
                menu.select_first(ctx);
            }
        });
    }

    pub(super) fn local_session_button(
        &self,
        picker: &LocalSessions,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let button = self.render_tab_bar_icon_button(
            appearance,
            icons::Icon::LayersThree01,
            &picker.button,
            WorkspaceAction::ToggleLocalSessions,
            text_owned("Local sessions"),
            None,
            picker.open,
            false,
        );
        SavePosition::new(
            Container::new(button.finish())
                .with_horizontal_margin(4.)
                .finish(),
            BUTTON_ID,
        )
        .finish()
    }
}
