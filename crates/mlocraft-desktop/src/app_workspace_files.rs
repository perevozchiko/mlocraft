use super::*;

impl DesktopApp {
    pub(super) fn open_file_modal(&mut self, mode: FileModalMode) {
        self.file_modal_mode = Some(mode);
        self.file_modal_overwrite = false;
        self.file_modal_dir = self
            .file_path
            .parent()
            .map_or_else(|| PathBuf::from("."), PathBuf::from);
        self.file_modal_name = match mode {
            FileModalMode::New => "new-workspace.json".to_owned(),
            FileModalMode::Open | FileModalMode::SaveAs => self.file_path.file_name().map_or_else(
                || "workspace.json".to_owned(),
                |n| n.to_string_lossy().into_owned(),
            ),
        };
    }

    pub(super) fn switch_workspace_file(&mut self, path: PathBuf) {
        self.commit_undo_snapshot();
        self.persist(true);
        self.persist_profile();
        let recent = self.recent_files.clone();
        *self = Self::from_file_path(path, recent);
        self.profile_dirty = true;
    }

    pub(super) fn create_new_workspace_file(&mut self, path: PathBuf, overwrite: bool) {
        if path.exists() && !overwrite {
            self.notice = Some(format!(
                "File {} already exists. Enable overwrite or choose another name.",
                path.display()
            ));
            return;
        }
        if path.exists() && Workspace::load_json(&path).is_err() {
            self.notice = Some(format!(
                "Refusing to overwrite unreadable file {} to prevent data loss.",
                path.display()
            ));
            return;
        }
        self.commit_undo_snapshot();
        self.persist(true);
        self.persist_profile();
        if let Some(parent) = path.parent() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                self.notice = Some(format!("Could not create folder: {err}"));
                return;
            }
        }
        let mut fresh = Workspace::new();
        fresh.ensure_inbox();
        fresh.ensure_default_flags();
        if let Err(err) = fresh.save_json(&path) {
            self.notice = Some(format!("Could not create workspace: {err}"));
            return;
        }
        let recent = self.recent_files.clone();
        *self = Self::from_file_path(path, recent);
        self.profile_dirty = true;
    }

    pub(super) fn save_workspace_as_file(&mut self, path: PathBuf, overwrite: bool) {
        if path != self.file_path && path.exists() && !overwrite {
            self.notice = Some(format!(
                "File {} already exists. Enable overwrite or choose another name.",
                path.display()
            ));
            return;
        }
        if path != self.file_path && path.exists() && Workspace::load_json(&path).is_err() {
            self.notice = Some(format!(
                "Refusing to overwrite unreadable file {} to prevent data loss.",
                path.display()
            ));
            return;
        }
        self.commit_undo_snapshot();
        self.persist(true);
        self.persist_profile();
        if let Some(parent) = path.parent() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                self.notice = Some(format!("Could not create folder: {err}"));
                return;
            }
        }
        match self.workspace.save_json(&path) {
            Ok(()) => {
                self.file_path = path.clone();
                self.save_enabled = true;
                self.backup_available = false;
                self.dirty = false;
                push_unique_recent(&mut self.recent_files, path.clone());
                self.profile_dirty = true;
                self.persist_profile();
                self.notice = Some(format!("Workspace saved as {}.", path.display()));
            }
            Err(err) => {
                self.notice = Some(format!("Could not save workspace: {err}"));
            }
        }
    }

    pub(super) fn mark_dirty(&mut self) {
        self.dirty = true;
        self.profile_dirty = true;
        self.last_change = Instant::now();
        self.undo_changed = true;
    }

    /// Called once per frame: stores the pre-edit snapshot, merging edits made in quick succession.
    pub(super) fn commit_undo_snapshot(&mut self) {
        if !self.undo_changed {
            return;
        }
        self.undo_changed = false;
        let merge = self
            .undo_last_record
            .is_some_and(|at| at.elapsed() < Duration::from_millis(800));
        if !merge {
            self.undo_history.record(self.undo_baseline.clone());
        }
        self.undo_last_record = Some(Instant::now());
        self.workspace
            .stamp_modified(&self.undo_baseline, Local::now().naive_local());
        self.undo_baseline = self.workspace.clone();
    }

    pub(super) fn apply_restored_workspace(&mut self, restored: Workspace) {
        let mut restored = restored;
        restored.sync_state = self.workspace.sync_state.clone();
        restored.preserve_inbox_from(&self.workspace);
        self.workspace = restored;
        self.undo_baseline = self.workspace.clone();
        self.undo_changed = false;
        self.undo_last_record = None;
        self.dirty = true;
        self.profile_dirty = true;
        self.last_change = Instant::now();
        match self.selected {
            Some(id) if self.workspace.tasks.contains_key(&id) => self.select_internal(id),
            _ => self.selected = None,
        }
    }

    pub(super) fn undo(&mut self) {
        if !self.save_enabled {
            return;
        }
        self.commit_undo_snapshot();
        if let Some(restored) = self.undo_history.undo(self.workspace.clone()) {
            self.apply_restored_workspace(restored);
        }
    }

    pub(super) fn redo(&mut self) {
        if !self.save_enabled {
            return;
        }
        self.commit_undo_snapshot();
        if let Some(restored) = self.undo_history.redo(self.workspace.clone()) {
            self.apply_restored_workspace(restored);
        }
    }
}
