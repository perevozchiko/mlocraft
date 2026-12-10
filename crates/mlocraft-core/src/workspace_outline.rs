use super::*;

impl Workspace {
    /// Imports an indented text outline. Indentation (tabs or spaces)
    /// structures the hierarchy. Lines with children become projects; leaf lines
    /// become plain tasks.
    pub fn import_outline(
        &mut self,
        parent: Option<TaskId>,
        text: &str,
    ) -> Result<Vec<TaskId>, CoreError> {
        self.import_outline_with_options(parent, text, false)
    }

    /// Imports an indented text outline with optional inline token parsing
    /// (`@Context`, `due:YYYY-MM-DD`, `start:YYYY-MM-DD`, `!star`, `-p`, `-f`,
    /// `imp:0..200`, `urg:0..200`). If `parent` is a plain task, it is promoted
    /// to a project so subtasks can be attached under it.
    pub fn import_outline_with_options(
        &mut self,
        parent: Option<TaskId>,
        text: &str,
        parse_inline: bool,
    ) -> Result<Vec<TaskId>, CoreError> {
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.is_empty() {
            return Ok(Vec::new());
        }

        if let Some(pid) = parent {
            let p = self.task_mut(pid)?;
            if p.kind == TaskKind::Task {
                p.kind = TaskKind::Project;
            }
        }

        let mut parsed: Vec<(usize, &str)> = Vec::with_capacity(lines.len());
        for line in lines {
            let mut indent = 0;
            for ch in line.chars() {
                if ch == ' ' {
                    indent += 1;
                } else if ch == '\t' {
                    indent += 4;
                } else {
                    break;
                }
            }
            parsed.push((indent, line.trim()));
        }

        let mut created_roots = Vec::new();
        let mut stack: Vec<(usize, TaskId)> = Vec::new();

        for i in 0..parsed.len() {
            let (indent, raw_line) = parsed[i];
            let has_children = i + 1 < parsed.len() && parsed[i + 1].0 > indent;

            let (title, explicit_kind, contexts, start_date, due_date, starred, imp, urg) =
                if parse_inline {
                    self.parse_inline_task_tokens(raw_line)?
                } else {
                    (
                        raw_line.to_owned(),
                        None,
                        BTreeSet::new(),
                        None,
                        None,
                        false,
                        0,
                        0,
                    )
                };

            let kind = match (explicit_kind, has_children) {
                (Some(TaskKind::Folder), _) => TaskKind::Folder,
                (Some(TaskKind::Project), _) | (_, true) => TaskKind::Project,
                (Some(TaskKind::Task) | None, false) => TaskKind::Task,
            };

            while let Some((parent_indent, _)) = stack.last() {
                if *parent_indent >= indent {
                    stack.pop();
                } else {
                    break;
                }
            }

            let item_parent = stack.last().map(|(_, id)| *id).or(parent);
            let new_id = self.create_task(item_parent, kind, title)?;

            if !contexts.is_empty() {
                self.set_task_contexts(new_id, contexts)?;
            }
            if start_date.is_some() || due_date.is_some() {
                let effective_start = match (start_date, due_date) {
                    (Some(s), Some(d)) if s > d => Some(d),
                    (s, _) => s,
                };
                self.set_dates(
                    new_id,
                    TaskDates {
                        start: effective_start,
                        due: due_date,
                        completed: None,
                        ..Default::default()
                    },
                )?;
            }
            if starred {
                self.set_starred(new_id, true)?;
            }
            if imp > 0 || urg > 0 {
                self.set_scoring(new_id, imp, urg, None)?;
            }

            if stack.is_empty() {
                created_roots.push(new_id);
            }
            if has_children {
                stack.push((indent, new_id));
            }
        }

        Ok(created_roots)
    }
}
