use std::io::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result};
use schemars::SchemaGenerator;
use serde_json::{Map, Value};
use settings::schema::SettingSchemaEntry;
use settings::{SettingSurfaces, SettingsMode};
use tempfile::NamedTempFile;
use warp_core::channel::ChannelState;
use warp_core::features::FeatureFlag;

/// Writes the settings schema to a file or prints it to standard output.
pub fn dump_settings_schema(output_path: Option<&Path>) -> Result<()> {
    let output = settings_schema_json(|flag| flag.is_enabled())?;

    if let Some(path) = output_path {
        write_atomically(path, output.as_bytes())?;
        eprintln!("Wrote settings schema to {}", path.display());
    } else {
        println!("{output}");
    }

    Ok(())
}

fn available_in_lite(entry: &SettingSchemaEntry) -> bool {
    if !(entry.surfaces_fn)().includes(SettingsMode::Gui) {
        return false;
    }
    let section = entry.hierarchy.unwrap_or_default();
    if matches!(
        section.split('.').next(),
        Some("account" | "agents" | "cloud_platform" | "warp_drive")
    ) {
        return false;
    }
    match section {
        "appearance.zero_state" | "code.indexing" | "warpify.ssh" => false,
        "code.editor" => matches!(
            entry.storage_key,
            "open_file_editor"
                | "show_hidden_files"
                | "show_project_explorer"
                | "show_global_search"
        ),
        "appearance.blocks" => entry.storage_key != "should_show_ssh_block",
        "appearance.tabs" => !matches!(
            entry.storage_key,
            "header_toolbar_chip_selection" | "show_indicators_button"
        ),
        "appearance.text" => !matches!(
            entry.storage_key,
            "ai_font_name"
                | "match_ai_font"
                | "notebook_font_size"
                | "match_notebook_to_monospace_font_size"
        ),
        "appearance.vertical_tabs" => !matches!(
            entry.storage_key,
            "show_pr_link" | "use_latest_prompt_as_title"
        ),
        "general" => entry.storage_key != "autoupdate_enabled",
        "privacy" => !matches!(
            entry.storage_key,
            "telemetry_enabled" | "crash_reporting_enabled"
        ),
        "terminal" => entry.storage_key != "show_terminal_zero_state_block",
        "terminal.input" => !matches!(
            entry.storage_key,
            "at_context_menu_in_terminal_mode"
                | "enable_ai_command_search_hash_trigger"
                | "enable_slash_commands_in_terminal"
                | "outline_codebase_symbols_for_at_context_menu"
                | "show_terminal_input_message_bar"
        ),
        "text_editing" => entry.storage_key != "code_editor_line_number_mode",
        _ => true,
    }
}

fn settings_schema_json(is_flag_enabled: impl Fn(FeatureFlag) -> bool) -> Result<String> {
    let lite = is_flag_enabled(FeatureFlag::WarpLite);
    let mut generator = SchemaGenerator::default();
    let mut root_properties = Map::new();
    let mut entry_count = 0;

    for entry in inventory::iter::<SettingSchemaEntry> {
        if entry.is_private || (lite && !available_in_lite(entry)) {
            continue;
        }

        if entry
            .feature_flag
            .is_some_and(|flag| !is_flag_enabled(flag))
        {
            continue;
        }

        let type_schema = (entry.schema_fn)(&mut generator);
        let mut schema_value = type_schema.to_value();
        schema_value
            .as_object_mut()
            .expect("setting schema should be an object")
            .insert(
                "x-warp-surfaces".to_string(),
                Value::Array(setting_surface_names((entry.surfaces_fn)())),
            );
        let default_json = (entry.file_default_value_fn)();

        if let Ok(default_value) = serde_json::from_str::<Value>(&default_json)
            && let Some(object) = schema_value.as_object_mut()
        {
            object.insert("default".to_string(), default_value);
        }

        if !entry.description.is_empty()
            && let Some(object) = schema_value.as_object_mut()
        {
            object.insert(
                "description".to_string(),
                Value::String(entry.description.to_string()),
            );
        }

        let target = if let Some(hierarchy) = entry.hierarchy {
            ensure_hierarchy(&mut root_properties, hierarchy)
        } else {
            &mut root_properties
        };

        target.insert(entry.storage_key.to_string(), schema_value);
        entry_count += 1;
    }

    let definitions = generator.take_definitions(true);
    let mut root = Map::new();
    root.insert(
        "$schema".to_string(),
        Value::String("https://json-schema.org/draft/2020-12/schema".to_string()),
    );
    root.insert(
        "title".to_string(),
        Value::String("Warp Settings".to_string()),
    );
    root.insert(
        "description".to_string(),
        Value::String(format!(
            "JSON Schema for Warp settings ({} channel, {entry_count} settings)",
            ChannelState::channel()
        )),
    );
    root.insert("type".to_string(), Value::String("object".to_string()));
    root.insert("properties".to_string(), Value::Object(root_properties));

    if !definitions.is_empty() {
        root.insert("$defs".to_string(), Value::Object(definitions));
    }

    let mut root_value = Value::Object(root);
    if lite {
        for pointer in [
            "/properties/notifications/properties/preferences/default",
            "/$defs/NotificationsSettings/properties",
        ] {
            if let Some(fields) = root_value
                .pointer_mut(pointer)
                .and_then(Value::as_object_mut)
            {
                fields.remove("is_agent_task_completed_enabled");
            }
        }
        if let Some(choices) = root_value
            .pointer_mut("/$defs/EditorChoice/oneOf")
            .and_then(Value::as_array_mut)
        {
            for choice in choices {
                if let Some(values) = choice.get_mut("enum").and_then(Value::as_array_mut) {
                    values.retain(|value| value != "warp");
                }
            }
        }
    }
    strip_numeric_metadata(&mut root_value);
    strip_empty_enum_entries(&mut root_value);

    serde_json::to_string_pretty(&root_value).context("settings schema should serialize")
}

