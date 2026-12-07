use super::*;

impl DesktopApp {
    pub(super) fn persist_profile(&mut self) {
        if !self.profile_dirty {
            return;
        }
        self.capture_active_tab();
        let profile = DesktopProfile {
            sync_server_url: self.sync_server_url.clone(),
            sync_username: self.sync_username.clone(),
            selected_saved_view: match self.view {
                View::Saved(id) => Some(id.0),
                _ => None,
            },
            theme: self.theme,
            show_inspector: self.show_inspector,
            show_views_pane: self.show_views_pane,
            tabs: self.tabs.clone(),
            active_tab: self.active_tab,
            columns: self.columns,
            appearance: self.appearance,
            views_prefs: self.views_prefs.clone(),
            recent_files: self.recent_files.clone(),
            bookmarks: self.bookmarks,
            show_reminder_alerts: self.show_reminder_alerts,
            auto_open_reminders: self.auto_open_reminders,
        };
        let path = profile_file_path(&self.file_path);
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let bytes = serde_json::to_vec_pretty(&profile)?;
            let mut temp_name = path.as_os_str().to_os_string();
            temp_name.push(format!(".tmp.{}", std::process::id()));
            let temporary = PathBuf::from(temp_name);
            std::fs::write(&temporary, bytes)?;
            std::fs::rename(&temporary, &path)?;
            Ok(())
        })();
        match result {
            Ok(()) => self.profile_dirty = false,
            Err(error) => self.notice = Some(format!("Could not save profile: {error}")),
        }
    }

    pub(super) fn persist(&mut self, force: bool) {
        if !self.dirty || !self.save_enabled {
            return;
        }
        if !force && self.last_change.elapsed() < Duration::from_millis(750) {
            return;
        }
        if let Some(parent) = self.file_path.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                self.notice = Some(format!("Could not create the data folder: {error}"));
                return;
            }
        }
        let mut candidate = self.workspace.clone();
        candidate.record_diff_operations(&self.persisted_baseline);
        match candidate.save_json(&self.file_path) {
            Ok(()) => {
                self.workspace = candidate;
                self.persisted_baseline = self.workspace.clone();
                self.dirty = false;
                self.notice = None;
            }
            Err(error) => self.notice = Some(format!("Could not save tasks: {error}")),
        }
    }

    pub(super) fn start_sync(&mut self, ctx: &egui::Context) {
        if self.sync_receiver.is_some() || !self.save_enabled {
            return;
        }
        let Some(token) = self.sync_token.clone() else {
            self.sync_status = "Connect a device in Synchronization settings".into();
            return;
        };
        self.commit_undo_snapshot();
        self.persist(true);
        if self.dirty {
            return;
        }
        let url = self.sync_server_url.clone();
        let workspace = self.workspace.clone();
        let started_clock = workspace.lamport_clock();
        let (sender, receiver) = mpsc::channel();
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let result = sync::SyncClient::new(&url)
                .and_then(|client| client.sync(&token, &workspace))
                .map(SyncEvent::Delta);
            let _ = sender.send(result);
            repaint.request_repaint();
        });
        self.sync_receiver = Some(receiver);
        self.sync_last_attempt = Some(Instant::now());
        self.sync_started_clock = Some(started_clock);
        self.sync_status = "Syncing…".into();
    }

    pub(super) fn start_sync_connection(&mut self, ctx: &egui::Context) {
        if self.sync_receiver.is_some() || !self.save_enabled {
            return;
        }
        self.commit_undo_snapshot();
        self.persist(true);
        if self.dirty {
            return;
        }
        let url = self.sync_server_url.clone();
        let username = self.sync_username.clone();
        let password = std::mem::take(&mut self.sync_password_draft);
        let register = self.sync_register;
        let workspace = self.workspace.clone();
        let started_clock = workspace.lamport_clock();
        let (sender, receiver) = mpsc::channel();
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let result = sync::SyncClient::new(&url)
                .and_then(|client| client.connect(&username, &password, register, &workspace))
                .map(SyncEvent::Connected);
            let _ = sender.send(result);
            repaint.request_repaint();
        });
        self.sync_receiver = Some(receiver);
        self.sync_started_clock = Some(started_clock);
        self.sync_status = "Connecting…".into();
        self.profile_dirty = true;
    }

    pub(super) fn poll_sync_result(&mut self) {
        let result = self
            .sync_receiver
            .as_ref()
            .and_then(|receiver| receiver.try_recv().ok());
        let Some(result) = result else {
            return;
        };
        self.sync_receiver = None;
        let started_clock = self.sync_started_clock.take();
        match result {
            Err(message) => self.sync_status = format!("Sync failed: {message}"),
            Ok(SyncEvent::Connected(bootstrap)) => {
                if bootstrap.workspace.is_some()
                    && started_clock != Some(self.workspace.lamport_clock())
                {
                    self.sync_status =
                        "Local changes were made while connecting. Connect again to keep them."
                            .into();
                    return;
                }
                let mut candidate = bootstrap
                    .workspace
                    .unwrap_or_else(|| self.workspace.clone());
                candidate.acknowledge_operations_up_to(
                    &bootstrap.acknowledged,
                    candidate.server_cursor(),
                );
                if let Err(error) = candidate
                    .validate()
                    .and_then(|_| candidate.save_json(&self.file_path))
                {
                    self.sync_status = format!("Could not save connected workspace: {error}");
                    return;
                }
                if let Err(error) = sync::save_token(
                    &self.sync_server_url,
                    &self.sync_username,
                    candidate.workspace_id(),
                    &bootstrap.token,
                ) {
                    self.sync_status = format!("Could not save device token: {error}");
                    return;
                }
                self.workspace = candidate;
                self.persisted_baseline = self.workspace.clone();
                self.undo_baseline = self.workspace.clone();
                self.undo_history = UndoHistory::default();
                self.sync_token = Some(bootstrap.token);
                self.sync_status = "Connected".into();
                self.sync_last_attempt = None;
                self.profile_dirty = true;
                self.dirty = false;
            }
            Ok(SyncEvent::Delta(delta)) => {
                let mut candidate = if let Some(snapshot) = delta.snapshot {
                    if !self.workspace.pending_operations().is_empty() {
                        self.sync_status =
                            "Snapshot received while local edits are pending; retry later".into();
                        return;
                    }
                    snapshot
                } else {
                    self.workspace.clone()
                };
                candidate
                    .acknowledge_operations_up_to(&delta.acknowledged, candidate.server_cursor());
                for operation in &delta.operations {
                    if let Err(error) = candidate.apply_remote_operation(operation) {
                        self.sync_status = format!("Could not apply remote change: {error}");
                        return;
                    }
                }
                candidate.set_server_cursor(delta.cursor);
                if let Err(error) = candidate
                    .validate()
                    .and_then(|_| candidate.save_json(&self.file_path))
                {
                    self.sync_status = format!("Could not save synchronized workspace: {error}");
                    return;
                }
                self.workspace = candidate;
                self.persisted_baseline = self.workspace.clone();
                self.undo_baseline = self.workspace.clone();
                self.undo_history = UndoHistory::default();
                self.sync_status = "Up to date".into();
            }
        }
    }
}
