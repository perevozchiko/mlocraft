use super::*;

/// How an optional table column is shown: by available width, always, or never.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ColumnMode {
    #[default]
    Auto,
    Show,
    Hide,
}

impl ColumnMode {
    fn resolve(self, auto: bool) -> bool {
        match self {
            Self::Auto => auto,
            Self::Show => true,
            Self::Hide => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(super) struct ColumnPrefs {
    #[serde(default)]
    pub(super) context: ColumnMode,
    #[serde(default)]
    pub(super) icons: ColumnMode,
    #[serde(default)]
    pub(super) goal: ColumnMode,
    #[serde(default)]
    pub(super) progress: ColumnMode,
    #[serde(default)]
    pub(super) importance: ColumnMode,
    #[serde(default = "default_column_order")]
    pub(super) order: [TableColumn; 7],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TableColumn {
    Context,
    Icons,
    Goal,
    Progress,
    DueDate,
    Importance,
    Star,
}

pub(super) fn default_column_order() -> [TableColumn; 7] {
    [
        TableColumn::Context,
        TableColumn::Icons,
        TableColumn::Goal,
        TableColumn::Progress,
        TableColumn::DueDate,
        TableColumn::Importance,
        TableColumn::Star,
    ]
}

impl Default for ColumnPrefs {
    fn default() -> Self {
        Self {
            context: ColumnMode::Auto,
            icons: ColumnMode::Auto,
            goal: ColumnMode::Auto,
            progress: ColumnMode::Auto,
            importance: ColumnMode::Auto,
            order: default_column_order(),
        }
    }
}

impl ColumnPrefs {
    pub(super) fn entries_mut(&mut self) -> [(&'static str, &mut ColumnMode); 5] {
        [
            ("Context", &mut self.context),
            ("Icons", &mut self.icons),
            ("Goal", &mut self.goal),
            ("Progress", &mut self.progress),
            ("Priority", &mut self.importance),
        ]
    }

    pub(super) fn ordered_columns(&self) -> [TableColumn; 7] {
        let mut ordered = default_column_order();
        let mut count = 0;
        for column in self.order.into_iter().chain(default_column_order()) {
            if !ordered[..count].contains(&column) {
                ordered[count] = column;
                count += 1;
            }
        }
        ordered
    }

    pub(super) fn move_column(&mut self, column: TableColumn, direction: isize) {
        let mut order = self.ordered_columns();
        let index = order.iter().position(|item| *item == column).unwrap();
        if let Some(other) = index.checked_add_signed(direction) {
            if other < order.len() {
                order.swap(index, other);
                self.order = order;
            }
        }
    }
}

impl TableColumn {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Context => "Context",
            Self::Icons => "Icons",
            Self::Goal => "Goal",
            Self::Progress => "Progress",
            Self::DueDate => "Due Date",
            Self::Importance => "Importance",
            Self::Star => "Star",
        }
    }
}

pub(super) struct TableLayout {
    pub(super) tree_width: f32,
    pub(super) context: bool,
    pub(super) icons: bool,
    pub(super) goal: bool,
    pub(super) progress: bool,
    pub(super) importance: bool,
}

impl TableLayout {
    pub(super) fn new(width: f32, prefs: &ColumnPrefs) -> Self {
        let context = prefs.context.resolve(width >= 1100.0);
        let icons = prefs.icons.resolve(width >= 370.0);
        let goal = prefs.goal.resolve(width >= 1100.0);
        let progress = prefs.progress.resolve(width >= 1400.0);
        let importance = prefs.importance.resolve(width >= 1400.0);
        let optional_width = if context { 110.0 } else { 0.0 }
            + if icons { 45.0 } else { 0.0 }
            + if goal { 60.0 } else { 0.0 }
            + if progress { 60.0 } else { 0.0 }
            + if importance { 50.0 } else { 0.0 };
        let column_count = 3
            + usize::from(context)
            + usize::from(icons)
            + usize::from(goal)
            + usize::from(progress)
            + usize::from(importance);
        let tree_width =
            (width - optional_width - 95.0 - 24.0 - (column_count - 1) as f32 * 6.0).max(120.0);
        Self {
            tree_width,
            context,
            icons,
            goal,
            progress,
            importance,
        }
    }

    pub(super) fn visible(&self, column: TableColumn) -> bool {
        match column {
            TableColumn::Context => self.context,
            TableColumn::Icons => self.icons,
            TableColumn::Goal => self.goal,
            TableColumn::Progress => self.progress,
            TableColumn::Importance => self.importance,
            TableColumn::DueDate | TableColumn::Star => true,
        }
    }
}

impl TableColumn {
    pub(super) fn width(self) -> f32 {
        match self {
            Self::Context => 110.0,
            Self::Icons => 45.0,
            Self::Goal | Self::Progress => 60.0,
            Self::DueDate => 95.0,
            Self::Importance => 50.0,
            Self::Star => 24.0,
        }
    }
}

pub(super) fn table_cell(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    add: impl FnOnce(&mut egui::Ui),
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(child.clip_rect().intersect(rect));
    add(&mut child);
}