fn setting_surface_names(surfaces: SettingSurfaces) -> Vec<Value> {
    [(SettingsMode::Gui, "gui"), (SettingsMode::Tui, "tui")]
        .into_iter()
        .filter(|(mode, _)| surfaces.includes(*mode))
        .map(|(_, name)| Value::String(name.to_owned()))
        .collect()
}

fn ensure_hierarchy<'a>(
    root_properties: &'a mut Map<String, Value>,
    hierarchy: &str,
) -> &'a mut Map<String, Value> {
    let mut current = root_properties;

    for segment in hierarchy.split('.') {
        let entry = current.entry(segment.to_string()).or_insert_with(|| {
            Value::Object({
                let mut object = Map::new();
                object.insert("type".to_string(), Value::String("object".to_string()));
                object.insert("properties".to_string(), Value::Object(Map::new()));
                object
            })
        });

        current = entry
            .as_object_mut()
            .expect("hierarchy node should be an object")
            .entry("properties")
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .expect("properties should be an object");
    }

    current
}

fn strip_numeric_metadata(value: &mut Value) {
    match value {
        Value::Object(map) => {
            let is_numeric = map
                .get("type")
                .and_then(Value::as_str)
                .is_some_and(|value_type| value_type == "integer" || value_type == "number");

            if is_numeric {
                map.remove("minimum");
                map.remove("maximum");
                map.remove("format");
            }

            for value in map.values_mut() {
                strip_numeric_metadata(value);
            }
        }
        Value::Array(array) => {
            for value in array {
                strip_numeric_metadata(value);
            }
        }
        _ => {}
    }
}

fn strip_empty_enum_entries(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(one_of)) = map.get_mut("oneOf") {
                one_of.retain(|entry| {
                    !matches!(entry, Value::Object(object)
                        if object.get("enum").is_some_and(|value| value.as_array().is_some_and(Vec::is_empty))
                    )
                });
            }

            for value in map.values_mut() {
                strip_empty_enum_entries(value);
            }
        }
        Value::Array(array) => {
            for value in array {
                strip_empty_enum_entries(value);
            }
        }
        _ => {}
    }
}

fn write_atomically(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)
        .with_context(|| format!("failed to create {}", parent.display()))?;

    let mut temporary_file = NamedTempFile::new_in(parent)
        .with_context(|| format!("failed to create a temporary file in {}", parent.display()))?;
    temporary_file
        .write_all(contents)
        .with_context(|| format!("failed to write temporary schema for {}", path.display()))?;
    temporary_file
        .persist(path)
        .map_err(|error| error.error)
        .with_context(|| format!("failed to persist settings schema to {}", path.display()))?;

    Ok(())
}

#[cfg(test)]
#[path = "schema_generation_tests.rs"]
mod tests;
