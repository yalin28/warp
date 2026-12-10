//! Agent run errors and the harness modules local and cloud runs still call.

use std::time::Duration;

#[cfg(test)]
use uuid::Uuid;
use warp_errors::{ErrorExt, register_error};
use warp_graphql::ai::AgentTaskState;
use warpui::Entity;

#[cfg(test)]
use crate::ai::agent::CancellationReason;

#[cfg(feature = "local_fs")]
pub(crate) mod cache_setup;
pub(crate) mod environment;
mod error_classification;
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
    #[cfg(test)]
    TerminalUnavailable,
    #[error("Invalid runtime state - please file a bug report.")]
    InvalidRuntimeState,
    #[error("Requested MCP server not found: {0}")]
    #[cfg(test)]
    MCPServerNotFound(uuid::Uuid),
    #[error("Failed to resolve managed MCP server {uid}: {message}")]
    #[cfg(test)]
    ManagedMcpResolutionFailed { uid: Uuid, message: String },
    #[error("Failed to start MCP servers: {}", .details.join("; "))]
    #[cfg(test)]
    MCPStartupFailed {
        /// One line per unavailable server (e.g. "'datadog' failed to start:
        /// connection refused").
        details: Vec<String>,
    },
    #[error("Agent profile \"{0}\" not found")]
    #[cfg(test)]
    ProfileError(String),
    #[error(
        "Failed to authenticate with server - please log in via 'oz login', provide an API key via '--api-key <key>', or set the WARP_API_KEY environment variable"
    )]
    #[cfg(test)]
    NotLoggedIn,
    #[error("Terminal bootstrap failed")]
    #[cfg(test)]
    BootstrapFailed {
        #[source]
        error: terminal::BootstrapError,
    },
    #[error("Unable to share agent session")]
    #[cfg(test)]
    ShareSessionFailed {
        #[source]
        error: terminal::ShareSessionError,
    },
    #[error("Error syncing Warp Drive")]
    #[cfg(test)]
    WarpDriveSyncFailed,
    #[error("Requested environment not found: {0}")]
    #[cfg(test)]
    EnvironmentNotFound(String),
    #[error("Environment setup failed: {0}")]
    EnvironmentSetupFailed(String),
    #[error("Conversation was canceled: {reason}")]
    #[cfg(test)]
    ConversationCancelled { reason: CancellationReason },
    #[error("The agent got stuck waiting for user confirmation on the action: {blocked_action}")]
    #[cfg(test)]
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
    #[error(
        "Conversation {conversation_id} was produced by the {expected} harness, but --harness {got} was requested. \
         Re-run with --harness {expected} (or omit --harness to match) to continue this conversation."
    )]
    #[cfg(test)]
    ConversationHarnessMismatch {
        conversation_id: String,
        expected: String,
        got: String,
    },
    #[error(
        "Conversation {conversation_id} has no stored transcript for the {harness} harness. \
         The prior run may have crashed before saving any state."
    )]
    #[cfg(test)]
    ConversationResumeStateMissing {
        harness: String,
        conversation_id: String,
    },
    #[error("Harness '{harness}' setup failed: {reason}")]
    HarnessSetupFailed { harness: String, reason: String },
    #[error("Harness '{harness}' auth preflight failed")]
    #[cfg(test)]
    HarnessAuthCheckFailed {
        harness: String,
        /// Stderr/stdout captured from the failing command, for logs.
        detail: String,
    },
    #[error("Harness '{harness}' reported a runtime failure matching '{pattern}'")]
    #[cfg(test)]
    HarnessRuntimeFailureDetected {
        harness: String,
        /// The originating needle from `runtime_error_patterns` that hit.
        pattern: String,
        /// Matching row(s) from the harness block, trimmed and capped.
        excerpt: String,
    },
    /// `WARP_SANDBOX_DEADLINE` expired before `run_internal` completed.
    #[error("{}", sandbox_deadline_message(*on_free_plan))]
    #[cfg(test)]
    SandboxDeadlineReached {
        /// Whether the run's workspace is on the free plan, which determines
        /// whether the message points the user at upgrading.
        on_free_plan: bool,
    },
}

/// User-facing message for [`AgentDriverError::SandboxDeadlineReached`].
///
/// The free plan's runtime cap is fixed, so those runs get an upgrade hint;
/// paid plans can configure the limit and are only told it was hit.
#[cfg(test)]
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

/// Type token for harness tasks spawned on the UI runtime.
#[allow(dead_code)]
pub struct AgentDriver;

impl Entity for AgentDriver {
    type Event = ();
}
