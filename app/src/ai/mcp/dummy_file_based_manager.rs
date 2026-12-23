use warpui::{Entity, ModelContext, SingletonEntity};

#[derive(Default)]
pub struct FileBasedMCPManager;

impl FileBasedMCPManager {
    pub fn new(_ctx: &mut ModelContext<Self>) -> Self {
        Self
    }
}

impl Entity for FileBasedMCPManager {
    type Event = ();
}

impl SingletonEntity for FileBasedMCPManager {}
