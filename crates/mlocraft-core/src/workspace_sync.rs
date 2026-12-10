use super::*;

impl Workspace {
    pub fn new() -> Self {
        Self {
            workspace_id: Uuid::new_v4(),
            tasks: BTreeMap::new(),
            roots: Vec::new(),
            contexts: BTreeMap::new(),
            views: BTreeMap::new(),
            flags: BTreeMap::new(),
            dashboards: BTreeMap::new(),
            automations: BTreeMap::new(),
            formatting_rules: Vec::new(),
            next_task_id: 1,
            next_context_id: 1,
            next_view_id: 1,
            next_flag_id: 1,
            next_dashboard_id: 1,
            next_automation_id: 1,
            next_formatting_rule_id: 1,
            inbox: None,
            sync_state: SyncState {
                device_id: Uuid::new_v4(),
                ..Default::default()
            },
        }
    }

    pub(super) fn check_not_inbox(&self, id: TaskId) -> Result<(), CoreError> {
        if self.inbox == Some(id) {
            Err(CoreError::InboxProtected)
        } else {
            Ok(())
        }
    }

    pub fn inbox_id(&self) -> Option<TaskId> {
        self.inbox.filter(|id| self.tasks.contains_key(id))
    }

    /// Keep the durable Inbox when restoring an older local undo snapshot that
    /// predates its first creation. The Inbox cannot be deleted by a sync command.
    pub fn preserve_inbox_from(&mut self, current: &Workspace) {
        if self.inbox_id().is_some() {
            return;
        }
        let Some(id) = current.inbox_id() else {
            return;
        };
        if self.tasks.contains_key(&id) {
            return;
        }
        let mut inbox = current.tasks[&id].clone();
        inbox.children.clear();
        self.tasks.insert(id, inbox);
        self.roots.insert(0, id);
        self.inbox = Some(id);
        self.next_task_id = self.next_task_id.max(id.0.saturating_add(1));
    }

    pub fn workspace_id(&self) -> Uuid {
        self.workspace_id
    }

    pub fn set_workspace_id(&mut self, id: Uuid) {
        self.workspace_id = id;
    }

    pub fn device_id(&self) -> Uuid {
        self.sync_state.device_id
    }

    pub fn set_device_id(&mut self, device_id: Uuid) {
        self.sync_state.device_id = device_id;
    }

    pub fn server_cursor(&self) -> u64 {
        self.sync_state.server_cursor
    }

    pub fn set_server_cursor(&mut self, cursor: u64) {
        self.sync_state.server_cursor = cursor;
    }

    pub fn lamport_clock(&self) -> u64 {
        self.sync_state.lamport_clock
    }

    pub fn pending_operations(&self) -> &[OperationRecord] {
        &self.sync_state.pending_operations
    }

    pub fn drain_pending_operations(&mut self) -> Vec<OperationRecord> {
        std::mem::take(&mut self.sync_state.pending_operations)
    }

    pub fn acknowledge_operations_up_to(&mut self, op_ids: &[Uuid], server_cursor: u64) {
        let acked: HashSet<Uuid> = op_ids.iter().copied().collect();
        self.sync_state
            .pending_operations
            .retain(|op| !acked.contains(&op.op_id));
        if server_cursor > self.sync_state.server_cursor {
            self.sync_state.server_cursor = server_cursor;
        }
    }

    pub fn is_operation_applied(&self, op_id: &Uuid) -> bool {
        self.sync_state.applied_operation_ids.contains(op_id)
    }

    /// Forgets the IDs of operations that can no longer arrive in a pull.
    ///
    /// The applied set makes applying a pulled operation idempotent. Call this
    /// once a pull has reached the server's latest cursor and the workspace
    /// holds that cursor. Later pulls start above it. Every operation this
    /// device pushed and had acknowledged was committed before that pull
    /// started, so it is at or below the cursor. The only operations that can
    /// still arrive are this device's queued ones, which may already be on the
    /// server if a push reply was lost. The set keeps their IDs and drops the
    /// rest, instead of growing by one ID per operation.
    pub fn forget_pulled_operation_ids(&mut self) {
        let queued: HashSet<Uuid> = self
            .sync_state
            .pending_operations
            .iter()
            .map(|op| op.op_id)
            .collect();
        self.sync_state
            .applied_operation_ids
            .retain(|id| queued.contains(id));
    }

