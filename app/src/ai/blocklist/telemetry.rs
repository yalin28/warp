use agent_history::agent::action::{RunAgentsExecutionMode, RunAgentsRequest};
use agent_history::agent::action_result::{
    RunAgentsAgentOutcomeKind, RunAgentsLaunchedExecutionMode, RunAgentsResult,
};
use serde::Serialize;
use serde_json::{Value, json};
use strum_macros::{EnumDiscriminants, EnumIter};
use warp_core::send_telemetry_from_app_ctx;
use warp_core::telemetry::{EnablementState, TelemetryEvent, TelemetryEventDesc};
use warpui::AppContext;

use crate::ai::agent::conversation::AIConversationId;
use crate::ai::agent::{AIAgentActionResultType, AIAgentActionType};

#[derive(Debug, EnumDiscriminants)]
#[strum_discriminants(derive(EnumIter))]
pub enum BlocklistOrchestrationTelemetryEvent {
    TeamAgentCommunicationFailed(TeamAgentCommunicationFailedEvent),
    RunAgentsCompleted(RunAgentsCompletedEvent),
    #[cfg(feature = "tui")]
    PillBarInteraction(PillBarInteractionEvent),
    OrchestrationEntered(OrchestrationEnteredEvent),
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum TeamAgentCommunicationKind {
    Message,
    LifecycleEvent,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum TeamAgentCommunicationTransport {
    Local,
    ServerApi,
}
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum TeamAgentOrchestrationVersion {
    V1,
    V2,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum TeamAgentCommunicationFailureReason {
    InvalidLifecycleEventType,
    MissingSourceConversation,
    MissingSourceIdentifier,
    UnknownAgent,
    NoTargets,
    RequestFailed,
}

#[derive(Debug, Serialize)]
pub struct TeamAgentCommunicationFailedEvent {
    pub communication_kind: TeamAgentCommunicationKind,
    pub transport: TeamAgentCommunicationTransport,
    pub orchestration_version: TeamAgentOrchestrationVersion,
    pub failure_reason: TeamAgentCommunicationFailureReason,
    pub source_conversation_id: AIConversationId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_run_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle_event_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// Run-wide execution mode reported on telemetry payloads. A flat
/// enum so the payload stays metadata-only and never carries an
/// environment id or worker host.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrchestrationExecutionModeKind {
    Local,
    Remote,
}

impl OrchestrationExecutionModeKind {
    pub fn from_run_agents(mode: &RunAgentsExecutionMode) -> Self {
        if mode.is_remote() {
            Self::Remote
        } else {
            Self::Local
        }
    }
}

/// Closed-set bucket for the run-wide harness selection. Anything
/// unrecognized collapses to `Unknown` to keep the analytics column
/// low-cardinality.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrchestrationHarnessKind {
    Oz,
    ClaudeCode,
    Codex,
    OpenCode,
    Gemini,
    Unknown,
}

impl OrchestrationHarnessKind {
    pub fn from_str(harness_type: &str) -> Self {
        match harness_type {
            "oz" | "" => Self::Oz,
            "claude" | "claude-code" | "claude_code" => Self::ClaudeCode,
            "codex" => Self::Codex,
            "opencode" | "open-code" | "open_code" => Self::OpenCode,
            "gemini" => Self::Gemini,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunAgentsResultKind {
    Launched,
    Failure,
    Denied,
    Cancelled,
}

#[derive(Debug, Serialize)]
pub struct RunAgentsCompletedEvent {
    pub conversation_id: AIConversationId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    pub requested_agent_count: usize,
    pub launched_agent_count: usize,
    pub failed_agent_count: usize,
    pub result: RunAgentsResultKind,
    pub harness: OrchestrationHarnessKind,
    pub execution_mode: OrchestrationExecutionModeKind,
}

/// Surface that first introduced orchestration into a conversation.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrchestrationEntrySource {
    /// `/orchestrate` slash-command mode on a user query.
    SlashCommandOrchestrate,
}

#[derive(Debug, Serialize)]
pub struct OrchestrationEnteredEvent {
    pub conversation_id: AIConversationId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    pub entry_source: OrchestrationEntrySource,
}

#[cfg(feature = "tui")]
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PillBarPillKind {
    Orchestrator,
    Child,
    /// A leading breadcrumb pill navigating back up the drill-down tree
    /// (to the tree root or the anchor's parent level).
    Breadcrumb,
}

/// Concrete user actions against an orchestration pill bar entry.
#[cfg(feature = "tui")]
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PillBarActionKind {
    /// User clicked the pill body. See `switch_outcome` for what
    /// happened next.
    Switch,
    OpenInNewPane,
    OpenInNewTab,
    /// User picked "Focus pane" from a pill's 3-dot menu. Distinct
    /// from a pill-body click that resolves to the same outcome
    /// (those are `Switch` with `switch_outcome = focused_existing_pane`).
    FocusOpenedConversation,
    Stop,
    Kill,
    TogglePinOn,
    TogglePinOff,
    ViewInOz,
    OpenMenu,
}

/// Outcome of a pill-body click. Closed enum so future navigation
/// outcomes can be added without splitting `Switch` into multiple
/// action variants again.
#[cfg(feature = "tui")]
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PillSwitchOutcome {
    /// Pill click navigated within the current pane.
    SwitchedInPlace,
    /// Target conversation was already owned by another visible
    /// terminal view; focus moved there instead of switching in place.
    FocusedExistingPane,
}

#[cfg(feature = "tui")]
#[derive(Debug, Serialize)]
pub struct PillBarInteractionEvent {
    pub action: PillBarActionKind,
    pub pill_kind: PillBarPillKind,
    pub total_pills: usize,
    pub total_pinned: usize,
    /// The drill-down anchor whose level the bar was rendering when the
    /// interaction happened. At orchestration depth 1 this is always the
    /// tree root.
    pub source_conversation_id: AIConversationId,
    /// Root of the orchestration tree containing the anchor. Equal to
    /// `source_conversation_id` when the bar is anchored at the root.
    pub root_conversation_id: AIConversationId,
    /// The pill the action targets.
    pub target_conversation_id: AIConversationId,
    /// Present only when `action == Switch`. Distinguishes whether the
    /// pill-body click navigated within the current pane or moved
    /// focus to an existing pane already owning the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_outcome: Option<PillSwitchOutcome>,
}

pub fn run_agents_completed_event(
    conversation_id: AIConversationId,
    request: &RunAgentsRequest,
    result: &RunAgentsResult,
) -> RunAgentsCompletedEvent {
    let (result_kind, harness, execution_mode, launched_agent_count, failed_agent_count) =
        match result {
            RunAgentsResult::Launched {
                harness_type,
                execution_mode,
                agents,
                ..
            } => {
                let launched_agent_count = agents
                    .iter()
                    .filter(|agent| {
                        matches!(&agent.kind, RunAgentsAgentOutcomeKind::Launched { .. })
                    })
                    .count();
                let failed_agent_count = agents.len().saturating_sub(launched_agent_count);
                let execution_mode = match execution_mode {
                    RunAgentsLaunchedExecutionMode::Local => OrchestrationExecutionModeKind::Local,
                    RunAgentsLaunchedExecutionMode::Remote { .. } => {
                        OrchestrationExecutionModeKind::Remote
                    }
                };
                (
                    RunAgentsResultKind::Launched,
                    OrchestrationHarnessKind::from_str(harness_type),
                    execution_mode,
                    launched_agent_count,
                    failed_agent_count,
                )
            }
            RunAgentsResult::Failure { .. } => (
                RunAgentsResultKind::Failure,
                OrchestrationHarnessKind::from_str(&request.harness_type),
                OrchestrationExecutionModeKind::from_run_agents(&request.execution_mode),
                0,
                request.agent_run_configs.len(),
            ),
            RunAgentsResult::Denied { .. } => (
                RunAgentsResultKind::Denied,
                OrchestrationHarnessKind::from_str(&request.harness_type),
                OrchestrationExecutionModeKind::from_run_agents(&request.execution_mode),
                0,
                0,
            ),
            RunAgentsResult::Cancelled => (
                RunAgentsResultKind::Cancelled,
                OrchestrationHarnessKind::from_str(&request.harness_type),
                OrchestrationExecutionModeKind::from_run_agents(&request.execution_mode),
                0,
                0,
            ),
        };
    RunAgentsCompletedEvent {
        conversation_id,
        plan_id: (!request.plan_id.is_empty()).then(|| request.plan_id.clone()),
        requested_agent_count: request.agent_run_configs.len(),
        launched_agent_count,
        failed_agent_count,
        result: result_kind,
        harness,
        execution_mode,
    }
}

pub(crate) fn send_run_agents_completed_telemetry(
    conversation_id: AIConversationId,
    action: &AIAgentActionType,
    result: &AIAgentActionResultType,
    ctx: &mut AppContext,
) {
    let (AIAgentActionType::RunAgents(request), AIAgentActionResultType::RunAgents(result)) =
        (action, result)
    else {
        return;
    };
    send_telemetry_from_app_ctx!(
        BlocklistOrchestrationTelemetryEvent::RunAgentsCompleted(run_agents_completed_event(
            conversation_id,
            request,
            result,
        )),
        ctx
    );
}

impl TelemetryEvent for BlocklistOrchestrationTelemetryEvent {
    fn name(&self) -> &'static str {
        BlocklistOrchestrationTelemetryEventDiscriminants::from(self).name()
    }

    fn payload(&self) -> Option<Value> {
        match self {
            Self::TeamAgentCommunicationFailed(event) => Some(json!(event)),
            Self::RunAgentsCompleted(event) => Some(json!(event)),
            #[cfg(feature = "tui")]
            Self::PillBarInteraction(event) => Some(json!(event)),
            Self::OrchestrationEntered(event) => Some(json!(event)),
        }
    }

    fn description(&self) -> &'static str {
        BlocklistOrchestrationTelemetryEventDiscriminants::from(self).description()
    }

    fn enablement_state(&self) -> EnablementState {
        BlocklistOrchestrationTelemetryEventDiscriminants::from(self).enablement_state()
    }

    fn contains_ugc(&self) -> bool {
        false
    }

    fn event_descs() -> impl Iterator<Item = Box<dyn TelemetryEventDesc>> {
        warp_core::telemetry::enum_events::<Self>()
    }
}

impl TelemetryEventDesc for BlocklistOrchestrationTelemetryEventDiscriminants {
    fn name(&self) -> &'static str {
        match self {
            Self::TeamAgentCommunicationFailed => {
                "AgentMode.Orchestration.TeamAgentCommunicationFailed"
            }
            Self::RunAgentsCompleted => "AgentMode.Orchestration.RunAgentsCompleted",
            #[cfg(feature = "tui")]
            Self::PillBarInteraction => "AgentMode.Orchestration.PillBarInteraction",
            Self::OrchestrationEntered => "AgentMode.Orchestration.Entered",
        }
    }

    fn description(&self) -> &'static str {
        match self {
            Self::TeamAgentCommunicationFailed => {
                "Failed to send an orchestration message or lifecycle event for a TeamAgent"
            }
            Self::RunAgentsCompleted => {
                "A run_agents request completed with actual launched and failed child counts"
            }
            #[cfg(feature = "tui")]
            Self::PillBarInteraction => {
                "User interacted with the orchestration pill bar (switch, pin, open in pane/tab, stop, kill, etc.)"
            }
            Self::OrchestrationEntered => {
                "Orchestration was activated in a conversation via /orchestrate."
            }
        }
    }

    fn enablement_state(&self) -> EnablementState {
        EnablementState::Always
    }
}

warp_core::register_telemetry_event!(BlocklistOrchestrationTelemetryEvent);

#[cfg(test)]
#[path = "telemetry_tests.rs"]
mod tests;
