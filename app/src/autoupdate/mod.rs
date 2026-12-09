#![allow(dead_code)]
//! Warp Lite does not download or install updates.
//!
//! The stage types stay so existing menus can match on them. Every entry point
//! that used to talk to the update service or spawn an installer is a no-op.

use std::sync::Arc;

use anyhow::Result;
use channel_versions::{Changelog, VersionInfo};
use warpui::accessibility::{AccessibilityContent, WarpA11yRole};
use warpui::{AppContext, Entity, ModelContext, SingletonEntity, ViewContext};

use crate::server::server_api::ServerApi;
use crate::workspace::Workspace;

#[derive(Clone, Debug)]
pub struct DownloadedUpdate {
    pub version: VersionInfo,
    pub update_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum AutoupdateStage {
    #[default]
    NoUpdateAvailable,
    CheckingForUpdate,
    DownloadingUpdate,
    UnableToUpdateToNewVersion {
        new_version: VersionInfo,
    },
    UpdateReady {
        new_version: VersionInfo,
        update_id: String,
    },
    Updating {
        new_version: VersionInfo,
        update_id: String,
    },
    UnableToLaunchNewVersion {
        new_version: VersionInfo,
    },
    UpdatedPendingRestart {
        new_version: VersionInfo,
    },
}

impl AutoupdateStage {
    pub fn ready_for_update(&self) -> bool {
        matches!(
            self,
            AutoupdateStage::UpdateReady { .. } | AutoupdateStage::UpdatedPendingRestart { .. }
        )
    }

    pub fn available_new_version(&self) -> Option<&VersionInfo> {
        match self {
            AutoupdateStage::UnableToUpdateToNewVersion { new_version }
            | AutoupdateStage::UpdateReady { new_version, .. }
            | AutoupdateStage::Updating { new_version, .. }
            | AutoupdateStage::UnableToLaunchNewVersion { new_version }
            | AutoupdateStage::UpdatedPendingRestart { new_version } => Some(new_version),
            AutoupdateStage::NoUpdateAvailable
            | AutoupdateStage::CheckingForUpdate
            | AutoupdateStage::DownloadingUpdate => None,
        }
    }
}

pub struct AutoupdateState {
    stage: AutoupdateStage,
}

impl AutoupdateState {
    pub fn new(_server_api: Arc<ServerApi>) -> Self {
        Self {
            stage: AutoupdateStage::default(),
        }
    }

    pub fn register(ctx: &mut AppContext, server_api: Arc<ServerApi>) {
        ctx.add_singleton_model(move |_ctx| Self::new(server_api));
    }

    pub fn start_polling(&mut self, _ctx: &mut ModelContext<Self>) {}

    pub fn manually_check_for_update(&mut self, _ctx: &mut ModelContext<Self>) {}

    pub fn maybe_daily_check_for_update(&mut self, _ctx: &mut ModelContext<Self>) {}
}

pub enum AutoupdateStateEvent {
    CheckComplete {
        result: Box<Result<UpdateReady>>,
        request_type: RequestType,
    },
    UpdateAvailable,
}

impl Entity for AutoupdateState {
    type Event = AutoupdateStateEvent;
}

impl SingletonEntity for AutoupdateState {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateReady {
    Yes {
        new_version: VersionInfo,
        update_id: String,
    },
    CanDownload {
        new_version: VersionInfo,
        update_id: String,
    },
    No,
}

pub enum DownloadReady {
    Yes,
    NeedsAuthorization,
    No,
}

pub enum ReadyForRelaunch {
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestType {
    ManualCheck,
    Poll,
    DailyCheck,
}

pub fn accessibility_content(
    update_available: &Result<UpdateReady>,
    request_type: RequestType,
) -> Option<AccessibilityContent> {
    match (request_type, update_available) {
        (RequestType::ManualCheck, Ok(UpdateReady::Yes { .. })) => Some(AccessibilityContent::new(
            "Update available.",
            "Use the command palette to install and relaunch Warp",
            WarpA11yRole::HelpRole,
        )),
        (RequestType::ManualCheck, _) => Some(AccessibilityContent::new_without_help(
            "No updates available",
            WarpA11yRole::HelpRole,
        )),
        _ => None,
    }
}

pub fn get_update_state(app: &AppContext) -> AutoupdateStage {
    AutoupdateState::as_ref(app).stage.clone()
}

pub fn apply_update(
    _initiating_workspace: &mut Workspace,
    _ctx: &mut ViewContext<Workspace>,
) -> Result<ReadyForRelaunch> {
    Ok(ReadyForRelaunch::No)
}

pub fn initiate_relaunch_for_update(_app: &mut AppContext) {}

pub fn apply_pending_update<F>(_app: &mut AppContext, _on_update_complete: F) -> bool
where
    F: FnOnce(&mut AppContext) + Send + 'static,
{
    false
}

pub fn cancel_relaunch(_app: &mut AppContext) {}

pub fn spawn_child_if_necessary(_app: &mut AppContext) {}

pub fn manually_download_new_version(_ctx: &mut AppContext) {}

pub fn remove_old_executable() -> Result<()> {
    Ok(())
}

pub(crate) fn check_and_report_update_errors(_ctx: &mut AppContext) {}

pub async fn get_current_changelog(_server_api: Arc<ServerApi>) -> Result<Option<Changelog>> {
    Ok(None)
}

pub fn is_incoming_version_past_current(_version: Option<&str>) -> bool {
    false
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum RelaunchStatus {
    #[default]
    None,
    Requested,
    Failed,
}

#[derive(Clone, Copy, Default)]
pub struct RelaunchModel {
    relaunch_status: RelaunchStatus,
}

impl RelaunchModel {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Entity for RelaunchModel {
    type Event = ();
}

impl SingletonEntity for RelaunchModel {}

#[cfg(target_os = "linux")]
pub mod linux {
    #[derive(Clone, Copy, Debug)]
    pub enum UpdateMethod {
        Unknown,
    }

    impl UpdateMethod {
        pub fn detect() -> Self {
            Self::Unknown
        }
    }
}
