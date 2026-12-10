//! Startup classification for cloud-agent launches, plus the plain option-list
//! types shared by pickers. Orchestration configuration, edit state, and field
//! catalogs are gone.

mod remote_child;
#[cfg(feature = "tui")]
mod snapshots;

pub(crate) use remote_child::should_disable_snapshot;
#[cfg_attr(not(feature = "tui"), allow(unused_imports))]
pub use remote_child::{
    CloudAgentStartupAuthFlow, CloudAgentStartupBlocker, CloudAgentStartupFailure,
    CloudAgentStartupIssue, CloudAgentStartupPresentation, classify_cloud_agent_startup_error,
    oz_run_url,
};
#[cfg(feature = "tui")]
pub use snapshots::{
    OptionBadge, OptionFooter, OptionRow, OptionSnapshot, OptionSourceStatus, oz_model_snapshot,
};
