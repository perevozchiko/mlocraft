use super::*;

impl Workspace {
    pub fn load_json(path: impl AsRef<Path>) -> Result<Self, CoreError> {
        let bytes = fs::read(path)?;
        Self::decode_json(&bytes)
    }

    pub(super) fn decode_json(bytes: &[u8]) -> Result<Self, CoreError> {
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        let format = value
            .get("format")
            .and_then(|v| v.as_str())
            .ok_or(CoreError::UnsupportedVersion)?;
        let version = value
            .get("version")
            .and_then(|v| v.as_u64())
            .ok_or(CoreError::UnsupportedVersion)? as u32;

        if format != FILE_FORMAT {
            return Err(CoreError::UnsupportedVersion);
        }

        if version == FILE_VERSION_V1 || version == FILE_VERSION_V2 {
            let mut file: WorkspaceFile = serde_json::from_value(value)?;
            file.workspace.ensure_v2_migration();
            file.workspace.validate()?;
            Ok(file.workspace)
        } else {
            Err(CoreError::UnsupportedVersion)
        }
    }

    /// Migrates a legacy FILE_VERSION 1 JSON string to a fully-populated FILE_VERSION 2 Workspace.
    /// Uses deterministic UUID derivation so repeated migrations on any device yield identical UUIDs.
    pub fn migrate_v1_to_v2(json_str: &str) -> Result<Self, CoreError> {
        let value: serde_json::Value = serde_json::from_str(json_str)?;
        let format = value
            .get("format")
            .and_then(|v| v.as_str())
            .ok_or(CoreError::UnsupportedVersion)?;
        let version = value
            .get("version")
            .and_then(|v| v.as_u64())
            .ok_or(CoreError::UnsupportedVersion)? as u32;

        if format != FILE_FORMAT || (version != FILE_VERSION_V1 && version != FILE_VERSION_V2) {
            return Err(CoreError::UnsupportedVersion);
        }

        let mut file: WorkspaceFile = serde_json::from_value(value)?;
        file.workspace.ensure_v2_migration();
        file.workspace.validate()?;
        Ok(file.workspace)
    }

    /// Migrates a v1 workspace file on disk to v2.
    /// Preserves the original file as `<path>.v1.bak` before saving the v2 format.
    pub fn migrate_v1_file(path: impl AsRef<Path>) -> Result<Self, CoreError> {
        let path = path.as_ref();
        let bytes = fs::read(path)?;
        let text =
            std::str::from_utf8(&bytes).map_err(|e| CoreError::CorruptData(e.to_string()))?;
        let workspace = Self::migrate_v1_to_v2(text)?;
        let mut v1_bak_os = path.as_os_str().to_os_string();
        v1_bak_os.push(".v1.bak");
        let v1_bak = PathBuf::from(v1_bak_os);
        PendingFile::write(&v1_bak, &bytes)?.commit(&v1_bak)?;
        workspace.save_json(path)?;
        Ok(workspace)
    }

    /// Tries the primary file first. If it is missing or invalid, reads a
    /// validated `.bak` snapshot without changing either file. Permission and
    /// other I/O errors on the primary file are returned directly.
    pub fn load_json_or_backup(path: impl AsRef<Path>) -> Result<(Self, LoadSource), CoreError> {
        let path = path.as_ref();
        match Self::load_json(path) {
            Ok(workspace) => Ok((workspace, LoadSource::Primary)),
            Err(
                primary @ (CoreError::Json(_)
                | CoreError::UnsupportedVersion
                | CoreError::CorruptData(_)),
            ) => Self::load_json(backup_path(path))
                .map(|workspace| (workspace, LoadSource::Backup))
                .map_err(|backup| {
                    CoreError::CorruptData(format!(
                        "primary file: {primary}; backup file: {backup}"
                    ))
                }),
            Err(CoreError::Io(primary)) if primary.kind() == io::ErrorKind::NotFound => {
                Self::load_json(backup_path(path))
                    .map(|workspace| (workspace, LoadSource::Backup))
                    .map_err(|backup| {
                        CoreError::CorruptData(format!(
                            "primary file is missing; backup file: {backup}"
                        ))
                    })
            }
            Err(error) => Err(error),
        }
    }

