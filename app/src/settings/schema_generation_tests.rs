use std::collections::HashSet;

use serde_json::json;
use settings::SettingsMode;
use settings::schema::SettingSchemaEntry;
use warp_core::features::FeatureFlag;

use super::{
    setting_surface_names, settings_schema_json, strip_empty_enum_entries, strip_numeric_metadata,
};

#[test]
fn strips_numeric_metadata_recursively() {
    let mut schema = json!({
        "type": "object",
        "properties": {
            "count": {
                "type": "integer",
                "minimum": 0,
                "maximum": 255,
                "format": "uint8"
            }
        }
    });

    strip_numeric_metadata(&mut schema);

    assert_eq!(
        schema,
        json!({
            "type": "object",
            "properties": {
                "count": {
                    "type": "integer"
                }
            }
        })
    );
}

#[test]
fn strips_empty_enum_entries() {
    let mut schema = json!({
        "oneOf": [
            {
                "enum": [],
                "type": "string"
            },
            {
                "const": "kept"
            }
        ]
    });

    strip_empty_enum_entries(&mut schema);

    assert_eq!(
        schema,
        json!({
            "oneOf": [
                {
                    "const": "kept"
                }
            ]
        })
    );
}

#[test]
fn generates_a_settings_schema() {
    let schema = settings_schema_json(|_| false).unwrap();
    let schema: serde_json::Value = serde_json::from_str(&schema).unwrap();

    assert_eq!(schema["title"], "Warp Settings");
    assert_eq!(schema["type"], "object");
    assert!(schema["properties"].is_object());
}

#[test]
fn lite_schema_only_advertises_local_controls() {
    let schema = settings_schema_json(|flag| flag == FeatureFlag::WarpLite).unwrap();
    let lite: serde_json::Value = serde_json::from_str(&schema).unwrap();
    let full = settings_schema_json(|flag| flag != FeatureFlag::WarpLite).unwrap();
    let full: serde_json::Value = serde_json::from_str(&full).unwrap();
    for pointer in [
        "/properties/account",
        "/properties/agents",
        "/properties/cloud_platform",
        "/properties/warp_drive",
        "/properties/warpify/properties/ssh",
        "/properties/privacy/properties/telemetry_enabled",
        "/properties/general/properties/autoupdate_enabled",
        "/properties/notifications/properties/preferences/default/is_agent_task_completed_enabled",
        "/$defs/NotificationsSettings/properties/is_agent_task_completed_enabled",
        "/$defs/AgentToolbarChipSelection",
    ] {
        assert!(full.pointer(pointer).is_some(), "{pointer}");
        assert!(lite.pointer(pointer).is_none(), "{pointer}");
    }
    for pointer in [
        "/properties/general/properties/language",
        "/properties/terminal/properties/input/properties/autosuggestions",
        "/properties/code/properties/editor/properties/open_file_editor",
        "/properties/privacy/properties/secret_redaction",
    ] {
        assert_eq!(
            lite.pointer(pointer).unwrap(),
            full.pointer(pointer).unwrap()
        );
    }
    let choices = &lite["$defs"]["EditorChoice"]["oneOf"][0]["enum"];
    assert_eq!(choices, &json!(["system_default", "env_editor"]));
}

#[test]
fn surface_annotation_matches_setting_schema_entry_metadata() {
    for entry in inventory::iter::<SettingSchemaEntry> {
        let surfaces = (entry.surfaces_fn)();
        let annotation = setting_surface_names(surfaces);
        let annotation_names: HashSet<&str> = annotation
            .iter()
            .filter_map(|value| value.as_str())
            .collect();

        assert_eq!(
            annotation_names.contains("gui"),
            surfaces.includes(SettingsMode::Gui),
            "GUI surface mismatch for {}",
            entry.storage_key
        );
        assert_eq!(
            annotation_names.contains("tui"),
            surfaces.includes(SettingsMode::Tui),
            "TUI surface mismatch for {}",
            entry.storage_key
        );
        assert_eq!(
            annotation_names.len(),
            usize::from(surfaces.includes(SettingsMode::Gui))
                + usize::from(surfaces.includes(SettingsMode::Tui)),
            "unexpected surface annotation for {}",
            entry.storage_key
        );
    }
}
