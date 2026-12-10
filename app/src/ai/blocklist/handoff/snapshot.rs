//! Workspace derivation for local-to-cloud handoff.
//!
//! The handoff no longer uploads a snapshot. Local sessions still derive the
//! touched workspace so the outcome can report whether the conversation had
//! filesystem content. Remote sessions skip derivation because that used to
//! run on the daemon as part of the upload.

use std::path::PathBuf;

use warp_util::standardized_path::StandardizedPath;
use warpui::{SingletonEntity, ViewContext};

use crate::ai::blocklist::handoff::touched_repos::{TouchedWorkspace, derive_touched_workspace};
use crate::remote_server::manager::RemoteServerManager;
use crate::terminal::model::session::SessionId;
use crate::workspace::Workspace;

/// Whether workspace derivation runs on this machine.
pub enum SnapshotUploadTarget {
    /// Derive the touched workspace from local paths.
    Local,
    /// Skip derivation. The remote daemon no longer uploads a snapshot.
    Remote,
}

/// Derive the touched workspace for a handoff. Never uploads files or calls
/// the snapshot API.
pub(super) async fn derive_handoff_workspace(
    paths: Vec<StandardizedPath>,
    target: SnapshotUploadTarget,
) -> TouchedWorkspace {
    match target {
        SnapshotUploadTarget::Remote => TouchedWorkspace::default(),
        SnapshotUploadTarget::Local => {
            let local_paths: Vec<PathBuf> =
                paths.iter().map(|sp| sp.to_local_path_lossy()).collect();
            derive_touched_workspace(local_paths).await
        }
    }
}

/// Resolve whether a session should derive its workspace locally.
pub(crate) fn resolve_upload_target(
    session_id: SessionId,
    ctx: &mut ViewContext<Workspace>,
) -> SnapshotUploadTarget {
    let host_id = RemoteServerManager::as_ref(ctx)
        .host_id_for_session(session_id)
        .cloned();
    match host_id {
        Some(_) => SnapshotUploadTarget::Remote,
        None => SnapshotUploadTarget::Local,
    }
}
