use super::*;

impl DesktopApp {
    pub(super) fn render_sidebar_section(
        &mut self,
        ui: &mut egui::Ui,
        group_key: &str,
        title: &str,
        default_view: View,
        is_active_group: bool,
    ) -> bool {
        let height = 30.0;
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::click(),
        );
        let is_collapsed = self.views_prefs.collapsed_groups.contains(group_key);
        let is_group_selected = self.selected_view_group.as_deref() == Some(group_key);
        let is_hovered = response.hovered();

        let header_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(71, 85, 105),
            AppTheme::Dark => egui::Color32::from_rgb(218, 224, 230),
        };
        let active_green = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(76, 140, 43),
            AppTheme::Dark => egui::Color32::from_rgb(138, 198, 142),
        };

        if is_group_selected {
            let sel_bg = match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(206, 216, 206),
                AppTheme::Dark => egui::Color32::from_rgb(66, 72, 68),
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, sel_bg);
        } else if is_hovered {
            let hover_bg = match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(220, 224, 228),
                AppTheme::Dark => egui::Color32::from_rgb(66, 68, 70),
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, hover_bg);
        }

        if is_active_group || is_group_selected {
            let bar_rect = egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height()));
            ui.painter()
                .rect_filled(bar_rect, egui::CornerRadius::ZERO, active_green);
        }

        let branch_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(120, 130, 140),
            AppTheme::Dark => egui::Color32::from_rgb(128, 132, 136),
        };
        let bx = rect.left() + 17.0;
        let by = rect.center().y + 1.0;
        if is_collapsed {
            let points = vec![
                egui::pos2(bx - 2.0, by - 4.0),
                egui::pos2(bx + 2.0, by),
                egui::pos2(bx - 2.0, by + 4.0),
            ];
            ui.painter().add(egui::Shape::line(
                points,
                egui::Stroke::new(1.5_f32, branch_color),
            ));
        } else {
            let points = vec![
                egui::pos2(bx - 3.5, by + 2.5),
                egui::pos2(bx + 2.5, by + 2.5),
                egui::pos2(bx + 2.5, by - 3.5),
            ];
            ui.painter().add(egui::Shape::line(
                points,
                egui::Stroke::new(1.5_f32, branch_color),
            ));
        }

        let text_color = if is_active_group || is_group_selected {
            active_green
        } else {
            header_color
        };
        let font = if is_active_group || is_group_selected {
            egui::FontId::proportional(13.5)
        } else {
            egui::FontId::proportional(13.0)
        };
        ui.painter().text(
            egui::pos2(rect.left() + 27.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title,
            font,
            text_color,
        );

        if response.double_clicked() {
            if is_collapsed {
                self.views_prefs.collapsed_groups.remove(group_key);
            } else {
                self.views_prefs
                    .collapsed_groups
                    .insert(group_key.to_owned());
            }
            self.profile_dirty = true;
        } else if response.clicked() {
            let clicked_arrow = response
                .interact_pointer_pos()
                .is_some_and(|p| p.x < rect.left() + 25.0);
            if clicked_arrow || is_group_selected {
                if is_collapsed {
                    self.views_prefs.collapsed_groups.remove(group_key);
                } else {
                    self.views_prefs
                        .collapsed_groups
                        .insert(group_key.to_owned());
                }
            }
            if !clicked_arrow {
                self.editing_task = None;
                self.view = default_view;
                self.selected_view_group = Some(group_key.to_owned());
            }
            self.profile_dirty = true;
        }

        !self.views_prefs.collapsed_groups.contains(group_key)
    }

    pub(super) fn render_sidebar_item(
        &mut self,
        ui: &mut egui::Ui,
        view: View,
        icon: NavIcon,
        title: &str,
        badge: Option<String>,
    ) {
        if let Some(key) = Self::view_key(view) {
            if self.views_prefs.hidden_views.contains(key) {
                return;
            }
        }
        let badge = badge.filter(|text| {
            self.views_prefs.show_counters && (!self.views_prefs.hide_if_zero || text != "0")
        });
        let is_selected = self.view == view && self.selected_view_group.is_none();
        let height = 32.0;
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::click(),
        );

        let is_hovered = response.hovered();

        if is_selected {
            let (bg, accent) = match self.theme {
                AppTheme::Light => (
                    egui::Color32::from_rgb(203, 207, 208),
                    egui::Color32::from_rgb(104, 159, 56),
                ),
                AppTheme::Dark => (
                    egui::Color32::from_rgb(145, 146, 146),
                    egui::Color32::from_rgb(96, 157, 97),
                ),
            };
            ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, bg);
            let bar_rect = egui::Rect::from_min_size(rect.min, egui::vec2(3.5, rect.height()));
            ui.painter()
                .rect_filled(bar_rect, egui::CornerRadius::ZERO, accent);
        } else if is_hovered {
            let hover_bg = match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(220, 224, 228),
                AppTheme::Dark => egui::Color32::from_rgb(68, 70, 72),
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, hover_bg);
        }

        let text_color = if is_selected {
            match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(15, 23, 42),
                AppTheme::Dark => egui::Color32::from_rgb(24, 48, 22),
            }
        } else {
            match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(51, 65, 85),
                AppTheme::Dark => egui::Color32::from_rgb(218, 224, 230),
            }
        };
        let icon_color = if is_selected {
            match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(51, 65, 85),
                AppTheme::Dark => egui::Color32::from_rgb(92, 98, 102),
            }
        } else {
            match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(100, 116, 139),
                AppTheme::Dark => egui::Color32::from_rgb(122, 128, 134),
            }
        };

        // Top-level items (Inbox, Starred, Trash) start closer to the left;
        // child items inside sections (All tasks, Projects, Goals, Review, Active Actions, etc.)
        // have extra left padding (38pt icon left edge, 66pt text start).
        let is_child_item = !matches!(view, View::Inbox | View::Starred | View::Trash);
        let (icon_cx, label_x) = if is_child_item {
            (rect.left() + 47.0, rect.left() + 65.0)
        } else {
            (rect.left() + 34.0, rect.left() + 52.0)
        };

        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(icon_cx, rect.center().y),
            egui::vec2(19.0, 19.0),
        );
        paint_nav_icon(ui.painter(), icon_rect, icon, icon_color);

        ui.painter().text(
            egui::pos2(label_x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(13.0),
            text_color,
        );

        if let Some(badge_text) = badge {
            let badge_color = if is_selected {
                text_color
            } else if matches!(
                view,
                View::Inbox | View::Outline | View::Actions | View::DueSoon
            ) {
                match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(76, 140, 43),
                    AppTheme::Dark => egui::Color32::from_rgb(116, 184, 119),
                }
            } else {
                match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(100, 116, 139),
                    AppTheme::Dark => egui::Color32::from_rgb(168, 178, 190),
                }
            };

            if view == View::Outline {
                // Outline view displays dual counters: `[✓] <completed>` and `Σ <total>`
                let completed_cnt = self
                    .workspace
                    .tasks
                    .values()
                    .filter(|t| {
                        t.deleted_at.is_none()
                            && t.status == TaskStatus::Completed
                            && (!self.views_prefs.ignore_folders || t.kind != TaskKind::Folder)
                    })
                    .count();
                let sigma_str = format!("Σ {badge_text}");
                let sigma_galley = ui.painter().layout_no_wrap(
                    sigma_str.clone(),
                    egui::FontId::proportional(11.5),
                    badge_color,
                );
                let sigma_w = sigma_galley.size().x;
                ui.painter().text(
                    egui::pos2(rect.right() - 8.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    sigma_str,
                    egui::FontId::proportional(11.5),
                    badge_color,
                );

                let comp_str = completed_cnt.to_string();
                let comp_right = rect.right() - 16.0 - sigma_w;
                let comp_galley = ui.painter().layout_no_wrap(
                    comp_str.clone(),
                    egui::FontId::proportional(11.5),
                    badge_color,
                );
                let comp_w = comp_galley.size().x;
                ui.painter().text(
                    egui::pos2(comp_right, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    comp_str,
                    egui::FontId::proportional(11.5),
                    badge_color,
                );
                let chk_rect = egui::Rect::from_center_size(
                    egui::pos2(comp_right - comp_w - 7.0, rect.center().y),
                    egui::vec2(11.0, 11.0),
                );
                paint_nav_icon(ui.painter(), chk_rect, NavIcon::Completed, badge_color);
            } else {
                ui.painter().text(
                    egui::pos2(rect.right() - 8.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    badge_text,
                    egui::FontId::proportional(11.5),
                    badge_color,
                );
            }
        } else if let View::Saved(id) = view {
            if let Some(v) = self.workspace.views.get(&id) {
                if let Some(ref hotkey) = v.hotkey {
                    ui.painter().text(
                        egui::pos2(rect.right() - 8.0, rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        hotkey,
                        egui::FontId::proportional(11.0),
                        match self.theme {
                            AppTheme::Light => egui::Color32::from_rgb(120, 130, 140),
                            AppTheme::Dark => egui::Color32::from_rgb(150, 160, 170),
                        },
                    );
                }
            }
        }

        if response.clicked() {
            self.set_view(view);
        }
    }

    pub(super) fn active_view_icon_and_title(&self) -> (NavIcon, String) {
        match self.view {
            View::Inbox => (NavIcon::Inbox, "Inbox".to_owned()),
            View::Starred => (NavIcon::Star, "Starred".to_owned()),
            View::Outline => (NavIcon::Outline, "All tasks".to_owned()),
            View::Projects => (NavIcon::Projects, "Projects".to_owned()),
            View::Goals => (NavIcon::Goals, "Goals".to_owned()),
            View::Review => (NavIcon::Review, "Review".to_owned()),
            View::Actions => (NavIcon::Actions, "Active Actions".to_owned()),
            View::ActionsByContext => (NavIcon::ContextGroup, "Active by Context".to_owned()),
            View::ActionsByProject => (NavIcon::ProjectGroup, "Active by Project".to_owned()),
            View::DueSoon => (NavIcon::Calendar, "Due Next 7 days".to_owned()),
            View::MissedReminders => (NavIcon::Reminder, "Missed Reminders".to_owned()),
            View::CompletedRecently => (NavIcon::Completed, "Completed Recently".to_owned()),
            View::ModifiedRecently => (NavIcon::Modified, "Modified Recently".to_owned()),
            View::Trash => (NavIcon::Trash, "Trash".to_owned()),
            View::QuickOutline => (NavIcon::Quick, "Quick Outline".to_owned()),
            View::Export => (NavIcon::Export, "Export / CSV".to_owned()),
            View::Search => (NavIcon::Search, "Search".to_owned()),
            View::NewSaved => (NavIcon::Saved, "New view".to_owned()),
            View::Saved(id) => (
                NavIcon::Saved,
                self.workspace
                    .views
                    .get(&id)
                    .map_or_else(|| "Saved view".to_owned(), |v| v.name.clone()),
            ),
            View::Dashboard(id) => (
                NavIcon::Dashboard,
                self.workspace
                    .dashboards
                    .get(&id)
                    .map_or_else(|| "Dashboard".to_owned(), |d| d.name.clone()),
            ),
        }
    }

    pub(super) fn active_sidebar_filter_count(&self) -> usize {
        let hierarchy_differs = if self.sidebar_filter_hierarchy_override {
            let base = match self.view {
                View::Saved(id) => self
                    .workspace
                    .views
                    .get(&id)
                    .is_some_and(|v| v.filter.hierarchy == ViewHierarchy::Tree),
                View::NewSaved => self.saved_hierarchy == ViewHierarchy::Tree,
                _ => true,
            };
            self.sidebar_filter_show_hierarchy != base
        } else if matches!(self.view, View::Saved(_) | View::NewSaved) {
            false
        } else {
            !self.sidebar_filter_show_hierarchy
        };
        usize::from(self.sidebar_filter_show_actions != "All")
            + usize::from(hierarchy_differs)
            + usize::from(self.hide_completed)
            + usize::from(!self.quick_filter_text.trim().is_empty())
            + self.sidebar_filter_contexts.len()
            + usize::from(self.sidebar_filter_context_none)
            + self.sidebar_filter_flags.len()
            + usize::from(self.sidebar_filter_flag_none)
            + usize::from(self.sidebar_filter_start_from.is_some())
            + usize::from(self.sidebar_filter_start_to.is_some())
            + usize::from(self.sidebar_filter_hide_undated)
            + usize::from(self.sidebar_filter_group_by != "(none)")
            + usize::from(self.sidebar_filter_sort_by != "Computed-Score")
            + usize::from(
                self.sidebar_filter_secondary_sort_by != "(none)"
                    && !self.sidebar_filter_secondary_sort_by.is_empty(),
            )
    }

    pub(super) fn effective_show_hierarchy(&self) -> bool {
        if self.sidebar_filter_hierarchy_override {
            return self.sidebar_filter_show_hierarchy;
        }
        if self.view == View::NewSaved {
            return self.saved_hierarchy == ViewHierarchy::Tree;
        }
        if let View::Saved(id) = self.view {
            if let Some(view) = self.workspace.views.get(&id) {
                return view.filter.hierarchy == ViewHierarchy::Tree;
            }
        }
        self.sidebar_filter_show_hierarchy
    }

    pub(super) fn effective_group_by(&self) -> &str {
        if self.view == View::NewSaved {
            return view_group_label(self.saved_group_by);
        }
        if self.sidebar_filter_group_override || self.sidebar_filter_group_by != "(none)" {
            return &self.sidebar_filter_group_by;
        }
        if let View::Saved(id) = self.view {
            if let Some(view) = self.workspace.views.get(&id) {
                return view_group_label(view.filter.group_by);
            }
        }
        "(none)"
    }

    pub(super) fn reset_sidebar_filter(&mut self) {
        self.apply_tab_filter(&TabFilter {
            open: self.sidebar_filter_open,
            ..TabFilter::default()
        });
        self.sidebar_filter_group_override = false;
        self.sidebar_filter_hierarchy_override = false;
        if let View::Saved(id) = self.view {
            if self
                .workspace
                .views
                .get(&id)
                .is_some_and(|v| v.filter.hierarchy == ViewHierarchy::Tree)
            {
                let today = Local::now().date_naive();
                if let Ok(tree) = self.workspace.query_saved_view_tree(id, today) {
                    expand_filtered_tree_ancestors(&mut self.expanded, &tree, &self.workspace);
                }
            }
        }
    }
}
