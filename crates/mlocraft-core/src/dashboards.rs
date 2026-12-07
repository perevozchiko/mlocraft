use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DashboardId(pub u64);

impl Display for DashboardId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DashboardViewTarget {
    Outline,
    Inbox,
    #[default]
    Actions,
    Projects,
    Goals,
    Starred,
    Review,
    DueSoon,
    CompletedRecently,
    ModifiedRecently,
    Trash,
    Saved(ViewId),
}

impl DashboardViewTarget {
    pub fn default_title(&self, ws: &Workspace) -> String {
        match self {
            Self::Outline => "Outline".to_string(),
            Self::Inbox => "Inbox".to_string(),
            Self::Actions => "Active Actions".to_string(),
            Self::Projects => "Projects".to_string(),
            Self::Goals => "Goals".to_string(),
            Self::Starred => "Starred".to_string(),
            Self::Review => "Review".to_string(),
            Self::DueSoon => "Due Soon".to_string(),
            Self::CompletedRecently => "Completed Recently".to_string(),
            Self::ModifiedRecently => "Modified Recently".to_string(),
            Self::Trash => "Trash".to_string(),
            Self::Saved(id) => ws
                .views
                .get(id)
                .map_or_else(|| format!("View #{}", id.0), |v| v.name.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardPane {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub target: DashboardViewTarget,
    #[serde(default)]
    pub assign_flag_on_drop: Option<FlagId>,
    #[serde(default)]
    pub assign_context_on_drop: Option<ContextId>,
}

pub fn default_dashboard_columns() -> usize {
    2
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dashboard {
    pub id: DashboardId,
    #[serde(default)]
    pub uuid: Uuid,
    pub name: String,
    #[serde(default = "default_dashboard_columns")]
    pub columns: usize,
    #[serde(default)]
    pub panes: Vec<DashboardPane>,
    #[serde(default)]
    pub hotkey: Option<String>,
}
