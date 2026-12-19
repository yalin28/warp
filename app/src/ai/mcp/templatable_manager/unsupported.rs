use std::collections::HashMap;

use uuid::Uuid;
use warpui::{AppContext, ModelContext};

use super::FigmaMcpStatus;
use crate::ai::mcp::TemplatableMCPServerInstallation;

#[derive(Default)]
pub struct TemplatableMCPServerManager;

impl TemplatableMCPServerManager {
    pub fn new(
        _locally_installed_servers: HashMap<Uuid, TemplatableMCPServerInstallation>,
        _running_server_uuids: Vec<Uuid>,
        _running_legacy_servers: &[Uuid],
        _ctx: &mut ModelContext<Self>,
    ) -> Self {
        Self
    }

    pub fn get_figma_installation_uuid(&self) -> Option<Uuid> {
        None
    }

    pub fn get_figma_mcp_status(&self) -> FigmaMcpStatus {
        FigmaMcpStatus::NotInstalled
    }

    pub fn get_mcp_name(_uuid: &Uuid, _app: &AppContext) -> Option<String> {
        None
    }
}
