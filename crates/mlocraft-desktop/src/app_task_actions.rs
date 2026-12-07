use super::*;

impl DesktopApp {
    pub(super) fn copy_selected_task(&mut self, ctx: &egui::Context) {
        let ids: Vec<TaskId> = if !self.multi_selected.is_empty() {
            self.multi_selected.iter().copied().collect()
        } else if let Some(id) = self.selected {
            vec![id]
        } else {
            return;
        };
        if let Ok(copied) = self.workspace.copy_task_branches(&ids) {
            let text = self.export_task_branch_as_text(ids[0]);
            ctx.copy_text(text);
            self.task_clipboard = Some(copied);
            self.notice = Some(format!("Copied {} task(s) to clipboard.", ids.len()));
        }
    }

    pub(super) fn copy_selected_as_text(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.selected {
            let text = self.export_task_branch_as_text(id);
            ctx.copy_text(text);
            self.notice = Some("Copied task branch as text.".into());
        }
    }

    pub(super) fn copy_selected_as_local_link(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.selected {
            if let Some(task) = self.workspace.tasks.get(&id) {
                let link = format_task_link(task);
                let title = task.title.clone();
                ctx.copy_text(link);
                self.notice = Some(format!("Copied local link for task #{}: {}", id.0, title));
            }
        }
    }

    pub(super) fn copy_selected_as_url(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.selected {
            let url = format_task_url(id);
            ctx.copy_text(url.clone());
            self.notice = Some(format!("Copied URL for task #{}: {}", id.0, url));
        }
    }

    pub(super) fn paste_task(&mut self, as_subtask: bool) {
        let Some(copied) = self.task_clipboard.clone() else {
            self.notice = Some("Clipboard is empty.".into());
            return;
        };
        let (parent, index) = if as_subtask {
            if let Some(sel) = self.selected {
                let child_count = self
                    .workspace
                    .tasks
                    .get(&sel)
                    .map_or(0, |t| t.children.len());
                (Some(sel), child_count)
            } else {
                (None, self.workspace.roots.len())
            }
        } else if let Some(sel) = self.selected {
            let parent = self.workspace.tasks.get(&sel).and_then(|t| t.parent);
            let siblings = match parent {
                Some(p) => self
                    .workspace
                    .tasks
                    .get(&p)
                    .map_or_else(Vec::new, |pt| pt.children.clone()),
                None => self.workspace.roots.clone(),
            };
            let pos = siblings
                .iter()
                .position(|&s| s == sel)
                .map(|i| i + 1)
                .unwrap_or(siblings.len());
            (parent, pos)
        } else {
            (None, self.workspace.roots.len())
        };

        if let Ok(new_ids) = self
            .workspace
            .paste_task_branches(&copied, parent, index, false)
        {
            if let Some(&first) = new_ids.first() {
                self.select(first);
                if let Some(p) = parent {
                    self.expanded.insert(p);
                }
                self.mark_dirty();
                self.notice = Some(format!("Pasted {} task(s).", new_ids.len()));
            }
        }
    }

    pub(super) fn paste_text_as_subtasks(&mut self) {
        let text = match arboard::Clipboard::new().and_then(|mut cb| cb.get_text()) {
            Ok(t) if !t.trim().is_empty() => t,
            _ => {
                self.notice = Some("Clipboard does not contain text.".into());
                return;
            }
        };
        let parent = self.selected;
        match self
            .workspace
            .import_outline_with_options(parent, &text, true)
        {
            Ok(ids) => {
                let count = ids.len();
                if let Some(p) = parent {
                    self.expanded.insert(p);
                }
                self.mark_dirty();
                self.notice = Some(format!("Imported {count} subtasks from clipboard text."));
            }
            Err(err) => {
                self.notice = Some(format!("Could not paste text as subtasks: {err}"));
            }
        }
    }

    pub(super) fn delete_selected_task(&mut self, today: NaiveDate) {
        if self.multi_selected.len() > 1 {
            let sel_ids: Vec<TaskId> = self.multi_selected.iter().copied().collect();
            let _ = self.workspace.batch_trash(&sel_ids, today);
            self.selected = None;
            self.multi_selected.clear();
            self.mark_dirty();
        } else if let Some(sel) = self.selected {
            if self.workspace.trash_task(sel, today).is_ok() {
                self.selected = None;
                self.multi_selected.clear();
                self.mark_dirty();
            }
        }
    }

