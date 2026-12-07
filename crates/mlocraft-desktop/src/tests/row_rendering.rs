use super::*;

#[test]
fn task_row_renders_descendants_only_when_expanded_or_in_review() {
    let mut app = DesktopApp::new();
    let parent = app
        .workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let child = app
        .workspace
        .create_task(Some(parent), TaskKind::Task, "Action")
        .unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
    let ctx = egui::Context::default();

    let render = |app: &mut DesktopApp| {
        app.cached_visible_ids.clear();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                app.render_task_row(ui, parent, 0, true, today, None);
            });
        });
        app.cached_visible_ids.clone()
    };

    assert_eq!(render(&mut app), vec![parent]);
    app.expanded.insert(parent);
    assert_eq!(render(&mut app), vec![parent, child]);
    app.expanded.remove(&parent);
    app.view = View::Review;
    assert_eq!(render(&mut app), vec![parent, child]);
}

#[test]
fn completed_row_visibility_respects_completed_view() {
    let mut app = DesktopApp::new();
    let task = app
        .workspace
        .create_task(None, TaskKind::Task, "Finished")
        .unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
    app.workspace
        .set_status_at(task, TaskStatus::Completed, today)
        .unwrap();
    app.hide_completed = true;
    let ctx = egui::Context::default();

    let render_height = |app: &mut DesktopApp| {
        let mut height = 0.0;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let top = ui.next_widget_position().y;
                app.render_task_row(ui, task, 0, false, today, None);
                height = ui.next_widget_position().y - top;
            });
        });
        height
    };

    assert_eq!(render_height(&mut app), 0.0);
    app.view = View::CompletedRecently;
    assert!(render_height(&mut app) > 0.0);
}

#[test]
fn action_row_uses_project_prefix_only_for_project_children() {
    let mut app = DesktopApp::new();
    let project = app
        .workspace
        .create_task(None, TaskKind::Project, "Launch")
        .unwrap();
    let project_action = app
        .workspace
        .create_task(Some(project), TaskKind::Task, "Ship")
        .unwrap();
    let standalone = app
        .workspace
        .create_task(None, TaskKind::Task, "Call")
        .unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();

    app.view = View::Actions;
    assert_eq!(
        app.task_row_data(project_action, today, None)
            .unwrap()
            .display_title,
        "[Prj:Launch] - Ship"
    );
    assert_eq!(
        app.task_row_data(standalone, today, None)
            .unwrap()
            .display_title,
        "Call"
    );
    app.view = View::Outline;
    assert_eq!(
        app.task_row_data(project_action, today, None)
            .unwrap()
            .display_title,
        "Ship"
    );
}
