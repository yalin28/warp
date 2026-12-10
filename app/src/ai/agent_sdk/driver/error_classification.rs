use warp_graphql::ai::{AgentTaskState, PlatformErrorCode};

use super::AgentDriverError;
#[cfg(test)]
use super::terminal::ShareSessionError;
use crate::server::server_api::ai::TaskStatusUpdate;

/// Classify an `AgentDriverError` into a task state and a `TaskStatusUpdate`
/// suitable for reporting via `update_agent_task`.
pub fn classify_driver_error(error: &AgentDriverError) -> (AgentTaskState, TaskStatusUpdate) {
    match error {
        // --- Warp-side errors (task → ERROR) ---
        #[cfg(test)]
        AgentDriverError::TerminalUnavailable => (
            AgentTaskState::Error,
            TaskStatusUpdate::with_error_code(
                "An internal error occurred. Please try running your task again. If the issue persists, contact support.",
                PlatformErrorCode::InternalError,
            ),
        ),
        AgentDriverError::InvalidRuntimeState => (
            AgentTaskState::Error,
            TaskStatusUpdate::with_error_code(
                "An internal error occurred. Please try running your task again. If the issue persists, contact support.",
                PlatformErrorCode::InternalError,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::BootstrapFailed { error } => (
            AgentTaskState::Error,
            TaskStatusUpdate::with_error_code(
                format!("Terminal session failed to start: {error}"),
                PlatformErrorCode::InternalError,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::ShareSessionFailed { error: share_err } => {
            let message = match share_err {
                ShareSessionError::Internal(_) => {
                    "Failed to share agent session due to an internal error. Please try running your task again.".to_string()
                }
                ShareSessionError::Failed(reason) => {
                    // The reason string comes from the session-sharing layer and is aimed at
                    // interactive users (e.g. "try sharing again"). Provide a cloud-agent-
                    // appropriate message instead of wrapping it, which would produce
                    // repetitive "try again" text.
                    format!("Failed to share agent session: {reason}")
                }
                ShareSessionError::Disabled => {
                    "Session sharing is not enabled for your account. This is likely because \
                     an administrator has disabled session sharing for your team. Please \
                     verify that session sharing is enabled in your team settings, or try \
                     running without the --share flag."
                    .to_string()
                }
            };
            (
                AgentTaskState::Error,
                TaskStatusUpdate::with_error_code(
                    message,
                    match share_err {
                        ShareSessionError::Disabled => PlatformErrorCode::FeatureNotAvailable,
                        _ => PlatformErrorCode::InternalError,
                    },
                ),
            )
        }
        #[cfg(test)]
        AgentDriverError::WarpDriveSyncFailed => (
            AgentTaskState::Error,
            TaskStatusUpdate::with_error_code(
                "Warp Drive failed to sync. Please check your network connection and try again.",
                PlatformErrorCode::InternalError,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::NotLoggedIn => {
            let bin = warp_cli::binary_name().unwrap_or_else(|| "warp".to_string());
            (
                AgentTaskState::Error,
                TaskStatusUpdate::with_error_code(
                    format!(
                        "Authentication required. Log in via '{bin} login', provide an API key via '--api-key', or set the WARP_API_KEY environment variable."
                    ),
                    PlatformErrorCode::AuthenticationRequired,
                ),
            )
        }
        #[cfg(test)]
        AgentDriverError::MCPServerNotFound(uuid) => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!(
                    "MCP server {uuid} was not found. Verify the server exists in your Warp Drive and the UUID is correct."
                ),
                PlatformErrorCode::EnvironmentSetupFailed,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::ManagedMcpResolutionFailed { uid, message } => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!("Managed MCP server {uid} could not be resolved: {message}"),
                PlatformErrorCode::EnvironmentSetupFailed,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::MCPStartupFailed { details } => {
            let server_lines = details
                .iter()
                .map(|detail| format!("- {detail}"))
                .collect::<Vec<_>>()
                .join("\n");
            (
                AgentTaskState::Failed,
                TaskStatusUpdate::with_error_code(
                    format!(
                        "One or more MCP servers failed to start:\n\n{server_lines}\n\nCheck that each server's configuration is valid and that it is reachable from the agent's environment."
                    ),
                    PlatformErrorCode::EnvironmentSetupFailed,
                ),
            )
        }
        #[cfg(test)]
        AgentDriverError::ProfileError(name) => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!(
                    "Agent profile \"{name}\" not found. Check the profile ID and ensure it exists in your team's Warp Drive."
                ),
                PlatformErrorCode::ResourceNotFound,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::EnvironmentNotFound(id) => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!(
                    "Environment '{id}' not found. Verify the environment ID and ensure it exists in your team settings."
                ),
                PlatformErrorCode::ResourceNotFound,
            ),
        ),
        AgentDriverError::EnvironmentSetupFailed(msg) => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!(
                    "Environment setup failed: {msg}. Check your repository URLs and setup commands."
                ),
                PlatformErrorCode::EnvironmentSetupFailed,
            ),
        ),
        // The shell died while an environment setup command was running
        // (e.g. the command ran `exit`). This is a user-side environment
        // configuration problem, so classify as FAILED.
        AgentDriverError::SetupCommandExitedShell { .. } => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                error.to_string(),
                PlatformErrorCode::EnvironmentSetupFailed,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::ConversationCancelled { .. } => (
            AgentTaskState::Cancelled,
            TaskStatusUpdate::message("Task cancelled."),
        ),
        #[cfg(test)]
        AgentDriverError::ConversationBlocked { blocked_action } => (
            AgentTaskState::Blocked,
            TaskStatusUpdate::message(format!(
                "The agent got stuck waiting for user confirmation on the action: {blocked_action}"
            )),
        ),
        #[cfg(test)]
        AgentDriverError::ConversationHarnessMismatch {
            conversation_id,
            expected,
            got,
        } => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!(
                    "Conversation {conversation_id} was produced by the {expected} harness, but --harness {got} was requested. \
                     Re-run with --harness {expected} (or omit --harness) to continue this conversation."
                ),
                PlatformErrorCode::EnvironmentSetupFailed,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::ConversationResumeStateMissing {
            harness,
            conversation_id,
        } => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!(
                    "Conversation {conversation_id} has no stored transcript for the {harness} harness. \
                     The prior run may have crashed before saving any state."
                ),
                PlatformErrorCode::ResourceNotFound,
            ),
        ),
        AgentDriverError::HarnessSetupFailed { harness, reason } => (
            AgentTaskState::Failed,
            TaskStatusUpdate::with_error_code(
                format!("Harness '{harness}' validation failed: {reason}"),
                PlatformErrorCode::EnvironmentSetupFailed,
            ),
        ),
        #[cfg(test)]
        AgentDriverError::HarnessAuthCheckFailed { harness, .. } => {
            let message = format!(
                "Harness '{harness}' authentication check failed: login credentials \
                 are invalid or expired. Verify that the authentication secret \
                 configured for this harness is correct."
            );
            (
                AgentTaskState::Failed,
                TaskStatusUpdate::with_error_code(
                    message,
                    PlatformErrorCode::AuthenticationRequired,
                ),
            )
        }
        #[cfg(test)]
        AgentDriverError::HarnessRuntimeFailureDetected {
            harness,
            pattern,
            excerpt,
        } => {
            let message = format!(
                "Harness '{harness}' could not make a successful API request. \
                 Matched failure pattern '{pattern}' in harness output: \"{excerpt}\". \
                 This usually means the API key is invalid, out of credits, or the \
                 account is misconfigured."
            );
            (
                AgentTaskState::Failed,
                TaskStatusUpdate::with_error_code(
                    message,
                    PlatformErrorCode::AuthenticationRequired,
                ),
            )
        }
        // The sandbox deadline is either a fixed limit (free plan) the user can
        // remove by upgrading, or a configurable limit (paid plan) they can adjust.
        // Either way, it's a task outcome: the user's work didn't fit in the allowed
        // time, so report as FAILED with no error code.
        #[cfg(test)]
        AgentDriverError::SandboxDeadlineReached { .. } => (
            AgentTaskState::Failed,
            TaskStatusUpdate::message(error.to_string()),
        ),
    }
}

#[cfg(test)]
#[path = "error_classification_tests.rs"]
mod tests;
