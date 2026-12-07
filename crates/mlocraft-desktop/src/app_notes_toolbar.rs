use super::*;

impl DesktopApp {
    pub(super) fn render_notes_toolbar(&mut self, ui: &mut egui::Ui, task_id: Option<TaskId>) {
        let enabled = task_id.is_some() && self.save_enabled;
        let notes_edit_id = task_id.map(|id| egui::Id::new(("task_notes_edit", id.0)));
        ui.add_enabled_ui(enabled, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // --- 1. Text style dropdown button ---
                let (style_rect, style_resp) =
                    ui.allocate_exact_size(egui::vec2(86.0, 22.0), egui::Sense::click());
                if style_resp.hovered() && enabled {
                    ui.painter().rect_filled(
                        style_rect,
                        egui::CornerRadius::same(2),
                        ui.visuals().widgets.hovered.bg_fill,
                    );
                }
                let fg = if enabled {
                    ui.visuals().text_color()
                } else {
                    ui.visuals().weak_text_color()
                };
                ui.painter().text(
                    egui::pos2(style_rect.left() + 4.0, style_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Text style",
                    egui::FontId::proportional(11.5),
                    fg,
                );
                // Dropdown triangle
                let ac = egui::pos2(style_rect.right() - 8.0, style_rect.center().y + 1.0);
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(ac.x - 3.0, ac.y - 2.0),
                        egui::pos2(ac.x + 3.0, ac.y - 2.0),
                        egui::pos2(ac.x, ac.y + 2.0),
                    ],
                    fg,
                    egui::Stroke::NONE,
                ));