    /// Returns `snapshot`, the server's workspace at `server_cursor`, with this
    /// device's identity and queued operations.
    ///
    /// The queued operations are not in the snapshot: acknowledged ones have
    /// already left the queue. They are applied on top of it and stay queued
    /// for the next push. If one no longer applies to the snapshot, it is
    /// skipped here and stays queued, and the server decides on it when it is
    /// pushed. A server snapshot comes from a pull that has reached the latest
    /// cursor, so the applied set keeps only the queued IDs.
    pub fn rebased_onto_snapshot(&self, mut snapshot: Workspace, server_cursor: u64) -> Workspace {
        let queued = self.sync_state.pending_operations.clone();
        snapshot.sync_state = SyncState {
            device_id: self.sync_state.device_id,
            server_cursor,
            lamport_clock: snapshot
                .sync_state
                .lamport_clock
                .max(self.sync_state.lamport_clock),
            pending_operations: Vec::new(),
            applied_operation_ids: BTreeSet::new(),
        };
        snapshot.apply_remote_operations(&queued);
        for op in &queued {
            snapshot.sync_state.applied_operation_ids.insert(op.op_id);
        }
        snapshot.sync_state.pending_operations = queued;
        snapshot
    }

    pub fn task_by_uuid(&self, uuid: Uuid) -> Option<&Task> {
        self.tasks.values().find(|t| t.uuid == uuid)
    }

    pub fn task_by_uuid_mut(&mut self, uuid: Uuid) -> Option<&mut Task> {
        self.tasks.values_mut().find(|t| t.uuid == uuid)
    }

    pub fn task_id_by_uuid(&self, uuid: Uuid) -> Option<TaskId> {
        self.tasks.values().find(|t| t.uuid == uuid).map(|t| t.id)
    }

    pub fn context_by_uuid(&self, uuid: Uuid) -> Option<&Context> {
        self.contexts.values().find(|c| c.uuid == uuid)
    }

    pub fn context_id_by_uuid(&self, uuid: Uuid) -> Option<ContextId> {
        self.contexts
            .values()
            .find(|c| c.uuid == uuid)
            .map(|c| c.id)
    }

    pub fn flag_by_uuid(&self, uuid: Uuid) -> Option<&Flag> {
        self.flags.values().find(|f| f.uuid == uuid)
    }

    pub fn flag_id_by_uuid(&self, uuid: Uuid) -> Option<FlagId> {
        self.flags.values().find(|f| f.uuid == uuid).map(|f| f.id)
    }

    pub fn view_by_uuid(&self, uuid: Uuid) -> Option<&SavedView> {
        self.views.values().find(|v| v.uuid == uuid)
    }

    pub fn view_id_by_uuid(&self, uuid: Uuid) -> Option<ViewId> {
        self.views.values().find(|v| v.uuid == uuid).map(|v| v.id)
    }

    /// The filter and details that record `view` for other devices.
    pub(super) fn view_to_sync(&self, view: &SavedView) -> (ViewFilter, ViewDetails) {
        let mut filter = view.filter.clone();
        let flag_uuid = |id: &FlagId| self.flags.get(id).map(|flag| flag.uuid);
        let details = ViewDetails {
            contexts: std::mem::take(&mut filter.contexts)
                .iter()
                .filter_map(|id| self.contexts.get(id).map(|context| context.uuid))
                .collect(),
            flag: filter.flag.take().as_ref().and_then(flag_uuid),
            flags: std::mem::take(&mut filter.flags)
                .iter()
                .filter_map(flag_uuid)
                .collect(),
            group: view.group.clone(),
            order: view.order,
            hotkey: view.hotkey.clone(),
        };
        (filter, details)
    }

    /// The filter of a received view with this device's context and flag IDs. Contexts
    /// and flags that no longer exist are left out.
    pub(super) fn view_filter_from_sync(
        &self,
        filter: &ViewFilter,
        details: Option<&ViewDetails>,
    ) -> ViewFilter {
        let mut filter = filter.clone();
        if let Some(details) = details {
            filter.contexts = details
                .contexts
                .iter()
                .filter_map(|uuid| self.context_id_by_uuid(*uuid))
                .collect();
            filter.flag = details.flag.and_then(|uuid| self.flag_id_by_uuid(uuid));
            filter.flags = details
                .flags
                .iter()
                .filter_map(|uuid| self.flag_id_by_uuid(*uuid))
                .collect();
        } else {
            filter.contexts.retain(|id| self.contexts.contains_key(id));
            filter.flag = filter.flag.filter(|id| self.flags.contains_key(id));
            filter.flags.retain(|id| self.flags.contains_key(id));
        }
        filter
    }

