//! Pure, dependency-light AI model types shared across Warp crates.
//!
//! This crate sits below `warp_terminal` and `ai` in the dependency graph, so
//! it must not depend on any workspace crate above `warp_core`. Keep the
//! contents limited to IDs, small enums, and small serializable structs.

mod agent;
mod ambient_agent;
mod document;
mod execution_context;
pub mod llm_id;
pub mod locations;

pub use agent::{
    AIAgentActionId, AIConversationId, EntrypointType, PassiveSuggestionTriggerType, TaskId,
};
pub use ambient_agent::{AmbientAgentTaskId, ParseAmbientAgentTaskIdError};
pub use document::AIDocumentId;
pub use execution_context::{WarpAiExecutionContext, WarpAiOsContext};
pub use llm_id::LLMId;
