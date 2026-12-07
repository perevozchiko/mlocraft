use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NavIcon {
    Inbox,
    Star,
    Outline,
    Projects,
    Goals,
    Review,
    Actions,
    Trash,
    Saved,
    Quick,
    Export,
    Notes,
    Recurrence,
    Link,
    NewTaskSquare,
    Subtask,
    EyeCheck,
    ExpandAll,
    CollapseAll,
    ZoomOutBranch,
    Focus,
    Promote,
    Demote,
    Up,
    Down,
    ContextGroup,
    ProjectGroup,
    Calendar,
    Completed,
    Reminder,
    Modified,
    Gear,
    PaneToggleUp,
    PaneToggleDown,
    PaneToggleLeft,
    PaneToggleRight,
    Sync,
    Search,
    Funnel,
    InspectorPropsTab,
    InspectorNotesTab,
    BulletList,
    Image,
    Dashboard,
}

pub(super) fn paint_nav_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    icon: NavIcon,
    color: egui::Color32,
) {
    let p = |x: f32, y: f32| {
        egui::pos2(
            rect.left() + x * rect.width(),
            rect.top() + y * rect.height(),
        )
    };
    let stroke = egui::Stroke::new(1.4_f32, color);
    let thin_stroke = egui::Stroke::new(1.15_f32, color);
    let line = |points: &[(f32, f32)], closed: bool| {
        let points: Vec<_> = points.iter().map(|&(x, y)| p(x, y)).collect();
        if closed {
            painter.add(egui::Shape::closed_line(points, stroke));
        } else {
            painter.add(egui::Shape::line(points, stroke));
        }
    };
    let thin_line = |points: &[(f32, f32)], closed: bool| {
        let points: Vec<_> = points.iter().map(|&(x, y)| p(x, y)).collect();
        if closed {
            painter.add(egui::Shape::closed_line(points, thin_stroke));
        } else {
            painter.add(egui::Shape::line(points, thin_stroke));
        }
    };
    match icon {
        NavIcon::Inbox => {
            // Clean inbox tray with front cutout and receiving arrow
            line(
                &[(0.14, 0.36), (0.14, 0.82), (0.86, 0.82), (0.86, 0.36)],
                false,
            );
            line(
                &[
                    (0.14, 0.60),
                    (0.34, 0.60),
                    (0.40, 0.70),
                    (0.60, 0.70),
                    (0.66, 0.60),
                    (0.86, 0.60),
                ],
                false,
            );
            // Downward arrow into tray
            line(&[(0.50, 0.16), (0.50, 0.50)], false);
            line(&[(0.36, 0.36), (0.50, 0.50), (0.64, 0.36)], false);
        }
        NavIcon::Star => {
            let points: Vec<_> = (0..10)
                .map(|n| {
                    let angle =
                        -std::f32::consts::FRAC_PI_2 + n as f32 * std::f32::consts::PI / 5.0;
                    let radius = if n % 2 == 0 { 0.45 } else { 0.20 };
                    p(0.5 + angle.cos() * radius, 0.52 + angle.sin() * radius)
                })
                .collect();
            painter.add(egui::Shape::closed_line(points, stroke));
        }
        NavIcon::Outline => {
            // Outliner hierarchy: root node and branching indented child levels
            painter.circle_filled(p(0.18, 0.24), rect.width() * 0.055, color);
            line(&[(0.32, 0.24), (0.84, 0.24)], false);
            // Tree stem
            thin_line(&[(0.18, 0.32), (0.18, 0.78)], false);
            // Branch 1
            thin_line(&[(0.18, 0.50), (0.34, 0.50)], false);
            painter.circle_filled(p(0.40, 0.50), rect.width() * 0.045, color);
            line(&[(0.50, 0.50), (0.84, 0.50)], false);
            // Branch 2
            thin_line(&[(0.18, 0.78), (0.34, 0.78)], false);
            painter.circle_filled(p(0.40, 0.78), rect.width() * 0.045, color);
            line(&[(0.50, 0.78), (0.74, 0.78)], false);
        }
        NavIcon::Actions => {
            // Next Action indicator: dynamic action lightning bolt
            let pts = [
                (0.56, 0.12),
                (0.28, 0.52),
                (0.50, 0.52),
                (0.44, 0.88),
                (0.74, 0.46),
                (0.52, 0.46),
            ];
            line(&pts, true);
        }
        NavIcon::Projects => {
            // Project folder with embedded milestone progress tracker
            line(
                &[
                    (0.14, 0.26),
                    (0.40, 0.26),
                    (0.48, 0.36),
                    (0.86, 0.36),
                    (0.86, 0.80),
                    (0.14, 0.80),
                ],
                true,
            );
            // Milestone line inside project folder
            thin_line(&[(0.26, 0.60), (0.74, 0.60)], false);
            painter.circle_filled(p(0.38, 0.60), rect.width() * 0.05, color);
            painter.circle_filled(p(0.62, 0.60), rect.width() * 0.05, color);
        }
        NavIcon::Goals => {
            painter.circle_stroke(p(0.5, 0.5), rect.width() * 0.42, stroke);
            painter.circle_stroke(p(0.5, 0.5), rect.width() * 0.23, stroke);
            painter.circle_filled(p(0.5, 0.5), rect.width() * 0.07, color);
        }
        NavIcon::Review => {
            // Periodic review cycle: circular evaluation arrow with verified audit mark
            let mut arc = Vec::new();
            for i in 0..=14 {
                let a = -2.3 + (i as f32 / 14.0) * 4.9;
                arc.push((0.50 + a.cos() * 0.35, 0.52 + a.sin() * 0.35));
            }
            line(&arc, false);
            // Cycle arrow head at top-right
            line(&[(0.78, 0.38), (0.83, 0.23), (0.68, 0.21)], false);
            // Central audit checkmark
            line(&[(0.36, 0.52), (0.47, 0.63), (0.65, 0.43)], false);
        }
        NavIcon::Trash => {
            // Clean wastebasket with handle, lid and tapered body
            line(&[(0.18, 0.28), (0.82, 0.28)], false);
            line(
                &[(0.40, 0.28), (0.40, 0.18), (0.60, 0.18), (0.60, 0.28)],
                false,
            );
            line(
                &[(0.26, 0.28), (0.30, 0.84), (0.70, 0.84), (0.74, 0.28)],
                true,
            );
            thin_line(&[(0.42, 0.40), (0.42, 0.74)], false);
            thin_line(&[(0.58, 0.40), (0.58, 0.74)], false);
        }
        NavIcon::Saved => {
            line(
                &[
                    (0.24, 0.12),
                    (0.76, 0.12),
                    (0.76, 0.88),
                    (0.50, 0.69),
                    (0.24, 0.88),
                ],
                true,
            );
        }
        NavIcon::Quick => {
            for y in [0.24, 0.48, 0.72] {
                line(&[(0.20, y), (0.80, y)], false);
            }
        }
        NavIcon::Export => {
            line(
                &[(0.18, 0.62), (0.18, 0.84), (0.82, 0.84), (0.82, 0.62)],
                false,
            );
            line(&[(0.50, 0.16), (0.50, 0.67)], false);
            line(&[(0.32, 0.50), (0.50, 0.68), (0.68, 0.50)], false);
        }
        NavIcon::Notes => {
            line(
                &[
                    (0.20, 0.12),
                    (0.65, 0.12),
                    (0.82, 0.30),
                    (0.82, 0.88),
                    (0.20, 0.88),
                ],
                true,
            );
            line(&[(0.64, 0.12), (0.64, 0.32), (0.82, 0.32)], false);
        }
        NavIcon::Recurrence => {
            painter.circle_stroke(p(0.50, 0.50), rect.width() * 0.30, stroke);
            line(&[(0.68, 0.20), (0.82, 0.24), (0.76, 0.39)], false);
        }
        NavIcon::Link => {
            line(
                &[
                    (0.42, 0.40),
                    (0.60, 0.22),
                    (0.74, 0.22),
                    (0.80, 0.28),
                    (0.80, 0.42),
                    (0.62, 0.60),
                ],
                false,
            );
            line(
                &[
                    (0.58, 0.60),
                    (0.40, 0.78),
                    (0.26, 0.78),
                    (0.20, 0.72),
                    (0.20, 0.58),
                    (0.38, 0.40),
                ],
                false,
            );
            line(&[(0.34, 0.66), (0.66, 0.34)], false);
        }
        NavIcon::NewTaskSquare => {
            line(
                &[(0.12, 0.12), (0.88, 0.12), (0.88, 0.88), (0.12, 0.88)],
                true,
            );
            line(&[(0.50, 0.28), (0.50, 0.72)], false);
            line(&[(0.28, 0.50), (0.72, 0.50)], false);
        }
        NavIcon::Subtask => {
            // Child subtask: parent line branching down to indented child with plus
            line(&[(0.18, 0.20), (0.46, 0.20)], false);
            line(&[(0.26, 0.20), (0.26, 0.64), (0.42, 0.64)], false);
            line(
                &[(0.44, 0.44), (0.84, 0.44), (0.84, 0.84), (0.44, 0.84)],
                true,
            );
            thin_line(&[(0.64, 0.54), (0.64, 0.74)], false);
            thin_line(&[(0.54, 0.64), (0.74, 0.64)], false);
        }
        NavIcon::EyeCheck => {
            // Clean eye visibility outline with pupil
            let upper = [
                (0.10, 0.50),
                (0.30, 0.26),
                (0.50, 0.20),
                (0.70, 0.26),
                (0.90, 0.50),
            ];
            let lower = [
                (0.10, 0.50),
                (0.30, 0.74),
                (0.50, 0.80),
                (0.70, 0.74),
                (0.90, 0.50),
            ];
            line(&upper, false);
            line(&lower, false);
            painter.circle_filled(p(0.50, 0.50), rect.width() * 0.14, color);
        }
        NavIcon::ExpandAll => {
            // Double outward expanding chevrons
            line(&[(0.24, 0.40), (0.50, 0.16), (0.76, 0.40)], false);
            line(&[(0.24, 0.60), (0.50, 0.84), (0.76, 0.60)], false);
        }
        NavIcon::CollapseAll => {
            // Double inward collapsing chevrons
            line(&[(0.24, 0.24), (0.50, 0.48), (0.76, 0.24)], false);
            line(&[(0.24, 0.76), (0.50, 0.52), (0.76, 0.76)], false);
        }
        NavIcon::ZoomOutBranch => {
            // Outward expanding zoom / reset focus frame
            line(
                &[(0.34, 0.34), (0.66, 0.34), (0.66, 0.66), (0.34, 0.66)],
                true,
            );
            line(&[(0.28, 0.28), (0.16, 0.16)], false);
            line(&[(0.16, 0.26), (0.16, 0.16), (0.26, 0.16)], false);
            line(&[(0.72, 0.72), (0.84, 0.84)], false);
            line(&[(0.84, 0.74), (0.84, 0.84), (0.74, 0.84)], false);
        }
        NavIcon::Focus => {
            // Viewfinder focus corners framing active branch target
            line(&[(0.18, 0.34), (0.18, 0.18), (0.34, 0.18)], false);
            line(&[(0.66, 0.18), (0.82, 0.18), (0.82, 0.34)], false);
            line(&[(0.18, 0.66), (0.18, 0.82), (0.34, 0.82)], false);
            line(&[(0.66, 0.82), (0.82, 0.82), (0.82, 0.66)], false);
            painter.circle_filled(p(0.50, 0.50), rect.width() * 0.11, color);
        }
        NavIcon::Promote | NavIcon::Demote => {
            let left = matches!(icon, NavIcon::Promote);
            let tip = if left { 0.16 } else { 0.84 };
            let back = if left { 0.84 } else { 0.16 };
            line(&[(back, 0.50), (tip, 0.50)], false);
            line(
                &[
                    (if left { 0.42 } else { 0.58 }, 0.24),
                    (tip, 0.50),
                    (if left { 0.42 } else { 0.58 }, 0.76),
                ],
                false,
            );
        }
        NavIcon::Up | NavIcon::Down => {
            let up = matches!(icon, NavIcon::Up);
            let tip = if up { 0.14 } else { 0.86 };
            let back = if up { 0.86 } else { 0.14 };
            line(&[(0.50, back), (0.50, tip)], false);
            line(
                &[
                    (0.24, if up { 0.40 } else { 0.60 }),
                    (0.50, tip),
                    (0.76, if up { 0.40 } else { 0.60 }),
                ],
                false,
            );
        }
        NavIcon::ContextGroup => {
            // Context tag label with attachment ring
            line(
                &[
                    (0.50, 0.14),
                    (0.78, 0.34),
                    (0.78, 0.84),
                    (0.22, 0.84),
                    (0.22, 0.34),
                ],
                true,
            );
            painter.circle_stroke(p(0.50, 0.36), rect.width() * 0.08, stroke);
            thin_line(&[(0.34, 0.58), (0.66, 0.58)], false);
            thin_line(&[(0.34, 0.70), (0.56, 0.70)], false);
        }
        NavIcon::ProjectGroup => {
            // Grouped project folder with child hierarchy branches
            line(
                &[
                    (0.14, 0.18),
                    (0.42, 0.18),
                    (0.50, 0.28),
                    (0.86, 0.28),
                    (0.86, 0.52),
                    (0.14, 0.52),
                ],
                true,
            );
            thin_line(&[(0.26, 0.52), (0.26, 0.84)], false);
            thin_line(&[(0.26, 0.68), (0.42, 0.68)], false);
            line(&[(0.48, 0.68), (0.84, 0.68)], false);
            thin_line(&[(0.26, 0.84), (0.42, 0.84)], false);
            line(&[(0.48, 0.84), (0.74, 0.84)], false);
        }
        NavIcon::Calendar => {
            // Weekly calendar schedule with rings, header, and multi-day indicator
            line(
                &[(0.14, 0.22), (0.86, 0.22), (0.86, 0.88), (0.14, 0.88)],
                true,
            );
            line(&[(0.32, 0.10), (0.32, 0.26)], false);
            line(&[(0.68, 0.10), (0.68, 0.26)], false);
            line(&[(0.14, 0.40), (0.86, 0.40)], false);
            // 7-day indicator bars
            thin_line(&[(0.26, 0.56), (0.44, 0.56)], false);
            thin_line(&[(0.54, 0.56), (0.74, 0.56)], false);
            thin_line(&[(0.26, 0.72), (0.40, 0.72)], false);
            thin_line(&[(0.50, 0.72), (0.74, 0.72)], false);
        }
        NavIcon::Completed => {
            line(
                &[(0.18, 0.18), (0.82, 0.18), (0.82, 0.82), (0.18, 0.82)],
                true,
            );
            line(&[(0.32, 0.50), (0.46, 0.64), (0.72, 0.34)], false);
        }
        NavIcon::Reminder => {
            // Notification bell with top loop and clapper
            line(&[(0.44, 0.14), (0.56, 0.14), (0.50, 0.20)], false);
            line(
                &[
                    (0.50, 0.20),
                    (0.32, 0.30),
                    (0.30, 0.62),
                    (0.16, 0.74),
                    (0.84, 0.74),
                    (0.70, 0.62),
                    (0.68, 0.30),
                    (0.50, 0.20),
                ],
                true,
            );
            painter.circle_filled(p(0.50, 0.84), rect.width() * 0.07, color);
        }
        NavIcon::Modified => {
            line(
                &[(0.16, 0.22), (0.76, 0.22), (0.76, 0.82), (0.16, 0.82)],
                true,
            );
            line(&[(0.32, 0.52), (0.46, 0.66), (0.88, 0.16)], false);
        }
        NavIcon::Gear => {
            painter.circle_stroke(p(0.50, 0.50), rect.width() * 0.26, stroke);
            painter.circle_filled(p(0.50, 0.50), rect.width() * 0.10, color);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                thin_line(
                    &[
                        (0.50 + a.cos() * 0.26, 0.50 + a.sin() * 0.26),
                        (0.50 + a.cos() * 0.42, 0.50 + a.sin() * 0.42),
                    ],
                    false,
                );
            }
        }
        NavIcon::PaneToggleUp => {
            line(
                &[(0.16, 0.10), (0.84, 0.10), (0.84, 0.90), (0.16, 0.90)],
                true,
            );
            thin_line(&[(0.50, 0.72), (0.50, 0.30)], false);
            thin_line(&[(0.34, 0.46), (0.50, 0.28), (0.66, 0.46)], false);
        }
        NavIcon::PaneToggleDown => {
            line(
                &[(0.16, 0.10), (0.84, 0.10), (0.84, 0.90), (0.16, 0.90)],
                true,
            );
            thin_line(&[(0.50, 0.28), (0.50, 0.70)], false);
            thin_line(&[(0.34, 0.54), (0.50, 0.72), (0.66, 0.54)], false);
        }
        NavIcon::PaneToggleLeft => {
            line(
                &[(0.10, 0.16), (0.90, 0.16), (0.90, 0.84), (0.10, 0.84)],
                true,
            );
            thin_line(&[(0.38, 0.16), (0.38, 0.84)], false);
            let left_bar = egui::Rect::from_min_max(p(0.14, 0.20), p(0.35, 0.80));
            painter.rect_filled(
                left_bar,
                egui::CornerRadius::ZERO,
                color.gamma_multiply(0.45),
            );
        }
        NavIcon::PaneToggleRight => {
            line(
                &[(0.10, 0.16), (0.90, 0.16), (0.90, 0.84), (0.10, 0.84)],
                true,
            );
            thin_line(&[(0.62, 0.16), (0.62, 0.84)], false);
            let right_bar = egui::Rect::from_min_max(p(0.65, 0.20), p(0.86, 0.80));
            painter.rect_filled(
                right_bar,
                egui::CornerRadius::ZERO,
                color.gamma_multiply(0.45),
            );
        }
        NavIcon::Sync => {
            // Circular arrows for sync
            let mut top_arc = Vec::new();
            for i in 0..=10 {
                let a = -2.6 + (i as f32 / 10.0) * 2.1;
                top_arc.push((0.50 + a.cos() * 0.34, 0.50 + a.sin() * 0.34));
            }
            line(&top_arc, false);
            thin_line(&[(0.70, 0.16), (0.82, 0.32), (0.64, 0.34)], false);

            let mut bot_arc = Vec::new();
            for i in 0..=10 {
                let a = 0.54 + (i as f32 / 10.0) * 2.1;
                bot_arc.push((0.50 + a.cos() * 0.34, 0.50 + a.sin() * 0.34));
            }
            line(&bot_arc, false);
            thin_line(&[(0.30, 0.84), (0.18, 0.68), (0.36, 0.66)], false);
        }
        NavIcon::Search => {
            painter.circle_stroke(p(0.42, 0.42), rect.width() * 0.26, stroke);
            line(&[(0.62, 0.62), (0.86, 0.86)], false);
        }
        NavIcon::Funnel => {
            line(
                &[
                    (0.14, 0.18),
                    (0.86, 0.18),
                    (0.58, 0.52),
                    (0.58, 0.84),
                    (0.42, 0.78),
                    (0.42, 0.52),
                ],
                true,
            );
        }
        NavIcon::InspectorPropsTab => {
            // Parameter adjustment sliders representing task property controls
            line(&[(0.18, 0.34), (0.82, 0.34)], false);
            painter.circle_filled(p(0.40, 0.34), rect.width() * 0.08, color);
            line(&[(0.18, 0.66), (0.82, 0.66)], false);
            painter.circle_filled(p(0.66, 0.66), rect.width() * 0.08, color);
        }
        NavIcon::InspectorNotesTab => {
            // Notes document with folded corner and line markers
            line(
                &[
                    (0.20, 0.14),
                    (0.60, 0.14),
                    (0.80, 0.34),
                    (0.80, 0.86),
                    (0.20, 0.86),
                ],
                true,
            );
            line(&[(0.60, 0.14), (0.60, 0.34), (0.80, 0.34)], false);
            thin_line(&[(0.32, 0.48), (0.68, 0.48)], false);
            thin_line(&[(0.32, 0.64), (0.58, 0.64)], false);
        }
        NavIcon::BulletList => {
            for y in [0.24_f32, 0.50, 0.76] {
                painter.circle_filled(p(0.20, y), rect.width() * 0.055, color);
                line(&[(0.36, y), (0.84, y)], false);
            }
        }
        NavIcon::Image => {
            line(
                &[(0.14, 0.18), (0.86, 0.18), (0.86, 0.82), (0.14, 0.82)],
                true,
            );
            painter.circle_filled(p(0.68, 0.34), rect.width() * 0.065, color);
            line(
                &[
                    (0.18, 0.76),
                    (0.38, 0.50),
                    (0.54, 0.66),
                    (0.68, 0.54),
                    (0.82, 0.76),
                ],
                false,
            );
        }
        NavIcon::Dashboard => {
            line(
                &[(0.16, 0.16), (0.46, 0.16), (0.46, 0.46), (0.16, 0.46)],
                true,
            );
            line(
                &[(0.54, 0.16), (0.84, 0.16), (0.84, 0.46), (0.54, 0.46)],
                true,
            );
            line(
                &[(0.16, 0.54), (0.46, 0.54), (0.46, 0.84), (0.16, 0.84)],
                true,
            );
            line(
                &[(0.54, 0.54), (0.84, 0.54), (0.84, 0.84), (0.54, 0.84)],
                true,
            );
        }
    }
}

