use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FormattingRuleId(pub u64);

impl std::fmt::Display for FormattingRuleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormattingDueCondition {
    Overdue,
    DueToday,
    DueTomorrow,
    DueNext7Days,
    NoDueDate,
}

impl std::fmt::Display for FormattingDueCondition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Overdue => write!(f, "Overdue"),
            Self::DueToday => write!(f, "Due Today"),
            Self::DueTomorrow => write!(f, "Due Tomorrow"),
            Self::DueNext7Days => write!(f, "Due Next 7 Days"),
            Self::NoDueDate => write!(f, "No Due Date"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct FormattingCondition {
    #[serde(default)]
    pub due: Option<FormattingDueCondition>,
    #[serde(default)]
    pub status: Option<TaskStatus>,
    #[serde(default)]
    pub kind: Option<TaskKind>,
    #[serde(default)]
    pub flag: Option<FlagId>,
    #[serde(default)]
    pub context: Option<ContextId>,
    #[serde(default)]
    pub starred: Option<bool>,
    #[serde(default)]
    pub min_importance: Option<i32>,
    #[serde(default)]
    pub min_urgency: Option<i32>,
    #[serde(default)]
    pub title_contains: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TaskTextStyle {
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub strikethrough: bool,
    #[serde(default)]
    pub color_rgb: Option<[u8; 3]>,
}

impl TaskTextStyle {
    pub fn is_empty(&self) -> bool {
        !self.bold && !self.italic && !self.strikethrough && self.color_rgb.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormattingRule {
    pub id: FormattingRuleId,
    #[serde(default)]
    pub uuid: Uuid,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub condition: FormattingCondition,
    #[serde(default)]
    pub style: TaskTextStyle,
}
