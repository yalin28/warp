//! Runtime behavior and chrome defaults for the Warp Lite product slice.

use warp_core::features::FeatureFlag;

pub fn is_active() -> bool {
    FeatureFlag::WarpLite.is_enabled()
}

/// Continuous, low-chrome terminal presentation with optional block dividers.
pub fn uses_continuous_terminal_chrome() -> bool {
    is_active() || FeatureFlag::MinimalistUI.is_enabled()
}

/// Capsule-style tab bar controls (rounded pills).
pub fn uses_capsule_tab_bar() -> bool {
    is_active()
}

#[cfg(test)]
#[path = "warp_lite_tests.rs"]
mod tests;