pub(super) fn icon_button(ui: &mut egui::Ui, enabled: bool, icon: NavIcon, tooltip: &str) -> bool {
    let response = ui
        .add_enabled(
            enabled,
            egui::Button::new("")
                .frame(false)
                .min_size(egui::vec2(26.0, 24.0)),
        )
        .on_hover_text(tooltip);
    if response.hovered() && enabled {
        ui.painter().rect_filled(
            response.rect,
            egui::CornerRadius::same(3),
            egui::Color32::from_rgba_unmultiplied(128, 128, 128, 36),
        );
    }
    let color = if matches!(icon, NavIcon::Trash) {
        if enabled {
            egui::Color32::from_rgb(190, 24, 24)
        } else {
            egui::Color32::from_rgb(140, 40, 40)
        }
    } else if enabled {
        ui.visuals().widgets.inactive.fg_stroke.color
    } else {
        ui.visuals().weak_text_color()
    };
    paint_nav_icon(ui.painter(), response.rect.shrink(4.0), icon, color);
    response.clicked()
}

pub(super) fn paint_calendar_grid_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    color: egui::Color32,
) {
    let p = |x: f32, y: f32| {
        egui::pos2(
            rect.left() + x * rect.width(),
            rect.top() + y * rect.height(),
        )
    };
    let stroke = egui::Stroke::new(1.3_f32, color);
    // Outer frame
    painter.rect_stroke(
        egui::Rect::from_min_max(p(0.10, 0.20), p(0.90, 0.90)),
        egui::CornerRadius::same(2),
        stroke,
        egui::StrokeKind::Middle,
    );
    // Header line
    painter.line_segment([p(0.10, 0.38), p(0.90, 0.38)], stroke);
    // Top rings
    painter.line_segment([p(0.30, 0.08), p(0.30, 0.24)], stroke);
    painter.line_segment([p(0.70, 0.08), p(0.70, 0.24)], stroke);
    // 3 rows x 3 columns of dots/small squares
    let dot_sz = (rect.width() * 0.08).max(1.5);
    for y in [0.50_f32, 0.65, 0.80] {
        for x in [0.28_f32, 0.50, 0.72] {
            painter.rect_filled(
                egui::Rect::from_center_size(p(x, y), egui::vec2(dot_sz, dot_sz)),
                egui::CornerRadius::ZERO,
                color.gamma_multiply(0.7),
            );
        }
    }
}

pub(super) fn paint_info_circle_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    color: egui::Color32,
) {
    let p = |x: f32, y: f32| {
        egui::pos2(
            rect.left() + x * rect.width(),
            rect.top() + y * rect.height(),
        )
    };
    let stroke = egui::Stroke::new(1.3_f32, color);
    // Circle
    painter.circle_stroke(p(0.50, 0.50), rect.width() * 0.42, stroke);
    // Dot of 'i'
    painter.circle_filled(p(0.50, 0.32), rect.width() * 0.065, color);
    // Stem of 'i'
    painter.line_segment(
        [p(0.50, 0.44), p(0.50, 0.72)],
        egui::Stroke::new(1.5_f32, color),
    );
    painter.line_segment([p(0.40, 0.72), p(0.60, 0.72)], stroke);
}
