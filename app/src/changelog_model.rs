use std::sync::Arc;

use warpui::{Entity, SingletonEntity};

use crate::server::server_api::ServerApi;

/// Startup singleton. The What's new UI and its network fetch are gone; the
/// model stays registered because startup still looks it up.
pub struct ChangelogModel;

impl ChangelogModel {
    pub fn new(_server_api: Arc<ServerApi>) -> Self {
        Self
    }
}

impl Entity for ChangelogModel {
    type Event = ();
}

impl SingletonEntity for ChangelogModel {}
