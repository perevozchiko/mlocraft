use super::workspace_sync_links::default_uuid;
use super::*;

impl Workspace {
    pub fn automation_rule(&self, id: AutomationRuleId) -> Result<&AutomationRule, CoreError> {
        self.automations
            .get(&id)
            .ok_or(CoreError::AutomationNotFound(id))
    }

    pub fn automation_rule_mut(
        &mut self,
        id: AutomationRuleId,
    ) -> Result<&mut AutomationRule, CoreError> {
        self.automations
            .get_mut(&id)
            .ok_or(CoreError::AutomationNotFound(id))
    }

    pub fn add_automation_rule_with_uuid(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
        event: AutomationEvent,
        condition: AutomationCondition,
        actions: Vec<AutomationAction>,
    ) -> Result<AutomationRuleId, CoreError> {
        let name = nonempty(name.into())?;
        let id = AutomationRuleId(self.next_automation_id);
        self.next_automation_id = self
            .next_automation_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("automation rule ID space exhausted".into()))?;
        self.automations.insert(
            id,
            AutomationRule {
                id,
                uuid,
                name,
                enabled: true,
                event,
                condition,
                actions,
            },
        );
        Ok(id)
    }

    pub fn add_automation_rule(
        &mut self,
        name: impl Into<String>,
        event: AutomationEvent,
        condition: AutomationCondition,
        actions: Vec<AutomationAction>,
    ) -> Result<AutomationRuleId, CoreError> {
        self.add_automation_rule_with_uuid(Uuid::new_v4(), name, event, condition, actions)
    }

    pub fn update_automation_rule(&mut self, rule: AutomationRule) -> Result<(), CoreError> {
        let name = nonempty(rule.name.clone())?;
        if !self.automations.contains_key(&rule.id) {
            return Err(CoreError::AutomationNotFound(rule.id));
        }
        let mut r = rule;
        r.name = name;
        self.automations.insert(r.id, r);
        Ok(())
    }

    /// Replaces all the rules. A rule with the ID 0 is new; the others must exist.
    /// Rules that are left out are removed.
    pub fn set_automation_rules(&mut self, rules: Vec<AutomationRule>) -> Result<(), CoreError> {
        let mut proposed = self.clone();
        let mut result = BTreeMap::new();
        for mut rule in rules {
            if rule.id == AutomationRuleId(0) {
                let id = proposed.add_automation_rule(
                    rule.name,
                    rule.event,
                    rule.condition,
                    rule.actions,
                )?;
                let added = proposed.automation_rule_mut(id)?;
                added.enabled = rule.enabled;
                result.insert(id, added.clone());
                continue;
            }
            rule.uuid = self.automation_rule(rule.id)?.uuid;
            rule.name = nonempty(rule.name)?;
            if result.insert(rule.id, rule).is_some() {
                return Err(CoreError::CorruptData("an automation is repeated".into()));
            }
        }
        proposed.automations = result;
        *self = proposed;
        Ok(())
    }

    pub fn remove_automation_rule(&mut self, id: AutomationRuleId) -> Result<(), CoreError> {
        if self.automations.remove(&id).is_some() {
            Ok(())
        } else {
            Err(CoreError::AutomationNotFound(id))
        }
    }

    pub fn trigger_automation(
        &mut self,
        event: AutomationEvent,
        task_id: TaskId,
    ) -> Vec<ExecutedAction> {
        let task = match self.tasks.get(&task_id) {
            Some(t) => t.clone(),
            None => return Vec::new(),
        };

        let mut executed = Vec::new();
        let rules: Vec<AutomationRule> = self.automations.values().cloned().collect();

        for rule in rules {
            if !rule.enabled || rule.event != event {
                continue;
            }

            let cond = &rule.condition;
            if let Some(is_proj) = cond.is_project {
                let task_is_proj = task.kind == TaskKind::Project;
                if task_is_proj != is_proj {
                    continue;
                }
            }
            if let Some(ctx) = cond.has_context {
                if !task.contexts.contains(&ctx) {
                    continue;
                }
            }
            if let Some(flg) = cond.has_flag {
                if task.flag != Some(flg) {
                    continue;
                }
            }
            if let Some(min_imp) = cond.min_importance {
                if (task.importance as i32) < min_imp {
                    continue;
                }
            }
            if let Some(min_urg) = cond.min_urgency {
                if (task.urgency as i32) < min_urg {
                    continue;
                }
            }
            if let Some(ref text) = cond.title_contains {
                if !task.title.to_lowercase().contains(&text.to_lowercase()) {
                    continue;
                }
            }

            for action in &rule.actions {
                let mut applied_action = action.clone();
                match &action {
                    AutomationAction::SetFlag { flag } => {
                        let _ = self.set_task_flag(task_id, *flag);
                    }
                    AutomationAction::AddContext { context } => {
                        let _ = self.add_task_context(task_id, *context);
                    }
                    AutomationAction::RemoveContext { context } => {
                        let _ = self.remove_task_context(task_id, *context);
                    }
                    AutomationAction::SetStarred { starred } => {
                        if let Some(t) = self.tasks.get_mut(&task_id) {
                            t.starred = *starred;
                        }
                    }
                    AutomationAction::ShowNotification { message } => {
                        let formatted = message
                            .replace("{title}", &task.title)
                            .replace("{id}", &task_id.0.to_string());
                        applied_action = AutomationAction::ShowNotification { message: formatted };
                    }
                    AutomationAction::OpenUrl { url } => {
                        let formatted = url
                            .replace("{title}", &task.title)
                            .replace("{id}", &task_id.0.to_string());
                        applied_action = AutomationAction::OpenUrl { url: formatted };
                    }
                    AutomationAction::ExecuteCommand { command } => {
                        let formatted = command
                            .replace("{title}", &task.title)
                            .replace("{id}", &task_id.0.to_string());
                        applied_action = AutomationAction::ExecuteCommand { command: formatted };
                    }
                    AutomationAction::PlaySound { .. } => {}
                }

                executed.push(ExecutedAction {
                    rule_id: rule.id,
                    rule_name: rule.name.clone(),
                    task_id,
                    task_title: task.title.clone(),
                    action: applied_action,
                });
            }
        }

        executed
    }

    pub fn seed_default_automations(&mut self) {
        if !self.automations.is_empty() {
            return;
        }

        let _ = self.add_automation_rule_with_uuid(
            default_uuid("automation", "Celebrate Project Completion"),
            "Celebrate Project Completion",
            AutomationEvent::ProjectCompleted,
            AutomationCondition {
                is_project: Some(true),
                ..Default::default()
            },
            vec![
                AutomationAction::ShowNotification {
                    message: "Project '{title}' has been successfully completed! 🎯".to_string(),
                },
                AutomationAction::PlaySound {
                    sound_name: "Fanfare".to_string(),
                },
            ],
        );

        let _ = self.add_automation_rule_with_uuid(
            default_uuid("automation", "Notify on Task Review"),
            "Notify on Task Review",
            AutomationEvent::TaskReviewed,
            AutomationCondition::default(),
            vec![
                AutomationAction::ShowNotification {
                    message: "Periodic review completed for '{title}'".to_string(),
                },
                AutomationAction::PlaySound {
                    sound_name: "Chime".to_string(),
                },
            ],
        );
    }

    // ==========================================
    // F32: Auto-Formatting / Conditional Rules
    // ==========================================
}
