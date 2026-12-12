use pathfinder_geometry::vector::Vector2F;
use url::Url;

use super::items::WarpDriveItemId;
use super::{CloudObjectTypeAndId, DriveObjectType, DriveSortOrder};
use crate::ai::document::ai_document_model::AIDocumentId;
use crate::cloud_object::{CloudObjectLocation, Space};
use crate::server::ids::{ServerId, SyncId};
use crate::workflows::WorkflowViewMode;
use crate::workspaces::workspace::WorkspaceUid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DriveIndexSection {
    Space(Space),
    CreateATeam,
    JoinTeam,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SharedObjectLimitBannerKind {
    Notebook,
    Workflow,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DriveIndexAction {
    OpenObject(CloudObjectTypeAndId),
    OpenWorkflowInPane {
        cloud_object_type_and_id: CloudObjectTypeAndId,
        open_mode: WorkflowViewMode,
    },
    OpenImportModal {
        space: Space,
        initial_folder_id: Option<SyncId>,
    },
    OpenAIFactCollection,
    OpenMCPServerCollection,
    CreateObject {
        object_type: DriveObjectType,
        space: Space,
        initial_folder_id: Option<SyncId>,
    },
    CreateWorkflowWithContent {
        space: Space,
        initial_folder_id: Option<SyncId>,
        content: String,
        is_for_agent_mode: bool,
    },
    CopyObjectToClipboard(CloudObjectTypeAndId),
    CopyWorkflowId(CloudObjectTypeAndId),
    DuplicateObject(CloudObjectTypeAndId),
    CopyObjectLinkToClipboard(String),
    OpenObjectLinkOnDesktop(Url),
    ExportObject(CloudObjectTypeAndId),
    ToggleNewAssetsMenu(Space),
    ToggleSortingMenu,
    ToggleItemOverflowMenu {
        space: Space,
        warp_drive_item_id: WarpDriveItemId,
    },
    ToggleShareDialog {
        warp_drive_item_id: WarpDriveItemId,
    },
    ToggleSpaceOverflowMenu {
        space: Space,
        offset: Vector2F,
    },
    MoveObject {
        cloud_object_type_and_id: CloudObjectTypeAndId,
        new_space: Space,
    },
    LeaveSharedObject {
        cloud_object_type_and_id: CloudObjectTypeAndId,
    },
    OpenCloudObjectNamingDialog {
        space: Space,
        object_type: DriveObjectType,
        cloud_object_type_and_id: Option<CloudObjectTypeAndId>,
        initial_folder_id: Option<SyncId>,
    },
    CloseCloudObjectNamingDialog,
    DropIndexItem {
        cloud_object_type_and_id: CloudObjectTypeAndId,
        drop_target_location: CloudObjectLocation,
    },
    UpdateCurrentDropTarget {
        drop_target_location: CloudObjectLocation,
    },
    ClearDropTarget,
    ToggleSectionCollapsed(DriveIndexSection),
    OpenTeamSettingsPage,
    RunObject(CloudObjectTypeAndId),
    OpenWorkflowModalWithNew {
        space: Space,
        initial_folder_id: Option<SyncId>,
    },
    OpenWorkflowModalWithCloudWorkflow(SyncId),
    ToggleFolderOpen(SyncId),
    CollapseAllInLocation(CloudObjectLocation),
    InvokeEnvVarCollectionInSubshell(CloudObjectTypeAndId),
    TrashObject {
        cloud_object_type_and_id: CloudObjectTypeAndId,
    },
    UntrashObject {
        cloud_object_type_and_id: CloudObjectTypeAndId,
    },
    DeleteObject {
        cloud_object_type_and_id: CloudObjectTypeAndId,
    },
    EmptyTrash {
        space: Space,
    },
    OpenEmptyTrashConfirmationDialog {
        space: Space,
    },
    Autoscroll {
        delta: f32,
    },
    RenameFolder {
        folder_id: SyncId,
    },
    UpdateSortingChoice {
        sorting_choice: DriveSortOrder,
    },
    RetryFailedObject(CloudObjectTypeAndId),
    RetryAllFailedObjects,
    RevertFailedObject(ServerId),
    OpenTrashIndex,
    CloseTrashIndex,
    FocusPreviousItem,
    FocusNextItem,
    LeftArrowKey,
    RightArrowKey,
    EnterKey,
    EscapeKey,
    ToggleDriveItemContextMenu,
    ViewPlans {
        team_uid: ServerId,
    },
    ManageBilling {
        team_uid: ServerId,
    },
    DismissPersonalObjectLimits,
    DismissObjectLimitBanner {
        banner_kind: SharedObjectLimitBannerKind,
    },
    SetCurrentWorkspace(WorkspaceUid),
    AttachPlanAsContext(AIDocumentId),
}

#[derive(Copy, Clone, PartialEq)]
pub enum DriveIndexVariant {
    MainIndex,
    Trash,
}

pub fn warp_drive_section_header_position_id(section: &DriveIndexSection) -> String {
    format!("section_position_{section:?}")
}
