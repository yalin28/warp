//! Plain-data option lists shared by pickers that are not specific to one
//! frontend. Orchestration field builders are gone; the Oz model list remains
//! for handoff model selection.

use warpui::{AppContext, SingletonEntity};

use crate::LLMPreferences;
use crate::ai::llms::LLMInfo;

/// One selectable row in an option snapshot. Carries no GUI types.
#[derive(Debug, Clone, PartialEq)]
pub struct OptionRow {
    pub id: String,
    pub label: String,
    /// Harness identifier for rows representing harnesses; each frontend
    /// maps it to its own icon (GUI `Icon`) or glyph/color (TUI).
    pub harness: Option<warp_cli::agent::Harness>,
    pub badge: Option<OptionBadge>,
    pub disabled_reason: Option<String>,
}

impl OptionRow {
    /// Creates an enabled row with no badge or harness.
    fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            harness: None,
            badge: None,
            disabled_reason: None,
        }
    }
}

/// Secondary marker rendered next to a row's label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionBadge {
    Default,
    Recent,
    Connected,
    /// Constructed by the TUI ask-question card.
    Recommended,
}

/// Load state of the catalog backing a snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionSourceStatus {
    Ready,
    Loading,
    Failed { message: String },
    Empty { message: String },
}

/// Trailing affordance below the option list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionFooter {
    /// Free-form text entry (e.g. custom host slug).
    CustomText { label: String },
    /// "New API key…" affordance.
    CreateNewAuthSecret,
}

/// A complete option list for one configuration field.
#[derive(Debug, Clone, PartialEq)]
pub struct OptionSnapshot {
    pub rows: Vec<OptionRow>,
    pub selected_id: Option<String>,
    pub status: OptionSourceStatus,
    pub footer: Option<OptionFooter>,
}

impl OptionSnapshot {
    fn ready(rows: Vec<OptionRow>, selected_id: Option<String>) -> Self {
        Self {
            rows,
            selected_id,
            status: OptionSourceStatus::Ready,
            footer: None,
        }
    }
}

struct ModelChoiceInput {
    id: String,
    label: String,
    disabled_reason: Option<String>,
}

fn get_base_model_choices<'a>(
    llm_prefs: &'a LLMPreferences,
    app: &'a AppContext,
    is_local: bool,
) -> impl Iterator<Item = &'a LLMInfo> {
    llm_prefs
        .get_base_llm_choices_for_agent_mode(app)
        .filter(move |llm| is_local || llm_prefs.custom_llm_info_for_id(&llm.id).is_none())
}

/// Builds the Oz model options available for the requested execution location.
///
/// Local execution includes custom models backed by local endpoints. Cloud
/// execution excludes them because remote workers cannot reach those endpoints.
pub fn oz_model_snapshot(
    selected_model_id: &str,
    is_local: bool,
    ctx: &AppContext,
) -> OptionSnapshot {
    let llm_prefs = LLMPreferences::as_ref(ctx);
    let (auto_models, rest): (Vec<_>, Vec<_>) = get_base_model_choices(llm_prefs, ctx, is_local)
        .partition(|llm| llm.id.as_str().starts_with("auto"));
    let (custom_models, other_models): (Vec<_>, Vec<_>) = rest
        .into_iter()
        .partition(|llm| llm_prefs.custom_llm_info_for_id(&llm.id).is_some());
    let choices: Vec<ModelChoiceInput> = auto_models
        .into_iter()
        .chain(custom_models)
        .chain(other_models)
        .map(|llm| ModelChoiceInput {
            id: llm.id.to_string(),
            label: llm.menu_display_name(),
            disabled_reason: llm
                .disable_reason
                .as_ref()
                .map(|reason| reason.tooltip_text().to_string()),
        })
        .collect();
    let selected_id = choices
        .iter()
        .find(|choice| choice.id == selected_model_id)
        .map(|choice| choice.id.clone());
    let rows: Vec<OptionRow> = choices
        .into_iter()
        .map(|choice| OptionRow {
            disabled_reason: choice.disabled_reason,
            ..OptionRow::new(choice.id, choice.label)
        })
        .collect();
    if rows.is_empty() {
        return OptionSnapshot {
            rows,
            selected_id,
            status: OptionSourceStatus::Empty {
                message: "No models available".to_string(),
            },
            footer: None,
        };
    }
    OptionSnapshot::ready(rows, selected_id)
}