    pub fn dashboard_by_uuid(&self, uuid: Uuid) -> Option<&Dashboard> {
        self.dashboards.values().find(|d| d.uuid == uuid)
    }

    pub fn dashboard_id_by_uuid(&self, uuid: Uuid) -> Option<DashboardId> {
        self.dashboards
            .values()
            .find(|d| d.uuid == uuid)
            .map(|d| d.id)
    }

    pub fn automation_by_uuid(&self, uuid: Uuid) -> Option<&AutomationRule> {
        self.automations.values().find(|a| a.uuid == uuid)
    }

    pub fn automation_id_by_uuid(&self, uuid: Uuid) -> Option<AutomationRuleId> {
        self.automations
            .values()
            .find(|a| a.uuid == uuid)
            .map(|a| a.id)
    }

    /// Upgrades legacy or defaulted workspace records by assigning deterministic UUIDs
    /// to entities that do not have persistent non-nil UUIDs.
    pub fn ensure_v2_migration(&mut self) {
        if self.workspace_id.is_nil() {
            self.workspace_id = Uuid::new_v5(&MLOCRAFT_UUID_NAMESPACE, b"workspace:default");
        }
        for (id, task) in &mut self.tasks {
            if task.uuid.is_nil() {
                task.uuid = Uuid::new_v5(&self.workspace_id, format!("task:{}", id.0).as_bytes());
            }
        }
        for (id, context) in &mut self.contexts {
            if context.uuid.is_nil() {
                context.uuid =
                    Uuid::new_v5(&self.workspace_id, format!("context:{}", id.0).as_bytes());
            }
        }
        for (id, flag) in &mut self.flags {
            if flag.uuid.is_nil() {
                flag.uuid = Uuid::new_v5(&self.workspace_id, format!("flag:{}", id.0).as_bytes());
            }
        }
        for (id, view) in &mut self.views {
            if view.uuid.is_nil() {
                view.uuid = Uuid::new_v5(&self.workspace_id, format!("view:{}", id.0).as_bytes());
            }
        }
        for (id, dash) in &mut self.dashboards {
            if dash.uuid.is_nil() {
                dash.uuid =
                    Uuid::new_v5(&self.workspace_id, format!("dashboard:{}", id.0).as_bytes());
            }
        }
        for (id, rule) in &mut self.automations {
            if rule.uuid.is_nil() {
                rule.uuid = Uuid::new_v5(
                    &self.workspace_id,
                    format!("automation:{}", id.0).as_bytes(),
                );
            }
        }
        for rule in &mut self.formatting_rules {
            if rule.uuid.is_nil() {
                rule.uuid = Uuid::new_v5(
                    &self.workspace_id,
                    format!("formatting:{}", rule.id.0).as_bytes(),
                );
            }
        }
        if self.sync_state.device_id.is_nil() {
            self.sync_state.device_id = Uuid::new_v5(&self.workspace_id, b"device:default");
        }
    }

    /// Records and applies a local command, appending an `OperationRecord` to `pending_operations`.
    pub fn apply_command(
        &mut self,
        command: WorkspaceCommand,
    ) -> Result<OperationRecord, CoreError> {
        self.execute_command_internal(&command, false)?;
        self.sync_state.lamport_clock = self.sync_state.lamport_clock.saturating_add(1);
        let op = OperationRecord {
            op_id: Uuid::new_v4(),
            device_id: self.sync_state.device_id,
            timestamp: chrono::Utc::now().naive_utc(),
            lamport_clock: self.sync_state.lamport_clock,
            command,
        };
        self.sync_state.applied_operation_ids.insert(op.op_id);
        self.sync_state.pending_operations.push(op.clone());
        Ok(op)
    }

    pub(super) fn task_depth(&self, mut id: TaskId) -> usize {
        let mut depth = 0;
        let mut visited = HashSet::new();
        while let Some(task) = self.tasks.get(&id) {
            if !visited.insert(id) {
                break;
            }
            if let Some(parent_id) = task.parent {
                depth += 1;
                id = parent_id;
            } else {
                break;
            }
        }
        depth
    }
}
