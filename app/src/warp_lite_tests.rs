use warp_core::features::FeatureFlag;
use warp_core::settings::Setting;
use warp_core::telemetry::EnablementState;
use warpui::platform::SystemTheme;
use warpui::{App, SingletonEntity};

use crate::settings::{ThemeSettings, derived_theme_kind, respect_system_theme};
use crate::terminal::ShowBlockDividers;
use crate::test_util::settings::initialize_settings_for_tests;
use crate::themes::theme::{RespectSystemTheme, ThemeKind};

#[test]
fn block_dividers_default_off_only_in_lite_and_respect_saved_values() {
    for lite in [true, false] {
        let _lite = FeatureFlag::WarpLite.override_enabled(lite);
        let default = ShowBlockDividers::new(None);
        assert_eq!(*default.value(), !lite);
        assert!(!default.is_value_explicitly_set());
        for saved in [true, false] {
            assert_eq!(*ShowBlockDividers::new(Some(saved)).value(), saved);
        }
    }
}

#[test]
fn lite_uses_light_without_changing_saved_theme() {
    App::test((), |mut app| async move {
        let _lite = FeatureFlag::WarpLite.override_enabled(true);
        initialize_settings_for_tests(&mut app);
        app.update(|ctx| {
            ThemeSettings::handle(ctx).update(ctx, |settings, ctx| {
                settings.theme_kind.set_value(ThemeKind::Dark, ctx).unwrap();
                for follow_system in [false, true] {
                    settings
                        .use_system_theme
                        .set_value(follow_system, ctx)
                        .unwrap();
                    assert_eq!(respect_system_theme(settings), RespectSystemTheme::Off);
                    for system in [SystemTheme::Light, SystemTheme::Dark] {
                        assert_eq!(derived_theme_kind(settings, system), ThemeKind::Light);
                    }
                    assert_eq!(*settings.theme_kind.value(), ThemeKind::Dark);
                    assert_eq!(*settings.use_system_theme.value(), follow_system);
                }
            });
        });
    });
}

#[test]
fn lite_disables_even_always_enabled_telemetry() {
    for lite in [true, false] {
        let _lite = FeatureFlag::WarpLite.override_enabled(lite);
        let _debug = FeatureFlag::DebugMode.override_enabled(true);
        assert_eq!(EnablementState::Always.is_enabled(), !lite);
        assert_eq!(
            EnablementState::Flag(FeatureFlag::DebugMode).is_enabled(),
            !lite
        );
    }
}
