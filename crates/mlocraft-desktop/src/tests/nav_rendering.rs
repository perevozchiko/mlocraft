use super::*;

#[test]
fn sidebar_renders_both_modes_without_changing_active_filters() {
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();
    app.view = View::Actions;
    app.sidebar_filter_show_actions = "Next Actions".to_owned();

    for filter_open in [false, true] {
        app.sidebar_filter_open = filter_open;
        let active_filters = app.active_sidebar_filter_count();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| app.nav(ui));
        });
        assert!(!output.shapes.is_empty());
        assert_eq!(app.sidebar_filter_open, filter_open);
        assert_eq!(app.view, View::Actions);
        assert_eq!(app.sidebar_filter_show_actions, "Next Actions");
        assert_eq!(app.active_sidebar_filter_count(), active_filters);
    }
}
