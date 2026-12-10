use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AutomationRuleId(pub u64);

impl Display for AutomationRuleId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutomationEvent {
    TaskCompleted,
    ProjectCompleted,
    TaskCreated,
    TaskReviewed,
}

impl Display for AutomationEvent {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::TaskCompleted => write!(f, "Task Completed"),
            Self::ProjectCompleted => write!(f, "Project Completed"),
            Self::TaskCreated => write!(f, "Task Created"),
            Self::TaskReviewed => write!(f, "Task Reviewed"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AutomationCondition {
    #[serde(default)]
    pub is_project: Option<bool>,
    #[serde(default)]
    pub has_context: Option<ContextId>,
    #[serde(default)]
    pub has_flag: Option<FlagId>,
    #[serde(default)]
    pub min_importance: Option<i32>,
    #[serde(default)]
    pub min_urgency: Option<i32>,
    #[serde(default)]
    pub title_contains: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutomationAction {
    PlaySound { sound_name: String },
    ShowNotification { message: String },
    OpenUrl { url: String },
    ExecuteCommand { command: String },
    SetFlag { flag: Option<FlagId> },
    AddContext { context: ContextId },
    RemoveContext { context: ContextId },
    SetStarred { starred: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationRule {
    pub id: AutomationRuleId,
    #[serde(default)]
    pub uuid: Uuid,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub event: AutomationEvent,
    #[serde(default)]
    pub condition: AutomationCondition,
    #[serde(default)]
    pub actions: Vec<AutomationAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExecutedAction {
    pub rule_id: AutomationRuleId,
    pub rule_name: String,
    pub task_id: TaskId,
    pub task_title: String,
    pub action: AutomationAction,
}
