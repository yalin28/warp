//! Integration tests for settings sidebar search.
//!
//! These pin down search filtering of top-level pages and that a matching page
//! still renders its content.

use warp::features::FeatureFlag;
use warp::integration_testing::settings::{
    AppLanguage, assert_only_settings_results, assert_settings_nav_page_visible,
    assert_settings_section, assert_settings_widget_rendered, clear_settings_search,
    open_settings_page, set_interface_language, type_settings_search,
};
use warp::integration_testing::terminal::wait_until_bootstrapped_single_pane_for_tab;
use warp::settings_view::{SettingsSection, global_hotkey_widget_id};
use warpui_core::integration::TestStep;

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

pub fn test_lite_settings_search() -> Builder {
    FeatureFlag::WarpLite.set_enabled(true);
    let mut builder = new_builder()
        .with_real_display()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(open_settings_page(SettingsSection::Privacy))
        .with_step(TestStep::new("Local privacy").with_take_screenshot("privacy.png"));
    for (query, page, count, zh, en) in [
        (
            "分屏",
            SettingsSection::Appearance,
            2,
            "split-zh.png",
            "split-en.png",
        ),
        (
            "补全",
            SettingsSection::Features,
            3,
            "completion-zh.png",
            "completion-en.png",
        ),
    ] {
        builder = builder
            .with_step(type_settings_search(query))
            .with_step(assert_only_settings_results(page, count))
            .with_step(TestStep::new(zh).with_take_screenshot(zh))
            .with_step(set_interface_language(AppLanguage::English))
            .with_step(assert_only_settings_results(page, count))
            .with_step(TestStep::new(en).with_take_screenshot(en))
            .with_step(clear_settings_search())
            .with_step(set_interface_language(AppLanguage::SimplifiedChinese));
    }
    for (query, page, count, screenshot) in [
        ("split pane", SettingsSection::Appearance, 2, "split.png"),
        (
            "completion",
            SettingsSection::Features,
            3,
            "completion-all.png",
        ),
        ("history", SettingsSection::Privacy, 1, "history.png"),
        (
            "secret redaction",
            SettingsSection::Privacy,
            1,
            "secrets.png",
        ),
        ("terminal font", SettingsSection::Appearance, 1, "font.png"),
        (
            "completions menu",
            SettingsSection::Features,
            1,
            "completion.png",
        ),
    ] {
        builder = builder
            .with_step(type_settings_search(query))
            .with_step(assert_settings_section(page))
            .with_step(assert_only_settings_results(page, count))
            .with_step(TestStep::new(screenshot).with_take_screenshot(screenshot))
            .with_step(clear_settings_search());
    }
    for query in [
        "conversation",
        "warp drive",
        "cloud",
        "agent",
        "telemetry",
        "crash reports",
        "upload",
    ] {
        builder = builder.with_step(type_settings_search(query));
        if query == "conversation" {
            builder =
                builder.with_step(TestStep::new("No settings").with_take_screenshot("empty.png"));
        }
        for page in [
            SettingsSection::Appearance,
            SettingsSection::Features,
            SettingsSection::Privacy,
            SettingsSection::Keybindings,
            SettingsSection::About,
        ] {
            builder = builder.with_step(assert_settings_nav_page_visible(page, false));
        }
        builder =
            builder
                .with_step(clear_settings_search())
                .with_step(assert_settings_nav_page_visible(
                    SettingsSection::Privacy,
                    true,
                ));
    }
    builder.with_step(TestStep::new("Restored").with_take_screenshot("restored.png"))
}