    /// Creates a new workspace only if the path does not exist. Other read and
    /// format errors are returned to the caller.
    pub fn load_or_default(path: impl AsRef<Path>) -> Result<Self, CoreError> {
        match Self::load_json(path) {
            Ok(workspace) => Ok(workspace),
            Err(CoreError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(Self::new()),
            Err(error) => Err(error),
        }
    }

    /// Writes a versioned JSON snapshot using synced sibling temporary files.
    /// If a valid primary file exists, its exact bytes become `<path>.bak`
    /// before the new snapshot is installed. A damaged primary is never
    /// overwritten by this method; use [`Self::restore_from_backup`] explicitly.
    ///
    /// The commit uses `std::fs::rename`, which replaces an existing file on
    /// supported Windows, macOS, and Linux filesystems. On filesystems that do
    /// not provide atomic replacement, a crash during the rename can leave an
    /// uncertain primary state; the synced backup remains available. No file
    /// locking is provided, so simultaneous writers must be coordinated above
    /// this library.
    pub fn save_json(&self, path: impl AsRef<Path>) -> Result<(), CoreError> {
        self.validate()?;
        let path = path.as_ref();
        let data = serde_json::to_vec_pretty(&WorkspaceFile {
            format: FILE_FORMAT.to_owned(),
            version: FILE_VERSION,
            workspace: self.clone(),
        })?;
        let new_snapshot = PendingFile::write(path, &data)?;
        match fs::read(path) {
            Ok(previous) => {
                Self::decode_json(&previous)?;
                let backup = backup_path(path);
                PendingFile::write(&backup, &previous)?.commit(&backup)?;
                sync_parent_directory(path)?;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        new_snapshot.commit(path)?;
        sync_parent_directory(path).map_err(CoreError::DurabilityUncertain)?;
        Ok(())
    }

    /// Restores a valid `.bak` snapshot to the primary file. The backup is
    /// left untouched. A damaged primary is replaced only when this method is
    /// called explicitly, after the replacement bytes have been synced.
    pub fn restore_from_backup(path: impl AsRef<Path>) -> Result<Self, CoreError> {
        let path = path.as_ref();
        let backup = backup_path(path);
        let bytes = fs::read(&backup)?;
        let workspace = Self::decode_json(&bytes)?;
        PendingFile::write(path, &bytes)?.commit(path)?;
        sync_parent_directory(path).map_err(CoreError::DurabilityUncertain)?;
        Ok(workspace)
    }

    /// Identifies all tasks eligible for archiving given the specified options.
    /// Returns `(all_archived_ids, top_level_archived_roots)`.
    pub fn find_archivable_tasks(
        &self,
        options: &ArchiveOptions,
    ) -> Result<(BTreeSet<TaskId>, Vec<TaskId>), CoreError> {
        let mut all_archived = BTreeSet::new();
        let mut top_roots = Vec::new();

        match options.scope {
            ArchiveScope::Branch(branch_id) => {
                if !self.tasks.contains_key(&branch_id) {
                    return Err(CoreError::TaskNotFound(branch_id));
                }
                self.inspect_archivable_node(branch_id, options, &mut all_archived, &mut top_roots);
            }
            ArchiveScope::EntireOutline => {
                for &root_id in &self.roots {
                    self.inspect_archivable_node(
                        root_id,
                        options,
                        &mut all_archived,
                        &mut top_roots,
                    );
                }
            }
        }

        Ok((all_archived, top_roots))
    }

    pub(super) fn inspect_archivable_node(
        &self,
        node_id: TaskId,
        options: &ArchiveOptions,
        all_archived: &mut BTreeSet<TaskId>,
        top_roots: &mut Vec<TaskId>,
    ) {
        let Some(task) = self.tasks.get(&node_id) else {
            return;
        };

        // Trashed tasks are not archived from outline
        if task.deleted_at.is_some() {
            return;
        }

        // Branch marked "do not archive"
        if !options.include_do_not_archive && task.do_not_archive {
            return;
        }

        if task.status == TaskStatus::Completed {
            let date_ok = match options.completed_before {
                Some(cutoff) => task.dates.completed.is_some_and(|c| c <= cutoff),
                None => true,
            };

            // Cannot archive if active tasks depend on this task
            let dep_ok = !self
                .tasks
                .values()
                .any(|t| t.status == TaskStatus::Active && t.dependencies.contains(&node_id));

            if date_ok && dep_ok {
                let subtasks_ok = if options.require_all_subtasks_completed {
                    self.is_subtree_completely_completed(node_id, options.include_do_not_archive)
                } else {
                    true
                };

                if subtasks_ok {
                    top_roots.push(node_id);
                    self.collect_subtree_ids(node_id, all_archived);
                    return;
                }
            }
        }

        // If this node was not archived as a completed unit:
        // Only folders can have their children examined while the parent itself remains in the workspace.
        // Completed subtasks of open projects or recurring tasks are NOT archived.
        if task.kind == TaskKind::Folder {
            for child in &task.children {
                self.inspect_archivable_node(*child, options, all_archived, top_roots);
            }
        }
    }

    pub(super) fn is_subtree_completely_completed(
        &self,
        root_id: TaskId,
        include_do_not_archive: bool,
    ) -> bool {
        let mut stack = vec![root_id];
        while let Some(curr_id) = stack.pop() {
            let Some(curr) = self.tasks.get(&curr_id) else {
                return false;
            };
            if curr.status != TaskStatus::Completed || curr.deleted_at.is_some() {
                return false;
            }
            if !include_do_not_archive && curr.do_not_archive {
                return false;
            }
            if self
                .tasks
                .values()
                .any(|t| t.status == TaskStatus::Active && t.dependencies.contains(&curr_id))
            {
                return false;
            }
            for child in &curr.children {
                stack.push(*child);
            }
        }
        true
    }

    pub(super) fn collect_subtree_ids(&self, root_id: TaskId, out: &mut BTreeSet<TaskId>) {
        let mut stack = vec![root_id];
        while let Some(curr_id) = stack.pop() {
            out.insert(curr_id);
            if let Some(t) = self.tasks.get(&curr_id) {
                for c in &t.children {
                    stack.push(*c);
                }
            }
        }
    }

    /// Archives completed tasks matching the specified options into a separate file.
    /// The target archive file is updated atomically and verified before any tasks are
    /// removed from the current workspace. Corrupted archive files or backups are never
    /// overwritten.
    pub fn archive(
        &mut self,
        archive_path: Option<&Path>,
        options: &ArchiveOptions,
    ) -> Result<ArchiveReport, CoreError> {
        self.validate()?;
        if !options.purge_permanently && archive_path.is_none() {
            return Err(CoreError::CorruptData(
                "an archive destination path is required unless purging permanently".into(),
            ));
        }

        let (all_archived, top_roots) = self.find_archivable_tasks(options)?;
        if all_archived.is_empty() {
            return Ok(ArchiveReport {
                archived_task_count: 0,
                archived_roots: Vec::new(),
            });
        }

        if !options.purge_permanently {
            let path = archive_path.expect("checked above");
            // 1. Prepare target archive workspace
            let mut archive_ws = if path.exists() {
                // Note: load_json_or_backup will fail safely on a damaged primary/backup!
                let (ws, _) = Self::load_json_or_backup(path)?;
                ws
            } else {
                Self::new()
            };

            // 2. Clone each top-level archived branch into archive_ws
            for &root_id in &top_roots {
                let mut id_map = BTreeMap::new();
                let mut branch_nodes = Vec::new();
                let mut stack = vec![root_id];
                while let Some(curr) = stack.pop() {
                    branch_nodes.push(curr);
                    if let Some(t) = self.tasks.get(&curr) {
                        for c in &t.children {
                            stack.push(*c);
                        }
                    }
                }

                // Allocate IDs in archive_ws
                for &old_id in &branch_nodes {
                    let new_id = if archive_ws.tasks.contains_key(&old_id) {
                        let id = TaskId(archive_ws.next_task_id);
                        archive_ws.next_task_id =
                            archive_ws.next_task_id.checked_add(1).ok_or_else(|| {
                                CoreError::CorruptData("task ID counter overflow".into())
                            })?;
                        id
                    } else {
                        if old_id.0 >= archive_ws.next_task_id {
                            archive_ws.next_task_id = old_id.0 + 1;
                        }
                        old_id
                    };
                    id_map.insert(old_id, new_id);
                }

                // Copy tasks with remapped IDs
                for &old_id in &branch_nodes {
                    let old_task = &self.tasks[&old_id];
                    let new_id = id_map[&old_id];
                    let new_parent = if old_id == root_id {
                        None
                    } else {
                        old_task
                            .parent
                            .map(|p| id_map.get(&p).copied().unwrap_or(p))
                    };
                    let new_children: Vec<TaskId> = old_task
                        .children
                        .iter()
                        .map(|c| id_map.get(c).copied().unwrap_or(*c))
                        .collect();
                    let new_deps: BTreeSet<TaskId> = old_task
                        .dependencies
                        .iter()
                        .map(|d| id_map.get(d).copied().unwrap_or(*d))
                        .collect();

                    let cloned_task = Task {
                        id: new_id,
                        uuid: old_task.uuid,
                        title: old_task.title.clone(),
                        notes: old_task.notes.clone(),
                        parent: new_parent,
                        children: new_children,
                        kind: old_task.kind,
                        status: old_task.status,
                        dates: old_task.dates,
                        contexts: old_task.contexts.clone(),
                        dependencies: new_deps,
                        dependency_rule: old_task.dependency_rule,
                        project_mode: old_task.project_mode,
                        importance: old_task.importance,
                        urgency: old_task.urgency,
                        effort_points: old_task.effort_points,
                        recurrence: old_task.recurrence,
                        occurrences: old_task.occurrences.clone(),
                        hide_in_actions: old_task.hide_in_actions,
                        goal: old_task.goal,
                        review_date: old_task.review_date,
                        review_interval_days: old_task.review_interval_days,
                        deleted_at: old_task.deleted_at,
                        starred: old_task.starred,
                        created_at: old_task.created_at,
                        modified_at: old_task.modified_at,
                        reminder_at: old_task.reminder_at,
                        reminder_dismissed: old_task.reminder_dismissed,
                        flag: old_task.flag,
                        do_not_archive: old_task.do_not_archive,
                        text_tags: old_task.text_tags.clone(),
                        time_required_minutes: old_task.time_required_minutes,
                    };
                    archive_ws.tasks.insert(new_id, cloned_task);
                }

                let new_root = id_map[&root_id];
                archive_ws.roots.push(new_root);

                // Copy referenced contexts and flags
                for &old_id in &branch_nodes {
                    let task = &self.tasks[&old_id];
                    for &cid in &task.contexts {
                        if let std::collections::btree_map::Entry::Vacant(e) =
                            archive_ws.contexts.entry(cid)
                        {
                            if let Some(ctx) = self.contexts.get(&cid) {
                                e.insert(ctx.clone());
                                if cid.0 >= archive_ws.next_context_id {
                                    archive_ws.next_context_id = cid.0 + 1;
                                }
                            }
                        }
                    }
                    if let Some(fid) = task.flag {
                        if let std::collections::btree_map::Entry::Vacant(e) =
                            archive_ws.flags.entry(fid)
                        {
                            if let Some(flg) = self.flags.get(&fid) {
                                e.insert(flg.clone());
                                if fid.0 >= archive_ws.next_flag_id {
                                    archive_ws.next_flag_id = fid.0 + 1;
                                }
                            }
                        }
                    }
                }
            }

            // Validate and atomically save archive workspace
            archive_ws.validate()?;
            archive_ws.save_json(path)?;
            // Verify archive file on disk
            let (verified, _) = Self::load_json_or_backup(path)?;
            verified.validate()?;
        }

        // 3. Remove archived tasks from working workspace if requested
        if options.remove_from_workspace {
            for &root_id in &top_roots {
                if let Some(pos) = self.roots.iter().position(|r| *r == root_id) {
                    self.roots.remove(pos);
                }
                if let Some(parent_id) = self.tasks.get(&root_id).and_then(|t| t.parent) {
                    if let Some(parent_task) = self.tasks.get_mut(&parent_id) {
                        parent_task.children.retain(|c| *c != root_id);
                    }
                }
            }

            for id in &all_archived {
                self.tasks.remove(id);
            }

            for task in self.tasks.values_mut() {
                task.dependencies.retain(|dep| !all_archived.contains(dep));
            }

            self.validate()?;
        }

        Ok(ArchiveReport {
            archived_task_count: all_archived.len(),
            archived_roots: top_roots,
        })
    }

    /// Restores specified branches from an archive file back into the current workspace
    /// under `target_parent` (or at the root if `None`).
    /// Returns the new TaskIds of the restored roots in `self`.
    pub fn restore_from_archive(
        &mut self,
        archive_path: impl AsRef<Path>,
        root_ids: &[TaskId],
        target_parent: Option<TaskId>,
    ) -> Result<Vec<TaskId>, CoreError> {
        self.validate()?;
        if let Some(pid) = target_parent {
            if !self.tasks.contains_key(&pid) {
                return Err(CoreError::TaskNotFound(pid));
            }
        }

        let (archive_ws, _) = Self::load_json_or_backup(archive_path)?;
        archive_ws.validate()?;

        let mut restored_roots = Vec::new();

        for &orig_root in root_ids {
            if !archive_ws.tasks.contains_key(&orig_root) {
                return Err(CoreError::TaskNotFound(orig_root));
            }

            // Collect all descendants of orig_root in archive_ws
            let mut branch_nodes = Vec::new();
            let mut stack = vec![orig_root];
            while let Some(curr) = stack.pop() {
                branch_nodes.push(curr);
                if let Some(t) = archive_ws.tasks.get(&curr) {
                    for c in &t.children {
                        stack.push(*c);
                    }
                }
            }

            // Remap IDs
            let mut id_map = BTreeMap::new();
            for &old_id in &branch_nodes {
                let new_id = if self.tasks.contains_key(&old_id) {
                    let id = TaskId(self.next_task_id);
                    self.next_task_id = self
                        .next_task_id
                        .checked_add(1)
                        .ok_or_else(|| CoreError::CorruptData("task ID counter overflow".into()))?;
                    id
                } else {
                    if old_id.0 >= self.next_task_id {
                        self.next_task_id = old_id.0 + 1;
                    }
                    old_id
                };
                id_map.insert(old_id, new_id);
            }

            // Insert tasks
            for &old_id in &branch_nodes {
                let old_task = &archive_ws.tasks[&old_id];
                let new_id = id_map[&old_id];
                let new_parent = if old_id == orig_root {
                    target_parent
                } else {
                    old_task
                        .parent
                        .map(|p| id_map.get(&p).copied().unwrap_or(p))
                };
                let new_children: Vec<TaskId> = old_task
                    .children
                    .iter()
                    .map(|c| id_map.get(c).copied().unwrap_or(*c))
                    .collect();
                let new_deps: BTreeSet<TaskId> = old_task
                    .dependencies
                    .iter()
                    .map(|d| id_map.get(d).copied().unwrap_or(*d))
                    .collect();

                let restored_uuid =
                    if self.task_by_uuid(old_task.uuid).is_some() || old_task.uuid.is_nil() {
                        Uuid::new_v4()
                    } else {
                        old_task.uuid
                    };
                let restored_task = Task {
                    id: new_id,
                    uuid: restored_uuid,
                    title: old_task.title.clone(),
                    notes: old_task.notes.clone(),
                    parent: new_parent,
                    children: new_children,
                    kind: old_task.kind,
                    status: old_task.status,
                    dates: old_task.dates,
                    contexts: old_task.contexts.clone(),
                    dependencies: new_deps,
                    dependency_rule: old_task.dependency_rule,
                    project_mode: old_task.project_mode,
                    importance: old_task.importance,
                    urgency: old_task.urgency,
                    effort_points: old_task.effort_points,
                    recurrence: old_task.recurrence,
                    occurrences: old_task.occurrences.clone(),
                    hide_in_actions: old_task.hide_in_actions,
                    goal: old_task.goal,
                    review_date: old_task.review_date,
                    review_interval_days: old_task.review_interval_days,
                    deleted_at: old_task.deleted_at,
                    starred: old_task.starred,
                    created_at: old_task.created_at,
                    modified_at: old_task.modified_at,
                    reminder_at: old_task.reminder_at,
                    reminder_dismissed: old_task.reminder_dismissed,
                    flag: old_task.flag,
                    do_not_archive: old_task.do_not_archive,
                    text_tags: old_task.text_tags.clone(),
                    time_required_minutes: old_task.time_required_minutes,
                };
                self.tasks.insert(new_id, restored_task);
            }

            let new_root = id_map[&orig_root];
            if let Some(pid) = target_parent {
                let parent = self.tasks.get_mut(&pid).unwrap();
                if parent.kind == TaskKind::Task {
                    parent.kind = TaskKind::Project;
                }
                parent.children.push(new_root);
            } else {
                self.roots.push(new_root);
            }
            restored_roots.push(new_root);

            // Copy contexts and flags
            for &old_id in &branch_nodes {
                let t = &archive_ws.tasks[&old_id];
                for &cid in &t.contexts {
                    if let std::collections::btree_map::Entry::Vacant(e) = self.contexts.entry(cid)
                    {
                        if let Some(ctx) = archive_ws.contexts.get(&cid) {
                            e.insert(ctx.clone());
                            if cid.0 >= self.next_context_id {
                                self.next_context_id = cid.0 + 1;
                            }
                        }
                    }
                }
                if let Some(fid) = t.flag {
                    if let std::collections::btree_map::Entry::Vacant(e) = self.flags.entry(fid) {
                        if let Some(flg) = archive_ws.flags.get(&fid) {
                            e.insert(flg.clone());
                            if fid.0 >= self.next_flag_id {
                                self.next_flag_id = fid.0 + 1;
                            }
                        }
                    }
                }
            }
        }

        self.validate()?;
        Ok(restored_roots)
    }
}
