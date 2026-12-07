use super::*;

impl DesktopApp {
    pub(super) fn nav(&mut self, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();
        let header_bg = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(214, 220, 228),
            AppTheme::Dark => egui::Color32::from_rgb(54, 63, 73),
        };
        let header_fg = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(30, 41, 59),
            AppTheme::Dark => egui::Color32::from_rgb(196, 204, 212),
        };
        let header_icon_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(90, 102, 118),
            AppTheme::Dark => egui::Color32::from_rgb(138, 146, 156),
        };

        if self.sidebar_filter_open {
            self.render_sidebar_filter_pane(ui, today, header_bg, header_fg, header_icon_color);
            return;
        }

        // Default `Views` mode when `self.sidebar_filter_open == false`
        egui::Frame::new()
            .fill(header_bg)
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Views")
                            .size(15.5)
                            .strong()
                            .color(header_fg),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        // Pane toggle button [⬆] on the right of Views header
                        let (pane_rect, pane_resp) =
                            ui.allocate_exact_size(egui::vec2(18.0, 20.0), egui::Sense::click());
                        ui.painter().rect_stroke(
                            pane_rect,
                            egui::CornerRadius::same(1),
                            egui::Stroke::new(1.2_f32, header_fg.gamma_multiply(0.75)),
                            egui::StrokeKind::Inside,
                        );
                        paint_nav_icon(
                            ui.painter(),
                            pane_rect.shrink(2.0),
                            NavIcon::PaneToggleUp,
                            header_icon_color,
                        );
                        if pane_resp
                            .on_hover_text("Collapse Views & open Filter accordion")
                            .clicked()
                        {
                            self.sidebar_filter_open = true;
                        }

                        // Manage Views button `⚙ ▾`
                        let (gear_rect, gear_resp) =
                            ui.allocate_exact_size(egui::vec2(24.0, 18.0), egui::Sense::click());
                        let cog_rect = egui::Rect::from_min_size(
                            egui::pos2(gear_rect.left() + 1.0, gear_rect.top() + 3.0),
                            egui::vec2(12.0, 12.0),
                        );
                        paint_nav_icon(ui.painter(), cog_rect, NavIcon::Gear, header_icon_color);
                        let tri_cx = gear_rect.right() - 5.0;
                        let tri_cy = gear_rect.center().y + 1.0;
                        ui.painter().add(egui::Shape::convex_polygon(
                            vec![
                                egui::pos2(tri_cx - 3.0, tri_cy - 1.5),
                                egui::pos2(tri_cx + 3.0, tri_cy - 1.5),
                                egui::pos2(tri_cx, tri_cy + 2.0),
                            ],
                            header_icon_color,
                            egui::Stroke::NONE,
                        ));
                        if gear_resp.on_hover_text("Manage Views...").clicked() {
                            self.show_manage_views = true;
                        }
                    });
                });
            });

        let scroll_height = (ui.available_height() - 25.0).max(80.0);

        egui::ScrollArea::vertical()
            .max_height(scroll_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add_space(4.0);

                self.render_sidebar_item(
                    ui,
                    View::Inbox,
                    NavIcon::Inbox,
                    "Inbox",
                    Some(self.inbox_badge()),
                );
                self.render_sidebar_item(
                    ui,
                    View::Starred,
                    NavIcon::Star,
                    "Starred",
                    Some(self.starred_badge()),
                );

                ui.add_space(6.0);
                let is_outline_group = matches!(
                    self.view,
                    View::Outline | View::Projects | View::Goals | View::Review
                );
                if self.render_sidebar_section(
                    ui,
                    "outline",
                    "Outline",
                    View::Outline,
                    is_outline_group,
                ) {
                    self.render_sidebar_item(
                        ui,
                        View::Outline,
                        NavIcon::Outline,
                        "All tasks",
                        Some(self.outline_badge()),
                    );
                    self.render_sidebar_item(
                        ui,
                        View::Projects,
                        NavIcon::Projects,
                        "Projects",
                        Some(self.projects_badge()),
                    );
                    self.render_sidebar_item(
                        ui,
                        View::Goals,
                        NavIcon::Goals,
                        "Goals",
                        Some(self.goals_badge()),
                    );
                    self.render_sidebar_item(
                        ui,
                        View::Review,
                        NavIcon::Review,
                        "Review",
                        Some(self.review_badge(today)),
                    );
                }

                ui.add_space(6.0);
                let is_todo_group = matches!(
                    self.view,
                    View::Actions
                        | View::ActionsByContext
                        | View::ActionsByProject
                        | View::DueSoon
                        | View::MissedReminders
                );
                if self.render_sidebar_section(ui, "todo", "To-Do", View::Actions, is_todo_group) {
                    self.render_sidebar_item(
                        ui,
                        View::Actions,
                        NavIcon::Actions,
                        "Active Actions",
                        Some(self.actions_badge(today)),
                    );
                    self.render_sidebar_item(
                        ui,
                        View::ActionsByContext,
                        NavIcon::ContextGroup,
                        "Active by Context",
                        None,
                    );
                    self.render_sidebar_item(
                        ui,
                        View::ActionsByProject,
                        NavIcon::ProjectGroup,
                        "Active by Project",
                        None,
                    );
                    let due_7_count = due_soon_ids(&self.workspace, today).len();
                    self.render_sidebar_item(
                        ui,
                        View::DueSoon,
                        NavIcon::Calendar,
                        "Due Next 7 days",
                        Some(due_7_count.to_string()),
                    );
                    let missed = self
                        .workspace
                        .missed_reminders(Local::now().naive_local())
                        .len();
                    self.render_sidebar_item(
                        ui,
                        View::MissedReminders,
                        NavIcon::Reminder,
                        "Missed Reminders",
                        (missed > 0).then(|| missed.to_string()),
                    );
                }

                ui.add_space(6.0);
                let is_recent_group =
                    matches!(self.view, View::CompletedRecently | View::ModifiedRecently);
                if self.render_sidebar_section(
                    ui,
                    "recent",
                    "Recent",
                    View::ModifiedRecently,
                    is_recent_group,
                ) {
                    self.render_sidebar_item(
                        ui,
                        View::CompletedRecently,
                        NavIcon::Completed,
                        "Completed Recently",
                        None,
                    );
                    self.render_sidebar_item(
                        ui,
                        View::ModifiedRecently,
                        NavIcon::Modified,
                        "Modified Recently",
                        None,
                    );
                }

                let trashed_count = self.workspace.trashed_roots().len();
                if trashed_count > 0 {
                    ui.add_space(6.0);
                    self.render_sidebar_item(
                        ui,
                        View::Trash,
                        NavIcon::Trash,
                        "Trash",
                        Some(self.trash_badge()),
                    );
                }

                ui.add_space(6.0);
                let first_saved = self
                    .workspace
                    .views
                    .keys()
                    .next()
                    .copied()
                    .map_or(View::NewSaved, View::Saved);
                if self.render_sidebar_section(
                    ui,
                    "saved_views",
                    "Saved Views",
                    first_saved,
                    matches!(self.view, View::Saved(_) | View::NewSaved),
                ) {
                    let mut views_by_group: std::collections::BTreeMap<
                        Option<String>,
                        Vec<(ViewId, String, i32)>,
                    > = std::collections::BTreeMap::new();
                    for saved in self.workspace.views.values() {
                        views_by_group
                            .entry(saved.group.clone())
                            .or_default()
                            .push((saved.id, saved.name.clone(), saved.order));
                    }
                    for list in views_by_group.values_mut() {
                        list.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.1.cmp(&b.1)));
                    }
                    let mut sorted_groups: Vec<_> = views_by_group.into_iter().collect();
                    sorted_groups.sort_by(|(g1, _), (g2, _)| match (g1, g2) {
                        (None, None) => std::cmp::Ordering::Equal,
                        (None, Some(_)) => std::cmp::Ordering::Less,
                        (Some(_), None) => std::cmp::Ordering::Greater,
                        (Some(a), Some(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
                    });
                    for (group, list) in sorted_groups {
                        if let Some(ref group_name) = group {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.add_space(34.0);
                                ui.label(
                                    egui::RichText::new(group_name).strong().size(11.0).color(
                                        match self.theme {
                                            AppTheme::Light => {
                                                egui::Color32::from_rgb(100, 116, 139)
                                            }
                                            AppTheme::Dark => {
                                                egui::Color32::from_rgb(150, 160, 172)
                                            }
                                        },
                                    ),
                                );
                            });
                        }
                        for (id, name, _) in list {
                            self.render_sidebar_item(
                                ui,
                                View::Saved(id),
                                NavIcon::Saved,
                                &name,
                                None,
                            );
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.add_space(20.0);
                        if ui
                            .add_enabled(self.save_enabled, egui::Button::new("+ New view"))
                            .clicked()
                        {
                            self.new_saved_draft();
                        }
                    });
                }

                ui.add_space(6.0);
                if self.render_sidebar_section(
                    ui,
                    "tools",
                    "Tools",
                    View::QuickOutline,
                    matches!(self.view, View::QuickOutline | View::Export),
                ) {
                    self.render_sidebar_item(
                        ui,
                        View::QuickOutline,
                        NavIcon::Quick,
                        "Quick Outline",
                        None,
                    );
                    self.render_sidebar_item(
                        ui,
                        View::Export,
                        NavIcon::Export,
                        "Export / CSV",
                        None,
                    );
                }
                ui.add_space(4.0);
            });

        // Bottom collapsible `^ Filter` bar with vector-painted up-chevron (no `□` tofu glyph!)
        let (f_rect, f_resp) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
        ui.painter()
            .rect_filled(f_rect, egui::CornerRadius::ZERO, header_bg);
        let chev_c = egui::pos2(f_rect.left() + 12.0, f_rect.center().y);
        ui.painter().add(egui::Shape::line(
            vec![
                egui::pos2(chev_c.x - 4.0, chev_c.y + 2.0),
                egui::pos2(chev_c.x, chev_c.y - 2.5),
                egui::pos2(chev_c.x + 4.0, chev_c.y + 2.0),
            ],
            egui::Stroke::new(1.8_f32, header_fg),
        ));
        let active_filter_count = self.active_sidebar_filter_count();
        let filter_title = if active_filter_count > 0 {
            format!("Filter ({active_filter_count})")
        } else {
            "Filter".to_owned()
        };
        ui.painter().text(
            egui::pos2(f_rect.left() + 24.0, f_rect.center().y),
            egui::Align2::LEFT_CENTER,
            filter_title,
            egui::FontId::proportional(12.5),
            header_fg,
        );
        if f_resp.clicked() {
            self.sidebar_filter_open = true;
        }
    }
}
