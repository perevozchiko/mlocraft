use super::*;

/// Gives what an entity refers to another ID, or none if it does not exist.
pub(super) trait ReferenceMap {
    fn context(&mut self, id: ContextId) -> Option<ContextId>;
    fn flag(&mut self, id: FlagId) -> Option<FlagId>;
    fn view(&mut self, id: ViewId) -> Option<ViewId>;
}

pub(super) trait MapReferences: Clone {
    fn map_references(&mut self, map: &mut impl ReferenceMap);
}

impl MapReferences for Dashboard {
    fn map_references(&mut self, map: &mut impl ReferenceMap) {
        for pane in &mut self.panes {
            pane.assign_flag_on_drop = pane.assign_flag_on_drop.and_then(|id| map.flag(id));
            pane.assign_context_on_drop =
                pane.assign_context_on_drop.and_then(|id| map.context(id));
            if let DashboardViewTarget::Saved(id) = &mut pane.target {
                // No view has the ID 0, so the pane stays and is empty.
                *id = map.view(*id).unwrap_or(ViewId(0));
            }
        }
    }
}

impl MapReferences for AutomationRule {
    fn map_references(&mut self, map: &mut impl ReferenceMap) {
        let condition = &mut self.condition;
        let context = condition.has_context.and_then(|id| map.context(id));
        let flag = condition.has_flag.and_then(|id| map.flag(id));
        if context.is_some() != condition.has_context.is_some()
            || flag.is_some() != condition.has_flag.is_some()
        {
            // Without the condition the rule would apply to other tasks.
            self.enabled = false;
        }
        condition.has_context = context;
        condition.has_flag = flag;
        self.actions = std::mem::take(&mut self.actions)
            .into_iter()
            .filter_map(|action| match action {
                AutomationAction::SetFlag { flag: Some(id) } => map
                    .flag(id)
                    .map(|id| AutomationAction::SetFlag { flag: Some(id) }),
                AutomationAction::AddContext { context } => map
                    .context(context)
                    .map(|context| AutomationAction::AddContext { context }),
                AutomationAction::RemoveContext { context } => map
                    .context(context)
                    .map(|context| AutomationAction::RemoveContext { context }),
                other => Some(other),
            })
            .collect();
    }
}

impl MapReferences for FormattingRule {
    fn map_references(&mut self, map: &mut impl ReferenceMap) {
        let condition = &mut self.condition;
        let context = condition.context.and_then(|id| map.context(id));
        let flag = condition.flag.and_then(|id| map.flag(id));
        if context.is_some() != condition.context.is_some()
            || flag.is_some() != condition.flag.is_some()
        {
            self.enabled = false;
        }
        condition.context = context;
        condition.flag = flag;
    }
}

/// Collects the UUIDs of what an entity of `workspace` refers to.
struct Recorder<'a> {
    workspace: &'a Workspace,
    links: EntityLinks,
}

impl ReferenceMap for Recorder<'_> {
    fn context(&mut self, id: ContextId) -> Option<ContextId> {
        let uuid = self.workspace.contexts.get(&id)?.uuid;
        self.links.contexts.insert(id, uuid);
        Some(id)
    }

    fn flag(&mut self, id: FlagId) -> Option<FlagId> {
        let uuid = self.workspace.flags.get(&id)?.uuid;
        self.links.flags.insert(id, uuid);
        Some(id)
    }

    fn view(&mut self, id: ViewId) -> Option<ViewId> {
        let uuid = self.workspace.views.get(&id)?.uuid;
        self.links.views.insert(id, uuid);
        Some(id)
    }
}

/// Finds in `workspace` what an entity of another device refers to.
struct Resolver<'a> {
    workspace: &'a Workspace,
    links: &'a EntityLinks,
}

impl ReferenceMap for Resolver<'_> {
    fn context(&mut self, id: ContextId) -> Option<ContextId> {
        self.workspace
            .context_id_by_uuid(*self.links.contexts.get(&id)?)
    }

    fn flag(&mut self, id: FlagId) -> Option<FlagId> {
        self.workspace.flag_id_by_uuid(*self.links.flags.get(&id)?)
    }

    fn view(&mut self, id: ViewId) -> Option<ViewId> {
        self.workspace.view_id_by_uuid(*self.links.views.get(&id)?)
    }
}

