use super::{SurfaceDestination, surface_unavailable_reason};

#[test]
fn agent_management_surface_reports_unavailable() {
    warpui::App::test((), |mut app| async move {
        assert_eq!(
            app.update(|ctx| {
                surface_unavailable_reason(SurfaceDestination::AgentManagement, ctx)
            }),
            Some("agent management is unavailable")
        );
    });
}
