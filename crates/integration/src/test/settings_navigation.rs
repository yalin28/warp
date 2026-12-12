//! Integration tests for settings sidebar search.
//!
//! These pin down search filtering of top-level pages and that a matching page
//! still renders its content.

use warp::integration_testing::settings::{
    assert_settings_nav_page_visible, assert_settings_section, assert_settings_widget_rendered,
    open_settings_page, type_settings_search,
};
use warp::integration_testing::terminal::wait_until_bootstrapped_single_pane_for_tab;
use warp::settings_view::{SettingsSection, global_hotkey_widget_id};

use super::{Builder, new_builder};

/// A query that only matches a top-level page hides the other top-level rows
/// and moves the selection onto the surviving page.
pub fn test_settings_search_filters_top_level_pages() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(open_settings_page(SettingsSection::Appearance))
        .with_step(type_settings_search("keyboard shortcut"))
        .with_step(assert_settings_nav_page_visible(
            SettingsSection::Keybindings,
            true,
        ))
        .with_step(assert_settings_nav_page_visible(
            SettingsSection::About,
            false,
        ))
        .with_step(assert_settings_section(SettingsSection::Keybindings))
}

/// A search that matches a page must still render that page's content, not an
/// empty pane.
pub fn test_settings_search_subpage_still_renders_content() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(open_settings_page(SettingsSection::Appearance))
        .with_step(assert_settings_widget_rendered(
            global_hotkey_widget_id(),
            false,
        ))
        .with_step(type_settings_search("global hotkey"))
        .with_step(assert_settings_section(SettingsSection::Features))
        .with_step(assert_settings_widget_rendered(
            global_hotkey_widget_id(),
            true,
        ))
}
