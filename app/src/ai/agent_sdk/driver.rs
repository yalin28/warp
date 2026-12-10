//! Agent run errors and the harness modules local and cloud runs still call.

#![allow(dead_code)]

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use uuid::Uuid;
use warp_errors::{ErrorExt, register_error};
use warp_graphql::ai::AgentTaskState;
use warpui::Entity;

use crate::ai::agent::{CancellationReason, RenderableAIError};

pub(crate) mod attachments;
#[cfg(feature = "local_fs")]
pub(crate) mod cache_setup;
pub(crate) mod cloud_provider;
pub(crate) mod environment;
mod error_classification;
pub(crate) mod git_credentials;
pub(crate) mod harness;
mod snapshot;
pub(crate) mod terminal;

use environment::PrepareEnvironmentError;
pub(crate) use snapshot::upload_snapshot_for_handoff;

pub(crate) const WARP_DRIVE_SYNC_TIMEOUT: Duration = Duration::from_secs(60);
/// Maximum time to wait for an automatic error resume before propagating the error.
#[cfg(test)]
pub(crate) const AUTO_RESUME_TIMEOUT: Duration = Duration::from_secs(120);
/// Signals to Claude child-harness hooks that Warp already owns the background
/// message-listener lifecycle, so the plugin should reuse the shared state
/// files instead of spawning and cleaning up its own listener.
///
/// When this variable is absent, the Claude plugin falls back to its legacy
/// self-managed listener path so older Warp builds and standalone plugin
/// invocations keep working.
pub(crate) const OZ_MESSAGE_LISTENER_MANAGED_EXTERNALLY_ENV: &str =
    "OZ_MESSAGE_LISTENER_MANAGED_EXTERNALLY";
/// Warp-branded name for the same signal, injected alongside the `OZ_` one with the same value.
pub(crate) const WARP_MESSAGE_LISTENER_MANAGED_EXTERNALLY_ENV: &str =
    "WARP_MESSAGE_LISTENER_MANAGED_EXTERNALLY";
/// Optional root directory for the per-session Claude message-listener state
/// that Warp and the Claude hook scripts share.
pub(crate) const OZ_MESSAGE_LISTENER_STATE_ROOT_ENV: &str = "OZ_MESSAGE_LISTENER_STATE_ROOT";
/// Warp-branded name for the same state root, injected alongside the `OZ_` one.
pub(crate) const WARP_MESSAGE_LISTENER_STATE_ROOT_ENV: &str = "WARP_MESSAGE_LISTENER_STATE_ROOT";
// Keep exporting the legacy `OZ_PARENT_*` names to child hooks until the
// external Claude plugin has fully migrated to the canonical
// `OZ_MESSAGE_LISTENER_*` names.
const LEGACY_OZ_PARENT_LISTENER_MANAGED_EXTERNALLY_ENV: &str =
    "OZ_PARENT_LISTENER_MANAGED_EXTERNALLY";
const LEGACY_OZ_PARENT_STATE_ROOT_ENV: &str = "OZ_PARENT_STATE_ROOT";

