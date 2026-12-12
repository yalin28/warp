//! Runtime behavior and chrome defaults for the Warp Lite product slice.

use warp_core::features::FeatureFlag;
use warp_core::settings::Setting;
use warpui::{AppContext, SingletonEntity};

use crate::settings::ThemeSettings;
use crate::terminal::BlockListSettings;
use crate::themes::theme::ThemeKind;

pub fn is_active() -> bool {
    FeatureFlag::WarpLite.is_enabled()
}

/// Continuous, low-chrome terminal presentation (block dividers off, minimal borders).
pub fn uses_continuous_terminal_chrome() -> bool {
    is_active() || FeatureFlag::MinimalistUI.is_enabled()
}

/// Capsule-style tab bar controls (rounded pills).
pub fn uses_capsule_tab_bar() -> bool {
    is_active()
}

/// Apply one-time defaults for fresh Lite installs (light theme, continuous output).
pub fn apply_first_run_defaults_if_needed(ctx: &mut AppContext) {
    if !is_active() {
        return;
    }

    ThemeSettings::handle(ctx).update(ctx, |settings, ctx| {
        if *settings.use_system_theme.value() {
            let _ = settings.use_system_theme.set_value(false, ctx);
        }
        if *settings.theme_kind.value() != ThemeKind::Light {
            let _ = settings.theme_kind.set_value(ThemeKind::Light, ctx);
        }
    });

    BlockListSettings::handle(ctx).update(ctx, |settings, ctx| {
        if *settings.show_block_dividers.value() {
            let _ = settings.show_block_dividers.set_value(false, ctx);
        }
    });
}
