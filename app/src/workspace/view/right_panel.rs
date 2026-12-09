use warpui::elements::{Element, Empty};
use warpui::{AppContext, Entity, TypedActionView, View, ViewContext};

#[derive(Clone, Debug, PartialEq)]
pub enum RightPanelAction {}

#[derive(Clone, Debug)]
pub enum RightPanelEvent {}

pub struct RightPanelView;

impl RightPanelView {
    #[allow(unused_variables)]
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        Self
    }
}

impl Entity for RightPanelView {
    type Event = RightPanelEvent;
}

impl View for RightPanelView {
    fn ui_name() -> &'static str {
        "RightPanelView"
    }

    #[allow(unused_variables)]
    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        Empty::new().finish()
    }
}

impl TypedActionView for RightPanelView {
    type Action = RightPanelAction;

    #[allow(unused_variables)]
    fn handle_action(&mut self, action: &RightPanelAction, ctx: &mut ViewContext<Self>) {
        match *action {}
    }
}