/// The UUID of something every new workspace contains. It is the same on every device.
pub(super) fn default_uuid(kind: &str, name: &str) -> Uuid {
    let name = format!("default:{kind}:{name}");
    Uuid::new_v5(&MLOCRAFT_UUID_NAMESPACE, name.as_bytes())
}

impl Workspace {
    fn entity_to_sync<T: MapReferences>(&self, entity: &T) -> (T, EntityLinks) {
        let mut entity = entity.clone();
        let mut recorder = Recorder {
            workspace: self,
            links: EntityLinks::default(),
        };
        entity.map_references(&mut recorder);
        (entity, recorder.links)
    }

    pub(super) fn entity_from_sync<T: MapReferences>(&self, entity: &T, links: &EntityLinks) -> T {
        let mut entity = entity.clone();
        entity.map_references(&mut Resolver {
            workspace: self,
            links,
        });
        entity
    }

    pub fn formatting_rule_id_by_uuid(&self, uuid: Uuid) -> Option<FormattingRuleId> {
        self.formatting_rules
            .iter()
            .find(|rule| rule.uuid == uuid)
            .map(|rule| rule.id)
    }

    /// The commands that make the dashboards, automations and formatting rules of
    /// `before` those of `self`.
    ///
    /// The defaults that a new workspace starts with are not recorded: every device
    /// makes its own, and a workspace from before they had fixed UUIDs would get them twice.
    pub(super) fn diff_dashboards_and_rules(&self, before: &Workspace) -> Vec<WorkspaceCommand> {
        let mut commands = Vec::new();

        for dashboard in self.dashboards.values() {
            let old = before.dashboard_by_uuid(dashboard.uuid);
            let is_default = before.dashboards.is_empty()
                && dashboard.uuid == default_uuid("dashboard", &dashboard.name);
            if old == Some(dashboard) || is_default {
                continue;
            }
            let (dashboard, links) = self.entity_to_sync(dashboard);
            commands.push(if old.is_some() {
                WorkspaceCommand::UpdateDashboard { dashboard, links }
            } else {
                WorkspaceCommand::CreateDashboard { dashboard, links }
            });
        }
        for old in before.dashboards.values() {
            if self.dashboard_id_by_uuid(old.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteDashboard {
                    dashboard_uuid: old.uuid,
                });
            }
        }

        for rule in self.automations.values() {
            let old = before.automation_by_uuid(rule.uuid);
            let is_default = before.automations.is_empty()
                && rule.uuid == default_uuid("automation", &rule.name);
            if old == Some(rule) || is_default {
                continue;
            }
            let (rule, links) = self.entity_to_sync(rule);
            commands.push(if old.is_some() {
                WorkspaceCommand::UpdateAutomation { rule, links }
            } else {
                WorkspaceCommand::CreateAutomation { rule, links }
            });
        }
        for old in before.automations.values() {
            if self.automation_id_by_uuid(old.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteAutomation {
                    rule_uuid: old.uuid,
                });
            }
        }

        let find = |workspace: &Workspace, uuid: Uuid| {
            workspace
                .formatting_rules
                .iter()
                .position(|rule| rule.uuid == uuid)
        };
        // The order in which another device has the rules after the commands below.
        let mut order: Vec<Uuid> = before
            .formatting_rules
            .iter()
            .map(|rule| rule.uuid)
            .filter(|uuid| find(self, *uuid).is_some())
            .collect();
        for rule in &self.formatting_rules {
            let old = find(before, rule.uuid).map(|index| &before.formatting_rules[index]);
            if old.is_none() {
                order.push(rule.uuid);
            }
            let is_default = before.formatting_rules.is_empty()
                && rule.uuid == default_uuid("formatting", &rule.name);
            if old == Some(rule) || is_default {
                continue;
            }
            let (rule, links) = self.entity_to_sync(rule);
            commands.push(if old.is_some() {
                WorkspaceCommand::UpdateFormattingRule { rule, links }
            } else {
                WorkspaceCommand::CreateFormattingRule { rule, links }
            });
        }
        for old in &before.formatting_rules {
            if find(self, old.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteFormattingRule {
                    rule_uuid: old.uuid,
                });
            }
        }
        let rule_uuids: Vec<Uuid> = self.formatting_rules.iter().map(|rule| rule.uuid).collect();
        if order != rule_uuids {
            commands.push(WorkspaceCommand::SetFormattingRuleOrder { rule_uuids });
        }
        commands
    }
}
