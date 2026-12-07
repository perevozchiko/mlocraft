use super::*;

impl DesktopApp {
    pub(super) fn top_bar(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();

        if self.show_workspace_tabs {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let mut switch_to = None;
                let mut close = None;
                let mut pin_change = None;

                for (index, tab) in self.tabs.iter().enumerate() {
                    let is_active = index == self.active_tab;
                    let tab_view = if is_active { self.view } else { tab.view };
                    let badge = tab
                        .show_counter
                        .then(|| self.view_badge(tab_view, today))
                        .flatten();
                    let title = badge.as_ref().map_or_else(
                        || tab.title.clone(),
                        |badge| format!("{} ({badge})", tab.title),
                    );
                    let (bg, text_color, line_color) = if is_active {
                        match self.theme {
                            AppTheme::Light => (
                                egui::Color32::from_rgb(255, 255, 255),
                                egui::Color32::from_rgb(15, 23, 42),
                                egui::Color32::from_rgb(104, 159, 56),
                            ),
                            AppTheme::Dark => (
                                egui::Color32::from_rgb(45, 48, 55),
                                egui::Color32::from_rgb(248, 250, 252),
                                egui::Color32::from_rgb(132, 204, 22),
                            ),
                        }
                    } else {
                        match self.theme {
                            AppTheme::Light => (
                                egui::Color32::from_rgb(238, 242, 246),
                                egui::Color32::from_rgb(71, 85, 105),
                                egui::Color32::TRANSPARENT,
                            ),
                            AppTheme::Dark => (
                                egui::Color32::from_rgb(30, 32, 36),
                                egui::Color32::from_rgb(148, 163, 184),
                                egui::Color32::TRANSPARENT,
                            ),
                        }
                    };

                    let tab_height = 28.0;
                    let text_size = ui
                        .painter()
                        .layout_no_wrap(title.clone(), egui::FontId::proportional(12.0), text_color)
                        .size();
                    let can_close = self.tabs.len() > 1 && !tab.pinned;
                    let tab_width = if tab.pinned {
                        badge.as_ref().map_or(38.0, |badge| {
                            38.0 + ui
                                .painter()
                                .layout_no_wrap(
                                    badge.clone(),
                                    egui::FontId::proportional(11.0),
                                    text_color,
                                )
                                .size()
                                .x
                        })
                    } else {
                        text_size.x + if can_close { 58.0 } else { 40.0 }
                    };

                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(tab_width, tab_height),
                        egui::Sense::click(),
                    );
                    let resp = resp.on_hover_text(title.clone());
                    resp.context_menu(|ui| {
                        let label = if tab.pinned {
                            "Unpin this tab"
                        } else {
                            "Pin this tab"
                        };
                        if ui.button(label).clicked() {
                            pin_change = Some((index, !tab.pinned));
                            ui.close();
                        }
                    });
                    ui.painter().rect_filled(
                        rect,
                        egui::CornerRadius {
                            nw: 4,
                            ne: 4,
                            sw: 0,
                            se: 0,
                        },
                        bg,
                    );
                    if is_active {
                        let top_line =
                            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 3.0));
                        ui.painter()
                            .rect_filled(top_line, egui::CornerRadius::same(1), line_color);
                    }
                    let icon_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.min.x + 8.0, rect.min.y + 6.0),
                        egui::vec2(16.0, 16.0),
                    );
                    let tab_icon = if matches!(
                        tab_view,
                        View::Actions | View::ActionsByContext | View::ActionsByProject
                    ) {
                        NavIcon::Actions
                    } else {
                        NavIcon::Outline
                    };
                    paint_nav_icon(ui.painter(), icon_rect, tab_icon, text_color);
                    if tab.pinned {
                        if let Some(badge) = &badge {
                            ui.painter().text(
                                egui::pos2(rect.min.x + 30.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                badge,
                                egui::FontId::proportional(11.0),
                                text_color,
                            );
                        }
                    } else {
                        let label_pos = egui::pos2(rect.min.x + 30.0, rect.min.y + 7.0);
                        ui.painter().text(
                            label_pos,
                            egui::Align2::LEFT_TOP,
                            &title,
                            egui::FontId::proportional(12.0),
                            text_color,
                        );
                    }

                    let close_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.right() - 24.0, rect.top()),
                        egui::vec2(24.0, rect.height()),
                    );
                    if can_close {
                        ui.painter().text(
                            close_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "×",
                            egui::FontId::proportional(14.0),
                            text_color,
                        );
                    }
                    if resp.clicked() {
                        if can_close
                            && resp
                                .interact_pointer_pos()
                                .is_some_and(|position| close_rect.contains(position))
                        {
                            close = Some(index);
                        } else {
                            switch_to = Some(index);
                        }
                    }
                }

                let new_tab_clicked = ui.small_button("+").on_hover_text("New tab").clicked();
                if let Some((index, pinned)) = pin_change {
                    self.set_tab_pinned(index, pinned);
                } else if new_tab_clicked {
                    self.new_tab();
                } else if let Some(index) = close {
                    self.close_tab(index);
                } else if let Some(index) = switch_to {
                    self.switch_tab(index);
                }

                // Right side of Tab bar: Search (Ctrl+F) with magnifying glass, Settings Gear, Sync icon
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let search_id = ui.make_persistent_id("top_search_box");
                    let search_edit = ui.add(
                        egui::TextEdit::singleline(&mut self.search_text)
                            .id(search_id)
                            .hint_text("Search (Ctrl+F)")
                            .desired_width(165.0),
                    );
                    if self.request_search_focus {
                        search_edit.request_focus();
                        self.request_search_focus = false;
                    }
                    if search_edit.changed() {
                        self.profile_dirty = true;
                        if !self.search_text.trim().is_empty() {
                            self.set_view(View::Search);
                        }
                    }
                    let (mag_rect, _) =
                        ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                    paint_nav_icon(
                        ui.painter(),
                        mag_rect,
                        NavIcon::Search,
                        ui.visuals().weak_text_color(),
                    );

                    if icon_button(ui, true, NavIcon::Gear, "Options...") {
                        self.show_options_modal = true;
                    }
                    if icon_button(
                        ui,
                        self.save_enabled,
                        NavIcon::Sync,
                        "Synchronize / Save & Refresh (F5)",
                    ) {
                        self.commit_undo_snapshot();
                        self.dirty = true;
                        self.persist(true);
                        self.persist_profile();
                        self.notice = Some(format!("Saved {}.", self.file_path.display()));
                    }
                });
            });

            ui.add_space(2.0);
        }

        let breadcrumb_bg = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(241, 245, 249),
            AppTheme::Dark => egui::Color32::from_rgb(43, 45, 47),
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let can_back = self.nav_history_idx > 0 && !self.nav_history.is_empty();
            let can_fwd = self.nav_history_idx + 1 < self.nav_history.len();

            for (enabled, is_left, tip) in [(can_back, true, "Back"), (can_fwd, false, "Forward")] {
                let (chev_rect, chev_resp) =
                    ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                let color = if enabled {
                    ui.visuals().text_color()
                } else {
                    ui.visuals().weak_text_color().gamma_multiply(0.55)
                };
                let c = chev_rect.center();
                let dx = if is_left { -2.5 } else { 2.5 };
                ui.painter().add(egui::Shape::line(
                    vec![
                        egui::pos2(c.x - dx, c.y - 4.5),
                        egui::pos2(c.x + dx, c.y),
                        egui::pos2(c.x - dx, c.y + 4.5),
                    ],
                    egui::Stroke::new(1.6_f32, color),
                ));
                if enabled && chev_resp.on_hover_text(tip).clicked() {
                    if is_left {
                        self.nav_back();
                    } else {
                        self.nav_forward();
                    }
                }
            }
            ui.separator();

            egui::Frame::new()
                .fill(breadcrumb_bg)
                .corner_radius(egui::CornerRadius::same(2))
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 4.0).max(80.0));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let path = self.selection_path();
                        if path.is_empty() {
                            ui.weak("");
                        } else {
                            let sep_col = ui.visuals().weak_text_color();
                            for (idx, (crumb_id, crumb_title)) in path.iter().enumerate() {
                                if idx > 0 {
                                    // Vector chevron separator instead of unsupported `▸` glyph
                                    let (sep_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(10.0, 14.0),
                                        egui::Sense::hover(),
                                    );
                                    let sc = sep_rect.center();
                                    ui.painter().add(egui::Shape::line(
                                        vec![
                                            egui::pos2(sc.x - 2.0, sc.y - 3.5),
                                            egui::pos2(sc.x + 2.0, sc.y),
                                            egui::pos2(sc.x - 2.0, sc.y + 3.5),
                                        ],
                                        egui::Stroke::new(1.3_f32, sep_col),
                                    ));
                                }
                                let text = egui::RichText::new(crumb_title).size(12.0);
                                if ui.link(text).clicked() {
                                    self.select(*crumb_id);
                                }
                            }
                        }

                        if let Some(focused) = self.focused_root {
                            ui.separator();
                            if ui.small_button("Clear focus").clicked() {
                                self.focused_root = None;
                                self.profile_dirty = true;
                            }
                            if let Some(task) = self.workspace.tasks.get(&focused) {
                                ui.small(format!("Focus: {}", task.title));
                            }
                        }
                    });
                });
        });

        ui.add_space(3.0);

        if self.show_toolbar {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // Primary `[ [+] New task   ▾ ]` split button
                let btn_bg = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(38, 128, 206),
                    AppTheme::Dark => egui::Color32::from_rgb(44, 134, 212),
                };
                let btn_hover = egui::Color32::from_rgb(56, 146, 224);
                let total_w = 126.0;
                let arrow_w = 24.0;
                let main_w = total_w - arrow_w;
                let btn_h = 26.0;

                let (new_rect, _) =
                    ui.allocate_exact_size(egui::vec2(total_w, btn_h), egui::Sense::hover());
                let main_rect = egui::Rect::from_min_size(new_rect.min, egui::vec2(main_w, btn_h));
                let arrow_rect = egui::Rect::from_min_size(
                    egui::pos2(new_rect.left() + main_w, new_rect.top()),
                    egui::vec2(arrow_w, btn_h),
                );
                let main_resp = ui.interact(
                    main_rect,
                    ui.make_persistent_id("new_task_main_btn"),
                    egui::Sense::click(),
                );
                let arrow_resp = ui.interact(
                    arrow_rect,
                    ui.make_persistent_id("new_task_arrow_btn"),
                    egui::Sense::click(),
                );

                ui.painter()
                    .rect_filled(new_rect, egui::CornerRadius::same(2), btn_bg);
                if main_resp.hovered() {
                    ui.painter()
                        .rect_filled(main_rect, egui::CornerRadius::same(2), btn_hover);
                }
                if arrow_resp.hovered() {
                    ui.painter()
                        .rect_filled(arrow_rect, egui::CornerRadius::same(2), btn_hover);
                }
                if main_resp.hovered() || arrow_resp.hovered() {
                    ui.painter().line_segment(
                        [
                            egui::pos2(arrow_rect.left(), arrow_rect.top() + 4.0),
                            egui::pos2(arrow_rect.left(), arrow_rect.bottom() - 4.0),
                        ],
                        egui::Stroke::new(
                            1.0_f32,
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 70),
                        ),
                    );
                }

                let sq_rect = egui::Rect::from_center_size(
                    egui::pos2(new_rect.left() + 16.0, new_rect.center().y),
                    egui::vec2(15.0, 15.0),
                );
                paint_nav_icon(
                    ui.painter(),
                    sq_rect,
                    NavIcon::NewTaskSquare,
                    egui::Color32::WHITE,
                );
                // Draw bold-like crisp "New task" label
                for dx in [0.0_f32, 0.45] {
                    ui.painter().text(
                        egui::pos2(new_rect.left() + 30.0 + dx, new_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        "New task",
                        egui::FontId::proportional(13.0),
                        egui::Color32::WHITE,
                    );
                }
                let tri_cx = arrow_rect.center().x;
                let tri_cy = arrow_rect.center().y + 1.0;
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(tri_cx - 3.5, tri_cy - 2.0),
                        egui::pos2(tri_cx + 3.5, tri_cy - 2.0),
                        egui::pos2(tri_cx, tri_cy + 2.5),
                    ],
                    egui::Color32::WHITE,
                    egui::Stroke::NONE,
                ));

                if main_resp.on_hover_text("Add a new task (Ins)").clicked() {
                    let parent = self.default_new_item_parent();
                    self.create_task(parent, TaskKind::Task, "New task".into());
                }

                egui::Popup::menu(&arrow_resp)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        ui.set_min_width(135.0);
                        let parent = self.default_new_item_parent();
                        if ui.selectable_label(false, "New Task").clicked() {
                            self.create_task(parent, TaskKind::Task, "New task".into());
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                self.selected.is_some(),
                                egui::Button::selectable(false, "New Subtask"),
                            )
                            .clicked()
                        {
                            if let Some(sel) = self.selected {
                                self.create_task(Some(sel), TaskKind::Task, "New subtask".into());
                            }
                            ui.close();
                        }
                        ui.separator();
                        if ui.selectable_label(false, "New Folder").clicked() {
                            self.create_task(parent, TaskKind::Folder, "New folder".into());
                            ui.close();
                        }
                        if ui.selectable_label(false, "New Project").clicked() {
                            self.create_task(parent, TaskKind::Project, "New project".into());
                            ui.close();
                        }
                    });

                let has_sel = self.selected.is_some();

                // Immediately next to New task: Add subtask (overlapping squares with +)
                if icon_button(ui, has_sel, NavIcon::Subtask, "New subtask (Ins)") {
                    if let Some(sel) = self.selected {
                        self.create_task(Some(sel), TaskKind::Task, "New subtask".into());
                    }
                }

                ui.separator();

                // Group of 3 view/tree buttons: EyeCheck (Show/Hide completed), ExpandAll, CollapseAll
                if icon_button(
                    ui,
                    true,
                    NavIcon::EyeCheck,
                    if self.hide_completed {
                        "Show completed tasks"
                    } else {
                        "Hide completed tasks"
                    },
                ) {
                    self.hide_completed = !self.hide_completed;
                }

                if icon_button(ui, true, NavIcon::ExpandAll, "Expand all") {
                    let all_parents: Vec<TaskId> = self
                        .workspace
                        .tasks
                        .values()
                        .filter(|t| !t.children.is_empty() && t.deleted_at.is_none())
                        .map(|t| t.id)
                        .collect();
                    self.expanded.extend(all_parents);
                    self.profile_dirty = true;
                }

                if icon_button(ui, true, NavIcon::CollapseAll, "Collapse all") {
                    self.expanded.clear();
                    self.profile_dirty = true;
                }

                ui.separator();

                // Group of 2 branch zoom buttons: ZoomOutBranch (Clear focus) and Focus (Zoom in)
                if icon_button(
                    ui,
                    self.focused_root.is_some(),
                    NavIcon::ZoomOutBranch,
                    "Clear focus / Show full outline",
                ) {
                    self.focused_root = None;
                    self.profile_dirty = true;
                }

                if icon_button(ui, has_sel, NavIcon::Focus, "Focus on this branch") {
                    if let Some(sel) = self.selected {
                        self.focused_root = Some(sel);
                        self.profile_dirty = true;
                    }
                }

                ui.separator();

                // Group of 4 hierarchy movement arrows: ← → ↑ ↓
                if icon_button(ui, has_sel, NavIcon::Promote, "Promote task") {
                    if let Some(sel) = self.selected {
                        if let Ok(()) = self.workspace.promote_task(sel) {
                            self.mark_dirty();
                        }
                    }
                }

                if icon_button(ui, has_sel, NavIcon::Demote, "Demote task") {
                    if let Some(sel) = self.selected {
                        if let Ok(()) = self.workspace.demote_task(sel) {
                            self.mark_dirty();
                        }
                    }
                }

                if icon_button(ui, has_sel, NavIcon::Up, "Move up") {
                    self.move_selected_sibling(-1);
                }

                if icon_button(ui, has_sel, NavIcon::Down, "Move down") {
                    self.move_selected_sibling(1);
                }

                ui.separator();

                // Red Trash button
                let has_any_sel = has_sel || !self.multi_selected.is_empty();
                if icon_button(
                    ui,
                    has_any_sel,
                    NavIcon::Trash,
                    "Delete task (Move to Trash)",
                ) {
                    if self.multi_selected.len() > 1 {
                        let sel_ids: Vec<TaskId> = self.multi_selected.iter().copied().collect();
                        let _ = self.workspace.batch_trash(&sel_ids, today);
                        self.selected = None;
                        self.multi_selected.clear();
                        self.mark_dirty();
                    } else if let Some(sel) = self.selected {
                        if let Ok(()) = self.workspace.trash_task(sel, today) {
                            self.selected = None;
                            self.multi_selected.clear();
                            self.mark_dirty();
                        }
                    }
                }

                ui.separator();

                // Custom More dropdown button with vector triangle (replaces unsupported `▾` glyph)
                let (more_rect, more_resp) =
                    ui.allocate_exact_size(egui::vec2(56.0, 24.0), egui::Sense::click());
                if more_resp.hovered() {
                    ui.painter().rect_filled(
                        more_rect,
                        egui::CornerRadius::same(3),
                        egui::Color32::from_rgba_unmultiplied(128, 128, 128, 36),
                    );
                }
                let more_col = ui.visuals().widgets.inactive.fg_stroke.color;
                ui.painter().text(
                    egui::pos2(more_rect.left() + 6.0, more_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "More",
                    egui::FontId::proportional(12.5),
                    more_col,
                );
                let m_cx = more_rect.right() - 10.0;
                let m_cy = more_rect.center().y + 1.0;
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(m_cx - 3.0, m_cy - 1.5),
                        egui::pos2(m_cx + 3.0, m_cy - 1.5),
                        egui::pos2(m_cx, m_cy + 2.0),
                    ],
                    more_col,
                    egui::Stroke::NONE,
                ));
                egui::Popup::menu(&more_resp)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        ui.set_min_width(170.0);
                        if ui
                            .add_enabled(has_sel, egui::Button::new("Duplicate task / branch"))
                            .clicked()
                        {
                            if let Some(sel) = self.selected {
                                if let Ok(new_id) = self.workspace.duplicate_task(sel) {
                                    self.select(new_id);
                                    self.mark_dirty();
                                }
                            }
                            ui.close();
                        }
                        if ui
                            .add_enabled(has_sel, egui::Button::new("Toggle Starred"))
                            .clicked()
                        {
                            if let Some(sel) = self.selected {
                                let _ = self.workspace.toggle_starred(sel);
                                self.mark_dirty();
                            }
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Manage Contexts... (F8)").clicked() {
                            self.open_manage_contexts();
                            ui.close();
                        }
                        if ui.button("Manage Flags...").clicked() {
                            self.open_manage_flags();
                            ui.close();
                        }
                        if ui.button("Manage Views...").clicked() {
                            self.show_manage_views = true;
                            ui.close();
                        }
                    });

                // Right side of Main Toolbar:
                // Pane toggles (Properties pane, Views pane), Quick inline text filter (Ctrl+L) + Funnel, Filter Gear
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if icon_button(
                        ui,
                        true,
                        NavIcon::PaneToggleRight,
                        "Toggle Properties pane (Alt+F2)",
                    ) {
                        self.show_inspector = !self.show_inspector;
                        self.profile_dirty = true;
                    }
                    if icon_button(
                        ui,
                        true,
                        NavIcon::PaneToggleLeft,
                        "Toggle Task views pane (Alt+F1)",
                    ) {
                        self.show_views_pane = !self.show_views_pane;
                        self.profile_dirty = true;
                    }
                    ui.separator();
                    if !self.quick_filter_text.is_empty()
                        && ui
                            .small_button("×")
                            .on_hover_text("Clear text filter")
                            .clicked()
                    {
                        self.quick_filter_text.clear();
                    }
                    let qf_id = ui.make_persistent_id("quick_text_filter_box");
                    let qf_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.quick_filter_text)
                            .id(qf_id)
                            .hint_text("Filter (Ctrl+L)")
                            .desired_width(120.0),
                    );
                    if self.request_quick_filter_focus {
                        qf_resp.request_focus();
                        self.request_quick_filter_focus = false;
                    }
                    if icon_button(
                        ui,
                        true,
                        NavIcon::Funnel,
                        "Show / Hide Filter panel in left sidebar",
                    ) {
                        self.show_views_pane = true;
                        self.sidebar_filter_open = !self.sidebar_filter_open;
                    }
                });
            });

            ui.add_space(4.0);
        }

        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
            self.request_search_focus = true;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::L)) {
            self.request_quick_filter_focus = true;
        }
        if ctx.input(|i| {
            i.modifiers.command
                && !i.modifiers.shift
                && !i.modifiers.alt
                && i.key_pressed(egui::Key::P)
        }) {
            self.open_report_dialog(None);
        }
        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::F1)) {
            self.show_views_pane = !self.show_views_pane;
            self.profile_dirty = true;
        }
        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::F2)) {
            self.show_inspector = !self.show_inspector;
            self.profile_dirty = true;
        }
        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Q)) {
            self.show_inspector = true;
            self.inspector_edit_mode = !self.inspector_edit_mode;
            self.profile_dirty = true;
        }
        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Num1)) {
            self.show_inspector = true;
            self.inspector_edit_mode = true;
            self.profile_dirty = true;
        }

        if !ctx.wants_keyboard_input() {
            let num_keys = [
                (egui::Key::Num0, 0),
                (egui::Key::Num1, 1),
                (egui::Key::Num2, 2),
                (egui::Key::Num3, 3),
                (egui::Key::Num4, 4),
                (egui::Key::Num5, 5),
                (egui::Key::Num6, 6),
                (egui::Key::Num7, 7),
                (egui::Key::Num8, 8),
                (egui::Key::Num9, 9),
            ];
            for (key, slot) in num_keys {
                if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(key)) {
                    self.set_bookmark(slot);
                } else if ctx.input(|i| {
                    i.modifiers.command
                        && !i.modifiers.shift
                        && !i.modifiers.alt
                        && i.key_pressed(key)
                }) {
                    self.jump_to_bookmark(slot);
                }
            }
            if ctx.input(|i| {
                i.modifiers.command
                    && !i.modifiers.shift
                    && !i.modifiers.alt
                    && i.key_pressed(egui::Key::Period)
            }) {
                self.jump_next_bookmark();
            }
            if ctx.input(|i| {
                i.modifiers.command
                    && !i.modifiers.shift
                    && !i.modifiers.alt
                    && i.key_pressed(egui::Key::Comma)
            }) {
                self.jump_prev_bookmark();
            }
            if ctx.input(|i| {
                i.modifiers.command && i.modifiers.alt && i.key_pressed(egui::Key::Period)
            }) {
                self.show_bookmarks_window = true;
            }
            for (key, num) in [
                (egui::Key::Num1, 1),
                (egui::Key::Num2, 2),
                (egui::Key::Num3, 3),
                (egui::Key::Num4, 4),
                (egui::Key::Num5, 5),
                (egui::Key::Num6, 6),
                (egui::Key::Num7, 7),
                (egui::Key::Num8, 8),
                (egui::Key::Num9, 9),
            ] {
                if ctx.input(|i| {
                    (i.modifiers.command && i.modifiers.alt && i.key_pressed(key))
                        || (i.modifiers.ctrl && i.modifiers.alt && i.key_pressed(key))
                }) {
                    let num_str = num.to_string();
                    let target_view = self.workspace.views.iter().find_map(|(id, v)| {
                        if let Some(ref hk) = v.hotkey {
                            let hk_trim = hk.trim();
                            if hk_trim == num_str
                                || hk_trim.ends_with(&num_str)
                                || hk_trim.eq_ignore_ascii_case(&format!("Alt+{num}"))
                                || hk_trim.eq_ignore_ascii_case(&format!("Ctrl+Alt+{num}"))
                            {
                                return Some(*id);
                            }
                        }
                        None
                    });
                    if let Some(target_id) = target_view {
                        self.set_view(View::Saved(target_id));
                    }
                }
            }

            let ctrl_or_cmd = ctx.input(|i| i.modifiers.command || i.modifiers.ctrl);
            if ctrl_or_cmd && ctx.input(|i| i.key_pressed(egui::Key::A)) {
                let vis = self.cached_visible_ids.clone();
                self.select_all_visible(&vis);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && self.multi_selected.len() > 1 {
                self.clear_multi_selection();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
                let today = Local::now().date_naive();
                if self.multi_selected.len() > 1 {
                    let sel_ids: Vec<TaskId> = self.multi_selected.iter().copied().collect();
                    let _ = self.workspace.batch_trash(&sel_ids, today);
                    self.selected = None;
                    self.multi_selected.clear();
                    self.mark_dirty();
                } else if let Some(sel) = self.selected {
                    if self.workspace.trash_task(sel, today).is_ok() {
                        self.selected = None;
                        self.multi_selected.clear();
                        self.mark_dirty();
                    }
                }
            }
        }
    }

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();
        let total = self
            .workspace
            .tasks
            .values()
            .filter(|t| t.deleted_at.is_none())
            .count();
        let completed = self
            .workspace
            .tasks
            .values()
            .filter(|t| t.status == TaskStatus::Completed && t.deleted_at.is_none())
            .count();
        let started = self
            .workspace
            .tasks
            .values()
            .filter(|t| {
                t.status == TaskStatus::Active
                    && t.dates.start.is_some_and(|s| s <= today)
                    && t.deleted_at.is_none()
            })
            .count();
        let overdue = self
            .workspace
            .tasks
            .values()
            .filter(|t| {
                t.status == TaskStatus::Active
                    && t.dates.due.is_some_and(|d| d < today)
                    && t.deleted_at.is_none()
            })
            .count();
        let reviews = self.workspace.pending_reviews(today).len();
        let trashed = self.workspace.trashed_roots().len();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.small(format!("All: {total}"));
            ui.weak("|");
            ui.small(format!("Completed: {completed}"));
            ui.weak("|");
            ui.small(format!("Started: {started}"));
            ui.weak("|");
            if overdue > 0 {
                ui.colored_label(
                    egui::Color32::from_rgb(220, 38, 38),
                    format!("Overdue: {overdue}"),
                );
            } else {
                ui.small(format!("Overdue: {overdue}"));
            }
            if reviews > 0 {
                ui.weak("|");
                ui.small(format!("Review: {reviews}"));
            }
            if trashed > 0 {
                ui.weak("|");
                ui.small(format!("Trash: {trashed}"));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let name = match self.theme {
                    AppTheme::Light => "Light",
                    AppTheme::Dark => "Dark",
                };
                if ui.small_button(name).clicked() {
                    self.theme = match self.theme {
                        AppTheme::Light => AppTheme::Dark,
                        AppTheme::Dark => AppTheme::Light,
                    };
                    self.profile_dirty = true;
                }
                ui.weak("|");
                ui.small(format!(
                    "File: {}",
                    self.file_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ));
            });
        });
    }
}
