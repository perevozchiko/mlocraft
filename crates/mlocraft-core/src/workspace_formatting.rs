use super::workspace_sync_links::default_uuid;
use super::*;

impl Workspace {
    pub fn formatting_rules(&self) -> &[FormattingRule] {
        &self.formatting_rules
    }

    pub fn formatting_rule(&self, id: FormattingRuleId) -> Result<&FormattingRule, CoreError> {
        self.formatting_rules
            .iter()
            .find(|r| r.id == id)
            .ok_or(CoreError::FormattingRuleNotFound(id))
    }

    pub fn formatting_rule_mut(
        &mut self,
        id: FormattingRuleId,
    ) -> Result<&mut FormattingRule, CoreError> {
        self.formatting_rules
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or(CoreError::FormattingRuleNotFound(id))
    }

    pub fn add_formatting_rule_with_uuid(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
        condition: FormattingCondition,
        style: TaskTextStyle,
    ) -> Result<FormattingRuleId, CoreError> {
        let name = nonempty(name.into())?;
        let id = FormattingRuleId(self.next_formatting_rule_id);
        self.next_formatting_rule_id = self
            .next_formatting_rule_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("formatting rule ID space exhausted".into()))?;
        self.formatting_rules.push(FormattingRule {
            id,
            uuid,
            name,
            enabled: true,
            condition,
            style,
        });
        Ok(id)
    }

    pub fn add_formatting_rule(
        &mut self,
        name: impl Into<String>,
        condition: FormattingCondition,
        style: TaskTextStyle,
    ) -> Result<FormattingRuleId, CoreError> {
        self.add_formatting_rule_with_uuid(Uuid::new_v4(), name, condition, style)
    }

    pub fn update_formatting_rule(&mut self, rule: FormattingRule) -> Result<(), CoreError> {
        let name = nonempty(rule.name.clone())?;
        let index = self
            .formatting_rules
            .iter()
            .position(|r| r.id == rule.id)
            .ok_or(CoreError::FormattingRuleNotFound(rule.id))?;
        let mut r = rule;
        r.name = name;
        self.formatting_rules[index] = r;
        Ok(())
    }

    /// Replaces all the rules, in order. A rule with the ID 0 is new; the others must
    /// exist. Rules that are left out are removed.
    pub fn set_formatting_rules(&mut self, rules: Vec<FormattingRule>) -> Result<(), CoreError> {
        let mut proposed = self.clone();
        let mut result: Vec<FormattingRule> = Vec::with_capacity(rules.len());
        for mut rule in rules {
            if rule.id == FormattingRuleId(0) {
                let id = proposed.add_formatting_rule(rule.name, rule.condition, rule.style)?;
                let added = proposed.formatting_rule_mut(id)?;
                added.enabled = rule.enabled;
                result.push(added.clone());
                continue;
            }
            if result.iter().any(|other| other.id == rule.id) {
                return Err(CoreError::CorruptData(
                    "a formatting rule is repeated".into(),
                ));
            }
            rule.uuid = self.formatting_rule(rule.id)?.uuid;
            rule.name = nonempty(rule.name)?;
            result.push(rule);
        }
        proposed.formatting_rules = result;
        *self = proposed;
        Ok(())
    }

    pub fn remove_formatting_rule(&mut self, id: FormattingRuleId) -> Result<(), CoreError> {
        let index = self
            .formatting_rules
            .iter()
            .position(|r| r.id == id)
            .ok_or(CoreError::FormattingRuleNotFound(id))?;
        self.formatting_rules.remove(index);
        Ok(())
    }

    pub fn move_formatting_rule(
        &mut self,
        id: FormattingRuleId,
        up: bool,
    ) -> Result<(), CoreError> {
        let index = self
            .formatting_rules
            .iter()
            .position(|r| r.id == id)
            .ok_or(CoreError::FormattingRuleNotFound(id))?;
        if up {
            if index > 0 {
                self.formatting_rules.swap(index, index - 1);
            }
        } else if index + 1 < self.formatting_rules.len() {
            self.formatting_rules.swap(index, index + 1);
        }
        Ok(())
    }

    pub fn evaluate_task_style(&self, task_id: TaskId, today: NaiveDate) -> TaskTextStyle {
        let task = match self.tasks.get(&task_id) {
            Some(t) => t,
            None => return TaskTextStyle::default(),
        };

        let mut computed = TaskTextStyle::default();

        for rule in &self.formatting_rules {
            if !rule.enabled {
                continue;
            }

            let cond = &rule.condition;
            if let Some(status) = cond.status {
                if task.status != status {
                    continue;
                }
            }
            if let Some(kind) = cond.kind {
                if task.kind != kind {
                    continue;
                }
            }
            if let Some(flag) = cond.flag {
                if task.flag != Some(flag) {
                    continue;
                }
            }
            if let Some(context) = cond.context {
                if !task.contexts.contains(&context) {
                    continue;
                }
            }
            if let Some(starred) = cond.starred {
                if task.starred != starred {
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
            if let Some(due_cond) = cond.due {
                let matches_due = match due_cond {
                    FormattingDueCondition::Overdue => {
                        task.status != TaskStatus::Completed
                            && task.dates.due.is_some_and(|d| d < today)
                    }
                    FormattingDueCondition::DueToday => {
                        task.status != TaskStatus::Completed && task.dates.due == Some(today)
                    }
                    FormattingDueCondition::DueTomorrow => {
                        task.status != TaskStatus::Completed
                            && task.dates.due == Some(today + chrono::Duration::days(1))
                    }
                    FormattingDueCondition::DueNext7Days => {
                        task.status != TaskStatus::Completed
                            && task.dates.due.is_some_and(|d| {
                                d >= today && d <= today + chrono::Duration::days(7)
                            })
                    }
                    FormattingDueCondition::NoDueDate => task.dates.due.is_none(),
                };
                if !matches_due {
                    continue;
                }
            }

            computed.bold |= rule.style.bold;
            computed.italic |= rule.style.italic;
            computed.strikethrough |= rule.style.strikethrough;
            if computed.color_rgb.is_none() && rule.style.color_rgb.is_some() {
                computed.color_rgb = rule.style.color_rgb;
            }
        }

        computed
    }

    pub fn seed_default_formatting_rules(&mut self) {
        if !self.formatting_rules.is_empty() {
            return;
        }

        let _ = self.add_formatting_rule_with_uuid(
            default_uuid("formatting", "Overdue Tasks"),
            "Overdue Tasks",
            FormattingCondition {
                due: Some(FormattingDueCondition::Overdue),
                ..Default::default()
            },
            TaskTextStyle {
                bold: true,
                color_rgb: Some([239, 68, 68]), // Red
                ..Default::default()
            },
        );

        let _ = self.add_formatting_rule_with_uuid(
            default_uuid("formatting", "Due Today"),
            "Due Today",
            FormattingCondition {
                due: Some(FormattingDueCondition::DueToday),
                ..Default::default()
            },
            TaskTextStyle {
                bold: true,
                color_rgb: Some([249, 115, 22]), // Orange
                ..Default::default()
            },
        );

        let _ = self.add_formatting_rule_with_uuid(
            default_uuid("formatting", "Starred Tasks"),
            "Starred Tasks",
            FormattingCondition {
                starred: Some(true),
                ..Default::default()
            },
            TaskTextStyle {
                color_rgb: Some([234, 179, 8]), // Amber/Gold
                ..Default::default()
            },
        );

        let _ = self.add_formatting_rule_with_uuid(
            default_uuid("formatting", "Completed Tasks"),
            "Completed Tasks",
            FormattingCondition {
                status: Some(TaskStatus::Completed),
                ..Default::default()
            },
            TaskTextStyle {
                strikethrough: true,
                color_rgb: Some([148, 163, 184]), // Slate
                ..Default::default()
            },
        );
    }

    pub fn seed_defaults(&mut self) {
        self.seed_default_dashboards();
        self.seed_default_automations();
        self.seed_default_formatting_rules();
    }
}