    pub(super) fn select_sibling(&mut self, offset: isize) {
        let Some(id) = self.selected else { return };
        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };
        let siblings = match task.parent {
            Some(p) => self
                .workspace
                .tasks
                .get(&p)
                .map_or_else(Vec::new, |pt| pt.children.clone()),
            None => self.workspace.roots.clone(),
        };
        if let Some(pos) = siblings.iter().position(|&s| s == id) {
            let max_idx = siblings.len().saturating_sub(1) as isize;
            let target = (pos as isize + offset).clamp(0, max_idx) as usize;
            if target != pos {
                self.select(siblings[target]);
            }
        }
    }

    pub(super) fn select_project(&mut self, offset: isize) {
        let projects: Vec<TaskId> = self
            .cached_visible_ids
            .iter()
            .copied()
            .filter(|&id| {
                self.workspace
                    .tasks
                    .get(&id)
                    .is_some_and(|t| t.kind == TaskKind::Project)
            })
            .collect();
        if projects.is_empty() {
            return;
        }
        let cur_pos = self
            .selected
            .and_then(|sel| projects.iter().position(|&p| p == sel));
        let next_idx = match cur_pos {
            Some(pos) => {
                let max_idx = projects.len().saturating_sub(1) as isize;
                (pos as isize + offset).clamp(0, max_idx) as usize
            }
            None => {
                if offset > 0 {
                    0
                } else {
                    projects.len() - 1
                }
            }
        };
        self.select(projects[next_idx]);
    }

    pub(super) fn complete_branch_recursive(
        &mut self,
        root_id: TaskId,
        completed: bool,
        _today: NaiveDate,
    ) {
        let mut stack = vec![root_id];
        let mut ids = Vec::new();
        while let Some(id) = stack.pop() {
            ids.push(id);
            if let Some(task) = self.workspace.tasks.get(&id) {
                stack.extend(task.children.iter().copied());
            }
        }
        for id in ids {
            self.set_completed(id, completed);
        }
        self.mark_dirty();
        self.notice = Some(if completed {
            "Completed task and all subtasks.".into()
        } else {
            "Uncompleted task and all subtasks.".into()
        });
    }

    pub(super) fn clear_contexts_branch_recursive(&mut self, root_id: TaskId) {
        let mut stack = vec![root_id];
        while let Some(id) = stack.pop() {
            if let Some(task) = self.workspace.tasks.get_mut(&id) {
                stack.extend(task.children.iter().copied());
                task.contexts.clear();
            }
        }
        self.mark_dirty();
        self.notice = Some("Cleared contexts for task and all subtasks.".into());
    }

    pub(super) fn sort_subtasks(&mut self, parent_id: Option<TaskId>) {
        let mut children = match parent_id {
            Some(pid) => {
                if let Some(task) = self.workspace.tasks.get(&pid) {
                    task.children.clone()
                } else {
                    return;
                }
            }
            None => self.workspace.roots.clone(),
        };
        let tasks = &self.workspace.tasks;
        children.sort_by(|a, b| {
            let ta = tasks
                .get(a)
                .map(|t| t.title.to_lowercase())
                .unwrap_or_default();
            let tb = tasks
                .get(b)
                .map(|t| t.title.to_lowercase())
                .unwrap_or_default();
            ta.cmp(&tb)
        });
        match parent_id {
            Some(pid) => {
                if let Some(task) = self.workspace.tasks.get_mut(&pid) {
                    task.children = children;
                }
            }
            None => self.workspace.roots = children,
        }
        self.mark_dirty();
        self.notice = Some("Subtasks sorted alphabetically.".into());
    }

    pub(super) fn toggle_expand_subtasks(&mut self, id: TaskId) {
        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };
        if task.children.is_empty() {
            return;
        }
        let is_expanded = self.expanded.contains(&id);
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            if is_expanded {
                self.expanded.remove(&cur);
            } else {
                self.expanded.insert(cur);
            }
            if let Some(t) = self.workspace.tasks.get(&cur) {
                stack.extend(t.children.iter().copied());
            }
        }
        self.profile_dirty = true;
    }

    pub(super) fn set_flag_by_name(&mut self, flag_name: &str) {
        let flag_id = self.workspace.flags.iter().find_map(|(id, f)| {
            if f.name.eq_ignore_ascii_case(flag_name) {
                Some(*id)
            } else {
                None
            }
        });
        if let Some(fid) = flag_id {
            if let Some(sel) = self.selected {
                if let Some(task) = self.workspace.tasks.get_mut(&sel) {
                    task.flag = Some(fid);
                    self.mark_dirty();
                }
            }
        }
    }

    pub(super) fn export_task_branch_as_text(&self, root_id: TaskId) -> String {
        let mut out = String::new();
        fn visit(ws: &Workspace, id: TaskId, depth: usize, out: &mut String) {
            if let Some(task) = ws.tasks.get(&id) {
                if task.deleted_at.is_some() {
                    return;
                }
                let indent = "\t".repeat(depth);
                out.push_str(&format!("{}{}\n", indent, task.title));
                for &child in &task.children {
                    visit(ws, child, depth + 1, out);
                }
            }
        }
        visit(&self.workspace, root_id, 0, &mut out);
        out
    }
}