                if let (Some(id), Some(edit_id)) = (task_id, notes_edit_id) {
                    egui::Popup::menu(&style_resp)
                        .id(ui.make_persistent_id(("notes_style_popup", id.0)))
                        .width(170.0)
                        .show(|ui| {
                            let mut action_chosen = None;
                            if ui
                                .button(egui::RichText::new("Normal").size(12.0))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Normal);
                            }
                            if ui
                                .button(egui::RichText::new("Heading 1").strong().size(15.0))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Heading(1));
                            }
                            if ui
                                .button(egui::RichText::new("Heading 2").strong().size(14.0))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Heading(2));
                            }
                            if ui
                                .button(egui::RichText::new("Heading 3").strong().size(13.0))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Heading(3));
                            }
                            if ui
                                .button(egui::RichText::new("Heading 4").strong().size(12.0))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Heading(4));
                            }
                            if ui
                                .button(egui::RichText::new("Heading 5").strong().size(11.5))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Heading(5));
                            }
                            if ui
                                .button(egui::RichText::new("Heading 6").strong().size(11.0))
                                .clicked()
                            {
                                action_chosen = Some(NotesFormatAction::Heading(6));
                            }
                            ui.separator();
                            if ui.button("Quote (> )").clicked() {
                                action_chosen = Some(NotesFormatAction::Quote);
                            }
                            if ui.button("Code block (```)").clicked() {
                                action_chosen = Some(NotesFormatAction::CodeBlock);
                            }

                            if let Some(act) = action_chosen {
                                self.apply_notes_format_action(ui.ctx(), id, edit_id, act);
                                ui.close();
                            }
                        });
                }

                // --- 2. Bold button (B) ---
                let (b_rect, b_resp) =
                    ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                if b_resp.hovered() && enabled {
                    ui.painter().rect_filled(
                        b_rect,
                        egui::CornerRadius::same(2),
                        ui.visuals().widgets.hovered.bg_fill,
                    );
                }
                ui.painter().text(
                    b_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "B",
                    egui::FontId::proportional(13.0),
                    fg,
                );
                if b_resp.on_hover_text("Bold").clicked() {
                    if let (Some(id), Some(edit_id)) = (task_id, notes_edit_id) {
                        self.apply_notes_format_action(
                            ui.ctx(),
                            id,
                            edit_id,
                            NotesFormatAction::Bold,
                        );
                    }
                }

                // --- 3. Italic button (I) with crossbars ---
                let (i_rect, i_resp) =
                    ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                if i_resp.hovered() && enabled {
                    ui.painter().rect_filled(
                        i_rect,
                        egui::CornerRadius::same(2),
                        ui.visuals().widgets.hovered.bg_fill,
                    );
                }
                let i_stroke = egui::Stroke::new(1.6_f32, fg);
                let cx = i_rect.center().x;
                let cy = i_rect.center().y;
                ui.painter().line_segment(
                    [
                        egui::pos2(cx - 2.5, cy - 6.0),
                        egui::pos2(cx + 4.5, cy - 6.0),
                    ],
                    i_stroke,
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(cx - 4.5, cy + 6.0),
                        egui::pos2(cx + 2.5, cy + 6.0),
                    ],
                    i_stroke,
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(cx + 1.2, cy - 6.0),
                        egui::pos2(cx - 1.2, cy + 6.0),
                    ],
                    i_stroke,
                );
                if i_resp.on_hover_text("Italic").clicked() {
                    if let (Some(id), Some(edit_id)) = (task_id, notes_edit_id) {
                        self.apply_notes_format_action(
                            ui.ctx(),
                            id,
                            edit_id,
                            NotesFormatAction::Italic,
                        );
                    }
                }

                // --- 4. Highlight / Underline button (A with green underline) ---
                let (a_rect, a_resp) =
                    ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                if a_resp.hovered() && enabled {
                    ui.painter().rect_filled(
                        a_rect,
                        egui::CornerRadius::same(2),
                        ui.visuals().widgets.hovered.bg_fill,
                    );
                }
                ui.painter().text(
                    egui::pos2(a_rect.center().x, a_rect.center().y - 2.0),
                    egui::Align2::CENTER_CENTER,
                    "A",
                    egui::FontId::proportional(12.5),
                    fg,
                );
                let lime = if enabled {
                    egui::Color32::from_rgb(118, 198, 110)
                } else {
                    egui::Color32::from_rgb(118, 198, 110).gamma_multiply(0.4)
                };
                ui.painter().rect_filled(
                    egui::Rect::from_center_size(
                        egui::pos2(a_rect.center().x, a_rect.center().y + 6.5),
                        egui::vec2(12.0, 2.0),
                    ),
                    egui::CornerRadius::ZERO,
                    lime,
                );
                if a_resp.on_hover_text("Highlight / Underline").clicked() {
                    if let (Some(id), Some(edit_id)) = (task_id, notes_edit_id) {
                        self.apply_notes_format_action(
                            ui.ctx(),
                            id,
                            edit_id,
                            NotesFormatAction::Highlight,
                        );
                    }
                }

                // --- 5. Bullet list button ---
                if icon_button(ui, enabled, NavIcon::BulletList, "Bullet list") {
                    if let (Some(id), Some(edit_id)) = (task_id, notes_edit_id) {
                        self.apply_notes_format_action(
                            ui.ctx(),
                            id,
                            edit_id,
                            NotesFormatAction::BulletList,
                        );
                    }
                }

                // --- 6. Link button (Interlocking chain link) ---
                if icon_button(ui, enabled, NavIcon::Link, "Insert link (Web or Task)")
                    && task_id.is_some()
                {
                    if let Some([s, e]) = self.notes_selection {
                        if s < e {
                            let chars: Vec<char> = self.notes_draft.chars().collect();
                            if e <= chars.len() {
                                self.insert_link_search = chars[s..e].iter().collect();
                            }
                        }
                    }
                    self.show_insert_task_link_modal = true;
                }

                // --- 7. Image button (Rectangle frame + sun on right + mountains) ---
                if icon_button(ui, enabled, NavIcon::Image, "Insert markdown image") {
                    if let (Some(id), Some(edit_id)) = (task_id, notes_edit_id) {
                        let sel = self.get_active_notes_selection(ui.ctx(), edit_id);
                        let chars: Vec<char> = self.notes_draft.chars().collect();
                        let [s, e] = sel;
                        if s < e && e <= chars.len() {
                            let alt: String = chars[s..e].iter().collect();
                            let img_str = format!("![{alt}](url)");
                            let mut res: String = chars[..s].iter().collect();
                            res.push_str(&img_str);
                            res.extend(chars[e..].iter());
                            self.notes_draft = res;
                            let new_cursor = s + img_str.chars().count();
                            self.notes_selection = Some([new_cursor, new_cursor]);
                        } else {
                            let s_clamped = s.min(chars.len());
                            let mut res: String = chars[..s_clamped].iter().collect();
                            res.push_str("![image](url)");
                            res.extend(chars[s_clamped..].iter());
                            self.notes_draft = res;
                            let new_sel = [s_clamped + 2, s_clamped + 7];
                            self.notes_selection = Some(new_sel);
                        }
                        let _ = self.workspace.set_notes(id, self.notes_draft.clone());
                        self.mark_dirty();
                        self.update_notes_edit_cursor(ui.ctx(), edit_id);
                    }
                }
            });
        });
    }
}