#[derive(Debug, thiserror::Error)]
pub enum AgentDriverError {
    #[error("Terminal session is not available.")]
    TerminalUnavailable,
    #[error("Invalid runtime state - please file a bug report.")]
    InvalidRuntimeState,
    #[error("Requested MCP server not found: {0}")]
    MCPServerNotFound(uuid::Uuid),
    #[error("Failed to resolve managed MCP server {uid}: {message}")]
    ManagedMcpResolutionFailed { uid: Uuid, message: String },
    #[error("Failed to start MCP servers: {}", .details.join("; "))]
    MCPStartupFailed {
        /// One line per unavailable server (e.g. "'datadog' failed to start:
        /// connection refused").
        details: Vec<String>,
    },
    #[error("Failed to parse MCP server JSON: {0}")]
    MCPJsonParseError(String),
    #[error("MCP server configuration is missing required variables")]
    MCPMissingVariables,
    #[error("Agent profile \"{0}\" not found")]
    ProfileError(String),
    #[error(
        "Failed to authenticate with server - please log in via 'oz login', provide an API key via '--api-key <key>', or set the WARP_API_KEY environment variable"
    )]
    NotLoggedIn,
    #[error("Saved prompt not found for id {0}")]
    AIWorkflowNotFound(String),
    #[error("Terminal bootstrap failed")]
    BootstrapFailed {
        #[source]
        error: terminal::BootstrapError,
    },
    #[error("Unable to share agent session")]
    ShareSessionFailed {
        #[source]
        error: terminal::ShareSessionError,
    },
    #[error("Error syncing Warp Drive")]
    WarpDriveSyncFailed,
    #[error("Requested environment not found: {0}")]
    EnvironmentNotFound(String),
    #[error("Environment setup failed: {0}")]
    EnvironmentSetupFailed(String),
    #[error("Cloud provider setup failed")]
    CloudProviderSetupFailed(#[from] cloud_provider::CloudProviderSetupError),
    #[error("Could not resolve working directory {}", path.display())]
    InvalidWorkingDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{error}")]
    ConversationError { error: RenderableAIError },
    #[error("Conversation was canceled: {reason}")]
    ConversationCancelled { reason: CancellationReason },
    #[error("The agent got stuck waiting for user confirmation on the action: {blocked_action}")]
    ConversationBlocked { blocked_action: String },
    /// The shell process exited while an environment setup command was
    /// running (e.g. the command ran `exit`), so the run cannot continue.
    /// `command` is the (secret-redacted) command that was in flight (or
    /// most recently submitted) when the shell died.
    #[error(
        "The shell exited during setup command `{command}`, so the run could not continue. \
         Check the setup commands for this environment."
    )]
    SetupCommandExitedShell { command: String },
    #[error("Timed out refreshing team metadata")]
    TeamMetadataRefreshTimeout,
    #[error("{0}")]
    SkillResolutionFailed(String),
    #[error("Failed to build agent configuration")]
    ConfigBuildFailed(#[source] anyhow::Error),
    #[error("Failed to resolve server-side prompt")]
    PromptResolutionFailed(#[source] anyhow::Error),
    #[error("Failed to fetch task secrets")]
    SecretsFetchFailed(#[source] anyhow::Error),
    #[error("Failed to fetch task metadata")]
    TaskMetadataFetchFailed(#[source] anyhow::Error),
    #[error("Failed to load conversation: {0}")]
    ConversationLoadFailed(String),
    #[error("Failed to initialize AWS Bedrock credentials: {0}")]
    AwsBedrockCredentialsFailed(String),
    #[error(
        "Conversation {conversation_id} was produced by the {expected} harness, but --harness {got} was requested. \
         Re-run with --harness {expected} (or omit --harness to match) to continue this conversation."
    )]
    ConversationHarnessMismatch {
        conversation_id: String,
        expected: String,
        got: String,
    },
    #[error(
        "Task {task_id} was created with the {expected} harness, but --harness {got} was requested. \
         Re-run with --harness {expected} (or omit --harness to match) to continue this task."
    )]
    TaskHarnessMismatch {
        task_id: String,
        expected: String,
        got: String,
    },
    #[error(
        "Conversation {conversation_id} has no stored transcript for the {harness} harness. \
         The prior run may have crashed before saving any state."
    )]
    ConversationResumeStateMissing {
        harness: String,
        conversation_id: String,
    },
    #[error("Harness command exited with code {exit_code}")]
    HarnessCommandFailed { exit_code: i32 },
    #[error("Harness '{harness}' setup failed: {reason}")]
    HarnessSetupFailed { harness: String, reason: String },
    #[error("Harness '{harness}' config setup failed")]
    HarnessConfigSetupFailed {
        harness: String,
        #[source]
        error: anyhow::Error,
    },
    #[error("Harness '{harness}' auth preflight failed")]
    HarnessAuthCheckFailed {
        harness: String,
        /// Stderr/stdout captured from the failing command, for logs.
        detail: String,
    },
    #[error("Harness '{harness}' reported a runtime failure matching '{pattern}'")]
    HarnessRuntimeFailureDetected {
        harness: String,
        /// The originating needle from `runtime_error_patterns` that hit.
        pattern: String,
        /// Matching row(s) from the harness block, trimmed and capped.
        excerpt: String,
    },
    /// `WARP_SANDBOX_DEADLINE` expired before `run_internal` completed.
    /// For free plans, this is a user-facing limit (upgrade to remove it).
    /// For paid plans, it's a configurable limit the user or team set.
    /// Either way, it's a task outcome — the user's requested work didn't fit
    /// in the time they (or their plan) allow, so report as `FAILED`.
    #[error("{}", sandbox_deadline_message(*on_free_plan))]
    SandboxDeadlineReached {
        /// Whether the run's workspace is on the free plan, which determines
        /// whether the message points the user at upgrading.
        on_free_plan: bool,
    },
    /// The process received SIGTERM while the run was still in progress.
    /// SIGTERM is how instance teardown reaches the client — server-initiated
    /// sandbox shutdown, container-runtime stops, and self-hosted worker
    /// termination — and the client cannot distinguish which initiated it, so
    /// it is reported as `FAILED` (externally-originating).
    #[error(
        "The agent process was terminated (SIGTERM) before the run completed, most likely \
         because the instance or worker hosting the run was shut down."
    )]
    TerminatedBySignal,
}

/// User-facing message for [`AgentDriverError::SandboxDeadlineReached`].
///
/// The free plan's runtime cap is fixed, so those runs get an upgrade hint;
/// paid plans can configure the limit and are only told it was hit.
const fn sandbox_deadline_message(on_free_plan: bool) -> &'static str {
    if on_free_plan {
        "Sandbox maximum runtime reached. Upgrade to a paid plan to remove this limit."
    } else {
        "Sandbox maximum runtime reached."
    }
}

impl ErrorExt for AgentDriverError {
    fn is_actionable(&self) -> bool {
        error_classification::classify_driver_error(self).0 == AgentTaskState::Error
    }
}
register_error!(AgentDriverError);

impl From<warpui::ModelDropped> for AgentDriverError {
    fn from(_: warpui::ModelDropped) -> Self {
        AgentDriverError::InvalidRuntimeState
    }
}

impl From<PrepareEnvironmentError> for AgentDriverError {
    fn from(error: PrepareEnvironmentError) -> Self {
        match error {
            PrepareEnvironmentError::InvalidRuntimeState => AgentDriverError::InvalidRuntimeState,
            PrepareEnvironmentError::TerminalDriver { source } => source,
            error => AgentDriverError::EnvironmentSetupFailed(error.to_string()),
        }
    }
}

pub struct AgentDriver;

impl Entity for AgentDriver {
    type Event = ();
}
